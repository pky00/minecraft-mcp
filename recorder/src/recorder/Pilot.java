package recorder;

import java.util.concurrent.TimeUnit;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.util.Mth;

/**
 * Lets the brain press the keys and turn the view, when the brain is in play mode. You always come
 * first: the moment you touch the keyboard or mouse the brain lets go, and it only takes the
 * controls back once you have left them alone for a moment. Game thread only.
 */
final class Pilot {
    /** A control message older than this is stale: the brain has stalled or gone. */
    private static final long FRESH_NANOS = TimeUnit.MILLISECONDS.toNanos(300);
    /** How long you must leave the controls alone before the brain takes them back. */
    private static final long TAKEOVER_NANOS = TimeUnit.SECONDS.toNanos(1);
    /** The most the brain may turn in one tick, in degrees, whatever it asks for. */
    private static final float MAX_TURN = 30;

    private static boolean driving;
    private static boolean droveSinceTick;
    private static int heldKeys;
    private static boolean forcedMouseGrab;
    private static BrainLink.Control applied;

    private Pilot() {}

    /**
     * Called by {@link Ticker} on every frame, so the brain's answer is applied the moment it
     * arrives rather than a tick later.
     */
    static void frame(Minecraft mc) {
        BrainLink.Control control = BrainLink.latest();
        if (!mayDrive(mc, control)) {
            if (driving) {
                handBack(mc);
            }
            return;
        }
        if (control != applied) {
            apply(mc, control);
            applied = control;
        }
    }

    /** Called by {@link Ticker} once per tick. The game lets go of keys by itself, for example when a screen closes. */
    static void tick(Minecraft mc) {
        if (!driving) {
            return;
        }
        KeyMapping[] keys = Controls.keys(mc.options);
        for (int i = 0; i < keys.length; i++) {
            if ((heldKeys >> i & 1) != 0) {
                Controls.set(keys[i], true);
            }
        }
        // The game drops to 30 frames a second after a minute without keyboard or mouse input, and
        // to 10 after ten minutes. The brain's key presses aren't input as far as it can tell.
        mc.getFramerateLimitTracker().onInputReceived();
    }

    /**
     * Whether the brain had the controls at any point since this was last asked. That includes a
     * tick in which no new answer arrived from the brain: its last keys are still being held, so
     * what happens in that tick is still the brain's doing, not yours.
     */
    static boolean takeDroveFlag() {
        boolean drove = droveSinceTick || driving;
        droveSinceTick = false;
        return drove;
    }

    /** Called by {@link Ticker} when the player no longer exists. The game has already let go of the keys. */
    static void noWorld(Minecraft mc) {
        if (forcedMouseGrab) {
            Controls.setMouseGrabbedFlag(mc.mouseHandler, false);
            forcedMouseGrab = false;
        }
        driving = false;
        droveSinceTick = false;
        heldKeys = 0;
        applied = null;
    }

    private static boolean mayDrive(Minecraft mc, BrainLink.Control control) {
        return control != null
                && control.mode() == BrainLink.MODE_PLAY
                && System.nanoTime() - control.receivedNanos() < FRESH_NANOS
                && mc.gui.screen() == null
                && !mc.isPaused()
                && !mc.player.isDeadOrDying()
                && !UserInput.within(TAKEOVER_NANOS);
    }

    private static void apply(Minecraft mc, BrainLink.Control control) {
        LocalPlayer player = mc.player;
        // Noted first, so that if anything below fails, handing back still lets go of the keys.
        driving = true;
        droveSinceTick = true;
        heldKeys = control.keys();
        KeyMapping[] keys = Controls.keys(mc.options);
        for (int i = 0; i < keys.length; i++) {
            Controls.set(keys[i], (heldKeys >> i & 1) != 0);
        }
        if (!mc.mouseHandler.isMouseGrabbed()) {
            forcedMouseGrab = true;
            Controls.setMouseGrabbedFlag(mc.mouseHandler, true);
        }
        player.setYRot(player.getYRot() + turn(control.turnYaw()));
        player.setXRot(Mth.clamp(player.getXRot() + turn(control.turnPitch()), -90f, 90f));
    }

    private static float turn(float degrees) {
        return Float.isFinite(degrees) ? Mth.clamp(degrees, -MAX_TURN, MAX_TURN) : 0;
    }

    /** Gives the keys back as your hands have them: a key you are holding stays down, the rest go up. */
    private static void handBack(Minecraft mc) {
        driving = false;
        heldKeys = 0;
        for (KeyMapping key : Controls.keys(mc.options)) {
            Controls.set(key, UserInput.physicallyDown(mc, key));
        }
        if (forcedMouseGrab) {
            forcedMouseGrab = false;
            Controls.setMouseGrabbedFlag(mc.mouseHandler, false);
        }
    }
}
