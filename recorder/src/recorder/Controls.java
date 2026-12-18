package recorder;

import com.mojang.blaze3d.platform.InputConstants;
import java.lang.reflect.Field;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.MouseHandler;
import net.minecraft.client.input.MouseButtonInfo;
import net.minecraft.client.Options;

/**
 * Every key the recorder watches and the brain can press, in the order of their bits in a record and
 * in a control message: the nine that are held, then the four that do one thing at each press. The
 * hotbar and the mouse have places of their own.
 *
 * Left out are the keys that aren't playing: chat and commands, screenshots, the camera, the debug
 * keys and the pause menu.
 */
final class Controls {
    static final String[] NAMES = {"forward", "back", "left", "right", "jump", "sneak", "sprint", "attack", "use",
            "drop", "inventory", "swap hands", "pick block"};
    static final int SNEAK_BIT = 5;
    static final int ATTACK_BIT = 7;
    static final int USE_BIT = 8;
    static final int FIRST_TAP_BIT = 9;
    static final int DROP_BIT = 9;
    static final int INVENTORY_BIT = 10;
    static final int SWAP_BIT = 11;
    static final int PICK_BIT = 12;

    private static Field mouseGrabbedField;
    private static Field activeButtonField;

    private Controls() {}

    /** The keys that are held, in the order of their bits. */
    static KeyMapping[] keys(Options options) {
        return new KeyMapping[] {
            options.keyUp, options.keyDown, options.keyLeft, options.keyRight, options.keyJump,
            options.keyShift, options.keySprint, options.keyAttack, options.keyUse
        };
    }

    /** The keys that do one thing at each press, in the order of their bits from {@link #FIRST_TAP_BIT}. */
    static KeyMapping[] taps(Options options) {
        return new KeyMapping[] { options.keyDrop, options.keyInventory, options.keySwapOffhand, options.keyPickItem };
    }

    /**
     * Presses a key once. Being down and having been pressed are two things to the game: walking
     * and mining go by the first, dropping an item and hitting a mob by the second.
     */
    static void press(KeyMapping mapping) {
        if (!mapping.isUnbound()) {
            KeyMapping.click(InputConstants.getKey(mapping.saveString()));
        }
    }

    /**
     * Makes a key be down or up. Sneak and sprint can be set to toggle in the game's options, and
     * then telling the key "down" flips it while telling it "up" does nothing. So this leaves a
     * key alone when it is already as wanted, and flips it if plainly telling it didn't work.
     */
    static void set(KeyMapping key, boolean down) {
        if (key.isDown() == down) {
            return;
        }
        key.setDown(down);
        if (key.isDown() != down) {
            key.setDown(true);
        }
    }

    /**
     * Whether a mouse button is held down, by the game's own number for it.
     *
     * The game keeps a flag for each button, but only keeps them up to date while no screen is
     * open. With a screen open a click goes to the screen and the flags stay as they were: the
     * right button reads as held for as long as a furnace opened with it is open, and the left
     * never reads as held at all. What it does keep, screen or no screen, is the button that is
     * being held, for dragging. So that is asked while a screen is open.
     */
    static boolean mouseDown(Minecraft mc, int button) {
        MouseHandler mouse = mc.mouseHandler;
        if (mc.gui.screen() == null) {
            return switch (button) {
                case InputConstants.MOUSE_BUTTON_LEFT -> mouse.isLeftPressed();
                case InputConstants.MOUSE_BUTTON_RIGHT -> mouse.isRightPressed();
                case InputConstants.MOUSE_BUTTON_MIDDLE -> mouse.isMiddlePressed();
                default -> false;
            };
        }
        try {
            if (activeButtonField == null) {
                activeButtonField = MouseHandler.class.getDeclaredField("activeButton");
                activeButtonField.setAccessible(true);
            }
            MouseButtonInfo held = (MouseButtonInfo) activeButtonField.get(mouse);
            return held != null && held.button() == button;
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException("MouseHandler.activeButton not found. Did the game version change?", e);
        }
    }

    /**
     * The game only continues an attack (breaking a block) if it believes the mouse is grabbed, and
     * it isn't grabbed while the window is in the background. This sets the game's private flag
     * directly, so the brain can mine with the window unfocused and your real cursor stays free.
     */
    static void setMouseGrabbedFlag(MouseHandler mouse, boolean grabbed) {
        try {
            if (mouseGrabbedField == null) {
                mouseGrabbedField = MouseHandler.class.getDeclaredField("mouseGrabbed");
                mouseGrabbedField.setAccessible(true);
            }
            mouseGrabbedField.setBoolean(mouse, grabbed);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException("MouseHandler.mouseGrabbed not found. Did the game version change?", e);
        }
    }
}
