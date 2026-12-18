package recorder;

import com.mojang.blaze3d.platform.InputConstants;
import com.mojang.blaze3d.platform.Window;
import java.lang.reflect.Field;
import java.nio.ByteBuffer;
import java.util.List;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.MouseHandler;
import net.minecraft.client.gui.components.EditBox;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.client.gui.screens.inventory.AbstractRecipeBookScreen;
import net.minecraft.client.gui.screens.inventory.AnvilScreen;
import net.minecraft.client.gui.screens.inventory.CreativeModeInventoryScreen;
import net.minecraft.client.gui.screens.recipebook.RecipeBookComponent;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.client.input.MouseButtonEvent;
import net.minecraft.client.input.MouseButtonInfo;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.util.Mth;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.Slot;
import net.minecraft.world.item.ItemStack;

/**
 * The menus made of item slots: your inventory, chests, crafting tables, furnaces and the like.
 * What is in them, where the pointer is, and the means to point and click in them.
 *
 * Only these menus. Every other screen (chat, signs, books, the pause menu) is neither recorded nor
 * touched. Some of these menus have a box to type in, and while one could be typed in no keys are
 * looked at, only the mouse. Nothing typed is ever read. Game thread only.
 */
final class Menus {
    /** As many slots as a record has room for. The biggest menu in the game, a double chest, has 90. */
    static final int SLOTS = 96;
    private static final int FIXED_BYTES = 16;
    private static final int SLOT_BYTES = 8;
    /**
     * What a record keeps about menus, after the ray view. The first 16 bytes:
     *
     *   0  the screen: 0 none, 1 a menu of slots, 2 any other       6  pointer x, 8 pointer y
     *   1  the hotbar key pressed in the menu, 1 to 9, 0 for none  10  the menu's width, 12 its height
     *   2  the item on the pointer                                 14  how many slots the menu has
     *   4  how many of it
     *   5  1: the mouse buttons in a menu are as they were pressed. Recordings made on 2026-12-18
     *      and before have 0 here, and in them the buttons in a menu are not to be trusted.
     *
     * then 96 slots of 8 bytes: the item, how many, how worn (0 new, 255 about to break), x and y.
     * An item is its number plus one, and 0 is nothing. Places are in the game's own menu pixels,
     * from the menu's top left corner. With no menu open the slots are those of your inventory.
     */
    static final int BYTES = FIXED_BYTES + SLOTS * SLOT_BYTES;

    private static final int BUTTONS_AS_PRESSED = 1;

    static final int NO_SCREEN = 0;
    static final int A_MENU = 1;
    static final int ANOTHER_SCREEN = 2;

    /**
     * Moving the mouse turns the view in the world and moves the pointer in a menu, so both are
     * kept in the same place in a record, in degrees. This many menu pixels count as one degree:
     * from one slot to the next, 18 pixels, is 4.5 degrees.
     */
    static final double PIXELS_PER_DEGREE = 4;

    private static final int SHIFT = 1;

    private static Field leftField;
    private static Field topField;
    private static Field widthField;
    private static Field heightField;
    private static Field recipeBookField;
    private static Field mouseXField;
    private static Field mouseYField;

    private Menus() {}

    /** The menu that is open, or null when none is, or another kind of screen. */
    static AbstractContainerScreen<?> open(Minecraft mc) {
        return mc.gui.screen() instanceof AbstractContainerScreen<?> menu ? menu : null;
    }

    static int kind(Minecraft mc) {
        Screen screen = mc.gui.screen();
        return screen == null ? NO_SCREEN : screen instanceof AbstractContainerScreen<?> ? A_MENU : ANOTHER_SCREEN;
    }

    /**
     * Whether there is, or could be, a box to type in on this menu: the anvil's name, the creative
     * search, the recipe book's search. If it can't be told, the answer is yes.
     */
    static boolean couldBeTypedIn(AbstractContainerScreen<?> menu) {
        if (menu instanceof AnvilScreen || menu instanceof CreativeModeInventoryScreen) {
            return true;
        }
        if (menu instanceof AbstractRecipeBookScreen<?>) {
            try {
                if (recipeBookField == null) {
                    recipeBookField = field(AbstractRecipeBookScreen.class, "recipeBookComponent");
                }
                return ((RecipeBookComponent<?>) recipeBookField.get(menu)).isVisible();
            } catch (ReflectiveOperationException | RuntimeException e) {
                return true;
            }
        }
        // A text box in a menu this doesn't know of still shows itself when it is in use.
        return menu.getFocused() instanceof EditBox;
    }

    /** The pointer's place in menu pixels, from the menu's top left corner. */
    static double pointerX(Minecraft mc, AbstractContainerScreen<?> menu) {
        return mc.mouseHandler.getScaledXPos(mc.getWindow()) - left(menu);
    }

    static double pointerY(Minecraft mc, AbstractContainerScreen<?> menu) {
        return mc.mouseHandler.getScaledYPos(mc.getWindow()) - top(menu);
    }

    /** Writes what a record keeps about menus: see {@link #BYTES}. */
    static void write(Minecraft mc, int hotbarKey, ByteBuffer out) {
        AbstractContainerScreen<?> screen = open(mc);
        if (screen == null) {
            write(mc.player.inventoryMenu, kind(mc), hotbarKey, 0, 0, 0, 0, out);
        } else {
            write(screen.getMenu(), A_MENU, hotbarKey, pointerX(mc, screen), pointerY(mc, screen), width(screen), height(screen), out);
        }
    }

    static void write(AbstractContainerMenu menu, int kind, int hotbarKey, double pointerX, double pointerY, int width, int height, ByteBuffer out) {
        ItemStack carried = menu.getCarried();
        List<Slot> slots = menu.slots;
        int count = Math.min(slots.size(), SLOTS);
        out.put((byte) kind).put((byte) hotbarKey)
                .putShort((short) number(carried)).put((byte) Math.min(carried.getCount(), 255)).put((byte) BUTTONS_AS_PRESSED)
                .putShort(pixels(pointerX)).putShort(pixels(pointerY))
                .putShort((short) width).putShort((short) height)
                .putShort((short) count);
        for (int i = 0; i < SLOTS; i++) {
            if (i >= count) {
                out.putLong(0);
                continue;
            }
            Slot slot = slots.get(i);
            ItemStack stack = slot.getItem();
            int worn = stack.isDamageableItem() && stack.getMaxDamage() > 0
                    ? Math.min(255, stack.getDamageValue() * 255 / stack.getMaxDamage()) : 0;
            out.putShort((short) number(stack)).put((byte) Math.min(stack.getCount(), 255)).put((byte) worn)
                    .putShort((short) slot.x).putShort((short) slot.y);
        }
    }

    private static int number(ItemStack stack) {
        return stack.isEmpty() ? 0 : BuiltInRegistries.ITEM.getId(stack.getItem()) + 1;
    }

    private static short pixels(double place) {
        return (short) Mth.clamp(Math.round(place), Short.MIN_VALUE, Short.MAX_VALUE);
    }

    // ---- The brain's hand on the mouse ----

    /** Moves the pointer by this many degrees' worth of menu pixels, within the window. Your own cursor stays put. */
    static void movePointer(Minecraft mc, float right, float down) {
        MouseHandler mouse = mc.mouseHandler;
        Window window = mc.getWindow();
        double x = mouse.xpos() + right * PIXELS_PER_DEGREE * window.getScreenWidth() / window.getGuiScaledWidth();
        double y = mouse.ypos() + down * PIXELS_PER_DEGREE * window.getScreenHeight() / window.getGuiScaledHeight();
        x = Mth.clamp(x, 0, window.getScreenWidth() - 1);
        y = Mth.clamp(y, 0, window.getScreenHeight() - 1);
        try {
            if (mouseXField == null) {
                mouseXField = field(MouseHandler.class, "xpos");
                mouseYField = field(MouseHandler.class, "ypos");
            }
            mouseXField.setDouble(mouse, x);
            mouseYField.setDouble(mouse, y);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException("MouseHandler's xpos and ypos not found. Did the game version change?", e);
        }
        UserInput.pointerMovedByBrain(x, y);
    }

    static void press(Minecraft mc, AbstractContainerScreen<?> menu, int button, boolean shift) {
        menu.mouseClicked(event(mc, button, shift), false);
    }

    static void release(Minecraft mc, AbstractContainerScreen<?> menu, int button, boolean shift) {
        menu.mouseReleased(event(mc, button, shift));
    }

    /** The pointer moved with a button held, which is how items are spread over slots. */
    static void drag(Minecraft mc, AbstractContainerScreen<?> menu, int button, boolean shift, float right, float down) {
        menu.mouseDragged(event(mc, button, shift), right * PIXELS_PER_DEGREE, down * PIXELS_PER_DEGREE);
    }

    /** Presses a key in the menu, such as the one that drops what is under the pointer. */
    static void pressKey(AbstractContainerScreen<?> menu, KeyMapping mapping) {
        InputConstants.Key key = InputConstants.getKey(mapping.saveString());
        if (key.getType() == InputConstants.Type.KEYBOARD && key.getValue() > 0) {
            menu.keyPressed(new KeyEvent(key.getValue(), 0, 0));
        }
    }

    private static MouseButtonEvent event(Minecraft mc, int button, boolean shift) {
        return new MouseButtonEvent(mc.mouseHandler.getScaledXPos(mc.getWindow()), mc.mouseHandler.getScaledYPos(mc.getWindow()),
                new MouseButtonInfo(button, shift ? SHIFT : 0));
    }

    // ---- What the game keeps to itself ----

    private static int left(AbstractContainerScreen<?> menu) {
        leftField = known(leftField, "leftPos");
        return read(leftField, menu);
    }

    private static int top(AbstractContainerScreen<?> menu) {
        topField = known(topField, "topPos");
        return read(topField, menu);
    }

    private static int width(AbstractContainerScreen<?> menu) {
        widthField = known(widthField, "imageWidth");
        return read(widthField, menu);
    }

    private static int height(AbstractContainerScreen<?> menu) {
        heightField = known(heightField, "imageHeight");
        return read(heightField, menu);
    }

    private static Field known(Field field, String name) {
        if (field != null) {
            return field;
        }
        try {
            return field(AbstractContainerScreen.class, name);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException("AbstractContainerScreen." + name + " not found. Did the game version change?", e);
        }
    }

    private static int read(Field field, AbstractContainerScreen<?> menu) {
        try {
            return field.getInt(menu);
        } catch (IllegalAccessException e) {
            throw new IllegalStateException(e);
        }
    }

    private static Field field(Class<?> owner, String name) throws NoSuchFieldException {
        Field field = owner.getDeclaredField(name);
        field.setAccessible(true);
        return field;
    }
}
