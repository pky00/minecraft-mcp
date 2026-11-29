package mcmcp.game;

import java.util.ArrayList;
import java.util.Collections;
import java.util.Comparator;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.PriorityQueue;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.tags.FluidTags;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.ClipContext;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.FallingBlock;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;
import net.minecraft.world.phys.shapes.CollisionContext;
import net.minecraft.world.phys.shapes.VoxelShape;

/**
 * A* over block positions, where a position means "the player's feet are here". The game's own
 * pathfinding is built for mobs and can't drive a player, so this is ours. Moves are walking,
 * stepping up one block and dropping up to three. With a digger it can also tunnel, dig stairs up
 * or down, and dig straight down.
 *
 * It never leaves loaded chunks, so a far-off goal returns a partial path to the closest point
 * reached. Walking there loads more chunks, and the agent can call walk_to again.
 */
public final class Pathfinder {
    private static final int MAX_DROP = 3;

    /** Carpet and thin snow have a collision box but are walked over without jumping. */
    private static final double WALK_THROUGH_HEIGHT = 0.2;

    private static final double DIAGONAL_COST = 1.414;
    private static final double JUMP_COST = 2.0;
    private static final double DROP_COST_PER_BLOCK = 0.5;
    private static final double WATER_COST = 2.0;
    /**
     * Each step with your head under water. High enough that a path goes round or over the top
     * rather than along the bottom: in testing a path along a lake bed under an overhang drowned
     * the player two blocks from air.
     */
    private static final double UNDERWATER_COST = 20.0;
    private static final double DIG_DOWN_COST = 1.5;

    /** Digging costs about what walking around would, so a short detour beats a tunnel. */
    private static final double DIG_BASE_COST = 1.0;
    private static final double DIG_COST_PER_HARDNESS = 4.0;
    private static final double WRONG_TOOL_FACTOR = 4.0;
    private static final double FALLING_BLOCK_COST = 3.0;
    /** Deepslate is 3 and ores up to 4.5. Obsidian is 50, which takes far too long by hand. */
    private static final float MAX_DIG_HARDNESS = 5;

    private static final double EYE_HEIGHT = 1.62;
    /** Comfortably inside the 4.5-block survival reach, which is measured to the block's nearest edge. */
    private static final double REACH = 4.0;
    /** Just inside a face, so the line ends in the block rather than on its edge. */
    private static final double FACE_POINT_OFFSET = 0.4;

    private Pathfinder() {}

    /** Where a search is trying to get to. */
    public interface Goal {
        boolean reached(Level level, BlockPos feet);

        /** A guess at the cost left from here. Zero when reached. */
        double estimate(BlockPos feet);
    }

    /** One position on the path, and the blocks that must be clear before stepping there. */
    public record Step(BlockPos feet, List<BlockPos> clear) {}

    /** @param complete false if the steps only lead to the closest reachable point */
    public record Path(List<Step> steps, boolean complete) {}

    private record Node(BlockPos pos, Node parent, List<BlockPos> clear, double cost, double estimate) {}

    /** Feet within range blocks of the target column, and within one block of its height. */
    public static Goal near(BlockPos target, int range) {
        return new Goal() {
            @Override
            public boolean reached(Level level, BlockPos feet) {
                return Math.max(Math.abs(feet.getX() - target.getX()), Math.abs(feet.getZ() - target.getZ())) <= range
                        && Math.abs(feet.getY() - target.getY()) <= 1;
            }

            @Override
            public double estimate(BlockPos feet) {
                double across = Math.hypot(feet.getX() - target.getX(), feet.getZ() - target.getZ());
                return Math.max(0, across - range) + Math.max(0, Math.abs(feet.getY() - target.getY()) - 1);
            }
        };
    }

    /**
     * Standing where the block is within reach, and not inside it. With needsSight, the block must
     * also be visible from there, which is what mining and right-clicking need. The view is
     * checked from the middle of each position; notHere, if not null, never counts.
     */
    public static Goal withinReach(BlockPos block, boolean needsSight, BlockPos notHere) {
        Vec3 centre = Vec3.atCenterOf(block);
        return new Goal() {
            @Override
            public boolean reached(Level level, BlockPos feet) {
                if (feet.equals(block) || feet.above().equals(block) || feet.equals(notHere)) {
                    return false;
                }
                Vec3 eye = eyeAt(feet);
                return eye.distanceTo(centre) <= REACH && (!needsSight || canSeeBlock(level, eye, block));
            }

            @Override
            public double estimate(BlockPos feet) {
                return Math.max(0, eyeAt(feet).distanceTo(centre) - REACH);
            }
        };
    }

    /** At least this far, across the ground, from every threat. */
    public static Goal awayFrom(List<Vec3> threats, double distance) {
        return new Goal() {
            @Override
            public boolean reached(Level level, BlockPos feet) {
                return nearestThreat(feet) >= distance;
            }

            @Override
            public double estimate(BlockPos feet) {
                return Math.max(0, distance - nearestThreat(feet));
            }

            private double nearestThreat(BlockPos feet) {
                double nearest = Double.MAX_VALUE;
                for (Vec3 threat : threats) {
                    nearest = Math.min(nearest, Math.hypot(feet.getX() + 0.5 - threat.x, feet.getZ() + 0.5 - threat.z));
                }
                return nearest;
            }
        };
    }

    /** Anywhere your head is out of the water, nearest first, for when you're running out of air. */
    public static Goal toAir() {
        return new Goal() {
            @Override
            public boolean reached(Level level, BlockPos feet) {
                BlockPos head = feet.above();
                return level.isLoaded(head) && !isWater(level, head) && passable(level, head);
            }

            @Override
            public double estimate(BlockPos feet) {
                return 0;
            }
        };
    }

    /** @param digger the player whose tools decide what digging costs, or null to never dig */
    public static Path find(Level level, Player digger, BlockPos start, Goal goal, int maxNodes) {
        PriorityQueue<Node> open = new PriorityQueue<>(Comparator.comparingDouble(Node::estimate));
        Map<BlockPos, Double> bestCost = new HashMap<>();
        Node startNode = new Node(start, null, List.of(), 0, goal.estimate(start));
        open.add(startNode);
        bestCost.put(start, 0.0);
        Node closest = startNode;
        double closestEstimate = startNode.estimate;
        Search search = new Search(level, digger, goal, open, bestCost);

        for (int expanded = 0; !open.isEmpty() && expanded < maxNodes; expanded++) {
            Node node = open.poll();
            if (node.cost > bestCost.get(node.pos)) {
                continue;
            }
            if (goal.reached(level, node.pos)) {
                return new Path(stepsTo(node), true);
            }
            double left = goal.estimate(node.pos);
            if (left < closestEstimate) {
                closest = node;
                closestEstimate = left;
            }
            search.walkingMoves(node);
            if (digger != null) {
                search.diggingMoves(node);
            }
        }
        return new Path(stepsTo(closest), false);
    }

    /** One expansion's worth of context, so the move methods don't take seven arguments each. */
    private record Search(Level level, Player digger, Goal goal, PriorityQueue<Node> open, Map<BlockPos, Double> bestCost) {
        void walkingMoves(Node node) {
            BlockPos pos = node.pos;
            for (int dx = -1; dx <= 1; dx++) {
                for (int dz = -1; dz <= 1; dz++) {
                    if (dx == 0 && dz == 0) {
                        continue;
                    }
                    boolean diagonal = dx != 0 && dz != 0;
                    // Cutting a corner clips the player's box unless both sides are open.
                    if (diagonal && !(bodyFits(level, pos.offset(dx, 0, 0)) && bodyFits(level, pos.offset(0, 0, dz)))) {
                        continue;
                    }
                    double stepCost = diagonal ? DIAGONAL_COST : 1.0;
                    BlockPos ahead = pos.offset(dx, 0, dz);

                    if (canStand(level, ahead)) {
                        offer(node, ahead, stepCost, List.of());
                    } else if (!diagonal && canStand(level, ahead.above()) && passable(level, pos.above(2))) {
                        offer(node, ahead.above(), stepCost + JUMP_COST, List.of());
                    } else if (bodyFits(level, ahead)) {
                        for (int drop = 1; drop <= MAX_DROP; drop++) {
                            BlockPos landing = ahead.below(drop);
                            if (canStand(level, landing)) {
                                offer(node, landing, stepCost + drop * DROP_COST_PER_BLOCK, List.of());
                                break;
                            }
                            if (!passable(level, landing)) {
                                break;
                            }
                        }
                    }
                }
            }
        }

        /**
         * Moves that break blocks first, in the order they should be broken: top down, so the
         * crosshair always has a clear line to the next one. Only straight, not diagonal.
         */
        void diggingMoves(Node node) {
            BlockPos pos = node.pos;
            for (Direction direction : Direction.Plane.HORIZONTAL) {
                BlockPos side = pos.relative(direction);
                if (hasFloor(level, side.below())) {
                    tryDigging(node, side, List.of(side.above(), side), 1.0);
                }
                if (hasFloor(level, side)) {
                    BlockPos up = side.above();
                    tryDigging(node, up, List.of(pos.above(2), up.above(), up), 1.0 + JUMP_COST);
                }
                BlockPos down = side.below();
                if (hasFloor(level, down.below())) {
                    tryDigging(node, down, List.of(side.above(), side, down), 1.0 + DROP_COST_PER_BLOCK);
                }
            }
            BlockPos below = pos.below();
            if (hasFloor(level, below.below())) {
                tryDigging(node, below, List.of(below), DIG_DOWN_COST);
            }
        }

        /** Offers the move if every solid block in the way can be dug. Moves needing no digging are left to walkingMoves. */
        private void tryDigging(Node node, BlockPos to, List<BlockPos> clear, double moveCost) {
            double digging = 0;
            boolean anySolid = false;
            for (BlockPos pos : clear) {
                if (passable(level, pos)) {
                    continue;
                }
                double cost = digCost(level, digger, pos);
                if (cost < 0) {
                    return;
                }
                digging += cost;
                anySolid = true;
            }
            if (anySolid) {
                offer(node, to, moveCost + digging, clear);
            }
        }

        private void offer(Node from, BlockPos to, double stepCost, List<BlockPos> clear) {
            double extra = isWater(level, to) ? WATER_COST : 0;
            if (isWater(level, to.above())) {
                extra += UNDERWATER_COST;
            }
            double cost = from.cost + stepCost + extra;
            Double known = bestCost.get(to);
            if (known == null || cost < known) {
                bestCost.put(to, cost);
                open.add(new Node(to, from, clear, cost, cost + goal.estimate(to)));
            }
        }
    }

    /**
     * What it costs to dig this block out of the way, or -1 if it shouldn't be dug: too hard,
     * a hazard, next to water or lava (which would pour in), or something the user placed and
     * would miss, like a chest or a crafting table.
     */
    private static double digCost(Level level, Player digger, BlockPos pos) {
        if (!level.isLoaded(pos)) {
            return -1;
        }
        BlockState state = level.getBlockState(pos);
        if (isHazard(state) || !state.getFluidState().isEmpty() || state.hasBlockEntity() || state.is(Blocks.CRAFTING_TABLE)) {
            return -1;
        }
        float hardness = state.getDestroySpeed(level, pos);
        if (hardness < 0 || hardness > MAX_DIG_HARDNESS) {
            return -1;
        }
        for (Direction direction : Direction.values()) {
            BlockPos next = pos.relative(direction);
            if (!level.isLoaded(next) || !level.getFluidState(next).isEmpty()) {
                return -1;
            }
        }
        double cost = DIG_BASE_COST + hardness * DIG_COST_PER_HARDNESS;
        if (state.requiresCorrectToolForDrops() && !Items.hasCorrectTool(digger, state)) {
            cost *= WRONG_TOOL_FACTOR;
        }
        if (level.getBlockState(pos.above()).getBlock() instanceof FallingBlock) {
            cost += FALLING_BLOCK_COST;
        }
        return cost;
    }

    /**
     * Whether walking forward into this column could hurt: a hazard there, or a fall of more than
     * three blocks. A wall counts as safe, since walking into it just stops you.
     */
    public static boolean safeToWalkInto(Level level, BlockPos ahead) {
        if (!level.isLoaded(ahead)) {
            return false;
        }
        if (isHazard(level.getBlockState(ahead)) || isHazard(level.getBlockState(ahead.above()))) {
            return false;
        }
        if (!passable(level, ahead)) {
            return true;
        }
        for (int below = 1; below <= MAX_DROP + 1; below++) {
            BlockPos pos = ahead.below(below);
            if (!level.isLoaded(pos) || isHazard(level.getBlockState(pos))) {
                return false;
            }
            if (hasFloor(level, pos) || isWater(level, pos) || !passable(level, pos)) {
                return true;
            }
        }
        return false;
    }

    /** True if the block isn't air or anything else you can walk through. */
    public static boolean isSolid(Level level, BlockPos pos) {
        return level.isLoaded(pos) && !passable(level, pos) && !isHazard(level.getBlockState(pos));
    }

    private static Vec3 eyeAt(BlockPos feet) {
        return new Vec3(feet.getX() + 0.5, feet.getY() + EYE_HEIGHT, feet.getZ() + 0.5);
    }

    public static boolean canSeeBlock(Level level, Vec3 eye, BlockPos block) {
        return visiblePoint(level, eye, block) != null;
    }

    /**
     * A point on the block that a crosshair from this eye would land on: its middle, or else the
     * middle of one of its faces, nearest face first. Null if none can be seen. Aiming at the
     * middle alone fails up close: digging stairs, a view only 0.2 blocks off centre clipped the
     * block below the target first.
     */
    public static Vec3 visiblePoint(Level level, Vec3 eye, BlockPos block) {
        Vec3 centre = Vec3.atCenterOf(block);
        if (lineReaches(level, eye, centre, block)) {
            return centre;
        }
        List<Vec3> faces = new ArrayList<>();
        for (Direction face : Direction.values()) {
            faces.add(centre.add(face.getUnitVec3().scale(FACE_POINT_OFFSET)));
        }
        faces.sort(Comparator.comparingDouble(eye::distanceToSqr));
        for (Vec3 point : faces) {
            if (lineReaches(level, eye, point, block)) {
                return point;
            }
        }
        return null;
    }

    /** The same kind of line the crosshair uses: does it hit this block first? */
    private static boolean lineReaches(Level level, Vec3 eye, Vec3 point, BlockPos block) {
        ClipContext ray = new ClipContext(eye, point, ClipContext.Block.OUTLINE, ClipContext.Fluid.NONE, CollisionContext.empty());
        BlockHitResult hit = level.clip(ray);
        return hit.getType() == HitResult.Type.BLOCK && hit.getBlockPos().equals(block);
    }

    private static List<Step> stepsTo(Node node) {
        List<Step> steps = new ArrayList<>();
        for (Node at = node; at != null; at = at.parent) {
            steps.add(new Step(at.pos, at.clear));
        }
        Collections.reverse(steps);
        return steps;
    }

    /** Room for the body here, and a floor or water to stand in. */
    public static boolean canStandAt(Level level, BlockPos feet) {
        return canStand(level, feet);
    }

    private static boolean canStand(Level level, BlockPos feet) {
        return bodyFits(level, feet) && (hasFloor(level, feet.below()) || isWater(level, feet));
    }

    /** The player is two blocks tall. */
    private static boolean bodyFits(Level level, BlockPos feet) {
        return passable(level, feet) && passable(level, feet.above());
    }

    static boolean passable(Level level, BlockPos pos) {
        if (!level.isLoaded(pos)) {
            return false;
        }
        BlockState state = level.getBlockState(pos);
        if (isHazard(state)) {
            return false;
        }
        VoxelShape shape = state.getCollisionShape(level, pos);
        return shape.isEmpty() || shape.max(Direction.Axis.Y) <= WALK_THROUGH_HEIGHT;
    }

    /** Fences and walls are taller than one block, so they don't count as floor. */
    private static boolean hasFloor(Level level, BlockPos pos) {
        if (!level.isLoaded(pos)) {
            return false;
        }
        BlockState state = level.getBlockState(pos);
        if (isHazard(state)) {
            return false;
        }
        VoxelShape shape = state.getCollisionShape(level, pos);
        return !shape.isEmpty() && shape.max(Direction.Axis.Y) <= 1.0;
    }

    private static boolean isWater(Level level, BlockPos pos) {
        return level.isLoaded(pos) && level.getFluidState(pos).is(FluidTags.WATER);
    }

    private static boolean isHazard(BlockState state) {
        return state.getFluidState().is(FluidTags.LAVA)
                || state.is(Blocks.FIRE)
                || state.is(Blocks.SOUL_FIRE)
                || state.is(Blocks.CAMPFIRE)
                || state.is(Blocks.SOUL_CAMPFIRE)
                || state.is(Blocks.CACTUS)
                || state.is(Blocks.MAGMA_BLOCK)
                || state.is(Blocks.SWEET_BERRY_BUSH)
                || state.is(Blocks.WITHER_ROSE)
                || state.is(Blocks.POWDER_SNOW)
                || state.is(Blocks.COBWEB);
    }
}
