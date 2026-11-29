package mcmcp.game;

import java.util.Set;
import java.util.function.ToDoubleFunction;
import mcmcp.mcp.ToolError;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.component.DataComponents;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.inventory.ContainerInput;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.component.ItemAttributeModifiers;
import net.minecraft.world.level.block.state.BlockState;

/** Finding items and getting them into the player's hand. */
public final class Items {
    public static final int HOTBAR_SIZE = 9;
    private static final int MAIN_INVENTORY_END = 36;

    /** A player's bare-handed attack: 1 damage, 4 swings a second at most. */
    private static final double BASE_ATTACK_DAMAGE = 1.0;
    private static final double BASE_ATTACK_SPEED = 4.0;
    /** The bot swings about twice a second, so faster weapons don't help beyond that. */
    private static final double MAX_SWINGS_PER_SECOND = 2.0;

    /** Foods with a bad side effect, or too precious to eat without being asked. */
    private static final Set<Item> NEVER_EAT = Set.of(
            net.minecraft.world.item.Items.SPIDER_EYE,
            net.minecraft.world.item.Items.POISONOUS_POTATO,
            net.minecraft.world.item.Items.PUFFERFISH,
            net.minecraft.world.item.Items.SUSPICIOUS_STEW,
            net.minecraft.world.item.Items.CHORUS_FRUIT,
            net.minecraft.world.item.Items.GOLDEN_APPLE,
            net.minecraft.world.item.Items.ENCHANTED_GOLDEN_APPLE);
    /** Gives hunger, so only when there's nothing better and you're starving. */
    private static final Item LAST_RESORT = net.minecraft.world.item.Items.ROTTEN_FLESH;

    private Items() {}

    public static Item byId(String id) {
        Identifier key = Identifier.tryParse(id);
        if (key == null || !BuiltInRegistries.ITEM.containsKey(key)) {
            throw new ToolError("Unknown item: " + id);
        }
        return BuiltInRegistries.ITEM.getValue(key);
    }

    public static int count(LocalPlayer player, Item item) {
        Inventory inventory = player.getInventory();
        int total = 0;
        for (int slot = 0; slot < MAIN_INVENTORY_END; slot++) {
            ItemStack stack = inventory.getItem(slot);
            if (stack.getItem() == item) {
                total += stack.getCount();
            }
        }
        return total;
    }

    /**
     * Puts the item in the main hand: selects it if it's on the hotbar, otherwise swaps it in from
     * the main inventory. The swap goes through the server, so give it a tick before relying on it.
     */
    public static void bringToHand(Minecraft mc, Item item) {
        LocalPlayer player = mc.player;
        Inventory inventory = player.getInventory();
        if (player.getMainHandItem().getItem() == item) {
            return;
        }
        for (int slot = 0; slot < HOTBAR_SIZE; slot++) {
            if (inventory.getItem(slot).getItem() == item) {
                inventory.setSelectedSlot(slot);
                return;
            }
        }
        for (int slot = HOTBAR_SIZE; slot < MAIN_INVENTORY_END; slot++) {
            if (inventory.getItem(slot).getItem() == item) {
                swapWithHotbar(mc, slot, inventory.getSelectedSlot());
                return;
            }
        }
        throw new ToolError("No " + Describe.itemId(item) + " in the inventory.");
    }

    /**
     * Swaps a main inventory slot (9-35) with a hotbar slot, as pressing a number key over it does.
     * Doing it again swaps them back.
     */
    public static void swapWithHotbar(Minecraft mc, int inventorySlot, int hotbarSlot) {
        LocalPlayer player = mc.player;
        if (player.containerMenu != player.inventoryMenu) {
            throw new ToolError("Close the open container before reaching into the main inventory.");
        }
        // Inventory slots 9-35 have the same numbers in the player's menu, so this slot is valid there.
        mc.gameMode.handleContainerInput(player.inventoryMenu.containerId, inventorySlot, hotbarSlot, ContainerInput.SWAP, player);
    }

    public static int emptyHotbarSlot(Inventory inventory) {
        for (int slot = 0; slot < HOTBAR_SIZE; slot++) {
            if (inventory.getItem(slot).isEmpty()) {
                return slot;
            }
        }
        return -1;
    }

    /** Gets the item that breaks this block fastest into your hand, if it beats what you're holding. */
    public static void selectBestTool(Minecraft mc, BlockState block) {
        selectBest(mc, stack -> stack.getDestroySpeed(block));
    }

    /** Gets the item that deals the most damage per second, at the bot's swing rate, into your hand. */
    public static void selectBestWeapon(Minecraft mc) {
        selectBest(mc, Items::damagePerSecond);
    }

    /**
     * Selects the best item by this score, looking through the whole inventory, and swaps it onto
     * the hotbar if it's in the main inventory: into an empty hotbar slot, or else the selected
     * one. Crafting puts new tools in the main inventory when the hotbar is full, and in testing a
     * stone pickaxe sat unused in slot 35 while the player mined stone bare-handed, six times slower.
     * Hotbar items win ties, since they need no swap. With a container open, only the hotbar counts.
     */
    private static void selectBest(Minecraft mc, ToDoubleFunction<ItemStack> score) {
        LocalPlayer player = mc.player;
        Inventory inventory = player.getInventory();
        int selected = inventory.getSelectedSlot();
        int best = selected;
        double bestScore = score.applyAsDouble(inventory.getItem(selected));
        int end = player.containerMenu == player.inventoryMenu ? MAIN_INVENTORY_END : HOTBAR_SIZE;
        for (int slot = 0; slot < end; slot++) {
            double value = score.applyAsDouble(inventory.getItem(slot));
            if (value > bestScore) {
                best = slot;
                bestScore = value;
            }
        }
        if (best < HOTBAR_SIZE) {
            inventory.setSelectedSlot(best);
            return;
        }
        int hotbar = emptyHotbarSlot(inventory);
        if (hotbar < 0) {
            hotbar = selected;
        }
        swapWithHotbar(mc, best, hotbar);
        inventory.setSelectedSlot(hotbar);
    }

    /** Whether anything you carry is the right tool to get drops from this block. */
    public static boolean hasCorrectTool(Player player, BlockState block) {
        Inventory inventory = player.getInventory();
        for (int slot = 0; slot < MAIN_INVENTORY_END; slot++) {
            if (inventory.getItem(slot).isCorrectToolForDrops(block)) {
                return true;
            }
        }
        return false;
    }

    /** Damage per second of the best weapon you carry. Bare hands are 2. */
    public static double bestWeaponDps(Player player) {
        Inventory inventory = player.getInventory();
        double best = 0;
        for (int slot = 0; slot < MAIN_INVENTORY_END; slot++) {
            best = Math.max(best, damagePerSecond(inventory.getItem(slot)));
        }
        return best;
    }

    private static double damagePerSecond(ItemStack stack) {
        ItemAttributeModifiers modifiers = stack.getOrDefault(DataComponents.ATTRIBUTE_MODIFIERS, ItemAttributeModifiers.EMPTY);
        double damage = modifiers.compute(Attributes.ATTACK_DAMAGE, BASE_ATTACK_DAMAGE, EquipmentSlot.MAINHAND);
        double speed = modifiers.compute(Attributes.ATTACK_SPEED, BASE_ATTACK_SPEED, EquipmentSlot.MAINHAND);
        return damage * Math.min(speed, MAX_SWINGS_PER_SECOND);
    }

    /**
     * The inventory slot (0-35) of the most filling safe food, or -1. Rotten flesh only counts
     * when starving. Hotbar slots win ties, since they need no swap.
     */
    public static int bestFoodSlot(Player player, boolean starving) {
        Inventory inventory = player.getInventory();
        int best = -1;
        double bestValue = 0;
        for (int slot = 0; slot < MAIN_INVENTORY_END; slot++) {
            ItemStack stack = inventory.getItem(slot);
            FoodProperties food = stack.get(DataComponents.FOOD);
            if (food == null || NEVER_EAT.contains(stack.getItem()) || (stack.getItem() == LAST_RESORT && !starving)) {
                continue;
            }
            // Rotten flesh scores lowest of all, so anything else is eaten first.
            double value = stack.getItem() == LAST_RESORT ? 0.1 : food.nutrition() + food.saturation();
            if (value > bestValue) {
                best = slot;
                bestValue = value;
            }
        }
        return best;
    }
}
