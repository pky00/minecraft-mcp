package mcmcp.game.actions;

import java.util.List;
import java.util.Map;
import mcmcp.game.Action;
import mcmcp.game.Aim;
import mcmcp.game.Controls;
import mcmcp.game.Describe;
import mcmcp.game.Pathfinder;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.Options;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.BlockPos;
import net.minecraft.world.phys.Vec3;

/**
 * Plans a path and follows it by holding movement keys, so physics treats it like a real player.
 * If the path digs, it stops at each block in the way and breaks it the way {@link Mine} does.
 */
public final class WalkTo implements Action {
    private static final int WALK_SEARCH_NODES = 40_000;
    /** Getting within reach is usually close by, and a search that can't find a view would otherwise take long. */
    private static final int REACH_SEARCH_NODES = 10_000;
    private static final double WAYPOINT_RADIUS = 0.4;
    private static final int STUCK_AFTER_TICKS = 30;
    private static final int MAX_REPLANS = 3;
    private static final int MIN_FOOD_TO_SPRINT = 7;
    private static final int STRAIGHT_STEPS_TO_SPRINT = 4;
    private static final float MAX_DEGREES_OFF_TO_WALK = 50;
    private static final float MAX_DEGREES_OFF_TO_SPRINT = 10;

    private final Pathfinder.Goal goal;
    private final Map<String, Object> target;
    private final boolean dig;
    private final int searchNodes;

    private List<Pathfinder.Step> steps;
    private boolean pathComplete;
    private int nextStep;
    private int replans;
    private Vec3 lastProgressAt;
    private int ticksWithoutProgress;
    private Mine digging;

    /** @param target what to report as the target, or null */
    public WalkTo(Pathfinder.Goal goal, Map<String, Object> target, boolean dig, int searchNodes) {
        this.goal = goal;
        this.target = target;
        this.dig = dig;
        this.searchNodes = searchNodes;
    }

    /** Walks until your feet are within range blocks of x and z, and within one block of y. */
    public static WalkTo to(BlockPos pos, int range, boolean dig) {
        return new WalkTo(Pathfinder.near(pos, range), Describe.pos(pos), dig, WALK_SEARCH_NODES);
    }

    /**
     * Walks until the block is within reach, and visible if needsSight. Never digs.
     * @param notHere a spot that doesn't count, such as where you stand when the real view
     *     from there was blocked even though the middle of the block would see it
     */
    public static WalkTo withinReachOf(BlockPos block, boolean needsSight, BlockPos notHere) {
        return new WalkTo(Pathfinder.withinReach(block, needsSight, notHere), Describe.pos(block), false, REACH_SEARCH_NODES);
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        LocalPlayer player = mc.player;
        Controls.requireNoScreen(mc);

        if (digging != null) {
            return keepDigging(mc);
        }
        if (goal.reached(mc.level, player.blockPosition())) {
            return result(player, "arrived");
        }
        if (steps == null) {
            plan(mc);
            if (steps.size() <= 1 && !pathComplete) {
                return result(player, "no_path");
            }
        }
        advancePastReachedSteps(mc);
        if (nextStep >= steps.size()) {
            return result(player, pathComplete ? "arrived" : "partial");
        }
        Pathfinder.Step step = steps.get(nextStep);
        BlockPos inTheWay = firstSolid(mc, step);
        if (inTheWay != null) {
            stopMoving(mc);
            digging = new Mine(inTheWay, false);
            return null;
        }
        if (isStuck(player) || !Pathfinder.safeToWalkInto(mc.level, step.feet())) {
            if (replans >= MAX_REPLANS) {
                return result(player, "stuck");
            }
            replans++;
            plan(mc);
            return null;
        }
        steer(mc, step.feet());
        return null;
    }

    @Override
    public void stop(Minecraft mc) {
        if (digging != null) {
            digging.stop(mc);
            digging = null;
        }
    }

    @Override
    public void resume(Minecraft mc) {
        stop(mc);
        // The player has likely moved, so plan again from wherever they are now.
        steps = null;
        replans = 0;
    }

    private Map<String, Object> keepDigging(Minecraft mc) {
        Map<String, Object> mined = digging.tick(mc);
        if (mined == null) {
            return null;
        }
        digging.stop(mc);
        digging = null;
        Object status = mined.get("status");
        if (!"broken".equals(status) && !"nothing_here".equals(status)) {
            Map<String, Object> stuck = result(mc.player, "stuck");
            stuck.put("dig_result", mined);
            return stuck;
        }
        // Standing still while digging isn't being stuck.
        lastProgressAt = mc.player.position();
        ticksWithoutProgress = 0;
        return null;
    }

    /** Only blocks still solid now: one may have been dug already, or sand may have fallen in since. */
    private static BlockPos firstSolid(Minecraft mc, Pathfinder.Step step) {
        for (BlockPos pos : step.clear()) {
            if (Pathfinder.isSolid(mc.level, pos)) {
                return pos;
            }
        }
        return null;
    }

    private void plan(Minecraft mc) {
        Pathfinder.Path path = Pathfinder.find(mc.level, dig ? mc.player : null, mc.player.blockPosition(), goal, searchNodes);
        steps = path.steps();
        pathComplete = path.complete();
        nextStep = 0;
        ticksWithoutProgress = 0;
        lastProgressAt = mc.player.position();
    }

    /**
     * Waypoints allow a block of height either way, for jumps and drops in progress. So a step
     * that still has blocks to dig isn't reached yet, or a step one block down would be skipped
     * before its block is broken, and the last step only counts once the goal really is reached.
     */
    private void advancePastReachedSteps(Minecraft mc) {
        LocalPlayer player = mc.player;
        while (nextStep < steps.size()) {
            Pathfinder.Step step = steps.get(nextStep);
            boolean last = nextStep == steps.size() - 1;
            if (!hasReached(player, step.feet())
                    || firstSolid(mc, step) != null
                    || (last && pathComplete && !goal.reached(mc.level, player.blockPosition()))) {
                return;
            }
            nextStep++;
        }
    }

    private static boolean hasReached(LocalPlayer player, BlockPos step) {
        return horizontalDistance(player, step) < WAYPOINT_RADIUS && Math.abs(step.getY() - player.getY()) <= 1.0;
    }

    private static double horizontalDistance(LocalPlayer player, BlockPos step) {
        return Math.hypot(step.getX() + 0.5 - player.getX(), step.getZ() + 0.5 - player.getZ());
    }

    private boolean isStuck(LocalPlayer player) {
        if (player.position().distanceToSqr(lastProgressAt) > 0.25) {
            lastProgressAt = player.position();
            ticksWithoutProgress = 0;
            return false;
        }
        return ++ticksWithoutProgress > STUCK_AFTER_TICKS;
    }

    private static void stopMoving(Minecraft mc) {
        mc.options.keyUp.setDown(false);
        mc.options.keyJump.setDown(false);
        mc.options.keySprint.setDown(false);
    }

    private void steer(Minecraft mc, BlockPos step) {
        LocalPlayer player = mc.player;
        Options options = mc.options;
        Aim.face(Aim.yawTowards(step.getX() + 0.5 - player.getX(), step.getZ() + 0.5 - player.getZ()), 0);
        float facingError = Math.abs(Aim.yawError(player));

        // Turn first on sharp corners, like a person would. In mid-air above the next step, stop
        // pushing forward and let gravity finish the drop.
        boolean overStep = !player.onGround() && horizontalDistance(player, step) < WAYPOINT_RADIUS;
        boolean walk = !overStep && facingError < MAX_DEGREES_OFF_TO_WALK;
        options.keyUp.setDown(walk);

        boolean stepIsHigher = step.getY() > player.getY() + 0.5;
        boolean jump = player.isInWater() || (walk && player.onGround() && (stepIsHigher || player.horizontalCollision));
        options.keyJump.setDown(jump);

        options.keySprint.setDown(facingError < MAX_DEGREES_OFF_TO_SPRINT && canSprint(player));
    }

    private boolean canSprint(LocalPlayer player) {
        if (player.isInWater() || player.getFoodData().getFoodLevel() < MIN_FOOD_TO_SPRINT) {
            return false;
        }
        int last = nextStep + STRAIGHT_STEPS_TO_SPRINT;
        if (last >= steps.size()) {
            return false;
        }
        for (int i = nextStep; i <= last; i++) {
            if (!steps.get(i).clear().isEmpty()) {
                return false;
            }
        }
        BlockPos from = steps.get(nextStep).feet();
        BlockPos to = steps.get(last).feet();
        int dx = to.getX() - from.getX();
        int dz = to.getZ() - from.getZ();
        return from.getY() == to.getY()
                && (dx == 0 || dz == 0 || Math.abs(dx) == Math.abs(dz))
                && Math.max(Math.abs(dx), Math.abs(dz)) == STRAIGHT_STEPS_TO_SPRINT;
    }

    private Map<String, Object> result(LocalPlayer player, String status) {
        return Json.obj(
                "status", status,
                "position", Describe.pos(player.position()),
                "target", target,
                "note", note(status));
    }

    private String note(String status) {
        return switch (status) {
            case "partial" -> "This is as close as a path could get. Call walk_to again if more terrain has loaded.";
            case "no_path" -> dig
                    ? "There's no way there, even digging. Try another spot."
                    : "There's no way there on foot. Call walk_to again with dig true to dig through, or try another spot.";
            case "stuck" -> "Something kept blocking the way.";
            default -> null;
        };
    }
}
