package mcmcp.game;

import java.util.OptionalLong;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.world.Difficulty;
import net.minecraft.world.level.GameType;
import net.minecraft.world.level.LevelSettings;
import net.minecraft.world.level.WorldDataConfiguration;
import net.minecraft.world.level.levelgen.WorldOptions;
import net.minecraft.world.level.levelgen.presets.WorldPresets;

/** Opens a world on request without clicking through menus, creating it first if needed. */
public final class Worlds {
    private Worlds() {}

    /** Opens or creates a world. The seed, mode and cheats only apply when creating. Game thread only. */
    public static void open(Minecraft mc, String name, OptionalLong seed, GameType mode, boolean cheats) {
        if (mc.getLevelSource().levelExists(name)) {
            mc.createWorldOpenFlows().openWorld(name, () -> mc.gui.setScreen(new TitleScreen()));
            return;
        }
        LevelSettings settings = new LevelSettings(
                name,
                mode,
                new LevelSettings.DifficultySettings(Difficulty.NORMAL, false, false),
                cheats,
                WorldDataConfiguration.DEFAULT);
        WorldOptions options = new WorldOptions(seed.orElseGet(WorldOptions::randomSeed), true, false);
        mc.createWorldOpenFlows().createFreshLevel(
                name, settings, options, WorldPresets::createNormalWorldDimensions, new TitleScreen());
    }
}
