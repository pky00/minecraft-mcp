package mcmcp.game;

import java.lang.reflect.Field;
import mcmcp.mcp.ToolError;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.MouseHandler;
import net.minecraft.client.Options;

/** Drives the player's keys the way a person's keyboard would. Turning lives in {@link Aim}. */
public final class Controls {
    private static Field mouseGrabbedField;

    private Controls() {}

    /**
     * The game only continues an attack (breaking a block) if it believes the mouse is grabbed, and
     * it isn't grabbed while the window is in the background. This sets the game's private flag
     * directly, so mining works unfocused and your real cursor stays free.
     */
    public static void setMouseGrabbedFlag(MouseHandler mouse, boolean grabbed) {
        try {
            mouseGrabbedField().setBoolean(mouse, grabbed);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException("MouseHandler.mouseGrabbed not found. Did the game version change?", e);
        }
    }

    private static Field mouseGrabbedField() throws NoSuchFieldException {
        if (mouseGrabbedField == null) {
            mouseGrabbedField = MouseHandler.class.getDeclaredField("mouseGrabbed");
            mouseGrabbedField.setAccessible(true);
        }
        return mouseGrabbedField;
    }

    /** Looks up a key by the name used in the hold_keys tool. */
    public static KeyMapping key(Options options, String name) {
        return switch (name) {
            case "forward" -> options.keyUp;
            case "back" -> options.keyDown;
            case "left" -> options.keyLeft;
            case "right" -> options.keyRight;
            case "jump" -> options.keyJump;
            case "sneak" -> options.keyShift;
            case "sprint" -> options.keySprint;
            case "attack" -> options.keyAttack;
            case "use" -> options.keyUse;
            default -> throw new ToolError("Unknown key: " + name
                    + ". Use forward, back, left, right, jump, sneak, sprint, attack or use.");
        };
    }

    public static void requireNoScreen(Minecraft mc) {
        if (mc.gui.screen() != null) {
            throw new ToolError("A screen is open (" + Describe.screenName(mc.gui.screen()) + "). Call close_screen first.");
        }
    }
}
