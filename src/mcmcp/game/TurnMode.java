package mcmcp.game;

import net.minecraft.client.Minecraft;
import net.minecraft.client.server.IntegratedServer;
import net.minecraft.server.ServerTickRateManager;

/**
 * Optional turn-based play, off by default so the game runs in real time. When on, the world
 * stays frozen unless an action is running, using the same system as the /tick freeze command,
 * so the agent can think without mobs getting free hits.
 *
 * The freeze doesn't stop the player: fall damage, drowning and hunger still advance between calls.
 */
public final class TurnMode {
    private static volatile boolean enabled = false;

    private TurnMode() {}

    public static boolean enabled() {
        return enabled;
    }

    public static void setEnabled(boolean value) {
        enabled = value;
    }

    /** Brings the freeze in line with what it should be. Safe to call repeatedly, on the game thread. */
    static void apply(Minecraft mc) {
        IntegratedServer server = mc.getSingleplayerServer();
        if (server == null || mc.level == null) {
            return;
        }
        boolean shouldFreeze = enabled && !ActionRunner.busy();
        ServerTickRateManager rates = server.tickRateManager();
        if (rates.isFrozen() != shouldFreeze) {
            server.execute(() -> rates.setFrozen(shouldFreeze));
        }
    }

    public static boolean frozen(Minecraft mc) {
        IntegratedServer server = mc.getSingleplayerServer();
        return server != null && server.tickRateManager().isFrozen();
    }
}
