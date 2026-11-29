package mcmcp.mcp;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

/** One MCP tool: its name, description, argument schema and the code that runs it. */
public final class Tool {
    public interface Handler {
        /** Returns a map, sent to the agent as JSON text, or an {@link Image}. */
        Object call(Args args) throws Exception;
    }

    /** A tool result that includes a picture. */
    public record Image(byte[] png, Map<String, Object> details) {}

    private final String name;
    private final String description;
    private final Map<String, Object> properties = new LinkedHashMap<>();
    private final List<String> required = new ArrayList<>();
    private Handler handler;
    private boolean readOnly;

    private Tool(String name, String description) {
        this.name = name;
        this.description = description;
    }

    public static Tool named(String name, String description) {
        return new Tool(name, description);
    }

    public Tool intArg(String arg, String help) {
        return arg(arg, "integer", help, true);
    }

    public Tool optInt(String arg, String help) {
        return arg(arg, "integer", help, false);
    }

    public Tool optNum(String arg, String help) {
        return arg(arg, "number", help, false);
    }

    public Tool strArg(String arg, String help) {
        return arg(arg, "string", help, true);
    }

    public Tool optStr(String arg, String help) {
        return arg(arg, "string", help, false);
    }

    public Tool boolArg(String arg, String help) {
        return arg(arg, "boolean", help, true);
    }

    public Tool optBool(String arg, String help) {
        return arg(arg, "boolean", help, false);
    }

    public Tool strListArg(String arg, String help) {
        properties.put(arg, Json.obj("type", "array", "items", Json.obj("type", "string"), "description", help));
        required.add(arg);
        return this;
    }

    public Tool optStrList(String arg, String help) {
        properties.put(arg, Json.obj("type", "array", "items", Json.obj("type", "string"), "description", help));
        return this;
    }

    private Tool arg(String arg, String type, String help, boolean isRequired) {
        properties.put(arg, Json.obj("type", type, "description", help));
        if (isRequired) {
            required.add(arg);
        }
        return this;
    }

    /**
     * Marks a tool that only looks and changes nothing. It's advertised as such, and it shows new
     * events without using them up, so the next action's result still reports them.
     */
    public Tool readOnly() {
        readOnly = true;
        return this;
    }

    public boolean isReadOnly() {
        return readOnly;
    }

    public Tool run(Handler handler) {
        this.handler = handler;
        return this;
    }

    public String name() {
        return name;
    }

    public Handler handler() {
        return handler;
    }

    /** The tool as it appears in a tools/list response. */
    Map<String, Object> describe() {
        return Json.obj(
                "name", name,
                "description", description,
                "inputSchema", Json.obj("type", "object", "properties", properties, "required", required),
                "annotations", readOnly ? Json.obj("readOnlyHint", true) : null);
    }

    /** Typed access to a call's arguments. A missing required one becomes a ToolError. */
    public static final class Args {
        private final Map<String, Object> values;

        Args(Map<String, Object> values) {
            this.values = values;
        }

        public boolean has(String name) {
            return values.get(name) != null;
        }

        public int i(String name) {
            return ((Number) require(name)).intValue();
        }

        public int i(String name, int fallback) {
            return has(name) ? i(name) : fallback;
        }

        public double d(String name) {
            return ((Number) require(name)).doubleValue();
        }

        public long l(String name) {
            return ((Number) require(name)).longValue();
        }

        public String s(String name) {
            return (String) require(name);
        }

        public String s(String name, String fallback) {
            return has(name) ? s(name) : fallback;
        }

        public boolean b(String name) {
            return (Boolean) require(name);
        }

        public boolean b(String name, boolean fallback) {
            return has(name) ? b(name) : fallback;
        }

        public List<String> strings(String name) {
            return Json.asList(require(name)).stream().map(Object::toString).toList();
        }

        private Object require(String name) {
            Object value = values.get(name);
            if (value == null) {
                throw new ToolError("Missing argument: " + name);
            }
            return value;
        }
    }
}
