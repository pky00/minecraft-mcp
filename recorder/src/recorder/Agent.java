package recorder;

import java.nio.file.Path;

/**
 * Entry point when the official launcher starts the game with
 * -javaagent:D:\Projects\minecraft-mcp\build\minecraft-recorder.jar
 *
 * The JVM runs premain on the main thread just before Minecraft's own main, in the same process.
 * Nothing here may touch Minecraft's classes: the game has to set them up itself first.
 *
 * The recorder does nothing until a brain connects. Then it sends the brain what you see and what
 * you press, 20 times a second, and lets the brain press the keys when the brain asks to play.
 * It also records a singleplayer world to a file by itself when the world's name asks for it (see
 * {@link Tape}).
 */
public final class Agent {
    private static final int DEFAULT_PORT = 25598;

    private Agent() {}

    /** @param args optional port number, given as -javaagent:minecraft-recorder.jar=25600 */
    public static void premain(String args) {
        // An exception thrown from premain would stop the game from starting, so contain everything.
        try {
            int port = args == null || args.isBlank() ? DEFAULT_PORT : Integer.parseInt(args.trim());
            Game.markMainThread(Thread.currentThread());
            startInBackground(port);
        } catch (RuntimeException e) {
            System.err.println("[recorder] Not started: " + e);
        }
    }

    /**
     * Starts from a daemon thread. Threads inherit daemon status from the thread that creates them,
     * so the ones started here can't keep the game process alive after you quit.
     */
    private static void startInBackground(int port) {
        Thread starter = new Thread(() -> {
            try {
                BrainLink.start(port);
                RayThread.start();
                startTape();
                Ticker.start();
                System.out.println("[recorder] Waiting for a brain on 127.0.0.1:" + port);
            } catch (Exception e) {
                System.err.println("[recorder] Could not listen on port " + port + ": " + e);
            }
        }, "recorder-start");
        starter.setDaemon(true);
        starter.start();
    }

    /**
     * Recordings go to brain\recordings in the project this jar was built in: the jar is in the
     * project's build folder. If that can't be worked out, worlds are not recorded to a file, and
     * everything else works as usual.
     */
    private static void startTape() {
        try {
            Path jar = Path.of(Agent.class.getProtectionDomain().getCodeSource().getLocation().toURI());
            Path recordings = jar.toAbsolutePath().getParent().getParent().resolve("brain").resolve("recordings");
            Tape.start(recordings);
            System.out.println("[recorder] A world whose name starts with \"" + Tape.MARKER + "\" is recorded to " + recordings);
        } catch (Exception e) {
            System.err.println("[recorder] Worlds will not be recorded to a file: " + e);
        }
    }
}
