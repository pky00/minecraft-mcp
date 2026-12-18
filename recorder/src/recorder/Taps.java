package recorder;

import com.mojang.blaze3d.platform.InputConstants;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;

/**
 * Catches what you press too briefly for a look once a tick to see: the keys that do one thing at a
 * press, and clicks in a menu. It looks on every frame and remembers until the tick's record is
 * made. In a menu that could be typed in it looks at the mouse alone (see {@link Menus}), and on any
 * other screen at nothing. Game thread only.
 */
final class Taps {
    private static int caught;
    private static int hotbarKey;
    private static boolean menuWasOpen;
    private static boolean screenWasOpen;

    private Taps() {}

    /** Called by {@link Ticker} on every frame. */
    static void frame(Minecraft mc) {
        if (!mc.isWindowActive()) {
            return;
        }
        AbstractContainerScreen<?> menu = Menus.open(mc);
        if (menu == null) {
            if (mc.gui.screen() == null) {
                KeyMapping[] taps = Controls.taps(mc.options);
                for (int i = 0; i < taps.length; i++) {
                    if (taps[i].isDown()) {
                        caught |= 1 << (Controls.FIRST_TAP_BIT + i);
                    }
                }
            }
            return;
        }
        if (Controls.mouseDown(mc, InputConstants.MOUSE_BUTTON_LEFT)) {
            caught |= 1 << Controls.ATTACK_BIT;
        }
        if (Controls.mouseDown(mc, InputConstants.MOUSE_BUTTON_RIGHT)) {
            caught |= 1 << Controls.USE_BIT;
        }
        if (Controls.mouseDown(mc, InputConstants.MOUSE_BUTTON_MIDDLE)) {
            caught |= 1 << Controls.PICK_BIT;
        }
        if (Menus.couldBeTypedIn(menu)) {
            return;
        }
        if (UserInput.physicallyDown(mc, mc.options.keyShift)) {
            caught |= 1 << Controls.SNEAK_BIT;
        }
        if (UserInput.physicallyDown(mc, mc.options.keyDrop)) {
            caught |= 1 << Controls.DROP_BIT;
        }
        if (UserInput.physicallyDown(mc, mc.options.keySwapOffhand)) {
            caught |= 1 << Controls.SWAP_BIT;
        }
        for (int i = 0; i < mc.options.keyHotbarSlots.length && hotbarKey == 0; i++) {
            if (UserInput.physicallyDown(mc, mc.options.keyHotbarSlots[i])) {
                hotbarKey = i + 1;
            }
        }
    }

    /**
     * Everything caught since this was last asked, as bits. Opening your inventory and closing any
     * menu count as the inventory key, whichever key or button did it: they are told by what
     * happened, and not by looking for the key.
     */
    static int take(Minecraft mc) {
        AbstractContainerScreen<?> menu = Menus.open(mc);
        boolean screen = mc.gui.screen() != null;
        boolean opened = menu != null && !screenWasOpen && mc.player.containerMenu == mc.player.inventoryMenu;
        boolean closed = !screen && menuWasOpen;
        int taken = caught & ~(1 << Controls.INVENTORY_BIT);
        if (opened || closed) {
            taken |= 1 << Controls.INVENTORY_BIT;
        }
        caught = 0;
        menuWasOpen = menu != null;
        screenWasOpen = screen;
        return taken;
    }

    /** The hotbar key pressed in a menu since this was last asked, 1 to 9, or 0. */
    static int takeHotbarKey() {
        int taken = hotbarKey;
        hotbarKey = 0;
        return taken;
    }

    static void noWorld() {
        caught = 0;
        hotbarKey = 0;
        menuWasOpen = false;
        screenWasOpen = false;
    }
}
