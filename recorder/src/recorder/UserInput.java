package recorder;

import com.mojang.blaze3d.platform.InputConstants;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;

/**
 * Notices your own hands on the keyboard and mouse. It reads the real devices, which keys pressed
 * by a program don't touch, so only you count. Without window focus nothing counts: you can't be
 * playing, and the cursor passing over the window on its way elsewhere isn't you taking the
 * controls. Only game controls are looked at, and only whether they are down. Nothing you type is read.
 */
final class UserInput {
    /** Ticks after the game grabs or releases the mouse in which cursor movement is the game's own. */
    private static final int CURSOR_SETTLE_TICKS = 2;

    private static double lastMouseX = Double.NaN;
    private static double lastMouseY;
    private static boolean lastMouseGrabbed;
    private static int cursorSettleTicks;
    /** A nanoTime, or 0 for never. */
    private static long lastInputNanos;

    private UserInput() {}

    /** Called by {@link Ticker} every tick. */
    static void tick(Minecraft mc) {
        boolean moved = mouseMoved(mc);
        boolean input = mc.isWindowActive() && (moved
                || mc.mouseHandler.isLeftPressed() || mc.mouseHandler.isRightPressed() || mc.mouseHandler.isMiddlePressed()
                || anyBoundKeyHeld(mc));
        if (input) {
            lastInputNanos = System.nanoTime();
        }
    }

    /** Whether you touched the controls within this many nanoseconds. */
    static boolean within(long nanos) {
        return lastInputNanos != 0 && System.nanoTime() - lastInputNanos < nanos;
    }

    /** Whether your finger is on the key or mouse button this control is bound to. */
    static boolean physicallyDown(Minecraft mc, KeyMapping mapping) {
        InputConstants.Key key = InputConstants.getKey(mapping.saveString());
        if (key.getType() == InputConstants.Type.KEYBOARD) {
            return key.getValue() > 0 && InputConstants.isKeyDown(key.getValue());
        }
        if (key.getType() == InputConstants.Type.MOUSE) {
            // By the game's own names for the buttons. Their numbers have changed between versions:
            // 26.3 counts left, middle, right as 1, 2, 3, where earlier versions had 0, 2, 1.
            return switch (key.getValue()) {
                case InputConstants.MOUSE_BUTTON_LEFT -> mc.mouseHandler.isLeftPressed();
                case InputConstants.MOUSE_BUTTON_RIGHT -> mc.mouseHandler.isRightPressed();
                case InputConstants.MOUSE_BUTTON_MIDDLE -> mc.mouseHandler.isMiddlePressed();
                default -> false;
            };
        }
        return false;
    }

    /**
     * Whether the cursor moved since the last tick because you moved the mouse. The game moves it
     * too: to the middle of the window whenever it grabs the mouse or lets it go, which happens
     * each time a screen opens or closes. That isn't you.
     */
    private static boolean mouseMoved(Minecraft mc) {
        double x = mc.mouseHandler.xpos();
        double y = mc.mouseHandler.ypos();
        boolean moved = !Double.isNaN(lastMouseX) && (x != lastMouseX || y != lastMouseY);
        lastMouseX = x;
        lastMouseY = y;
        boolean grabbed = mc.mouseHandler.isMouseGrabbed();
        if (grabbed != lastMouseGrabbed) {
            lastMouseGrabbed = grabbed;
            cursorSettleTicks = CURSOR_SETTLE_TICKS;
        }
        if (cursorSettleTicks > 0) {
            cursorSettleTicks--;
            return false;
        }
        boolean atMiddle = Math.abs(x - mc.getWindow().getScreenWidth() / 2.0) < 1
                && Math.abs(y - mc.getWindow().getScreenHeight() / 2.0) < 1;
        return moved && !atMiddle;
    }

    private static boolean anyBoundKeyHeld(Minecraft mc) {
        for (KeyMapping mapping : mc.options.keyMappings) {
            InputConstants.Key key = InputConstants.getKey(mapping.saveString());
            if (key.getType() == InputConstants.Type.KEYBOARD && key.getValue() > 0 && InputConstants.isKeyDown(key.getValue())) {
                return true;
            }
        }
        return false;
    }
}
