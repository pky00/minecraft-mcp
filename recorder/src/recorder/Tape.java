package recorder;

import java.io.BufferedOutputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.TimeUnit;

/**
 * Records a world to a file by itself, with no brain connected. A world is recorded when its name
 * starts with {@link #MARKER}, so naming a world is all it takes to have everything you do in it
 * kept. One of these is one file.
 *
 * The file holds exactly what a connected brain would have been sent, a header and then one record
 * per game tick, so the engine reads it like any other recording. Each time the world is opened a
 * new file is started, named by the date, the time and the world.
 *
 * The game never waits for the disk: messages are handed to a thread of their own, and if the disk
 * falls far behind, records are left out rather than piled up in memory.
 *
 * This class has no Minecraft imports, so it can start before the game has.
 */
final class Tape {
    /** A world is recorded when its name starts with this, in capitals or not. */
    static final String MARKER = "Rec";
    /** Records waiting for the disk, at most. A minute's worth. */
    private static final int MAX_WAITING_RECORDS = 1200;
    private static final byte[] END = new byte[0];
    private static final DateTimeFormatter STAMP = DateTimeFormatter.ofPattern("yyyy-MM-dd_HH-mm");

    /** Where the files go. Null until {@link #start}, and then recording is off. */
    private static volatile Path folder;
    /** The file opened last, for finishing it when the game is quit. */
    private static volatile Tape latest;

    private final Path file;
    private final LinkedBlockingQueue<byte[]> waiting = new LinkedBlockingQueue<>();
    private final Thread writer;
    private boolean open = true;
    private long leftOut;

    private Tape(Path file, OutputStream out) {
        this.file = file;
        writer = new Thread(() -> writeLoop(out), "recorder-tape");
        writer.setDaemon(true);
        writer.start();
    }

    /** Says where recordings go. Until this is called nothing is recorded. */
    static void start(Path recordings) {
        folder = recordings;
        // Quitting the game from inside a world gives no other chance to finish the file.
        Runtime.getRuntime().addShutdownHook(new Thread(Tape::finish, "recorder-tape-end"));
    }

    /** Whether a world of this name is one to record. */
    static boolean wants(String worldName) {
        return folder != null && worldName != null
                && worldName.regionMatches(true, 0, MARKER, 0, MARKER.length());
    }

    /** Starts a new file for a world of this name, or returns null if it couldn't be made. */
    static Tape open(String worldName) {
        Path recordings = folder;
        if (recordings == null) {
            return null;
        }
        try {
            Files.createDirectories(recordings);
            String base = LocalDateTime.now().format(STAMP) + "_" + tidy(worldName);
            Path file = recordings.resolve(base + ".mcrec");
            for (int n = 2; Files.exists(file); n++) {
                file = recordings.resolve(base + "_" + n + ".mcrec");
            }
            OutputStream out = new BufferedOutputStream(
                    Files.newOutputStream(file, StandardOpenOption.CREATE_NEW, StandardOpenOption.WRITE), 1 << 16);
            Tape tape = new Tape(file, out);
            latest = tape;
            System.out.println("[recorder] Recording this world to " + file);
            return tape;
        } catch (IOException | RuntimeException e) {
            System.err.println("[recorder] Can't record this world: " + e);
            return null;
        }
    }

    Path file() {
        return file;
    }

    /** False once it is closed, or if the disk gave up on it. */
    synchronized boolean isOpen() {
        return open;
    }

    /** A header. Never left out: the records after it can't be read without it. */
    synchronized void header(byte[] message) {
        if (open) {
            waiting.add(message);
        }
    }

    /** One record, exactly as a brain would be sent it. */
    synchronized void record(byte[] message) {
        if (!open) {
            return;
        }
        if (waiting.size() >= MAX_WAITING_RECORDS) {
            leftOut++;
            return;
        }
        waiting.add(message);
    }

    /** Ends the file. What is still waiting is written first. */
    synchronized void close() {
        if (!open) {
            return;
        }
        open = false;
        waiting.add(END);
        if (leftOut > 0) {
            System.out.println("[recorder] " + leftOut + " records were left out of the recording because the disk was slow.");
        }
    }

    /** The game is quitting: gets the last records made, ends the file, and waits a moment for the disk. */
    static void finish() {
        Tape last = latest;
        if (last == null) {
            return;
        }
        RayThread.finish(1000);
        last.close();
        try {
            last.writer.join(TimeUnit.SECONDS.toMillis(3));
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }

    private void writeLoop(OutputStream out) {
        try (out) {
            while (true) {
                byte[] message = waiting.take();
                if (message == END) {
                    break;
                }
                out.write(message);
                // Nothing else is waiting, so put what there is on the disk. If the game is killed,
                // the file then holds everything up to its last tick.
                if (waiting.isEmpty()) {
                    out.flush();
                }
            }
            out.flush();
            System.out.println("[recorder] Recording finished: " + file);
        } catch (IOException e) {
            System.err.println("[recorder] Recording to " + file + " stopped: " + e);
            // Stop taking messages nobody will write.
            synchronized (this) {
                open = false;
            }
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }

    /** A world's name as part of a file name: letters, digits, dashes and underscores. */
    static String tidy(String worldName) {
        StringBuilder name = new StringBuilder();
        for (int i = 0; i < worldName.length() && name.length() < 60; i++) {
            char c = worldName.charAt(i);
            if (Character.isLetterOrDigit(c) || c == '-' || c == '_') {
                name.append(c);
            } else if (Character.isWhitespace(c) && name.length() > 0 && name.charAt(name.length() - 1) != '-') {
                name.append('-');
            }
        }
        while (name.length() > 0 && name.charAt(name.length() - 1) == '-') {
            name.setLength(name.length() - 1);
        }
        return name.length() == 0 ? "world" : name.toString();
    }
}
