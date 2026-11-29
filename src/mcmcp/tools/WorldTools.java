package mcmcp.tools;

import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.OptionalLong;
import mcmcp.game.Describe;
import mcmcp.game.Game;
import mcmcp.game.Reflexes;
import mcmcp.game.TurnMode;
import mcmcp.game.Worlds;
import mcmcp.mcp.Json;
import mcmcp.mcp.Tool;
import mcmcp.mcp.ToolError;
import net.minecraft.client.Minecraft;
import net.minecraft.world.level.GameType;

/** Tools about the game itself rather than the player. */
final class WorldTools {
    private WorldTools() {}

    static List<Tool> all() {
        return List.of(
                Tool.named("status", "Reports whether the game is ready. Works at any time, even during startup.")
                        .readOnly()
                        .run(args -> status()),

                Tool.named("open_world", "Opens one of the user's worlds by folder name, or creates a new one if no world "
                                + "has that name. The user normally opens worlds themselves, so only use this when asked. "
                                + "Poll status afterwards.")
                        .strArg("name", "World folder name")
                        .optInt("seed", "Seed for a new world. Random if left out.")
                        .optStr("game_mode", "For a new world: survival (default), creative, adventure or spectator")
                        .optBool("cheats", "For a new world: allow commands. Default false.")
                        .run(WorldTools::openWorld),

                Tool.named("pause_game", "Opens the pause menu, which pauses a singleplayer world. "
                                + "Actions can't run while paused. Call close_screen to resume.")
                        .run(args -> Game.inWorld(mc -> {
                            mc.pauseGame(false);
                            return Json.obj("status", "paused", "screen", Describe.screenName(mc.gui.screen()));
                        })),

                Tool.named("set_turn_mode", "Turns the freeze between tool calls on or off. Off by default, so the game "
                                + "runs in real time. When on, the world only runs while an action tool does, "
                                + "but your own player still ticks, so hunger, drowning and burning continue.")
                        .boolArg("enabled", "true to freeze between calls, false for real time")
                        .run(args -> {
                            TurnMode.setEnabled(args.b("enabled"));
                            return Json.obj("turn_mode", TurnMode.enabled());
                        }),

                Tool.named("set_reflexes", "Turns reflexes on or off; call with no arguments to see which are on. Reflexes "
                                + "react faster than you can between calls. They pause your current action, deal with the "
                                + "situation, then resume it, and report what they did as a reflex event. All are on by default.")
                        .optBool("fight", "Hit back at whatever attacks you, and at hostile mobs within 3 blocks.")
                        .optBool("flee", "Run from creepers, from mobs too strong to fight, and from fights when health is low.")
                        .optBool("eat", "Eat the best safe food when hungry and nothing hostile is near.")
                        .optBool("swim", "Swim up when running out of air.")
                        .optBool("look_around", "Glance around now and then while idle, then look back.")
                        .run(args -> Game.call(mc -> {
                            for (String name : Reflexes.NAMES) {
                                if (args.has(name)) {
                                    Reflexes.set(mc, name, args.b(name));
                                }
                            }
                            return Json.obj("reflexes", Reflexes.states());
                        })));
    }

    /** Reads simple fields off-thread on purpose, because this must answer while the game thread is busy loading. */
    private static Map<String, Object> status() {
        Minecraft mc = Game.clientOrNull();
        if (mc == null) {
            return Json.obj("phase", "starting");
        }
        if (!mc.isGameLoadFinished()) {
            return Json.obj("phase", "loading");
        }
        if (mc.player == null || mc.level == null) {
            return Json.obj("phase", "menu", "screen", Describe.screenName(mc.gui.screen()));
        }
        return Json.obj("phase", "in_world", "turn_mode", TurnMode.enabled(), "screen", Describe.screenName(mc.gui.screen()));
    }

    private static Map<String, Object> openWorld(Tool.Args args) {
        String name = args.s("name");
        OptionalLong seed = args.has("seed") ? OptionalLong.of(args.l("seed")) : OptionalLong.empty();
        GameType mode = parseGameType(args.s("game_mode", "survival"));
        boolean cheats = args.b("cheats", false);
        Minecraft mc = Game.client();
        if (mc.level != null) {
            throw new ToolError("A world is already open.");
        }
        // Don't wait: creating a world takes longer than a tool call should block.
        mc.execute(() -> Worlds.open(mc, name, seed, mode, cheats));
        return Json.obj("status", "opening", "world", name, "note", "Poll status until phase is in_world.");
    }

    private static GameType parseGameType(String name) {
        try {
            return GameType.valueOf(name.toUpperCase(Locale.ROOT));
        } catch (IllegalArgumentException e) {
            throw new ToolError("Unknown game mode: " + name);
        }
    }
}
