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
import mcmcp.mcp.ToolError;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.item.Item;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.Vec3;

/**
 * Places a block by clicking the face of a neighbouring block, as a player has to: walk within
 * reach if needed, get the item in hand, turn to the face while sneaking, pause a moment, click,
 * then check it worked.
 */
public final class Place implements Action {
    private static final int SETTLE_TICKS = 3;
    /** Sneaking moves about 1.3 blocks a second, and stepping clear takes under a block. */
    private static final int MAX_STEP_ASIDE_TICKS = 30;

    private enum Phase { PREPARE, AIM, CHECK }

    private final BlockPos pos;
    private final Item item;
    private Phase phase = Phase.PREPARE;
    private WalkTo walking;
    private Map<String, Object> walkResult;
    private BlockHitResult click;
    private int reactionTicks;
    private int settleTicks;
    private int stepAsideTicks;

    public Place(BlockPos pos, Item item) {
        this.pos = pos;
        this.item = item;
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
        if (phase == Phase.PREPARE) {
            Controls.requireNoScreen(mc);
            BlockState existing = mc.level.getBlockState(pos);
            if (!existing.canBeReplaced()) {
                return Json.obj("status", "occupied", "block", Describe.blockId(existing), "position", Describe.pos(pos));
            }
            // The game refuses to place a block inside you, and in testing every refused placement
            // was the player's own body overlapping the spot.
            boolean inTheWay = player.getBoundingBox().intersects(new AABB(pos));
            if (inTheWay && stepAsideTicks < MAX_STEP_ASIDE_TICKS && stepAside(mc)) {
                stepAsideTicks++;
                return null;
            }
            releaseMovement(mc);
            if (inTheWay || !player.isWithinBlockInteractionRange(pos, 0)) {
                if (walkResult == null) {
                    walking = WalkTo.withinReachOf(pos, false, inTheWay ? player.blockPosition() : null);
                    return null;
                }
                return inTheWay
                        ? Json.obj("status", "in_the_way", "position", Describe.pos(pos), "walk", walkResult,
                                "note", "You're standing where the block would go, and couldn't step aside.")
                        : Json.obj("status", "out_of_reach", "position", Describe.pos(pos), "walk", walkResult,
                                "note", "Couldn't get within reach. Try walk_to, with dig true if the way is blocked.");
            }
            click = findFaceToClick(mc);
            Items.bringToHand(mc, item);
            // At least 3 ticks, which also gives the item swap and sneaking time to reach the server.
            reactionTicks = Human.reactionTicks();
            phase = Phase.AIM;
        }

        if (phase == Phase.AIM) {
            Aim.at(player, click.getLocation());
            // Sneaking stops a click on something like a chest from opening it instead of placing.
            mc.options.keyShift.setDown(true);
            if (!Aim.settled(player) || reactionTicks-- > 0) {
                return null;
            }
            InteractionResult result = mc.gameMode.useItemOn(player, InteractionHand.MAIN_HAND, click);
            if (result instanceof InteractionResult.Success) {
                player.swing(InteractionHand.MAIN_HAND, player.getMainHandItem().getInteractAnimation(), false);
            }
            phase = Phase.CHECK;
            return null;
        }

        mc.options.keyShift.setDown(false);
        if (++settleTicks < SETTLE_TICKS) {
            return null;
        }
        BlockState now = mc.level.getBlockState(pos);
        boolean placed = !now.canBeReplaced();
        return Json.obj("status", placed ? "placed" : "failed", "block", Describe.blockId(now), "position", Describe.pos(pos),
                "note", placed ? null : "The game refused the placement. The player may be standing in the way.");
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
        if (phase == Phase.AIM) {
            // Start over: you may have moved, and a fight may have put a weapon in your hand.
            phase = Phase.PREPARE;
        }
    }

    /**
     * Shuffles out of the target block with the movement keys while sneaking, as a person would,
     * toward whichever standable neighbour lies furthest from it. Walking to another block isn't
     * enough: the walk counts as arrived once your feet cross into the next block, while your body,
     * 0.6 wide, still overlaps the old one. Sneaking keeps you from stepping off an edge.
     *
     * @return false if there's no standable neighbour to step into
     */
    private boolean stepAside(Minecraft mc) {
        LocalPlayer player = mc.player;
        double awayX = player.getX() - (pos.getX() + 0.5);
        double awayZ = player.getZ() - (pos.getZ() + 0.5);
        BlockPos feet = player.blockPosition();
        Direction best = null;
        double bestScore = -Double.MAX_VALUE;
        for (Direction direction : Direction.Plane.HORIZONTAL) {
            BlockPos next = feet.relative(direction);
            if (next.equals(pos) || !Pathfinder.canStandAt(mc.level, next)) {
                continue;
            }
            double score = direction.getStepX() * awayX + direction.getStepZ() * awayZ;
            if (score > bestScore) {
                best = direction;
                bestScore = score;
            }
        }
        if (best == null) {
            return false;
        }
        // Forward, back, left and right as directions on the ground, for the way you face now.
        double yaw = Math.toRadians(player.getYRot());
        double[][] keyDirections = {
                {-Math.sin(yaw), Math.cos(yaw)}, {Math.sin(yaw), -Math.cos(yaw)},
                {Math.cos(yaw), Math.sin(yaw)}, {-Math.cos(yaw), -Math.sin(yaw)}};
        KeyMapping[] keys = {mc.options.keyUp, mc.options.keyDown, mc.options.keyLeft, mc.options.keyRight};
        int pick = 0;
        for (int i = 1; i < keys.length; i++) {
            double dot = keyDirections[i][0] * best.getStepX() + keyDirections[i][1] * best.getStepZ();
            double bestDot = keyDirections[pick][0] * best.getStepX() + keyDirections[pick][1] * best.getStepZ();
            if (dot > bestDot) {
                pick = i;
            }
        }
        for (int i = 0; i < keys.length; i++) {
            keys[i].setDown(i == pick);
        }
        mc.options.keyShift.setDown(true);
        return true;
    }

    private static void releaseMovement(Minecraft mc) {
        mc.options.keyUp.setDown(false);
        mc.options.keyDown.setDown(false);
        mc.options.keyLeft.setDown(false);
        mc.options.keyRight.setDown(false);
    }

    private BlockHitResult findFaceToClick(Minecraft mc) {
        for (Direction toNeighbour : Direction.values()) {
            BlockPos neighbour = pos.relative(toNeighbour);
            BlockState state = mc.level.getBlockState(neighbour);
            if (!state.canBeReplaced() && !state.getCollisionShape(mc.level, neighbour).isEmpty()) {
                Direction face = toNeighbour.getOpposite();
                Vec3 faceCentre = Vec3.atCenterOf(neighbour).add(face.getUnitVec3().scale(0.5));
                return new BlockHitResult(faceCentre, face, neighbour, false);
            }
        }
        throw new ToolError("Nothing to place against at " + pos.toShortString() + ". A block needs a solid neighbour.");
    }
}
