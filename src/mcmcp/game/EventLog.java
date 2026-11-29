package mcmcp.game;

import java.io.BufferedWriter;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.format.DateTimeFormatter;
import java.time.temporal.ChronoUnit;
import java.util.LinkedHashMap;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ServerData;
import net.minecraft.client.server.IntegratedServer;

/**
 * Writes everything that happens in a world to a file, one JSON object per line, so a session can
 * be read back afterwards. A session starts when you join a world and ends when you leave it,
 * whether or not an agent is connected. Each one gets its own folder under
 * .minecraft/logs/minecraft-mcp/, holding events.jsonl and any screenshots.
 *
 * Writing happens on a background thread, so the game never waits on the disk.
 */
public final class EventLog {
    private static final DateTimeFormatter FOLDER_TIME = DateTimeFormatter.ofPattern("yyyy-MM-dd_HH-mm-ss");
    private static final DateTimeFormatter SCREENSHOT_TIME = DateTimeFormatter.ofPattern("HH-mm-ss-SSS");

    private static final ExecutorService writer = Executors.newSingleThreadExecutor(task -> {
        Thread thread = new Thread(task, "mcmcp-log");
        thread.setDaemon(true);
        return thread;
    });

    private static volatile Session session;
    // Copied each tick so threads other than the game's can stamp their lines too.
    private static volatile Map<String, Object> lastPosition;
    private static volatile long lastGameTime;

    private EventLog() {}

    private static final class Session {
        final Object connection;
        final Path folder;
        String dimension;        // game thread only
        BufferedWriter out;      // writer thread only
        boolean failed;          // writer thread only

        Session(Object connection, Path folder) {
            this.connection = connection;
            this.folder = folder;
        }
    }

    /**
     * Called by {@link Ticker} every tick while in a world. Starts a new session when you join a
     * world. Changing dimension keeps the same connection to the server, so it stays one session.
     */
    static void tick(Minecraft mc) {
        Object connection = mc.getConnection();
        Session current = session;
        if (current == null || current.connection != connection) {
            endSession();
            startSession(mc, connection);
        }
        lastPosition = Describe.pos(mc.player.blockPosition());
        lastGameTime = mc.level.getLevelData().getGameTime();

        Session active = session;
        String dimension = mc.level.dimension().identifier().getPath();
        if (!dimension.equals(active.dimension)) {
            if (active.dimension != null) {
                write(Json.obj("type", "dimension_changed", "dimension", dimension));
            }
            active.dimension = dimension;
        }
    }

    /** Called by {@link Ticker} when there's no world, and when a new world replaces the old one. */
    static void endSession() {
        Session ending = session;
        if (ending == null) {
            return;
        }
        write(Json.obj("type", "world_left"));
        session = null;
        writer.execute(() -> close(ending));
    }

    /** Adds one line to the current session. Does nothing outside a world. Safe from any thread. */
    public static void write(Map<String, Object> event) {
        Session target = session;
        if (target == null) {
            return;
        }
        Map<String, Object> line = new LinkedHashMap<>();
        line.put("time", LocalDateTime.now().truncatedTo(ChronoUnit.MILLIS).toString());
        line.put("game_time", lastGameTime);
        line.put("position", lastPosition);
        line.putAll(event);
        String text = Json.write(line);
        writer.execute(() -> append(target, text));
    }

    /** Records one tool call from the agent. Handed to the MCP server, which knows nothing of the game. */
    public static void toolCall(String tool, Map<String, Object> arguments, Map<String, Object> result, boolean failed, long millis) {
        write(Json.obj(
                "type", "tool_call",
                "tool", tool,
                "arguments", arguments,
                "failed", failed,
                "ms", millis,
                "result", result));
    }

    /** Where to save the next screenshot: the session's folder, or the main log folder outside a world. */
    public static Path screenshotPath(Minecraft mc) throws IOException {
        Session current = session;
        Path folder = current != null ? current.folder : logRoot(mc);
        Files.createDirectories(folder);
        return folder.resolve("screenshot_" + LocalTime.now().format(SCREENSHOT_TIME) + ".png");
    }

    private static void startSession(Minecraft mc, Object connection) {
        String world = worldName(mc);
        String folderName = LocalDateTime.now().format(FOLDER_TIME) + "_" + world.replaceAll("[^A-Za-z0-9._-]", "_");
        session = new Session(connection, logRoot(mc).resolve(folderName));
        lastPosition = Describe.pos(mc.player.blockPosition());
        lastGameTime = mc.level.getLevelData().getGameTime();
        Sightings.reset();
        Threats.reset();
        write(Json.obj("type", "world_joined", "world", world, "player", mc.player.getName().getString()));
    }

    private static Path logRoot(Minecraft mc) {
        return mc.gameDirectory.toPath().resolve("logs").resolve("minecraft-mcp");
    }

    private static String worldName(Minecraft mc) {
        IntegratedServer server = mc.getSingleplayerServer();
        if (server != null) {
            return server.getWorldData().getLevelName();
        }
        ServerData remote = mc.getCurrentServer();
        return remote != null ? remote.name : "unknown";
    }

    /** Flushes every line, so the log survives the game crashing. */
    private static void append(Session target, String text) {
        if (target.failed) {
            return;
        }
        try {
            if (target.out == null) {
                Files.createDirectories(target.folder);
                target.out = Files.newBufferedWriter(target.folder.resolve("events.jsonl"), StandardCharsets.UTF_8,
                        StandardOpenOption.CREATE, StandardOpenOption.APPEND);
            }
            target.out.write(text);
            target.out.newLine();
            target.out.flush();
        } catch (IOException e) {
            target.failed = true;
            System.err.println("[minecraft-mcp] Event log stopped: " + e);
        }
    }

    private static void close(Session ended) {
        if (ended.out != null) {
            try {
                ended.out.close();
            } catch (IOException e) {
                System.err.println("[minecraft-mcp] Couldn't close the event log: " + e);
            }
        }
    }
}
