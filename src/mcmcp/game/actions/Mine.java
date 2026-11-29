package mcmcp.game.actions;

import java.util.Map;
import mcmcp.game.Action;
import mcmcp.game.Aim;
import mcmcp.game.Controls;
import mcmcp.game.Describe;
import mcmcp.game.Human;
import mcmcp.game.Items;
import mcmcp.game.Pathfinder;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.tags.FluidTags;
import net.minecraft.tags.TagKey;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.material.Fluid;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.EntityHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;

/**
 * Breaks a block the way a player does: walk within reach if needed, turn to it, pause a moment,
 * then hold the attack key and let the game's own code do the breaking. Calling the block-breaking
 * methods directly wouldn't work: while the key is up, the game cancels any block break in
 * progress every tick.
 */
public final class Mine implements Action {
    /** Once fully turned, how long the crosshair may sit on something else before giving up. */
    private static final int TICKS_BEFORE_BLOCKED = 5;

    private final BlockPos pos;
    private final boolean approach;
    private WalkTo walking;
    private Map<String, Object> walkResult;
    private Block original;
    private boolean mouseWasGrabbed;
    private boolean started;
    private int reactionTicks;
    private int ticksNotOnTarget;
    private boolean triedAnotherSpot;

    /** @param approach walk within reach first if the block is too far or out of sight */
    public Mine(BlockPos pos, boolean approach) {
        this.pos = pos;
        this.approach = approach;
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        LocalPlayer player = mc.player;
        if (walking != null) {
            walkResult = walking.tick(mc);
            if (walkResult == null) {
                return null;
            }
            walking.stop(mc);
            walking = null;
        }
        BlockState state = mc.level.getBlockState(pos);

        if (!started) {
            Controls.requireNoScreen(mc);
            if (state.isAir()) {
                return Json.obj("status", "nothing_here", "position", Describe.pos(pos));
            }
            boolean inReach = player.isWithinBlockInteractionRange(pos, 0);
            if (approach && walkResult == null && !(inReach && Pathfinder.canSeeBlock(mc.level, player.getEyePosition(), pos))) {
                walking = WalkTo.withinReachOf(pos, true, inReach ? player.blockPosition() : null);
                return null;
            }
            if (!inReach) {
                return Json.obj("status", "out_of_reach", "block", Describe.blockId(state), "position", Describe.pos(pos),
                        "walk", walkResult, "note", "Couldn't get within reach. Try walk_to, with dig true if the way is blocked.");
            }
            BlockPos lava = fluidNextTo(mc, pos, FluidTags.LAVA);
            if (lava != null) {
                return Json.obj("status", "lava_behind", "block", Describe.blockId(state), "position", Describe.pos(pos),
                        "lava", Describe.pos(lava),
                        "note", "Breaking this would let lava in. Cover the lava first, for example by placing cobblestone there.");
            }
            original = state.getBlock();
            mouseWasGrabbed = mc.mouseHandler.isMouseGrabbed();
            Items.selectBestTool(mc, state);
            reactionTicks = Human.reactionTicks();
            started = true;
        }

        if (state.getBlock() != original) {
            BlockPos water = fluidNextTo(mc, pos, FluidTags.WATER);
            return Json.obj("status", "broken", "block", Describe.blockId(original.defaultBlockState()), "position", Describe.pos(pos),
                    "warning", water == null ? null : "Water is flowing in from " + water.toShortString() + ".");
        }

        // The middle if it can be seen, otherwise the nearest visible face.
        Vec3 point = Pathfinder.visiblePoint(mc.level, player.getEyePosition(), pos);
        Aim.at(player, point != null ? point : Vec3.atCenterOf(pos));
        // Only swing at the block itself, never at whatever the crosshair passes on the way.
        if (isOnTarget(mc.hitResult)) {
            ticksNotOnTarget = 0;
            if (reactionTicks > 0) {
                reactionTicks--;
                return null;
            }
            Controls.setMouseGrabbedFlag(mc.mouseHandler, true);
            mc.options.keyAttack.setDown(true);
            return null;
        }
        mc.options.keyAttack.setDown(false);
        if (Aim.settled(player) && ++ticksNotOnTarget > TICKS_BEFORE_BLOCKED) {
            if (approach && !triedAnotherSpot) {
                // Where we stand, the view clips something on the way. Try once from somewhere else.
                triedAnotherSpot = true;
                ticksNotOnTarget = 0;
                reactionTicks = Human.reactionTicks();
                walking = WalkTo.withinReachOf(pos, true, player.blockPosition());
                return null;
            }
            return Json.obj("status", "blocked", "position", Describe.pos(pos), "blocked_by", whatIsInTheWay(mc),
                    "note", "Mine what's in the way first, or come at it from another side.");
        }
        return null;
    }

    /** A neighbouring block holding this fluid, or null. */
    private static BlockPos fluidNextTo(Minecraft mc, BlockPos pos, TagKey<Fluid> fluid) {
        for (Direction direction : Direction.values()) {
            BlockPos next = pos.relative(direction);
            if (mc.level.getFluidState(next).is(fluid)) {
                return next;
            }
        }
        return null;
    }

    @Override
    public void stop(Minecraft mc) {
        if (walking != null) {
            walking.stop(mc);
        }
        if (started) {
            Controls.setMouseGrabbedFlag(mc.mouseHandler, mouseWasGrabbed);
        }
    }

    @Override
    public void resume(Minecraft mc) {
        if (walking != null) {
            walking.resume(mc);
        }
        if (started) {
            // A fight may have switched to a weapon and turned you away.
            BlockState state = mc.level.getBlockState(pos);
            if (!state.isAir()) {
                Items.selectBestTool(mc, state);
            }
            reactionTicks = Human.reactionTicks();
            ticksNotOnTarget = 0;
        }
    }

    private boolean isOnTarget(HitResult hit) {
        return hit instanceof BlockHitResult block
                && block.getType() == HitResult.Type.BLOCK
                && block.getBlockPos().equals(pos);
    }

    /** What the crosshair is on instead: a block and where it is, or an entity. */
    static Map<String, Object> whatIsInTheWay(Minecraft mc) {
        if (mc.hitResult instanceof BlockHitResult block && block.getType() == HitResult.Type.BLOCK) {
            return Json.obj(
                    "block", Describe.blockId(mc.level.getBlockState(block.getBlockPos())),
                    "position", Describe.pos(block.getBlockPos()));
        }
        if (mc.hitResult instanceof EntityHitResult entity) {
            return Json.obj("entity", Describe.entityRef(entity.getEntity()));
        }
        return Json.obj("note", "Nothing within reach. The block may be just out of range.");
    }
}
