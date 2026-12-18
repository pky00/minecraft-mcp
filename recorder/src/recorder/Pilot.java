package recorder;

import com.mojang.blaze3d.platform.InputConstants;
import java.util.concurrent.TimeUnit;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.util.Mth;

/**
 * Lets the brain press the keys and move the mouse, when the brain is in play mode: in the world,
 * and in the menus made of item slots, but on no other screen. You always come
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
    /** The answer the mouse was last moved by. */
    private static BrainLink.Control turnedBy;
    /** The keys and the hotbar slot the brain asked for at the last tick, to tell a press from a hold. */
    private static int lastKeys;
    private static int lastSlot;
    /** What was pressed at the last tick: the keys that do one thing at a press, and the hotbar key in a menu. */
    private static int tapped;
    private static int hotbarKeyInMenu;
    /** The mouse buttons the brain is holding down in a menu, as the bits of attack and use. */
    private static int buttonsDown;

    private static final int[] BUTTONS = {Controls.ATTACK_BIT, Controls.USE_BIT};
    private static final int BUTTON_BITS = 1 << Controls.ATTACK_BIT | 1 << Controls.USE_BIT;

    private Pilot() {}

    /**
     * Called by {@link Ticker} on every frame, so the keys the brain asks for are set the moment
     * its answer arrives rather than a tick later.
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
        tapped = 0;
        hotbarKeyInMenu = 0;
        if (!driving || applied == null) {
            lastKeys = 0;
            lastSlot = 0;
            buttonsDown = 0;
            return;
        }
        // The mouse moves once a tick, by the newest answer. An answer says how far to turn in one
        // tick, and the brain may send several a tick, so turning on every one of them would turn
        // several times too far. When no new answer has come since the last turn, there is none.
        float right = applied != turnedBy ? turn(applied.turnYaw()) : 0;
        float down = applied != turnedBy ? turn(applied.turnPitch()) : 0;
        turnedBy = applied;
        // A key is pressed when it goes from up to down, and so at most once a tick however often
        // the brain's answer flickers.
        int pressed = heldKeys & ~lastKeys;
        int slot = applied.hotbarSlot();
        lastKeys = heldKeys;
        AbstractContainerScreen<?> menu = Menus.open(mc);
        if (menu != null) {
            tickInMenu(mc, menu, right, down, pressed, slot);
        } else {
            tickInWorld(mc, right, down, pressed, slot);
        }
        lastSlot = slot;
        // The game drops to 30 frames a second after a minute without keyboard or mouse input, and
        // to 10 after ten minutes. The brain's key presses aren't input as far as it can tell.
        mc.getFramerateLimitTracker().onInputReceived();
    }

    private static void tickInWorld(Minecraft mc, float right, float down, int pressed, int slot) {
        buttonsDown = 0;
        KeyMapping[] keys = Controls.keys(mc.options);
        for (int i = 0; i < keys.length; i++) {
            if ((heldKeys >> i & 1) != 0) {
                Controls.set(keys[i], true);
            }
        }
        // Hitting a mob and putting down a block go by the press, mining by the hold.
        for (int bit : BUTTONS) {
            if ((pressed >> bit & 1) != 0) {
                Controls.press(keys[bit]);
            }
        }
        KeyMapping[] taps = Controls.taps(mc.options);
        for (int i = 0; i < taps.length; i++) {
            int bit = Controls.FIRST_TAP_BIT + i;
            if ((pressed >> bit & 1) != 0) {
                Controls.press(taps[i]);
                tapped |= 1 << bit;
            }
        }
        LocalPlayer player = mc.player;
        if (slot >= 1 && slot <= 9 && player.getInventory().getSelectedSlot() != slot - 1) {
            player.getInventory().setSelectedSlot(slot - 1);
        }
        player.setYRot(player.getYRot() + right);
        player.setXRot(Mth.clamp(player.getXRot() + down, -90f, 90f));
    }

    /**
     * In a menu the same hands do other things: the mouse moves the pointer, attack and use are its
     * left and right button, and sneak is shift. The inventory key closes the menu. Walking keys do
     * nothing, as they do nothing for you.
     */
    private static void tickInMenu(Minecraft mc, AbstractContainerScreen<?> menu, float right, float down, int pressed, int slot) {
        boolean shift = (heldKeys >> Controls.SNEAK_BIT & 1) != 0;
        if (right != 0 || down != 0) {
            Menus.movePointer(mc, right, down);
            for (int bit : BUTTONS) {
                if ((buttonsDown >> bit & 1) != 0) {
                    Menus.drag(mc, menu, button(bit), shift, right, down);
                }
            }
        }
        if ((pressed >> Controls.INVENTORY_BIT & 1) != 0) {
            buttonsDown = 0;
            menu.onClose();
            return;
        }
        for (int bit : BUTTONS) {
            boolean wasDown = (buttonsDown >> bit & 1) != 0;
            if ((pressed >> bit & 1) != 0 && !wasDown) {
                buttonsDown |= 1 << bit;
                Menus.press(mc, menu, button(bit), shift);
            } else if (wasDown && (heldKeys >> bit & 1) == 0) {
                buttonsDown &= ~(1 << bit);
                Menus.release(mc, menu, button(bit), shift);
            }
            if (Menus.open(mc) != menu) {
                return; // the click led out of this menu
            }
        }
        if ((pressed >> Controls.PICK_BIT & 1) != 0) {
            tapped |= 1 << Controls.PICK_BIT;
            Menus.press(mc, menu, InputConstants.MOUSE_BUTTON_MIDDLE, shift);
            Menus.release(mc, menu, InputConstants.MOUSE_BUTTON_MIDDLE, shift);
        }
        // Where a letter could end up in a text box, the brain leaves the keys alone too.
        if (Menus.couldBeTypedIn(menu)) {
            return;
        }
        if ((pressed >> Controls.DROP_BIT & 1) != 0) {
            tapped |= 1 << Controls.DROP_BIT;
            Menus.pressKey(menu, mc.options.keyDrop);
        }
        if ((pressed >> Controls.SWAP_BIT & 1) != 0) {
            tapped |= 1 << Controls.SWAP_BIT;
            Menus.pressKey(menu, mc.options.keySwapOffhand);
        }
        if (slot >= 1 && slot <= 9 && slot != lastSlot) {
            hotbarKeyInMenu = slot;
            Menus.pressKey(menu, mc.options.keyHotbarSlots[slot - 1]);
        }
    }

    private static int button(int bit) {
        return bit == Controls.ATTACK_BIT ? InputConstants.MOUSE_BUTTON_LEFT : InputConstants.MOUSE_BUTTON_RIGHT;
    }

    /** The keys that do one thing at a press that the brain pressed at the last tick, as bits. */
    static int tapped() {
        return tapped;
    }

    /** What the brain did with its keys in a menu at the last tick, as bits: what it pressed, and what it holds. */
    static int keysInMenu() {
        return tapped | heldKeys & (BUTTON_BITS | 1 << Controls.SNEAK_BIT);
    }

    static int hotbarKeyInMenu() {
        return hotbarKeyInMenu;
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
        turnedBy = null;
        lastKeys = 0;
        lastSlot = 0;
        tapped = 0;
        hotbarKeyInMenu = 0;
        buttonsDown = 0;
    }

    private static boolean mayDrive(Minecraft mc, BrainLink.Control control) {
        return control != null
                && control.mode() == BrainLink.MODE_PLAY
                && System.nanoTime() - control.receivedNanos() < FRESH_NANOS
                && Menus.kind(mc) != Menus.ANOTHER_SCREEN
                && !mc.isPaused()
                && !mc.player.isDeadOrDying()
                && !UserInput.within(TAKEOVER_NANOS);
    }

    /** Sets the keys that are held as the brain's answer has them. The rest is done in {@link #tick}. */
    private static void apply(Minecraft mc, BrainLink.Control control) {
        // Noted first, so that if anything below fails, handing back still lets go of the keys.
        driving = true;
        droveSinceTick = true;
        heldKeys = control.keys();
        if (Menus.open(mc) != null) {
            return; // the game has let go of every key, and one held down now would walk the player about
        }
        KeyMapping[] keys = Controls.keys(mc.options);
        for (int i = 0; i < keys.length; i++) {
            Controls.set(keys[i], (heldKeys >> i & 1) != 0);
        }
        if (!mc.mouseHandler.isMouseGrabbed()) {
            forcedMouseGrab = true;
            Controls.setMouseGrabbedFlag(mc.mouseHandler, true);
        }
    }

    private static float turn(float degrees) {
        return Float.isFinite(degrees) ? Mth.clamp(degrees, -MAX_TURN, MAX_TURN) : 0;
    }

    /** Gives the keys back as your hands have them: a key you are holding stays down, the rest go up. */
    private static void handBack(Minecraft mc) {
        driving = false;
        heldKeys = 0;
        AbstractContainerScreen<?> menu = Menus.open(mc);
        for (int bit : BUTTONS) {
            if (menu != null && (buttonsDown >> bit & 1) != 0) {
                Menus.release(mc, menu, button(bit), false);
            }
        }
        buttonsDown = 0;
        boolean inWorld = mc.gui.screen() == null;
        for (KeyMapping key : Controls.keys(mc.options)) {
            Controls.set(key, inWorld && UserInput.physicallyDown(mc, key));
        }
        if (forcedMouseGrab) {
            forcedMouseGrab = false;
            Controls.setMouseGrabbedFlag(mc.mouseHandler, false);
        }
    }
}
