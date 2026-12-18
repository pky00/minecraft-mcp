package recorder;

import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicBoolean;
import net.minecraft.client.Minecraft;

/**
 * Gives us a callback on every frame and once per game tick, without patching the game. A
 * background thread keeps posting a small task to the game thread, and the task does the per-tick
 * work only when the player's tick count has changed.
 *
 * Only one task is queued at a time. A task must not re-post itself, because the game drains its
 * task queue in a loop and would never get out of it.
 *
 * The game throws away every queued task when you leave a world (Minecraft.disconnect calls
 * dropAllTasks), and ours goes with them. So a task that hasn't run after a second is taken as
 * lost and another is posted. If the game was only frozen that long, two tasks run one after the
 * other, which does no harm: the work is keyed on the tick count.
 */
final class Ticker {
    private static final long POLL_INTERVAL_MS = 5;
    private static final long LOST_AFTER_NANOS = TimeUnit.SECONDS.toNanos(1);

    private static final AtomicBoolean queued = new AtomicBoolean();
    private static int lastTickCount = -1;

    private Ticker() {}

    static void start() {
        Thread thread = new Thread(Ticker::pollLoop, "recorder-ticker");
        thread.setDaemon(true);
        thread.start();
    }

    private static void pollLoop() {
        long postedNanos = 0;
        while (true) {
            try {
                Thread.sleep(POLL_INTERVAL_MS);
            } catch (InterruptedException e) {
                return;
            }
            Minecraft mc = Game.clientOrNull();
            if (mc == null) {
                continue;
            }
            long now = System.nanoTime();
            boolean lost = queued.get() && now - postedNanos > LOST_AFTER_NANOS;
            if (queued.compareAndSet(false, true) || lost) {
                postedNanos = now;
                mc.execute(() -> pulse(mc));
            }
        }
    }

    private static void pulse(Minecraft mc) {
        queued.set(false);
        try {
            if (mc.player == null || mc.level == null) {
                lastTickCount = -1;
                Pilot.noWorld(mc);
                Taps.noWorld();
                Recorder.noWorld(mc);
                return;
            }
            Taps.frame(mc);
            Pilot.frame(mc);
            if (mc.player.tickCount != lastTickCount) {
                lastTickCount = mc.player.tickCount;
                UserInput.tick(mc);
                Pilot.tick(mc);
                Recorder.tick(mc);
            }
        } catch (RuntimeException e) {
            // A bug on our side must never take the game down with it.
            System.err.println("[recorder] Tick failed: " + e);
            e.printStackTrace();
        }
    }
}
