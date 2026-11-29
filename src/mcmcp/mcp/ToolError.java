package mcmcp.mcp;

/** A problem the agent can act on. It reaches the agent as a tool error, not a protocol error. */
public final class ToolError extends RuntimeException {
    public ToolError(String message) {
        super(message);
    }
}
