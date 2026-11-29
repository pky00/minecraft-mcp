package mcmcp.game;

import java.util.HashMap;
import java.util.Iterator;
import java.util.Map;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.BlockPos;
import net.minecraft.world.effect.MobEffects;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.animal.AgeableWaterCreature;
import net.minecraft.world.entity.animal.fish.WaterAnimal;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.ClipContext;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;

/**
 * Notices mobs and other players appearing on screen: inside the camera's field of view, with
 * nothing solid in the way, not lost in deep water or darkness. Each one is logged when it comes
 * into view and when it leaves. Fish and squid are skipped: an ocean is full of them and they
 * drowned out everything else in the log. Hostile mobs are reported to the agent separately, by
 * {@link Threats}, whether they're on screen or not. Game thread only.
 */
public final class Sightings {
    /** Five checks a second is plenty for noticing things, and keeps raycasting cheap. */
    private static final int CHECK_EVERY_TICKS = 4;
    private static final double MAX_DISTANCE = 64;
    /** Out of view this long counts as gone, so briefly glancing away doesn't spam the log. */
    private static final int OUT_OF_VIEW_TICKS = 40;
    /** How far you can make out a mob in water: looking in from above, and from under the surface. */
    private static final double WATER_VIEW_FROM_ABOVE = 8;
    private static final double WATER_VIEW_UNDERWATER = 24;
    /** Light level at or below which a mob further than DARK_VIEW_DISTANCE is too dark to see. */
    private static final int DARK_LIGHT_LEVEL = 2;
    private static final double DARK_VIEW_DISTANCE = 8;

    private static final Map<Integer, Seen> inView = new HashMap<>();
    private static int ticks;

    private Sightings() {}

    private static final class Seen {
        final String type;
        int lastSeenTick;

        Seen(String type, int lastSeenTick) {
            this.type = type;
            this.lastSeenTick = lastSeenTick;
        }
    }

    /** Forgets everything, for a new world. */
    static void reset() {
        inView.clear();
    }

    /** Whether this entity has been on screen within the last couple of seconds. */
    static boolean recentlySeen(int entityId) {
        return inView.containsKey(entityId);
    }

    /** Called by {@link Ticker} once per game tick. */
    static void tick(Minecraft mc) {
        if (++ticks % CHECK_EVERY_TICKS != 0) {
            return;
        }
        LocalPlayer player = mc.player;
        ClientLevel level = mc.level;
        for (Entity entity : level.entitiesForRendering()) {
            boolean watched = (entity instanceof Mob && !isFishOrSquid(entity)) || (entity instanceof Player && entity != player);
            if (!watched || !entity.isAlive() || entity.distanceTo(player) > MAX_DISTANCE || !onScreen(mc, entity)) {
                continue;
            }
            Seen seen = inView.get(entity.getId());
            if (seen == null) {
                Map<String, Object> mob = Describe.entity(entity, player);
                EventLog.write(Json.obj("type", "mob_seen", "mob", mob));
                seen = new Seen((String) mob.get("type"), ticks);
                inView.put(entity.getId(), seen);
            }
            seen.lastSeenTick = ticks;
        }
        forgetOldSightings(level);
    }

    private static void forgetOldSightings(ClientLevel level) {
        Iterator<Map.Entry<Integer, Seen>> entries = inView.entrySet().iterator();
        while (entries.hasNext()) {
            Map.Entry<Integer, Seen> entry = entries.next();
            Entity entity = level.getEntity(entry.getKey());
            String why = null;
            if (entity == null || entity.isRemoved()) {
                why = "gone";
            } else if (!entity.isAlive()) {
                why = "died";
            } else if (ticks - entry.getValue().lastSeenTick > OUT_OF_VIEW_TICKS) {
                why = "out_of_view";
            }
            if (why != null) {
                EventLog.write(Json.obj("type", "mob_lost", "entity_id", entry.getKey(), "mob_type", entry.getValue().type, "reason", why));
                entries.remove();
            }
        }
    }

    /**
     * Inside the camera's view, and either the middle or the eyes can be seen without a solid
     * block in the way. The view check works from yaw and pitch offsets, so it's approximate near
     * the corners of the screen.
     */
    private static boolean onScreen(Minecraft mc, Entity entity) {
        LocalPlayer player = mc.player;
        int width = mc.getWindow().getWidth();
        int height = mc.getWindow().getHeight();
        if (width <= 0 || height <= 0) {
            return false;
        }
        Vec3 eye = player.getEyePosition();
        Vec3 middle = entity.getBoundingBox().getCenter();
        Vec3 toward = middle.subtract(eye);

        double halfHeightFov = mc.options.fov().get() / 2.0;
        double halfWidthFov = Math.toDegrees(Math.atan(Math.tan(Math.toRadians(halfHeightFov)) * width / height));
        double yawOff = Math.abs(Aim.wrapDegrees(Aim.yawTowards(toward.x, toward.z) - player.getYRot()));
        double pitchTo = -Math.toDegrees(Math.atan2(toward.y, Math.hypot(toward.x, toward.z)));
        double pitchOff = Math.abs(pitchTo - player.getXRot());
        if (yawOff > halfWidthFov || pitchOff > halfHeightFov) {
            return false;
        }
        return canSee(mc, entity);
    }

    /** Nothing solid in the way, and not hidden by deep water or darkness. Ignores which way you face. */
    static boolean canSee(Minecraft mc, Entity entity) {
        LocalPlayer player = mc.player;
        double distance = entity.distanceTo(player);
        if (entity.isInWater() && distance > (player.isUnderWater() ? WATER_VIEW_UNDERWATER : WATER_VIEW_FROM_ABOVE)) {
            return false;
        }
        boolean dark = mc.level.getMaxLocalRawBrightness(BlockPos.containing(entity.getEyePosition())) <= DARK_LIGHT_LEVEL;
        if (dark && distance > DARK_VIEW_DISTANCE && !player.hasEffect(MobEffects.NIGHT_VISION)) {
            return false;
        }
        Vec3 eye = player.getEyePosition();
        return clearLine(mc, eye, entity.getBoundingBox().getCenter()) || clearLine(mc, eye, entity.getEyePosition());
    }

    private static boolean isFishOrSquid(Entity entity) {
        return entity instanceof WaterAnimal || entity instanceof AgeableWaterCreature;
    }

    private static boolean clearLine(Minecraft mc, Vec3 from, Vec3 to) {
        ClipContext ray = new ClipContext(from, to, ClipContext.Block.VISUAL, ClipContext.Fluid.NONE, mc.player);
        return mc.level.clip(ray).getType() == HitResult.Type.MISS;
    }
}
