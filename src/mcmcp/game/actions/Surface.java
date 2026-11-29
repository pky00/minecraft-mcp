package mcmcp.game.actions;

import java.util.Map;
import mcmcp.game.Action;
import mcmcp.game.Describe;
import mcmcp.game.Pathfinder;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;

/**
 * The swim reflex's second step, for when holding jump isn't bringing air back, usually because
 * of a ceiling: walk or swim to the nearest place where your head is out of the water, then stay
 * there until your air is full. In testing the player drowned under a stone overhang two blocks
 * from an air pocket, holding jump the whole time.
 */
public final class Surface implements Action {
    private static final int SEARCH_NODES = 3_000;
    /** Air refills fast once you can breathe, so this is plenty. */
    private static final int MAX_BREATHING_TICKS = 100;

    private final int maxTicks;
    private WalkTo walk;
    private int ticks;
    private int breathingTicks;

    public Surface(int maxTicks) {
        this.maxTicks = maxTicks;
    }

    @Override
    public boolean interruptOnDamage() {
        return false;
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        LocalPlayer player = mc.player;
        if (++ticks > maxTicks) {
            return outcome(player, "timeout");
        }
        if (!player.isUnderWater()) {
            stop(mc);
            // Keep paddling so you don't sink straight back under.
            mc.options.keyJump.setDown(player.isInWater());
            if (++breathingTicks >= MAX_BREATHING_TICKS || player.getAirSupply() >= player.getMaxAirSupply()) {
                return outcome(player, "breathing");
            }
            return null;
        }
        breathingTicks = 0;
        if (walk == null) {
            walk = new WalkTo(Pathfinder.toAir(), null, false, SEARCH_NODES);
        }
        Map<String, Object> walked = walk.tick(mc);
        if (walked == null) {
            return null;
        }
        stop(mc);
        Object status = walked.get("status");
        if ("no_path".equals(status) || "stuck".equals(status)) {
            return outcome(player, "trapped");
        }
        // Arrived or got closer: look again from here on the next tick.
        return null;
    }

    @Override
    public void stop(Minecraft mc) {
        if (walk != null) {
            walk.stop(mc);
            walk = null;
        }
    }

    private static Map<String, Object> outcome(LocalPlayer player, String result) {
        return Json.obj("result", result, "air", player.getAirSupply(), "position", Describe.pos(player.position()));
    }
}
