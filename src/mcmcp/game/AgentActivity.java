package mcmcp.game;

/**
 * When the agent last made a tool call. Reflexes only act while an agent is playing, so they never
 * take over while you play yourself. Kept apart from {@link Reflexes} because the MCP server
 * touches it from the start, even before the game has set up its own classes.
 */
public final class AgentActivity {
    private static volatile long lastCallNanos;

    private AgentActivity() {}

    public static void noteCall() {
        lastCallNanos = System.nanoTime();
    }

    /** Whether the agent has made a call, and its last one came after this moment (a nanoTime). */
    static boolean calledSince(long nanos) {
        long last = lastCallNanos;
        return last != 0 && last - nanos > 0;
    }

    /** Whether there was a call within this many nanoseconds. */
    static boolean within(long nanos) {
        long last = lastCallNanos;
        return last != 0 && System.nanoTime() - last < nanos;
    }
}
