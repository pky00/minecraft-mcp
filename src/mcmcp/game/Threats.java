package mcmcp.game;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.monster.Enemy;

/**
 * Warns the agent about hostile mobs close by, whether or not they're on screen. A person hears a
 * zombie behind them; checking only what's in view meant the agent first learned of one when it
 * was already hitting. Each mob is reported once when it comes within range, and again only after
 * it has gone well away. Game thread only.
 */
public final class Threats {
    private static final int CHECK_EVERY_TICKS = 4;
    static final double WARN_DISTANCE = 16;
    private static final double FORGET_DISTANCE = 24;

    private static final Set<Integer> warned = new HashSet<>();
    private static int ticks;

    private Threats() {}

    /** Forgets everything, for a new world. */
    static void reset() {
        warned.clear();
    }

    /** Called by {@link Ticker} once per game tick. */
    static void tick(Minecraft mc) {
        if (++ticks % CHECK_EVERY_TICKS != 0) {
            return;
        }
        LocalPlayer player = mc.player;
        Set<Integer> stillNear = new HashSet<>();
        for (LivingEntity mob : hostilesWithin(mc, FORGET_DISTANCE)) {
            stillNear.add(mob.getId());
            if (mob.distanceTo(player) <= WARN_DISTANCE && warned.add(mob.getId())) {
                Events.report(Json.obj(
                        "type", "hostile_near",
                        "mob", Describe.entity(mob, player),
                        "on_screen", Sightings.recentlySeen(mob.getId())));
            }
        }
        warned.retainAll(stillNear);
    }

    /** Living hostile mobs within the radius, nearest first. */
    public static List<LivingEntity> hostilesWithin(Minecraft mc, double radius) {
        LocalPlayer player = mc.player;
        List<LivingEntity> found = new ArrayList<>();
        for (Entity entity : mc.level.entitiesForRendering()) {
            if (entity instanceof Enemy && entity instanceof LivingEntity living
                    && living.isAlive() && living.distanceTo(player) <= radius) {
                found.add(living);
            }
        }
        found.sort(Comparator.comparingDouble(mob -> mob.distanceTo(player)));
        return found;
    }
}
