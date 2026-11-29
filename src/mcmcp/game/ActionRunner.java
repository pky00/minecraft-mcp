package mcmcp.game;

import java.util.LinkedHashMap;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import mcmcp.mcp.Json;
import mcmcp.mcp.ToolError;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;

/**
 * Runs the agent's actions one at a time. A tool call starts an action from an HTTP thread and
 * blocks; the action advances once per game tick; when it ends, the blocked call gets the result.
 *
 * {@link Reflexes} can start an action of their own, which goes first: the agent's action is
 * paused, keys released, and resumed when the reflex is done. An agent action that arrives during
 * a reflex waits for it, except for the look_around reflex, which gives way straight away.
 *
 * All fields are touched only on the game thread.
 */
public final class ActionRunner {
    /** How long a call waits with no game ticks at all before giving up, as when the game is paused. */
    private static final long STALL_NANOS = TimeUnit.SECONDS.toNanos(30);
    private static final long POLL_SECONDS = 1;
    /** Statuses that mean the action did what was asked. Any other status gets "ok": false. */
    private static final Set<String> SUCCESS = Set.of(
            "arrived", "broken", "nothing_here", "placed", "done", "target_gone", "hit_limit", "sent");

    private static Running current;
    private static Running reflex;

    private ActionRunner() {}

    private static final class Running {
        final Action action;
        final int maxTicks;
        /** Null for the agent's own actions. */
        final String reflexName;
        /** Gives way to the agent at once rather than making it wait. */
        final boolean yields;
        final CompletableFuture<Map<String, Object>> result = new CompletableFuture<>();
        int ticks;
        boolean needsResume;
        volatile long lastAdvanceNanos = System.nanoTime();

        Running(Action action, int maxTicks, String reflexName, boolean yields) {
            this.action = action;
            this.maxTicks = maxTicks;
            this.reflexName = reflexName;
            this.yields = yields;
        }
    }

    /** Starts the action and blocks the calling thread until it finishes. Call from a tool handler. */
    public static Map<String, Object> run(Action action, int maxTicks) {
        Running running = new Running(action, maxTicks, null, false);
        Game.inWorld(mc -> {
            begin(mc, running);
            return null;
        });
        while (true) {
            try {
                return running.result.get(POLL_SECONDS, TimeUnit.SECONDS);
            } catch (TimeoutException e) {
                // A reflex running first still counts as the game advancing.
                if (System.nanoTime() - running.lastAdvanceNanos > STALL_NANOS) {
                    Game.call(mc -> {
                        if (current == running) {
                            finish(mc, running, Json.obj("status", "timeout", "reason", "The game didn't advance. Is it paused?"));
                        }
                        return null;
                    });
                }
            } catch (ExecutionException e) {
                throw Game.unwrap(e);
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
                throw new ToolError("Interrupted while waiting for the action.");
            }
        }
    }

    /** Whether anything should keep the world running in turn mode. A glance around doesn't. */
    public static boolean busy() {
        return current != null || (reflex != null && !reflex.yields);
    }

    static boolean hasAgentAction() {
        return current != null;
    }

    static Action agentAction() {
        return current == null ? null : current.action;
    }

    /** The reflex running now, or null. */
    public static String reflexName() {
        return reflex == null ? null : reflex.reflexName;
    }

    private static void begin(Minecraft mc, Running running) {
        if (mc.isPaused()) {
            // Paused means no ticks, so the action would never run.
            throw new ToolError("The game is paused (" + Describe.screenName(mc.gui.screen())
                    + "). Call close_screen to resume it.");
        }
        if (mc.player.isDeadOrDying()) {
            // A dead player doesn't tick either.
            throw new ToolError("You are dead. Call respawn.");
        }
        if (current != null) {
            finish(mc, current, Json.obj("status", "interrupted", "reason", "Replaced by a newer action."));
        }
        if (reflex != null && reflex.yields) {
            endReflex(mc, null);
        }
        current = running;
        TurnMode.apply(mc);
    }

    /**
     * Starts a reflex, pausing the agent's action if it has one. A yielding reflex only starts
     * when the agent has nothing running. Game thread.
     */
    static void startReflex(Minecraft mc, String name, String reason, Action action, int maxTicks, boolean yields) {
        if (yields && current != null) {
            return;
        }
        if (!yields) {
            // Logged only: the agent hears about it once, when it ends.
            EventLog.write(Json.obj("type", "reflex_started", "reflex", name, "reason", reason));
        }
        if (reflex != null) {
            endReflex(mc, Json.obj("result", "replaced"));
        }
        if (current != null) {
            KeyMapping.releaseAll();
            Aim.release();
            current.needsResume = true;
        }
        reflex = new Running(action, maxTicks, name, yields);
        TurnMode.apply(mc);
    }

    /** Stops this reflex if it's the one running, as when the agent turns it off. Game thread. */
    public static void stopReflex(Minecraft mc, String name) {
        if (reflex != null && reflex.reflexName.equals(name)) {
            endReflex(mc, Json.obj("result", "turned_off"));
        }
    }

    /** Called by {@link Ticker} on every pulse. The agent's action gets it unless a reflex has the controls. */
    static void frame(Minecraft mc) {
        if (current != null && reflex == null && !current.needsResume) {
            try {
                current.action.frame(mc);
            } catch (RuntimeException e) {
                fail(mc, current, e);
            }
        }
    }

    /** Called by {@link Ticker} once per game tick, after {@link Reflexes#decide}. */
    static void tick(Minecraft mc) {
        long now = System.nanoTime();
        if (current != null) {
            current.lastAdvanceNanos = now;
            // The game drops to 30 frames a second after a minute without keyboard or mouse input,
            // and to 10 after ten minutes. The agent's actions aren't input as far as it can tell,
            // so tell it. Aiming and STEVE-1 work per frame, and you may be watching.
            mc.getFramerateLimitTracker().onInputReceived();
        }
        if (reflex != null) {
            tickReflex(mc);
            return;
        }
        Running running = current;
        if (running == null) {
            return;
        }
        if (running.needsResume) {
            running.needsResume = false;
            running.action.resume(mc);
        }
        // Only reached when no reflex took the attack on, or the reflexes are off.
        if (running.action.interruptOnDamage() && Events.attackedThisTick()) {
            finish(mc, running, Json.obj("status", "interrupted", "reason", attackReason()));
            return;
        }
        try {
            Map<String, Object> result = advance(mc, running);
            if (result != null) {
                finish(mc, running, result);
            }
        } catch (RuntimeException e) {
            fail(mc, running, e);
        }
    }

    private static void tickReflex(Minecraft mc) {
        try {
            Map<String, Object> result = advance(mc, reflex);
            if (result != null) {
                endReflex(mc, result);
            }
        } catch (RuntimeException e) {
            System.err.println("[minecraft-mcp] Reflex " + reflex.reflexName + " failed: " + e);
            endReflex(mc, Json.obj("result", "error", "error", e.getMessage()));
        }
    }

    private static Map<String, Object> advance(Minecraft mc, Running running) {
        running.ticks++;
        if (running.ticks > running.maxTicks) {
            return running.reflexName == null
                    ? Json.obj("status", "timeout", "reason", "Ran for the maximum of " + running.maxTicks + " ticks.")
                    : Json.obj("result", "timeout");
        }
        return running.action.tick(mc);
    }

    private static String attackReason() {
        var attacker = Events.recentAttacker(1);
        return attacker == null ? "Something attacked you." : "You were attacked by " + Describe.entityType(attacker) + ".";
    }

    /**
     * Called by {@link Ticker} on every pulse, not every tick: a dead player stops ticking, so a
     * tick-based check would never see the death.
     */
    static void abortIfDead(Minecraft mc) {
        if (mc.player.isDeadOrDying()) {
            stopEverything(mc, "You died. Call respawn.", "died");
        }
    }

    /** Called by {@link Ticker} when the player no longer exists, such as after leaving the world. */
    static void abortNoWorld(Minecraft mc) {
        stopEverything(mc, "The world closed.", "world_closed");
    }

    private static void stopEverything(Minecraft mc, String reason, String reflexResult) {
        if (reflex != null) {
            endReflex(mc, Json.obj("result", reflexResult));
        }
        if (current != null) {
            finish(mc, current, Json.obj("status", "interrupted", "reason", reason));
        }
    }

    /** Reports what the reflex did as an event, unless it was only glancing around, and hands control back. */
    private static void endReflex(Minecraft mc, Map<String, Object> result) {
        Running ended = reflex;
        reflex = null;
        KeyMapping.releaseAll();
        Aim.release();
        stopQuietly(mc, ended);
        if (result != null && !ended.yields) {
            Map<String, Object> event = new LinkedHashMap<>(Json.obj("type", "reflex", "reflex", ended.reflexName));
            event.putAll(result);
            event.put("ticks", ended.ticks);
            Events.report(event);
        }
        Reflexes.ended(ended.reflexName, result);
        if (current != null) {
            current.needsResume = true;
        }
        TurnMode.apply(mc);
    }

    private static void finish(Minecraft mc, Running running, Map<String, Object> result) {
        current = null;
        releaseInputs(mc, running);
        Map<String, Object> full = new LinkedHashMap<>();
        Object status = result.get("status");
        if (status != null && !result.containsKey("ok")) {
            full.put("ok", SUCCESS.contains(status));
        }
        full.putAll(result);
        full.put("ticks", running.ticks);
        // A timeout or interruption can leave you anywhere, so say where.
        if (("timeout".equals(status) || "interrupted".equals(status)) && mc.player != null) {
            full.put("player_position", Describe.pos(mc.player.position()));
        }
        running.result.complete(full);
        TurnMode.apply(mc);
    }

    private static void fail(Minecraft mc, Running running, RuntimeException error) {
        current = null;
        releaseInputs(mc, running);
        running.result.completeExceptionally(error);
        TurnMode.apply(mc);
    }

    /** Leaves the keys alone while a reflex is using them; the paused action already let go of its own. */
    private static void releaseInputs(Minecraft mc, Running running) {
        if (reflex == null) {
            KeyMapping.releaseAll();
            Aim.release();
        }
        stopQuietly(mc, running);
    }

    private static void stopQuietly(Minecraft mc, Running running) {
        try {
            running.action.stop(mc);
        } catch (RuntimeException e) {
            System.err.println("[minecraft-mcp] Stopping an action failed: " + e);
        }
    }
}
