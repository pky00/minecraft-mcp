package mcmcp.game.actions;

import java.util.Map;
import mcmcp.game.Action;
import mcmcp.game.Aim;
import mcmcp.game.Controls;
import mcmcp.game.Describe;
import mcmcp.game.Human;
import mcmcp.game.Pathfinder;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.BlockPos;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;

/**
 * Right-clicks a block the player can actually see, walking within reach first if needed: opens
 * chests, crafting tables, doors and so on.
 */
public final class InteractBlock implements Action {
    /** Once fully turned, how long the crosshair may sit on something else before giving up. */
    private static final int TICKS_BEFORE_BLOCKED = 5;
    private static final int SETTLE_TICKS = 5;

    private final BlockPos pos;
    private WalkTo walking;
    private Map<String, Object> walkResult;
    private boolean started;
    private boolean triedAnotherSpot;
    private int reactionTicks;
    private int ticksNotOnTarget;
    private int ticksSinceClick = -1;
    private InteractionResult clickResult;

    public InteractBlock(BlockPos pos) {
        this.pos = pos;
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        LocalPlayer player = mc.player;
        if (ticksSinceClick >= 0) {
            if (++ticksSinceClick < SETTLE_TICKS) {
                return null;
            }
            return Json.obj(
                    "status", "done",
                    // Pass means the block had nothing to do, like right-clicking stone.
                    "ok", clickResult instanceof InteractionResult.Success,
                    "click_result", clickResult.getClass().getSimpleName(),
                    "block", Describe.blockId(mc.level.getBlockState(pos)),
                    "screen", Describe.screenName(mc.gui.screen()));
        }
        if (walking != null) {
            walkResult = walking.tick(mc);
            if (walkResult == null) {
                return null;
            }
            walking.stop(mc);
            walking = null;
        }
        if (!started) {
            Controls.requireNoScreen(mc);
            boolean inReach = player.isWithinBlockInteractionRange(pos, 0);
            if (walkResult == null && !(inReach && Pathfinder.canSeeBlock(mc.level, player.getEyePosition(), pos))) {
                walking = WalkTo.withinReachOf(pos, true, inReach ? player.blockPosition() : null);
                return null;
            }
            if (!inReach) {
                return Json.obj("status", "out_of_reach", "position", Describe.pos(pos), "walk", walkResult,
                        "note", "Couldn't get within reach. Try walk_to, with dig true if the way is blocked.");
            }
            reactionTicks = Human.reactionTicks();
            started = true;
        }

        // The middle if it can be seen, otherwise the nearest visible face.
        Vec3 point = Pathfinder.visiblePoint(mc.level, player.getEyePosition(), pos);
        Aim.at(player, point != null ? point : Vec3.atCenterOf(pos));
        if (mc.hitResult instanceof BlockHitResult hit
                && hit.getType() == HitResult.Type.BLOCK
                && hit.getBlockPos().equals(pos)) {
            ticksNotOnTarget = 0;
            if (reactionTicks-- > 0) {
                return null;
            }
            clickResult = mc.gameMode.useItemOn(player, InteractionHand.MAIN_HAND, hit);
            ticksSinceClick = 0;
            return null;
        }
        if (Aim.settled(player) && ++ticksNotOnTarget > TICKS_BEFORE_BLOCKED) {
            if (!triedAnotherSpot) {
                // Where we stand, the view clips something on the way. Try once from somewhere else.
                triedAnotherSpot = true;
                ticksNotOnTarget = 0;
                reactionTicks = Human.reactionTicks();
                walking = WalkTo.withinReachOf(pos, true, player.blockPosition());
                return null;
            }
            return Json.obj("status", "blocked", "position", Describe.pos(pos), "blocked_by", Mine.whatIsInTheWay(mc),
                    "note", "Something is between you and this block.");
        }
        return null;
    }

    @Override
    public void stop(Minecraft mc) {
        if (walking != null) {
            walking.stop(mc);
        }
    }

    @Override
    public void resume(Minecraft mc) {
        if (walking != null) {
            walking.resume(mc);
        }
        reactionTicks = Human.reactionTicks();
        ticksNotOnTarget = 0;
    }
}
