package mcmcp.game;

import java.util.concurrent.atomic.AtomicBoolean;
import net.minecraft.client.Minecraft;

/**
 * Gives us a once-per-tick callback without patching the game. A background thread keeps posting a
 * small task to the game thread, and the task only does work when the player's tick count changes.
 *
 * Only one task is queued at a time. A task must not re-post itself, because the game drains its
 * task queue in a loop and would never get out of it.
 */
public final class Ticker {
    private static final long POLL_INTERVAL_MS = 5;

    private static final AtomicBoolean queued = new AtomicBoolean();
    private static int lastTickCount = -1;

    private Ticker() {}

    public static void start() {
        Thread thread = new Thread(Ticker::pollLoop, "mcmcp-ticker");
        thread.setDaemon(true);
        thread.start();
    }

    private static void pollLoop() {
        while (true) {
            try {
                Thread.sleep(POLL_INTERVAL_MS);
            } catch (InterruptedException e) {
                return;
            }
            Minecraft mc = Game.clientOrNull();
            if (mc != null && queued.compareAndSet(false, true)) {
                mc.execute(() -> pulse(mc));
            }
        }
    }

    private static void pulse(Minecraft mc) {
        queued.set(false);
        try {
            if (mc.player == null || mc.level == null) {
                lastTickCount = -1;
                ActionRunner.abortNoWorld(mc);
                Aim.release();
                EventLog.endSession();
                return;
            }
            Aim.frame(mc);
            ActionRunner.abortIfDead(mc);
            ActionRunner.frame(mc);
            if (mc.player.tickCount != lastTickCount) {
                lastTickCount = mc.player.tickCount;
                EventLog.tick(mc);
                Events.tick(mc);
                Sightings.tick(mc);
                Threats.tick(mc);
                // Reflexes see this tick's damage before the action does, so they can take over
                // from it rather than it being interrupted.
                Reflexes.watchForUser(mc);
                Reflexes.beforeActions(mc);
                Reflexes.decide(mc);
                TurnMode.apply(mc);
                ActionRunner.tick(mc);
                Reflexes.afterActions(mc);
            }
        } catch (RuntimeException e) {
            // A bug on our side must never take the game down with it.
            System.err.println("[minecraft-mcp] Tick failed: " + e);
            e.printStackTrace();
        }
    }
}
