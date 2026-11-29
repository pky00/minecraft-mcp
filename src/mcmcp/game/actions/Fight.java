package mcmcp.game.actions;

import java.util.Map;
import mcmcp.game.Action;
import mcmcp.game.Describe;
import mcmcp.game.Items;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;

/**
 * The fight reflex: takes out the best weapon on the hotbar and fights one mob with {@link Attack}
 * until it dies or gets away, then puts the previous item back in hand.
 */
public final class Fight implements Action {
    private static final double GIVE_UP_DISTANCE = 16;
    /**
     * Five seconds without landing a hit means it can't be reached, such as a zombie at the top
     * of a shaft you're in. Fighting on would only take more hits.
     */
    private static final int MAX_TICKS_WITHOUT_HIT = 100;

    private final int targetId;
    private final Map<String, Object> target;
    private final String reason;
    private final Attack attack;
    private final int maxTicks;
    private int ticks;
    private int ticksSinceHit;
    private int lastHits;
    private int previousSlot = -1;

    public Fight(LivingEntity mob, String reason, int maxTicks) {
        this.targetId = mob.getId();
        this.target = Describe.entityRef(mob);
        this.reason = reason;
        this.attack = new Attack(targetId, Integer.MAX_VALUE);
        this.maxTicks = maxTicks;
    }

    @Override
    public boolean interruptOnDamage() {
        return false;
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        LocalPlayer player = mc.player;
        if (previousSlot < 0) {
            previousSlot = player.getInventory().getSelectedSlot();
            Items.selectBestWeapon(mc);
        }
        Entity mob = mc.level.getEntity(targetId);
        if (mob == null || mob.isRemoved()) {
            return outcome("gone");
        }
        if (!mob.isAlive()) {
            return outcome("killed");
        }
        if (mob.distanceTo(player) > GIVE_UP_DISTANCE) {
            return outcome("got_away");
        }
        if (++ticks > maxTicks) {
            return outcome("timeout");
        }
        ticksSinceHit = attack.hits() > lastHits ? 0 : ticksSinceHit + 1;
        lastHits = attack.hits();
        if (ticksSinceHit > MAX_TICKS_WITHOUT_HIT) {
            return outcome("unreachable");
        }
        Map<String, Object> result = attack.tick(mc);
        return result == null ? null : outcome(String.valueOf(result.get("status")));
    }

    @Override
    public void stop(Minecraft mc) {
        if (previousSlot >= 0 && mc.player != null) {
            mc.player.getInventory().setSelectedSlot(previousSlot);
        }
    }

    private Map<String, Object> outcome(String result) {
        return Json.obj("result", result, "reason", reason, "target", target, "hits", attack.hits());
    }
}
