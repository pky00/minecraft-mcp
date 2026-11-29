package mcmcp.game;

import net.minecraft.client.Minecraft;
import net.minecraft.client.server.IntegratedServer;

/**
 * How fast the world runs, in ticks a second: 20 normally. Changing it uses the same system as the
 * /tick rate command, which slows or speeds up everything together, the player included. That's
 * only possible in a singleplayer world, where the game runs its own server.
 */
public final class TickRate {
    private TickRate() {}

    public static boolean canSet(Minecraft mc) {
        return mc.getSingleplayerServer() != null;
    }

    public static float get(Minecraft mc) {
        IntegratedServer server = mc.getSingleplayerServer();
        return server != null ? server.tickRateManager().tickrate() : mc.level.tickRateManager().tickrate();
    }

    /** Does nothing when {@link #canSet} is false. The game picks the new rate up within a tick or two. */
    public static void set(Minecraft mc, float ticksPerSecond) {
        IntegratedServer server = mc.getSingleplayerServer();
        if (server != null) {
            server.execute(() -> server.tickRateManager().setTickRate(ticksPerSecond));
        }
    }
}
