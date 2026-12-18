package recorder;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.Locale;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.network.chat.Component;
import net.minecraft.util.Mth;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.EntityHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;

/**
 * Writes one record per game tick: what the player sees (the ray view), a little game state, and
 * what the controls did in that tick. A record goes to the brain, if one is connected, and to a
 * file, if the world that is open is one that is recorded by its name (see {@link Tape}). With
 * neither it does nothing at all, so the game runs as usual.
 *
 * Only what has to be read on the game's thread is read there: the body, the controls, and where
 * the eye and the mobs are. Casting the rays and sending the record are left to {@link RayThread},
 * so they don't hold up the picture.
 *
 * A record is 68 bytes of fixed fields, then the ray view's cells, then what is in the menu or the
 * inventory (see {@link Menus#BYTES}). All little-endian:
 *
 *   0  "TICK"                       32 yaw, 36 pitch (degrees)
 *   4  the player's tick count      40 speed x, 44 y, 48 z (blocks a tick)
 *   8  who had the controls         52 health, 56 food
 *   9  flags                        60 how far the mouse moved sideways this tick (right is positive)
 *  10  hotbar slot                  64 how far it moved up or down (down is positive)
 *  11  what the crosshair is on: 0 nothing, 1 a block, 2 an entity
 *  12  that block's or entity's number
 *  14  the keys held, as bits in the order of {@link Controls#NAMES}
 *  16  distance to what the crosshair is on
 *  20  x, 24 y, 28 z
 *
 * The mouse's movement is in degrees of turning the view. In a menu, where the view stands still and
 * the pointer moves, it is what the same movement would have turned (see {@link Menus}). The buttons
 * likewise: attack and use are the left and right button in a menu too, and sneak is shift.
 *
 * Game thread only, but for {@link Cost}.
 */
final class Recorder {
    /** "TICK" read as a little-endian number. */
    private static final int TICK_MAGIC = 0x4B434954;
    private static final int FIXED_BYTES = 68;
    private static final int RECORD_BYTES = FIXED_BYTES + RayView.WIDTH * RayView.HEIGHT * RayView.CELL_BYTES + Menus.BYTES;

    /** Nobody: the window is in the background, or a screen is open that isn't a menu of slots. */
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

    /** After this many records the recorder says how long a record takes to make, and again when a file is finished. */
    private static final int TIMED_RECORDS = 200;

    private static long headerSentTo;
    private static Object headerLevel;
    /** The singleplayer world last looked at for recording to a file, and the level its file last got a header for. */
    private static Object tapeWorld;
    private static Object tapeLevel;
    /** The file being recorded to, or null. */
    private static Tape tape;
    /** Ticks with no record because the rays were too far behind, for the file being recorded to. */
    private static int leftOut;
    private static boolean havePose;
    private static float lastYaw;
    private static float lastPitch;
    /** The menu that was open in the last record, and where the pointer was in it. */
    private static Object lastMenu;
    private static double lastPointerX;
    private static double lastPointerY;

    private Recorder() {}

    /** Called by {@link Ticker} once per game tick. */
    static void tick(Minecraft mc) {
        long started = System.nanoTime();
        boolean brainDrove = Pilot.takeDroveFlag();
        long connection = BrainLink.connectionId();
        boolean taping = followTape(mc);
        if (connection == 0) {
            headerSentTo = 0;
            if (!taping) {
                havePose = false;
                return;
            }
        }
        byte[] header = null;
        if (connection != 0 && (connection != headerSentTo || mc.level != headerLevel)) {
            byte[] made = RayView.header(mc.player.blockInteractionRange(), RECORD_BYTES);
            header = made;
            RayThread.inTurn(() -> BrainLink.sendHeader(connection, made));
            if (connection != headerSentTo) {
                RayThread.inTurn(Cost::startOver);
            }
            headerSentTo = connection;
            headerLevel = mc.level;
        }
        Tape to = taping ? tape : null;
        if (taping && mc.level != tapeLevel) {
            byte[] made = header != null ? header : RayView.header(mc.player.blockInteractionRange(), RECORD_BYTES);
            RayThread.inTurn(() -> to.header(made));
            tapeLevel = mc.level;
        }

        LocalPlayer player = mc.player;
        float yaw = player.getYRot();
        float pitch = player.getXRot();
        float turnYaw = havePose ? Mth.wrapDegrees(yaw - lastYaw) : 0;
        float turnPitch = havePose ? pitch - lastPitch : 0;
        lastYaw = yaw;
        lastPitch = pitch;
        havePose = true;

        AbstractContainerScreen<?> menu = Menus.open(mc);
        if (menu != null) {
            double x = Menus.pointerX(mc, menu);
            double y = Menus.pointerY(mc, menu);
            boolean same = menu == lastMenu;
            turnYaw = same ? (float) ((x - lastPointerX) / Menus.PIXELS_PER_DEGREE) : 0;
            turnPitch = same ? (float) ((y - lastPointerY) / Menus.PIXELS_PER_DEGREE) : 0;
            lastPointerX = x;
            lastPointerY = y;
        }
        lastMenu = menu;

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
        int taps = Taps.take(mc);
        int hotbarKey = Taps.takeHotbarKey();
        if (brainDrove) {
            // No finger pressed these. What the brain pressed is known for certain.
            taps = taps & 1 << Controls.INVENTORY_BIT | (menu != null ? Pilot.keysInMenu() : Pilot.tapped());
            hotbarKey = menu != null ? Pilot.hotbarKeyInMenu() : 0;
        }
        keys |= taps;
        boolean screenOpen = mc.gui.screen() != null;
        boolean focused = mc.isWindowActive();
        int source = brainDrove ? BRAIN
                : (keysWithNoFinger & ~TOGGLE_KEYS) != 0 ? ANOTHER_PROGRAM
                : focused && (!screenOpen || menu != null) ? YOU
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
        // The menu comes after the cells, and is written now: its slots aren't safe to read from another thread.
        ByteBuffer menuPart = out.duplicate().order(ByteOrder.LITTLE_ENDIAN);
        menuPart.position(RECORD_BYTES - Menus.BYTES);
        Menus.write(mc, hotbarKey, menuPart);
        RayView.Scene scene = RayView.look(mc);
        long onGameThread = System.nanoTime() - started;
        boolean taken = RayThread.record(() -> {
            long began = System.nanoTime();
            RayView.write(scene, out);
            BrainLink.sendRecord(connection, out.array());
            if (to != null) {
                to.record(out.array());
            }
            Cost.add(onGameThread, System.nanoTime() - began);
        });
        if (!taken) {
            leftOut++;
        }
    }

    /** How long records take to make, on the game's thread and on the rays' own. Kept on {@link RayThread} only. */
    private static final class Cost {
        private static int records;
        private static long gameNanos;
        private static long gameWorst;
        private static long rayNanos;
        private static long rayWorst;

        static void startOver() {
            records = 0;
            gameNanos = gameWorst = rayNanos = rayWorst = 0;
        }

        static void add(long onGameThread, long onRayThread) {
            records++;
            gameNanos += onGameThread;
            gameWorst = Math.max(gameWorst, onGameThread);
            rayNanos += onRayThread;
            rayWorst = Math.max(rayWorst, onRayThread);
            if (records == TIMED_RECORDS) {
                say("The first " + records + " records");
            }
        }

        static void say(String which) {
            if (records > 0) {
                // println, not printf: the game only copies whole printed lines into its log.
                System.out.println(String.format(Locale.ROOT,
                        "[recorder] %s took %.2f ms a tick of the game's own time (%.1f at most), and %.2f ms in the background (%.1f at most).",
                        which, gameNanos / 1e6 / records, gameWorst / 1e6, rayNanos / 1e6 / records, rayWorst / 1e6));
            }
        }
    }

    /** Called by {@link Ticker} when the player no longer exists, so the next world gets its own header. */
    static void noWorld(Minecraft mc) {
        havePose = false;
        headerLevel = null;
        tapeLevel = null;
        lastMenu = null;
        // Between two dimensions of one world there is a moment without a player, and the file
        // goes on. When the world itself has gone, the file is finished.
        if (mc.getSingleplayerServer() != tapeWorld) {
            closeTape();
            tapeWorld = null;
        }
    }

    /** Finishes the file being recorded to, if there is one, once the records on their way are in it. */
    private static void closeTape() {
        Tape done = tape;
        if (done == null) {
            return;
        }
        int missed = leftOut;
        tape = null;
        leftOut = 0;
        RayThread.inTurn(() -> {
            done.close();
            Cost.say("All " + Cost.records + " records");
            if (missed > 0) {
                System.out.println("[recorder] " + missed + " ticks have no record because the rays were too far behind.");
            }
        });
    }

    /**
     * Starts a file when a singleplayer world is opened whose name says it is to be recorded, and
     * finishes it when that world has gone. Says whether a file is open. A world on a server has no
     * singleplayer world behind it, so it is never recorded this way.
     */
    private static boolean followTape(Minecraft mc) {
        Object world = mc.getSingleplayerServer();
        if (world != tapeWorld) {
            closeTape();
            tapeWorld = world;
            tapeLevel = null;
            if (world != null) {
                String name = mc.getSingleplayerServer().getWorldData().getLevelName();
                if (Tape.wants(name)) {
                    tape = Tape.open(name);
                    leftOut = 0;
                    RayThread.inTurn(Cost::startOver);
                    mc.player.sendSystemMessage(Component.literal(tape != null
                            ? "[recorder] Recording this world to " + tape.file().getFileName()
                            : "[recorder] This world is NOT being recorded: the file could not be made. See the game's log."));
                }
            }
        }
        return tape != null && tape.isOpen();
    }
}
