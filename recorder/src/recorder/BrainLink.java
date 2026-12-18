package recorder;

import java.io.DataInputStream;
import java.io.IOException;
import java.io.OutputStream;
import java.net.InetAddress;
import java.net.ServerSocket;
import java.net.Socket;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayDeque;
import java.util.Arrays;
import java.util.Iterator;
import java.util.concurrent.atomic.AtomicLong;

/**
 * The meeting point between the game and the brain, a separate program. The brain connects to a
 * port on this computer only, and from then on the two talk in small binary messages, all
 * little-endian:
 *
 *   brain to game, once:      the 8 bytes "MCBRAIN1". Anything else and the connection is dropped,
 *                             so a web page or a stray program can't talk its way in.
 *   game to brain:            a header (see {@link RayView#header}) whenever a world starts, then
 *                             one record per game tick (see {@link Recorder}).
 *   brain to game, as often   20 bytes: "CTRL", the tick it answers, mode (0 watch, 1 play), the
 *   as it likes:              hotbar slot to hold (1 to 9, 0 to leave it), the keys as bits (see
 *                             {@link Controls}), and how far to move the mouse sideways and up or
 *                             down in one tick, in degrees of turning. The keys that are held are
 *                             set as each one arrives. The rest is done once a tick, by the newest
 *                             (see {@link Pilot}).
 *
 * One brain at a time: a new connection replaces the old one. The game never waits for the brain.
 * If the brain falls behind, the oldest waiting records are thrown away.
 *
 * This class has no Minecraft imports, so it can start before the game has.
 */
final class BrainLink {
    static final int MODE_PLAY = 1;

    private static final byte[] HELLO = "MCBRAIN1".getBytes(StandardCharsets.US_ASCII);
    private static final int HELLO_TIMEOUT_MS = 3000;
    /** "CTRL" read as a little-endian number. */
    private static final int CONTROL_MAGIC = 0x4C525443;
    private static final int CONTROL_BYTES = 20;
    /** Two seconds of ticks. */
    private static final int MAX_WAITING_RECORDS = 40;
    private static final long WRITER_WAIT_MS = 500;

    /** What the brain last asked for. */
    record Control(int tick, int mode, int hotbarSlot, int keys, float turnYaw, float turnPitch, long receivedNanos, long connection) {}

    private static volatile Client client;
    private static volatile Control latest;
    private static final AtomicLong nextId = new AtomicLong(1);
    private static final AtomicLong dropped = new AtomicLong();

    private BrainLink() {}

    static void start(int port) throws IOException {
        ServerSocket server = new ServerSocket(port, 4, InetAddress.getLoopbackAddress());
        daemon("recorder-link", () -> acceptLoop(server));
    }

    // ---- The game's side ----

    static boolean connected() {
        return client != null;
    }

    /** Changes with every new connection, so the recorder knows to send the header again. 0 means none. */
    static long connectionId() {
        Client current = client;
        return current == null ? 0 : current.id;
    }

    /** The brain's newest control message, or null if no brain is connected or it has sent none. */
    static Control latest() {
        // One from a brain that has since been replaced doesn't count.
        Control control = latest;
        return control != null && control.connection() == connectionId() ? control : null;
    }

    /**
     * Sends to the connection a message was made for, and to no other: one that has come since
     * hasn't had its own header yet, and couldn't read it.
     */
    static void sendHeader(long connection, byte[] message) {
        Client current = client;
        if (current != null && current.id == connection) {
            current.offer(message, true);
        }
    }

    static void sendRecord(long connection, byte[] message) {
        Client current = client;
        if (current != null && current.id == connection) {
            current.offer(message, false);
        }
    }

    /** Records thrown away because the brain wasn't reading fast enough. */
    static long droppedRecords() {
        return dropped.get();
    }

    // ---- The brain's side ----

    private static void acceptLoop(ServerSocket server) {
        while (true) {
            try {
                Socket socket = server.accept();
                daemon("recorder-link-in", () -> serve(socket));
            } catch (IOException e) {
                System.err.println("[recorder] Accepting a brain failed: " + e);
                return;
            }
        }
    }

    private static void serve(Socket socket) {
        Client mine = null;
        try (socket) {
            socket.setSoTimeout(HELLO_TIMEOUT_MS);
            DataInputStream in = new DataInputStream(socket.getInputStream());
            byte[] hello = new byte[HELLO.length];
            in.readFully(hello);
            if (!Arrays.equals(hello, HELLO)) {
                return;
            }
            socket.setSoTimeout(0);
            socket.setTcpNoDelay(true);
            mine = new Client(socket, nextId.getAndIncrement());
            Client old = client;
            latest = null;
            client = mine;
            if (old != null) {
                old.close();
            }
            Client writing = mine;
            daemon("recorder-link-out", writing::writeLoop);
            System.out.println("[recorder] A brain connected.");

            byte[] message = new byte[CONTROL_BYTES];
            ByteBuffer view = ByteBuffer.wrap(message).order(ByteOrder.LITTLE_ENDIAN);
            while (true) {
                in.readFully(message);
                if (view.getInt(0) != CONTROL_MAGIC) {
                    System.err.println("[recorder] The brain sent something that isn't a control message. Dropping it.");
                    return;
                }
                latest = new Control(view.getInt(4), message[8] & 0xFF, message[9] & 0xFF, view.getShort(10) & 0xFFFF,
                        view.getFloat(12), view.getFloat(16), System.nanoTime(), mine.id);
            }
        } catch (IOException e) {
            // The brain went away, or never said hello.
        } finally {
            if (mine != null) {
                mine.close();
                if (client == mine) {
                    client = null;
                    latest = null;
                    System.out.println("[recorder] The brain disconnected.");
                }
            }
        }
    }

    private static void daemon(String name, Runnable task) {
        Thread thread = new Thread(task, name);
        thread.setDaemon(true);
        thread.start();
    }

    /** One connected brain, and the messages waiting to go to it. */
    private static final class Client {
        final Socket socket;
        final long id;
        /** Guarded by itself. Headers are never thrown away: the brain can't read records without them. */
        private final ArrayDeque<byte[]> waiting = new ArrayDeque<>();
        private final ArrayDeque<Boolean> waitingIsHeader = new ArrayDeque<>();
        private int waitingRecords;

        Client(Socket socket, long id) {
            this.socket = socket;
            this.id = id;
        }

        void offer(byte[] message, boolean header) {
            synchronized (waiting) {
                if (!header && waitingRecords >= MAX_WAITING_RECORDS) {
                    dropOldestRecord();
                }
                waiting.add(message);
                waitingIsHeader.add(header);
                if (!header) {
                    waitingRecords++;
                }
                waiting.notifyAll();
            }
        }

        private void dropOldestRecord() {
            Iterator<byte[]> messages = waiting.iterator();
            Iterator<Boolean> kinds = waitingIsHeader.iterator();
            while (messages.hasNext()) {
                messages.next();
                if (!kinds.next()) {
                    messages.remove();
                    kinds.remove();
                    waitingRecords--;
                    dropped.incrementAndGet();
                    return;
                }
            }
        }

        private byte[] take() throws InterruptedException {
            synchronized (waiting) {
                if (waiting.isEmpty()) {
                    waiting.wait(WRITER_WAIT_MS);
                }
                byte[] message = waiting.poll();
                if (message != null && !waitingIsHeader.poll()) {
                    waitingRecords--;
                }
                return message;
            }
        }

        void writeLoop() {
            try {
                OutputStream out = socket.getOutputStream();
                while (!socket.isClosed()) {
                    byte[] message = take();
                    if (message != null) {
                        out.write(message);
                        out.flush();
                    }
                }
            } catch (IOException | InterruptedException e) {
                // The brain went away. The reading side notices too and tidies up.
            } finally {
                close();
            }
        }

        void close() {
            try {
                socket.close();
            } catch (IOException e) {
                // Already closed.
            }
        }
    }
}
