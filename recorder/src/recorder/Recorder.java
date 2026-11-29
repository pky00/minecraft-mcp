package recorder;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.Locale;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.util.Mth;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.EntityHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;

/**
 * Writes one record per game tick while a brain is connected: what the player sees (the ray view),
 * a little game state, and what the controls did in that tick. With no brain connected it does
 * nothing at all, so the game runs as usual.
 *
 * A record is 68 bytes of fixed fields, then the ray view's cells. All little-endian:
 *
 *   0  "TICK"                       32 yaw, 36 pitch (degrees)
 *   4  the player's tick count      40 speed x, 44 y, 48 z (blocks a tick)
 *   8  who had the controls         52 health, 56 food
 *   9  flags                        60 how far the view turned sideways this tick (right is positive)
 *  10  hotbar slot                  64 how far it turned up or down (down is positive)
 *  11  what the crosshair is on: 0 nothing, 1 a block, 2 an entity
 *  12  that block's or entity's number
 *  14  the keys held, as bits in the order of {@link Controls#NAMES}
 *  16  distance to what the crosshair is on
 *  20  x, 24 y, 28 z
 *
 * Game thread only.
 */
final class Recorder {
    /** "TICK" read as a little-endian number. */
    private static final int TICK_MAGIC = 0x4B434954;
    private static final int FIXED_BYTES = 68;
    private static final int RECORD_BYTES = FIXED_BYTES + RayView.WIDTH * RayView.HEIGHT * RayView.CELL_BYTES;

    /** Nobody: the window is in the background, or a screen is open. */
    private static final int NOBODY = 0;
    private static final int YOU = 1;
    /** A key is down that no finger is on, and it wasn't the brain: another program is playing. */
    private static final int ANOTHER_PROGRAM = 2;
    private static final int BRAIN = 3;

    private static final int ON_GROUND = 1;
    private static final int IN_WATER = 2;
    /** Walked into something this tick. */
    private static final int BLOCKED = 4;
    private static final int SCREEN_OPEN = 8;
    private static final int WINDOW_FOCUSED = 16;

    private static final int CROSSHAIR_BLOCK = 1;
    private static final int CROSSHAIR_ENTITY = 2;

    /** Keys a person can leave switched on without holding them, with the game's toggle options. */
    private static final int TOGGLE_KEYS = 1 << 5 | 1 << 6;

    /** After this many records the recorder says, once, how long a record takes to make. */
    private static final int TIMED_RECORDS = 200;

    private static long headerSentTo;
    private static Object headerLevel;
    private static int timedRecords;
    private static long timedNanos;
    private static boolean havePose;
    private static float lastYaw;
    private static float lastPitch;

    private Recorder() {}

    /** Called by {@link Ticker} once per game tick. */
    static void tick(Minecraft mc) {
        boolean brainDrove = Pilot.takeDroveFlag();
        long connection = BrainLink.connectionId();
        if (connection == 0) {
            havePose = false;
            headerSentTo = 0;
            return;
        }
        if (connection != headerSentTo || mc.level != headerLevel) {
            BrainLink.sendHeader(RayView.header(mc, RECORD_BYTES));
            if (connection != headerSentTo) {
                timedRecords = 0;
                timedNanos = 0;
            }
            headerSentTo = connection;
            headerLevel = mc.level;
        }
        long started = System.nanoTime();

        LocalPlayer player = mc.player;
        float yaw = player.getYRot();
        float pitch = player.getXRot();
        float turnYaw = havePose ? Mth.wrapDegrees(yaw - lastYaw) : 0;
        float turnPitch = havePose ? pitch - lastPitch : 0;
        lastYaw = yaw;
        lastPitch = pitch;
        havePose = true;

        KeyMapping[] mappings = Controls.keys(mc.options);
        int keys = 0;
        int keysWithNoFinger = 0;
        for (int i = 0; i < mappings.length; i++) {
            if (mappings[i].isDown()) {
                keys |= 1 << i;
                if (!UserInput.physicallyDown(mc, mappings[i])) {
                    keysWithNoFinger |= 1 << i;
                }
            }
        }
        boolean screenOpen = mc.gui.screen() != null;
        boolean focused = mc.isWindowActive();
        int source = brainDrove ? BRAIN
                : (keysWithNoFinger & ~TOGGLE_KEYS) != 0 ? ANOTHER_PROGRAM
                : focused && !screenOpen ? YOU
                : NOBODY;
        int flags = (player.onGround() ? ON_GROUND : 0)
                | (player.isInWater() ? IN_WATER : 0)
                | (player.horizontalCollision ? BLOCKED : 0)
                | (screenOpen ? SCREEN_OPEN : 0)
                | (focused ? WINDOW_FOCUSED : 0);

        int crosshairKind = 0;
        int crosshairNumber = 0;
        float crosshairDistance = 0;
        HitResult hit = mc.hitResult;
        if (hit instanceof BlockHitResult block && block.getType() == HitResult.Type.BLOCK) {
            crosshairKind = CROSSHAIR_BLOCK;
            crosshairNumber = BuiltInRegistries.BLOCK.getId(mc.level.getBlockState(block.getBlockPos()).getBlock());
            crosshairDistance = (float) block.getLocation().distanceTo(player.getEyePosition());
        } else if (hit instanceof EntityHitResult entity) {
            crosshairKind = CROSSHAIR_ENTITY;
            crosshairNumber = RayView.entityNumber(entity.getEntity());
            crosshairDistance = (float) entity.getLocation().distanceTo(player.getEyePosition());
        }

        Vec3 position = player.position();
        Vec3 speed = player.getDeltaMovement();
        ByteBuffer out = ByteBuffer.allocate(RECORD_BYTES).order(ByteOrder.LITTLE_ENDIAN);
        out.putInt(TICK_MAGIC).putInt(player.tickCount)
                .put((byte) source).put((byte) flags)
                .put((byte) player.getInventory().getSelectedSlot()).put((byte) crosshairKind)
                .putShort((short) crosshairNumber).putShort((short) keys)
                .putFloat(crosshairDistance)
                .putFloat((float) position.x).putFloat((float) position.y).putFloat((float) position.z)
                .putFloat(yaw).putFloat(pitch)
                .putFloat((float) speed.x).putFloat((float) speed.y).putFloat((float) speed.z)
                .putFloat(player.getHealth()).putFloat(player.getFoodData().getFoodLevel())
                .putFloat(turnYaw).putFloat(turnPitch);
        RayView.write(mc, out);
        BrainLink.sendRecord(out.array());

        // Casting the rays is the only real work here, and it runs on the game's own thread.
        if (timedRecords < TIMED_RECORDS) {
            timedNanos += System.nanoTime() - started;
            if (++timedRecords == TIMED_RECORDS) {
                // println, not printf: the game only copies whole printed lines into its log.
                System.out.println(String.format(Locale.ROOT,
                        "[recorder] Reading the view takes %.2f ms a tick, out of the 50 a tick has.",
                        timedNanos / 1e6 / TIMED_RECORDS));
            }
        }
    }

    /** Called by {@link Ticker} when the player no longer exists, so the next world gets its own header. */
    static void noWorld() {
        havePose = false;
        headerLevel = null;
    }
}
