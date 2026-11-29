package mcmcp.game;

import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.world.phys.Vec3;

/**
 * Turns the player gradually, the way a hand moves a mouse, instead of snapping. Actions set
 * where to look, and {@link #frame} moves the view part of the way there on every frame: fast
 * at first, slowing as it arrives. Game thread only.
 */
public final class Aim {
    /** How quickly the view closes the gap. Lower is snappier. */
    private static final double EASING_SECONDS = 0.08;
    private static final double MAX_DEGREES_PER_SECOND = 420;
    /** Keeps the last few degrees from crawling. */
    private static final double MIN_DEGREES_PER_SECOND = 25;
    /** Frames further apart than this count as a pause, not a long turn. */
    private static final double MAX_FRAME_SECONDS = 0.1;
    private static final float SETTLED_DEGREES = 1.5f;

    private static boolean active;
    private static float targetYaw;
    private static float targetPitch;
    private static long lastFrameNanos;

    private Aim() {}

    /** Starts turning toward a point. Call every tick when the point or the player moves. */
    public static void at(LocalPlayer player, Vec3 point) {
        Vec3 eye = player.getEyePosition();
        double dx = point.x - eye.x;
        double dy = point.y - eye.y;
        double dz = point.z - eye.z;
        face(yawTowards(dx, dz), (float) -Math.toDegrees(Math.atan2(dy, Math.hypot(dx, dz))));
    }

    /** Starts turning toward a direction. Pitch is clamped to straight up or down. */
    public static void face(float yaw, float pitch) {
        active = true;
        targetYaw = yaw;
        targetPitch = Math.clamp(pitch, -90f, 90f);
    }

    /** Stops steering the view, leaving it where it is. */
    public static void release() {
        active = false;
    }

    /** True once the view has reached the requested direction. */
    public static boolean settled(LocalPlayer player) {
        return active
                && Math.abs(yawError(player)) <= SETTLED_DEGREES
                && Math.abs(targetPitch - player.getXRot()) <= SETTLED_DEGREES;
    }

    /** Degrees left to turn horizontally, from -180 to 180. */
    public static float yawError(LocalPlayer player) {
        return wrapDegrees(targetYaw - player.getYRot());
    }

    public static float yawTowards(double dx, double dz) {
        return (float) (Math.toDegrees(Math.atan2(dz, dx)) - 90.0);
    }

    /**
     * Called by {@link Ticker} on every pulse, which is about once per frame. Turning per frame
     * rather than per tick keeps the motion smooth on screen.
     */
    static void frame(Minecraft mc) {
        long now = System.nanoTime();
        double seconds = lastFrameNanos == 0 ? 0 : (now - lastFrameNanos) / 1e9;
        lastFrameNanos = now;
        LocalPlayer player = mc.player;
        if (!active || player == null || mc.isPaused() || seconds <= 0 || seconds > MAX_FRAME_SECONDS) {
            return;
        }
        player.setYRot(player.getYRot() + step(yawError(player), seconds));
        player.setXRot(player.getXRot() + step(targetPitch - player.getXRot(), seconds));
    }

    private static float step(float remaining, double seconds) {
        double eased = Math.abs(remaining) * (1 - Math.exp(-seconds / EASING_SECONDS));
        double fastest = MAX_DEGREES_PER_SECOND * seconds;
        double slowest = Math.min(Math.abs(remaining), MIN_DEGREES_PER_SECOND * seconds);
        return (float) Math.copySign(Math.clamp(eased, slowest, fastest), remaining);
    }

    static float wrapDegrees(float degrees) {
        float wrapped = degrees % 360f;
        if (wrapped >= 180f) {
            wrapped -= 360f;
        } else if (wrapped < -180f) {
            wrapped += 360f;
        }
        return wrapped;
    }
}
