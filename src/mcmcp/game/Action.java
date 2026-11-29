package mcmcp.game;

import java.util.Map;
import net.minecraft.client.Minecraft;

/**
 * Something the player does over several game ticks, like walking somewhere or breaking a block.
 * The agent thinks in seconds and the game runs at 20 ticks a second, so the agent gives a goal
 * and an Action carries it out tick by tick.
 */
public interface Action {
    /** Runs once per tick on the game thread. Return null to keep going, or a result to finish. */
    Map<String, Object> tick(Minecraft mc);

    /**
     * Runs on every frame while this action is the one running, which is several times per tick.
     * Most actions only need {@link #tick}. This is for one that reacts to something arriving
     * between ticks.
     */
    default void frame(Minecraft mc) {}

    /** Runs once when the action ends for any reason. Held keys are already released for you. */
    default void stop(Minecraft mc) {}

    /**
     * A reflex, such as fighting back, took over for a while and has handed control back. Held
     * keys were released and the player may have moved, been turned, or had another hotbar slot
     * selected, so pick up again from wherever things are now.
     */
    default void resume(Minecraft mc) {}

    /**
     * Whether being attacked should end this action, so the agent can decide how to react. Only
     * attacks count, not drowning, burning or falling, which interrupting wouldn't help with.
     * When the fight or flee reflex takes the attack instead, the action is paused, not ended.
     */
    default boolean interruptOnDamage() {
        return true;
    }
}
