package mcmcp.game.actions;

import java.util.Map;
import mcmcp.game.Action;
import mcmcp.game.Aim;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.world.entity.Entity;

/**
 * The look_around reflex: while idle, glance at something for a moment, then look back where you
 * were facing, so a screenshot taken afterwards still shows what the agent was looking at.
 */
public final class Glance implements Action {
    /** Don't wait forever for the turn to settle on a moving target. */
    private static final int MAX_TURN_TICKS = 30;

    private enum Phase { LOOK, HOLD, BACK }

    private final Entity entity;
    private final float yaw;
    private final float pitch;
    private final int holdTicks;
    private float homeYaw;
    private float homePitch;
    private Phase phase;
    private int phaseTicks;

    /** @param entity something to look at, or null to look toward yaw and pitch */
    public Glance(Entity entity, float yaw, float pitch, int holdTicks) {
        this.entity = entity;
        this.yaw = yaw;
        this.pitch = pitch;
        this.holdTicks = holdTicks;
    }

    @Override
    public boolean interruptOnDamage() {
        return false;
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        LocalPlayer player = mc.player;
        if (phase == null) {
            homeYaw = player.getYRot();
            homePitch = player.getXRot();
            phase = Phase.LOOK;
        }
        phaseTicks++;
        switch (phase) {
            case LOOK, HOLD -> {
                if (entity != null && entity.isAlive()) {
                    Aim.at(player, entity.getEyePosition());
                } else {
                    Aim.face(yaw, pitch);
                }
                if (phase == Phase.LOOK && (Aim.settled(player) || phaseTicks > MAX_TURN_TICKS)) {
                    enter(Phase.HOLD);
                } else if (phase == Phase.HOLD && phaseTicks >= holdTicks) {
                    enter(Phase.BACK);
                }
            }
            case BACK -> {
                Aim.face(homeYaw, homePitch);
                if (Aim.settled(player) || phaseTicks > MAX_TURN_TICKS) {
                    return Json.obj("result", "done");
                }
            }
        }
        return null;
    }

    private void enter(Phase next) {
        phase = next;
        phaseTicks = 0;
    }
}
