package recorder;

import java.lang.reflect.Field;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.MouseHandler;
import net.minecraft.client.Options;

/** The nine game keys the recorder watches and the brain can press. */
final class Controls {
    /** In the order of their bits in a record and in a control message. */
    static final String[] NAMES = {"forward", "back", "left", "right", "jump", "sneak", "sprint", "attack", "use"};
    static final int ATTACK_BIT = 7;

    private static Field mouseGrabbedField;

    private Controls() {}

    static KeyMapping[] keys(Options options) {
        return new KeyMapping[] {
            options.keyUp, options.keyDown, options.keyLeft, options.keyRight, options.keyJump,
            options.keyShift, options.keySprint, options.keyAttack, options.keyUse
        };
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
