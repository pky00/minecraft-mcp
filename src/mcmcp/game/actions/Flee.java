package mcmcp.game.actions;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import mcmcp.game.Action;
import mcmcp.game.Describe;
import mcmcp.game.Pathfinder;
import mcmcp.game.Threats;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.phys.Vec3;

/**
 * The flee reflex: runs along a real path away from every hostile mob near, and from whatever
 * attacked, planning again every so often as they move, until none is within 16 blocks. Mobs that
 * come near while running count too: in testing, a flee from a spider ran into creepers that
 * weren't near when it started.
 */
public final class Flee implements Action {
    private static final double SAFE_DISTANCE = 16;
    /** Plan a little past safe, so you don't stop right at the edge. */
    private static final double PLAN_DISTANCE = 20;
    private static final int REPLAN_TICKS = 30;
    private static final int SEARCH_NODES = 4_000;

    private final int attackerId;
    private final String reason;
    private final int maxTicks;
    private WalkTo walk;
    private int ticksSincePlan;
    private int ticks;

    /** @param attacker what hit you, which may not count as hostile, or null */
    public Flee(LivingEntity attacker, String reason, int maxTicks) {
        this.attackerId = attacker == null ? -1 : attacker.getId();
        this.reason = reason;
        this.maxTicks = maxTicks;
    }

    @Override
    public boolean interruptOnDamage() {
        return false;
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        List<Vec3> threats = new ArrayList<>();
        Threats.hostilesWithin(mc, SAFE_DISTANCE).forEach(mob -> threats.add(mob.position()));
        Entity attacker = attackerId < 0 ? null : mc.level.getEntity(attackerId);
        if (attacker != null && attacker.isAlive() && attacker.distanceTo(mc.player) < SAFE_DISTANCE) {
            threats.add(attacker.position());
        }
        double nearest = Double.MAX_VALUE;
        for (Vec3 threat : threats) {
            nearest = Math.min(nearest, threat.distanceTo(mc.player.position()));
        }
        if (threats.isEmpty() || nearest >= SAFE_DISTANCE) {
            return outcome("safe", nearest);
        }
        if (++ticks > maxTicks) {
            return outcome("timeout", nearest);
        }
        if (walk == null || ++ticksSincePlan > REPLAN_TICKS) {
            stop(mc);
            walk = new WalkTo(Pathfinder.awayFrom(threats, PLAN_DISTANCE), null, false, SEARCH_NODES);
            ticksSincePlan = 0;
        }
        Map<String, Object> walked = walk.tick(mc);
        if (walked == null) {
            return null;
        }
        stop(mc);
        Object status = walked.get("status");
        if ("no_path".equals(status) || "stuck".equals(status)) {
            return outcome("cornered", nearest);
        }
        // Arrived or got partway: plan again from here on the next tick.
        return null;
    }

    @Override
    public void stop(Minecraft mc) {
        if (walk != null) {
            walk.stop(mc);
            walk = null;
        }
    }

    private Map<String, Object> outcome(String result, double nearest) {
        return Json.obj(
                "result", result,
                "reason", reason,
                "nearest_threat", nearest == Double.MAX_VALUE ? null : Describe.round(nearest));
    }
}
