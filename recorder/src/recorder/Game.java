package recorder;

import net.minecraft.client.Minecraft;

/** The way to the game's client object, which only exists once the game has started up. */
final class Game {
    private static volatile Thread mainThread;

    private Game() {}

    static void markMainThread(Thread thread) {
        mainThread = thread;
    }

    /**
     * The client, or null if it doesn't exist yet. Safe to call from any thread. Touching one of
     * Minecraft's classes too early would initialise it before the game's own startup has run.
     * Main renames its thread just before creating the client, after that startup, so the name is
     * our signal.
     */
    static Minecraft clientOrNull() {
        Thread thread = mainThread;
        return thread != null && thread.getName().equals("Render thread") ? Minecraft.getInstance() : null;
    }
}
