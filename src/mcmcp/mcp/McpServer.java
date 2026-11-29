package mcmcp.mcp;

import com.sun.net.httpserver.HttpExchange;
import com.sun.net.httpserver.HttpServer;
import java.io.IOException;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Base64;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.Executors;

/**
 * An MCP server over HTTP on localhost, built on the JDK's own HttpServer. Each POST holds one
 * JSON-RPC message and gets a plain JSON reply. It doesn't stream, which the MCP HTTP transport
 * allows and which a tools-only server doesn't need. Each client gets a session id when it
 * connects, only so that it gets its own copy of the game's events.
 *
 * HTTP rather than stdio because Minecraft writes its log to stdout, which would corrupt a stdio stream.
 * This class knows nothing about Minecraft.
 */
public final class McpServer {
    /** Newest first. Unknown client versions get the newest, and the client decides whether to continue. */
    private static final List<String> PROTOCOL_VERSIONS = List.of("2025-11-25", "2025-06-18", "2025-03-26");
    private static final String SESSION_HEADER = "Mcp-Session-Id";
    /** Requests without a session id, like a quick script's, share this one. */
    private static final String NO_SESSION = "";

    private final int port;
    private final Map<String, Tool> tools = new LinkedHashMap<>();
    private final String instructions;
    private final EventSource events;
    private final CallLog callLog;
    private final Map<String, Route> routes = new LinkedHashMap<>();
    private HttpServer http;

    /** An extra POST endpoint beside /mcp, on the same port and behind the same origin check. */
    public interface Route {
        Response handle(byte[] body) throws Exception;
    }

    /** A raw reply from a {@link Route}. */
    public record Response(int status, Map<String, String> headers, byte[] body) {
        public static Response json(int status, Map<String, Object> value) {
            return new Response(status, Map.of("Content-Type", "application/json"),
                    Json.write(value).getBytes(StandardCharsets.UTF_8));
        }
    }

    /** Where the events attached to tool results come from. */
    public interface EventSource {
        /** A client connected and was given this session id. */
        void addClient(String client);

        /** New events for this client. consume is false for read-only tools. */
        List<Map<String, Object>> since(String client, boolean consume);
    }

    private record Reply(String json, String newSession) {}

    /** Hears about every tool call once it's finished, for logging. */
    public interface CallLog {
        void record(String tool, Map<String, Object> arguments, Map<String, Object> result, boolean failed, long millis);
    }

    /**
     * @param events asked after every tool call; whatever it returns is attached to the result
     * @param callLog told about every tool call and its result
     */
    public McpServer(int port, List<Tool> tools, String instructions, EventSource events, CallLog callLog) {
        this.port = port;
        tools.forEach(tool -> this.tools.put(tool.name(), tool));
        this.instructions = instructions;
        this.events = events;
        this.callLog = callLog;
    }

    /** Adds an endpoint. Call before {@link #start}. */
    public McpServer route(String path, Route route) {
        routes.put(path, route);
        return this;
    }

    public void start() throws IOException {
        http = HttpServer.create(new InetSocketAddress(InetAddress.getLoopbackAddress(), port), 0);
        http.createContext("/mcp", this::handle);
        routes.forEach((path, route) -> http.createContext(path, exchange -> handleRoute(exchange, route)));
        // Tool calls can block for a minute while an action runs, so each gets its own thread.
        http.setExecutor(Executors.newCachedThreadPool(task -> {
            Thread thread = new Thread(task, "mcmcp-http");
            thread.setDaemon(true);
            return thread;
        }));
        http.start();
    }

    private void handle(HttpExchange exchange) throws IOException {
        try (exchange) {
            if (!originAllowed(exchange)) {
                reply(exchange, 403, "");
            } else if (!exchange.getRequestMethod().equals("POST")) {
                exchange.getResponseHeaders().set("Allow", "POST");
                reply(exchange, 405, "");
            } else {
                String body = new String(exchange.getRequestBody().readAllBytes(), StandardCharsets.UTF_8);
                String session = exchange.getRequestHeaders().getFirst(SESSION_HEADER);
                Reply response = respond(body, session == null ? NO_SESSION : session);
                if (response.json() == null) {
                    reply(exchange, 202, "");
                } else {
                    if (response.newSession() != null) {
                        exchange.getResponseHeaders().set(SESSION_HEADER, response.newSession());
                    }
                    exchange.getResponseHeaders().set("Content-Type", "application/json");
                    reply(exchange, 200, response.json());
                }
            }
        }
    }

    private static void handleRoute(HttpExchange exchange, Route route) throws IOException {
        try (exchange) {
            if (!originAllowed(exchange)) {
                reply(exchange, 403, "");
                return;
            }
            if (!exchange.getRequestMethod().equals("POST")) {
                exchange.getResponseHeaders().set("Allow", "POST");
                reply(exchange, 405, "");
                return;
            }
            Response response;
            try {
                response = route.handle(exchange.getRequestBody().readAllBytes());
            } catch (Exception e) {
                response = Response.json(500, Json.obj("error", e.getClass().getSimpleName() + ": " + e.getMessage()));
            }
            response.headers().forEach(exchange.getResponseHeaders()::set);
            byte[] body = response.body();
            exchange.sendResponseHeaders(response.status(), body.length == 0 ? -1 : body.length);
            if (body.length > 0) {
                exchange.getResponseBody().write(body);
            }
        }
    }

    /** Stops a web page in your browser from calling this server, as the MCP spec requires. */
    private static boolean originAllowed(HttpExchange exchange) {
        String origin = exchange.getRequestHeaders().getFirst("Origin");
        if (origin == null) {
            return true;
        }
        try {
            String host = URI.create(origin).getHost();
            return "localhost".equals(host) || "127.0.0.1".equals(host);
        } catch (IllegalArgumentException e) {
            return false;
        }
    }

    private static void reply(HttpExchange exchange, int status, String body) throws IOException {
        byte[] bytes = body.getBytes(StandardCharsets.UTF_8);
        exchange.sendResponseHeaders(status, bytes.length == 0 ? -1 : bytes.length);
        if (bytes.length > 0) {
            exchange.getResponseBody().write(bytes);
        }
    }

    /** The JSON reply, which is null for a notification since those get no reply. */
    private Reply respond(String body, String session) {
        Map<String, Object> request;
        try {
            request = Json.asObj(Json.parse(body));
        } catch (RuntimeException e) {
            return new Reply(Json.write(errorResponse(null, -32700, "Parse error: " + e.getMessage())), null);
        }
        Object id = request.get("id");
        String method = (String) request.get("method");
        if (id == null) {
            return new Reply(null, null);
        }
        if (method == null) {
            return new Reply(Json.write(errorResponse(id, -32600, "Invalid request: no method")), null);
        }
        Map<String, Object> params = request.get("params") == null ? Map.of() : Json.asObj(request.get("params"));
        if (method.equals("initialize")) {
            String newSession = UUID.randomUUID().toString();
            events.addClient(newSession);
            return new Reply(Json.write(resultResponse(id, initialize(params))), newSession);
        }
        return new Reply(Json.write(switch (method) {
            case "ping" -> resultResponse(id, Map.of());
            case "tools/list" -> resultResponse(id, Json.obj("tools", tools.values().stream().map(Tool::describe).toList()));
            case "tools/call" -> callTool(id, params, session);
            default -> errorResponse(id, -32601, "Method not found: " + method);
        }), null);
    }

    private Map<String, Object> initialize(Map<String, Object> params) {
        String requested = (String) params.get("protocolVersion");
        return Json.obj(
                "protocolVersion", PROTOCOL_VERSIONS.contains(requested) ? requested : PROTOCOL_VERSIONS.getFirst(),
                "capabilities", Json.obj("tools", Map.of()),
                "serverInfo", Json.obj("name", "minecraft-mcp", "version", "1.0.0"),
                "instructions", instructions);
    }

    private Map<String, Object> callTool(Object id, Map<String, Object> params, String session) {
        Tool tool = tools.get((String) params.get("name"));
        if (tool == null) {
            return errorResponse(id, -32602, "Unknown tool: " + params.get("name"));
        }
        Map<String, Object> arguments = params.get("arguments") == null ? Map.of() : Json.asObj(params.get("arguments"));
        Object output;
        boolean failed = false;
        long started = System.nanoTime();
        try {
            output = tool.handler().call(new Tool.Args(arguments));
        } catch (ToolError e) {
            output = Json.obj("error", e.getMessage());
            failed = true;
        } catch (Exception e) {
            output = Json.obj("error", e.getClass().getSimpleName() + ": " + e.getMessage());
            failed = true;
        }
        long millis = (System.nanoTime() - started) / 1_000_000;
        Map<String, Object> details = output instanceof Tool.Image image ? image.details() : Json.asObj(output);
        callLog.record(tool.name(), arguments, details, failed, millis);
        List<Map<String, Object>> pending = events.since(session, !tool.isReadOnly());
        return resultResponse(id, Json.obj("content", content(output, pending), "isError", failed));
    }

    private static List<Map<String, Object>> content(Object output, List<Map<String, Object>> pending) {
        List<Map<String, Object>> content = new ArrayList<>();
        if (output instanceof Tool.Image image) {
            content.add(Json.obj(
                    "type", "image",
                    "data", Base64.getEncoder().encodeToString(image.png()),
                    "mimeType", "image/png"));
            output = image.details();
        }
        content.add(Json.obj("type", "text", "text", Json.write(withEvents(Json.asObj(output), pending))));
        return content;
    }

    private static Map<String, Object> withEvents(Map<String, Object> result, List<Map<String, Object>> pending) {
        if (pending.isEmpty()) {
            return result;
        }
        Map<String, Object> merged = new LinkedHashMap<>(result);
        merged.put("events", pending);
        return merged;
    }

    private static Map<String, Object> resultResponse(Object id, Map<String, ?> result) {
        return Json.obj("jsonrpc", "2.0", "id", id, "result", result);
    }

    /** Written out by hand because a parse error must send "id": null, and Json.obj drops nulls. */
    private static Map<String, Object> errorResponse(Object id, int code, String message) {
        Map<String, Object> response = new LinkedHashMap<>();
        response.put("jsonrpc", "2.0");
        response.put("id", id);
        response.put("error", Json.obj("code", code, "message", message));
        return response;
    }
}
