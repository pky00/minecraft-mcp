package mcmcp.agent;

import java.util.List;
import java.util.Map;
import mcmcp.game.EventLog;
import mcmcp.game.Events;
import mcmcp.game.Game;
import mcmcp.game.AgentActivity;
import mcmcp.game.Ticker;
import mcmcp.mcp.McpServer;
import mcmcp.steve.SteveLink;
import mcmcp.tools.Tools;

/**
 * Entry point when the official launcher starts the game with
 * -javaagent:D:\Projects\minecraft-mcp\build\minecraft-mcp.jar
 *
 * The JVM runs premain on the main thread just before Minecraft's own main, in the same process,
 * and puts this jar on the same classpath as the game. Nothing here may touch Minecraft's classes:
 * the game has to set them up itself first.
 */
public final class Agent {
    private static final int DEFAULT_PORT = 25599;

    private Agent() {}

    /** @param args optional port number, given as -javaagent:minecraft-mcp.jar=25600 */
    public static void premain(String args) {
        // An exception thrown from premain would stop the game from starting, so contain everything.
        try {
            int port = args == null || args.isBlank() ? DEFAULT_PORT : Integer.parseInt(args.trim());
            Game.markMainThread(Thread.currentThread());
            startInBackground(port);
        } catch (RuntimeException e) {
            System.err.println("[minecraft-mcp] Not started: " + e);
        }
    }

    /**
     * Starts the server from a daemon thread. Threads inherit daemon status from the thread that
     * creates them, so the HTTP server's dispatcher becomes a daemon too. Otherwise it would keep
     * the game process alive after you quit, since the game exits by returning from main.
     */
    private static void startInBackground(int port) {
        Thread starter = new Thread(() -> {
            try {
                McpServer.EventSource events = new McpServer.EventSource() {
                    @Override
                    public void addClient(String client) {
                        Events.addClient(client);
                    }

                    @Override
                    public List<Map<String, Object>> since(String client, boolean consume) {
                        return Events.since(client, consume);
                    }
                };
                McpServer.CallLog callLog = (tool, arguments, result, failed, millis) -> {
                    AgentActivity.noteCall();
                    EventLog.toolCall(tool, arguments, result, failed, millis);
                };
                new McpServer(port, Tools.all(), Tools.INSTRUCTIONS, events, callLog)
                        .route("/steve", SteveLink::handle)
                        .start();
                Ticker.start();
                System.out.println("[minecraft-mcp] MCP server on http://127.0.0.1:" + port + "/mcp");
            } catch (Exception e) {
                System.err.println("[minecraft-mcp] Could not start the MCP server on port " + port + ": " + e);
            }
        }, "mcmcp-start");
        starter.setDaemon(true);
        starter.start();
    }
}
