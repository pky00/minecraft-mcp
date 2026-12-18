package recorder;

import java.util.concurrent.CountDownLatch;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;

/**
 * Does the recorder's heavy work, casting the rays, away from the thread that draws the game. The
 * game's thread only notes where the player is and what they press, and hands that over here.
 *
 * There is one thread and one queue, so everything reaches the brain and the file in the order it
 * happened: a header before its records, a file's last record before the file is finished.
 *
 * This class has no Minecraft imports, so it can start before the game has.
 */
final class RayThread {
    /**
     * Records waiting for their rays, at most. The rays see the world as it is when they are cast,
     * so a record that waits long would pair an old place with a newer world. Half a second is
     * already far behind; past that, records are left out, as ticks are when the game itself stalls.
     */
    static final int MAX_WAITING_RECORDS = 10;

    private static final LinkedBlockingQueue<Runnable> waiting = new LinkedBlockingQueue<>();
    private static final AtomicInteger waitingRecords = new AtomicInteger();

    private RayThread() {}

    static void start() {
        Thread thread = new Thread(RayThread::workLoop, "recorder-rays");
        thread.setDaemon(true);
        thread.start();
    }

    /** Hands over a record to make. Says false, and leaves it out, if too many are waiting already. */
    static boolean record(Runnable work) {
        // Only the game's thread adds records, so nothing can slip in between these two lines.
        if (waitingRecords.get() >= MAX_WAITING_RECORDS) {
            return false;
        }
        waitingRecords.incrementAndGet();
        waiting.add(() -> {
            waitingRecords.decrementAndGet();
            work.run();
        });
        return true;
    }

    /** Hands over something that must happen in its turn and is never left out. */
    static void inTurn(Runnable work) {
        waiting.add(work);
    }

    /** Waits until everything handed over so far is done, or the time is up. */
    static void finish(long milliseconds) {
        CountDownLatch done = new CountDownLatch(1);
        inTurn(done::countDown);
        try {
            done.await(milliseconds, TimeUnit.MILLISECONDS);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }

    private static void workLoop() {
        int failures = 0;
        while (true) {
            try {
                waiting.take().run();
            } catch (InterruptedException e) {
                return;
            } catch (Throwable e) {
                // One record lost. The thread has to live on, or nothing more would be recorded.
                if (failures++ < 5) {
                    System.err.println("[recorder] A record failed: " + e);
                    e.printStackTrace();
                }
            }
        }
    }
}
