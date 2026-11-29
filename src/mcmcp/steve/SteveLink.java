package mcmcp.steve;

import java.nio.charset.StandardCharsets;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import mcmcp.mcp.Json;
import mcmcp.mcp.McpServer;

/**
 * The meeting point between the game and the STEVE-1 worker, a separate Python program that runs
 * the model on the GPU. The worker calls the /steve endpoint; the game side is the Steve action.
 *
 * The worker asks for work ("wait"), and gets a job when the steve tool starts. Then it loops on
 * "step": each call hands over the action the model chose and gets back the next frame, captured
 * after the game tick that action was applied in. That mirrors the simulator STEVE-1 was trained
 * in, where every action gets one tick and then one new picture.
 *
 * This class has no Minecraft imports, so the server can set it up before the game has started.
 * Everything is guarded by one lock: the worker's calls arrive on HTTP threads, the game's on its own.
 */
public final class SteveLink {
    private static final long WAIT_FOR_JOB_SECONDS = 25;
    private static final long WAIT_FOR_FRAME_SECONDS = 10;
    /** What a waiting step is given when its job has ended. */
    private static final byte[] JOB_OVER = new byte[0];

    public record Job(long id, String prompt, double condScale) {}

    private static final Object lock = new Object();
    private static long nextId = 1;
    private static Job job;
    private static boolean taken;
    private static Map<String, Object> pendingAction;
    private static CompletableFuture<byte[]> waiter;
    private static long waiterWantsCapture;
    private static long captureCount;
    private static volatile long lastWorkerNanos;

    private SteveLink() {}

    // ---- The game's side ----

    /** Offers a job to the worker. */
    public static Job start(String prompt, double condScale) {
        synchronized (lock) {
            job = new Job(nextId++, prompt, condScale);
            taken = false;
            pendingAction = null;
            lock.notifyAll();
            return job;
        }
    }

    /** Ends the current job. The worker's next step, or the one it's waiting on, is told it's over. */
    public static void end() {
        synchronized (lock) {
            job = null;
            pendingAction = null;
            if (waiter != null) {
                waiter.complete(JOB_OVER);
                waiter = null;
            }
        }
    }

    /** Whether the worker has picked up the current job. */
    public static boolean taken() {
        synchronized (lock) {
            return taken;
        }
    }

    /** Whether the worker has called at all within this many nanoseconds. */
    public static boolean workerSeenWithin(long nanos) {
        long last = lastWorkerNanos;
        return last != 0 && System.nanoTime() - last < nanos;
    }

    /**
     * The action the worker sent, if a new one has arrived, for the game to apply now. The worker
     * then waits for the first frame captured from here on, which will show that action's tick.
     */
    public static Map<String, Object> takeAction() {
        synchronized (lock) {
            Map<String, Object> action = pendingAction;
            if (action != null) {
                pendingAction = null;
                waiterWantsCapture = captureCount + 1;
            }
            return action;
        }
    }

    /** Numbers the capture the game is about to request. */
    public static long nextCapture() {
        synchronized (lock) {
            return ++captureCount;
        }
    }

    /** A captured frame is ready, as rows of RGB bytes. */
    public static void frame(long capture, byte[] rgb) {
        synchronized (lock) {
            if (waiter != null && capture >= waiterWantsCapture) {
                waiter.complete(rgb);
                waiter = null;
            }
        }
    }

    // ---- The worker's side ----

    /** Handles one POST to /steve. */
    public static McpServer.Response handle(byte[] body) throws InterruptedException {
        Map<String, Object> request = Json.asObj(Json.parse(new String(body, StandardCharsets.UTF_8)));
        lastWorkerNanos = System.nanoTime();
        return switch (String.valueOf(request.get("op"))) {
            case "wait" -> waitForJob();
            case "step" -> step(request);
            default -> McpServer.Response.json(400, Json.obj("error", "Unknown op. Use wait or step."));
        };
    }

    private static McpServer.Response waitForJob() throws InterruptedException {
        long deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(WAIT_FOR_JOB_SECONDS);
        synchronized (lock) {
            while (job == null || taken) {
                long millis = (deadline - System.nanoTime()) / 1_000_000;
                if (millis <= 0) {
                    return McpServer.Response.json(200, Json.obj("job", null));
                }
                lock.wait(millis);
            }
            taken = true;
            return McpServer.Response.json(200,
                    Json.obj("job", Json.obj("id", job.id(), "prompt", job.prompt(), "cond_scale", job.condScale())));
        }
    }

    private static McpServer.Response step(Map<String, Object> request) throws InterruptedException {
        CompletableFuture<byte[]> mine = new CompletableFuture<>();
        synchronized (lock) {
            Object id = request.get("id");
            if (job == null || !(id instanceof Number number) || number.longValue() != job.id()) {
                return jobOver();
            }
            Object action = request.get("action");
            if (action != null) {
                pendingAction = Json.asObj(action);
                // Not until it's been applied: takeAction sets which capture counts.
                waiterWantsCapture = Long.MAX_VALUE;
            } else {
                waiterWantsCapture = captureCount + 1;
            }
            waiter = mine;
        }
        byte[] frame;
        try {
            frame = mine.get(WAIT_FOR_FRAME_SECONDS, TimeUnit.SECONDS);
        } catch (TimeoutException e) {
            // The game is paused, or a reflex has the controls. An empty reply tells the worker to ask again.
            return new McpServer.Response(200, Map.of("X-Steve-Done", "0"), new byte[0]);
        } catch (ExecutionException e) {
            throw new IllegalStateException(e);
        }
        if (frame == JOB_OVER) {
            return jobOver();
        }
        return new McpServer.Response(200, Map.of("X-Steve-Done", "0", "Content-Type", "application/octet-stream"), frame);
    }

    private static McpServer.Response jobOver() {
        return new McpServer.Response(200, Map.of("X-Steve-Done", "1"), new byte[0]);
    }
}
