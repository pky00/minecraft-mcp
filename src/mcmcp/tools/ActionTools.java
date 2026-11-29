package mcmcp.tools;

import java.util.List;
import java.util.Map;
import mcmcp.game.ActionRunner;
import mcmcp.game.Describe;
import mcmcp.game.Game;
import mcmcp.game.Items;
import mcmcp.game.actions.Attack;
import mcmcp.game.actions.HoldKeys;
import mcmcp.game.actions.InteractBlock;
import mcmcp.game.actions.Look;
import mcmcp.game.actions.Mine;
import mcmcp.game.actions.OneShot;
import mcmcp.game.actions.Place;
import mcmcp.game.actions.Steve;
import mcmcp.game.actions.WalkTo;
import mcmcp.mcp.Json;
import mcmcp.mcp.Tool;
import mcmcp.mcp.ToolError;
import mcmcp.steve.SteveLink;
import net.minecraft.core.BlockPos;
import net.minecraft.world.phys.Vec3;

/** Tools that make the player do something. Time passes while they run. */
final class ActionTools {
    private static final int DEFAULT_WALK_TICKS = 1200;
    private static final int DEFAULT_MINE_TICKS = 1200;
    private static final int DEFAULT_ATTACK_TICKS = 200;
    /** Placing and right-clicking may walk within reach first. */
    private static final int PLACE_TICKS = 600;
    private static final int INTERACT_TICKS = 600;
    private static final int ONE_SHOT_TICKS = 40;
    private static final long RESPAWN_WAIT_MS = 10_000;
    private static final long RESPAWN_POLL_MS = 100;
    private static final int MAX_HOLD_TICKS = 1200;
    private static final int MAX_CHAT_LENGTH = 256;
    private static final int MAX_PROMPT_LENGTH = 200;
    private static final int MAX_STEVE_SECONDS = 120;
    /** Room for the worker to pick the job up before the action's own time limit. */
    private static final int STEVE_EXTRA_TICKS = 120;
    /** The worker asks for work at least every 25 seconds, so this means it's alive. */
    private static final long WORKER_SEEN_NANOS = 60_000_000_000L;

    private ActionTools() {}

    static List<Tool> all() {
        return List.of(
                Tool.named("walk_to", "Walks to a position, finding a path around obstacles. Arrived means your feet are within "
                                + "range blocks of x and z and within 1 block of y. The status is arrived, partial (got closer, "
                                + "but not all the way), no_path (couldn't move at all), stuck, timeout or interrupted.")
                        .intArg("x", "Target X").intArg("y", "Target Y, where your feet should end up").intArg("z", "Target Z")
                        .optInt("range", "How close across the ground counts as arrived, in blocks. Default 1.")
                        .optBool("dig", "Break blocks in the way: tunnels, and stairs up or down, for example to get out of a hole. "
                                + "It won't dig next to water or lava, or break chests and other containers. Default false.")
                        .optInt("max_ticks", "Give up after this many ticks (20 per second). Default 1200.")
                        .run(args -> ActionRunner.run(
                                WalkTo.to(blockPos(args), Math.max(0, args.i("range", 1)), args.b("dig", false)),
                                args.i("max_ticks", DEFAULT_WALK_TICKS))),

                Tool.named("mine", "Breaks a block with the best tool you carry, walking within reach and sight of it first if "
                                + "needed. If something is in the way, blocked_by says what and where. It won't break a block "
                                + "with lava behind it, and warns if water flows in. Drops land nearby; walk over them to collect.")
                        .intArg("x", "Block X").intArg("y", "Block Y").intArg("z", "Block Z")
                        .optInt("max_ticks", "Give up after this many ticks. Default 1200. Hard blocks without the right tool take longer.")
                        .run(args -> ActionRunner.run(new Mine(blockPos(args), true), args.i("max_ticks", DEFAULT_MINE_TICKS))),

                Tool.named("place", "Places a block from your inventory, walking within reach first if needed, and stepping "
                                + "aside if you're standing where it goes. It needs a solid neighbouring block.")
                        .intArg("x", "Block X").intArg("y", "Block Y").intArg("z", "Block Z")
                        .strArg("item", "Item id to place, for example cobblestone")
                        .run(args -> ActionRunner.run(new Place(blockPos(args), Items.byId(args.s("item"))), PLACE_TICKS)),

                Tool.named("interact_block", "Right-clicks a block, walking within reach and sight of it first if needed: opens "
                                + "chests, crafting tables and furnaces, uses doors and buttons, sleeps in beds."
                                + " ok is false if the block had nothing to do.")
                        .intArg("x", "Block X").intArg("y", "Block Y").intArg("z", "Block Z")
                        .run(args -> ActionRunner.run(new InteractBlock(blockPos(args)), INTERACT_TICKS)),

                Tool.named("attack", "Chases an entity from observe's nearby_entities and hits it, waiting for full weapon charge. "
                                + "Keeps going through damage, and won't chase into lava or off a big drop. "
                                + "Ends when the target is gone, at max_hits or at max_ticks.")
                        .intArg("entity_id", "The entity_id from observe")
                        .optInt("max_hits", "Stop after this many hits. Default 20.")
                        .optInt("max_ticks", "Give up after this many ticks. Default 200.")
                        .run(args -> ActionRunner.run(
                                new Attack(args.i("entity_id"), args.i("max_hits", 20)),
                                args.i("max_ticks", DEFAULT_ATTACK_TICKS))),

                Tool.named("use_item", "Holds right-click with the selected item: eat, drink, draw a bow, raise a shield or throw. "
                                + "Food takes about 32 ticks. It acts on whatever you're looking at, so aim first with look_at if that matters.")
                        .optInt("ticks", "How long to hold. Default 1.")
                        .run(args -> ActionRunner.run(
                                new HoldKeys(List.of("use"), holdTicks(args, 1), false),
                                holdTicks(args, 1) + 5)),

                Tool.named("look_at", "Turns smoothly to face a point, given as x, y, z or as yaw and pitch.")
                        .optNum("x", "Point X").optNum("y", "Point Y").optNum("z", "Point Z")
                        .optNum("yaw", "Degrees: 0 is south, 90 west, 180 north, -90 east")
                        .optNum("pitch", "Degrees: 0 is level, 90 straight down, -90 straight up")
                        .run(ActionTools::lookAt),

                Tool.named("hold_keys", "Low-level control: holds keys for some ticks. Prefer the goal tools; use this for things they don't cover. "
                                + "Keys: forward, back, left, right, jump, sneak, sprint, attack, use.")
                        .strListArg("keys", "Keys to hold")
                        .optInt("ticks", "How long to hold. Default 20.")
                        .run(args -> ActionRunner.run(
                                new HoldKeys(args.strings("keys"), holdTicks(args, 20), false),
                                holdTicks(args, 20) + 5)),

                Tool.named("wait", "Lets time pass. Ends early if something attacks you and the reflexes don't deal with it.")
                        .intArg("ticks", "How long to wait, 20 per second")
                        .run(args -> ActionRunner.run(
                                new HoldKeys(List.of(), holdTicks(args, 20), true),
                                holdTicks(args, 20) + 5)),

                Tool.named("select_hotbar", "Selects a hotbar slot.")
                        .intArg("slot", "Slot 0 to 8")
                        .run(ActionTools::selectHotbar),

                Tool.named("drop_item", "Drops the held item.")
                        .optBool("whole_stack", "Drop the whole stack instead of one. Default false.")
                        .run(ActionTools::dropItem),

                Tool.named("chat", "Sends a chat message, or a command if it starts with /. Commands need cheats enabled.")
                        .strArg("message", "The text to send")
                        .run(ActionTools::chat),

                Tool.named("respawn", "Presses Respawn on the death screen, then waits until you're back.")
                        .run(ActionTools::respawn),

                Tool.named("steve", "Hands the controls to STEVE-1 for a while. STEVE-1 is a model that plays from the "
                                + "screen like a person, for short, loose jobs such as \"chop a tree\", \"dig down\", "
                                + "\"collect dirt\" or \"explore\". It can't use the inventory or craft, and it isn't "
                                + "exact: use the other tools for anything specific. The world runs slower while it plays, "
                                + "at the pace the model keeps up with, so a run takes longer on the clock than the "
                                + "seconds you ask for. It needs the STEVE-1 worker running.")
                        .strArg("prompt", "What to do, in a few plain words")
                        .optInt("seconds", "How long to let it play, in game time. Default 20, at most 120.")
                        .run(ActionTools::steve));
    }

    private static BlockPos blockPos(Tool.Args args) {
        return new BlockPos(args.i("x"), args.i("y"), args.i("z"));
    }

    private static int holdTicks(Tool.Args args, int fallback) {
        return Math.clamp(args.i("ticks", fallback), 0, MAX_HOLD_TICKS);
    }

    private static Map<String, Object> lookAt(Tool.Args args) {
        boolean hasPoint = args.has("x") && args.has("y") && args.has("z");
        boolean hasAngles = args.has("yaw") && args.has("pitch");
        if (!hasPoint && !hasAngles) {
            throw new ToolError("Give x, y and z, or give yaw and pitch.");
        }
        Look look = hasPoint
                ? Look.at(new Vec3(args.d("x"), args.d("y"), args.d("z")))
                : Look.direction((float) args.d("yaw"), (float) args.d("pitch"));
        return ActionRunner.run(look, ONE_SHOT_TICKS);
    }

    /**
     * Not an action: actions advance on the player's own ticks, and a dead player doesn't tick.
     * This asks the server straight away, the same as the death screen's button, then polls.
     */
    private static Map<String, Object> respawn(Tool.Args args) throws InterruptedException {
        boolean requested = Game.inWorld(mc -> {
            if (!mc.player.isDeadOrDying()) {
                return false;
            }
            mc.player.respawn();
            return true;
        });
        if (!requested) {
            return Json.obj("ok", true, "status", "not_dead");
        }
        long deadline = System.currentTimeMillis() + RESPAWN_WAIT_MS;
        while (System.currentTimeMillis() < deadline) {
            Thread.sleep(RESPAWN_POLL_MS);
            Map<String, Object> back = Game.call(mc -> mc.player == null || mc.player.isDeadOrDying()
                    ? null
                    : Json.obj(
                            "ok", true,
                            "status", "respawned",
                            "position", Describe.pos(mc.player.position()),
                            "health", Describe.round(mc.player.getHealth())));
            if (back != null) {
                return back;
            }
        }
        return Json.obj("ok", false, "status", "requested", "note", "Asked to respawn, but you're not back yet. Call status.");
    }

    private static Map<String, Object> steve(Tool.Args args) {
        String prompt = args.s("prompt").strip();
        if (prompt.isEmpty() || prompt.length() > MAX_PROMPT_LENGTH) {
            throw new ToolError("The prompt must be 1 to " + MAX_PROMPT_LENGTH + " characters.");
        }
        if (!SteveLink.workerSeenWithin(WORKER_SEEN_NANOS)) {
            throw new ToolError("The STEVE-1 worker isn't running. Ask the user to start it with steve\\run.cmd, "
                    + "and wait for it to say the models are loaded.");
        }
        int ticks = Math.clamp(args.i("seconds", 20), 1, MAX_STEVE_SECONDS) * 20;
        return ActionRunner.run(new Steve(prompt, ticks), ticks + STEVE_EXTRA_TICKS);
    }

    private static Map<String, Object> selectHotbar(Tool.Args args) {
        int slot = args.i("slot");
        if (slot < 0 || slot > 8) {
            throw new ToolError("Hotbar slots are 0 to 8.");
        }
        return ActionRunner.run(new OneShot(
                mc -> mc.player.getInventory().setSelectedSlot(slot),
                mc -> Json.obj("status", "done", "held_item", Describe.item(mc.player.getMainHandItem()))), ONE_SHOT_TICKS);
    }

    private static Map<String, Object> dropItem(Tool.Args args) {
        boolean wholeStack = args.b("whole_stack", false);
        return ActionRunner.run(new OneShot(
                mc -> mc.gameMode.dropItem(mc.player, wholeStack),
                mc -> Json.obj("status", "done", "held_item", Describe.item(mc.player.getMainHandItem()))), ONE_SHOT_TICKS);
    }

    private static Map<String, Object> chat(Tool.Args args) {
        String message = args.s("message");
        if (message.isBlank() || message.length() > MAX_CHAT_LENGTH) {
            throw new ToolError("Messages must be 1 to " + MAX_CHAT_LENGTH + " characters.");
        }
        Game.inWorld(mc -> {
            if (message.startsWith("/")) {
                mc.player.connection.sendCommand(message.substring(1));
            } else {
                mc.player.connection.sendChat(message);
            }
            return null;
        });
        return ActionRunner.run(new OneShot(mc -> {}, mc -> Json.obj("status", "sent")), ONE_SHOT_TICKS);
    }
}
