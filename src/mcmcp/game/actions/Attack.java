package mcmcp.game.actions;

import java.util.Map;
import mcmcp.game.Action;
import mcmcp.game.Aim;
import mcmcp.game.Controls;
import mcmcp.game.Human;
import mcmcp.game.Pathfinder;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.BlockPos;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.phys.EntityHitResult;

/**
 * Chases an entity and hits it at a human pace. It only swings when the crosshair is really on the
 * target, so walls block hits as they do for a player. Between swings it waits for the weapon to
 * recharge, for the target's hurt flash to end (hits during it do nothing), and a little extra.
 * The chase is a straight line, and it won't step into lava or off a drop of more than three blocks.
 */
public final class Attack implements Action {
    private static final float FULL_CHARGE = 1.0f;
    /** Only chase while roughly facing the target, so it turns before running. */
    private static final float MAX_DEGREES_OFF_TO_CHASE = 45;
    private static final double LOOK_AHEAD_BLOCKS = 0.8;

    private final int entityId;
    private final int maxHits;
    private int hits;
    private int ticksSinceSwing;
    private int nextSwingGap = Human.reactionTicks();

    public Attack(int entityId, int maxHits) {
        this.entityId = entityId;
        this.maxHits = maxHits;
    }

    public int hits() {
        return hits;
    }

    /** You usually take damage in a fight, and that shouldn't stop the fight. */
    @Override
    public boolean interruptOnDamage() {
        return false;
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        LocalPlayer player = mc.player;
        Controls.requireNoScreen(mc);

        Entity target = mc.level.getEntity(entityId);
        if (target == null || !target.isAlive() || target.isRemoved()) {
            return Json.obj("status", "target_gone", "hits", hits);
        }

        Aim.at(player, target.getBoundingBox().getCenter());
        boolean onTarget = mc.hitResult instanceof EntityHitResult hit && hit.getEntity() == target;
        boolean chase = !onTarget
                && !player.isWithinEntityInteractionRange(target, 0)
                && Math.abs(Aim.yawError(player)) < MAX_DEGREES_OFF_TO_CHASE
                && Pathfinder.safeToWalkInto(mc.level, blockAhead(player));
        mc.options.keyUp.setDown(chase);
        mc.options.keyJump.setDown(chase && player.onGround() && player.horizontalCollision);

        ticksSinceSwing++;
        if (onTarget && readyToSwing(player, target)) {
            mc.gameMode.attack(player, target);
            player.swing(InteractionHand.MAIN_HAND, player.getMainHandItem().getAttackAnimation(), false);
            hits++;
            ticksSinceSwing = 0;
            nextSwingGap = Human.swingGapTicks();
            if (hits >= maxHits) {
                return Json.obj("status", "hit_limit", "hits", hits);
            }
        }
        return null;
    }

    /** The block column the player is about to walk into. */
    private static BlockPos blockAhead(LocalPlayer player) {
        double yaw = Math.toRadians(player.getYRot());
        return BlockPos.containing(
                player.getX() - Math.sin(yaw) * LOOK_AHEAD_BLOCKS,
                player.getY(),
                player.getZ() + Math.cos(yaw) * LOOK_AHEAD_BLOCKS);
    }

    private boolean readyToSwing(LocalPlayer player, Entity target) {
        boolean recovering = target instanceof LivingEntity living && living.hurtTime > 0;
        return !recovering
                && ticksSinceSwing >= nextSwingGap
                && player.getAttackStrengthScale(0.5f) >= FULL_CHARGE;
    }
}
