package mcmcp.game;

import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import java.util.function.Function;
import java.util.function.Supplier;
import mcmcp.mcp.ToolError;
import net.minecraft.client.Minecraft;

/**
 * The way into the game from other threads. Game state is only safe on the game's main thread,
 * so everything goes through {@link #call}, which runs a task there and waits for the answer.
 */
public final class Game {
    private static final long CALL_TIMEOUT_SECONDS = 10;

    private static volatile Thread mainThread;

    private Game() {}

    public static void markMainThread(Thread thread) {
        mainThread = thread;
    }

    /**
     * True once it's safe to touch Minecraft's classes. Touching one too early would initialise it
     * before the game's own startup has run. Main renames its thread just before creating the
     * client, after that startup, so the name is our signal.
     */
    public static boolean started() {
        Thread thread = mainThread;
        return thread != null && thread.getName().equals("Render thread");
    }

    /** The client, or null if it doesn't exist yet. Safe to call from any thread. */
    public static Minecraft clientOrNull() {
        return started() ? Minecraft.getInstance() : null;
    }

    public static Minecraft client() {
        Minecraft mc = clientOrNull();
        if (mc == null) {
            throw new ToolError("The game is still starting. Call status and try again shortly.");
        }
        return mc;
    }

    /** Runs a task on the game thread and returns its result. */
    public static <T> T call(Function<Minecraft, T> task) {
        Minecraft mc = client();
        try {
            return mc.submit((Supplier<T>) () -> task.apply(mc)).get(CALL_TIMEOUT_SECONDS, TimeUnit.SECONDS);
        } catch (TimeoutException e) {
            throw new ToolError("The game thread didn't respond in time. It may be busy loading.");
        } catch (ExecutionException e) {
            throw unwrap(e);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            throw new ToolError("Interrupted while waiting for the game.");
        }
    }

    /** Like {@link #call}, but fails with a clear message when no world is loaded. */
    public static <T> T inWorld(Function<Minecraft, T> task) {
        return call(mc -> {
            requireWorld(mc);
            return task.apply(mc);
        });
    }

    public static void requireWorld(Minecraft mc) {
        if (mc.player == null || mc.level == null) {
            throw new ToolError("No world is loaded. Call status, or open one with open_world.");
        }
    }

    /** Gets the original error back out of the wrappers CompletableFuture adds. */
    static RuntimeException unwrap(Throwable error) {
        Throwable cause = error;
        while ((cause instanceof ExecutionException || cause instanceof java.util.concurrent.CompletionException)
                && cause.getCause() != null) {
            cause = cause.getCause();
        }
        return cause instanceof RuntimeException runtime ? runtime : new RuntimeException(cause);
    }
}
