package mcmcp.tools;

import java.util.ArrayList;
import java.util.List;
import mcmcp.mcp.Tool;

/** The full tool list the MCP server offers. */
public final class Tools {
    public static final String INSTRUCTIONS = """
            You are playing Minecraft as the user's own player, in a world they opened. Call status \
            first. If phase isn't in_world, ask the user to open a world, then call observe.
            The game runs in real time, so the world keeps moving while you think. To freeze it \
            between your calls instead, call set_turn_mode with enabled true. You can pause the game \
            with pause_game and resume it with close_screen.
            Reflexes handle what's too fast for you: they fight back, flee from creepers or when \
            health is low, eat when hungry, swim up for air and glance around while idle. They pause \
            your current action and resume it after. They stay on from your first call until the \
            user takes the keyboard or mouse, and come back with your next call. Turn them off with \
            set_reflexes if they get in your way. If something attacks you and the reflexes don't \
            take it on, your action ends early.
            Damage, death, reflexes, hostile mobs within 16 blocks and chat since your last call \
            appear as "events" in the next result. Read-only tools like observe show new events \
            without using them up, so your next action reports them again.
            Every action result has ok, true or false. When it's false, read status and note.
            mine, place and interact_block walk within reach on their own. walk_to only digs if you \
            pass dig true. Block and item ids don't need the minecraft: prefix. Your view is limited: \
            scan_blocks only reports exposed blocks unless you ask otherwise, and screenshot shows \
            what you actually see.
            steve hands the controls to STEVE-1, a model that plays from the screen like a person, \
            for short, loose jobs such as chopping a tree, digging or exploring. It isn't exact and \
            it can't craft, so use the other tools for anything specific, and check what it did \
            with observe or inventory afterwards.""";

    private Tools() {}

    public static List<Tool> all() {
        List<Tool> tools = new ArrayList<>();
        tools.addAll(WorldTools.all());
        tools.addAll(SenseTools.all());
        tools.addAll(ActionTools.all());
        tools.addAll(ContainerTools.all());
        return tools;
    }
}
