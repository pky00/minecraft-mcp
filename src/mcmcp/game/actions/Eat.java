package mcmcp.game.actions;

import java.util.Map;
import mcmcp.game.Action;
import mcmcp.game.Describe;
import mcmcp.game.Items;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.world.InteractionHand;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;

/**
 * The eat reflex: gets the best food into hand, eats it, then puts things back as they were. Food
 * from the main inventory is swapped onto the hotbar and swapped back afterwards, so a pickaxe
 * doesn't end up buried in the inventory.
 *
 * It starts eating through the game's use-item call rather than by pressing right-click, which
 * would open a chest or a door if the crosshair happened to be on one.
 */
public final class Eat implements Action {
    private static final int SWAP_SETTLE_TICKS = 2;
    private static final int MAX_EAT_TICKS = 60;

    private enum Phase { SELECT, START, EATING }

    private final int foodSlot;
    private Item food;
    private int previousSlot = -1;
    private int swappedInto = -1;
    private int foodLevelBefore;
    private Phase phase = Phase.SELECT;
    private int phaseTicks;

    private Eat(int foodSlot) {
        this.foodSlot = foodSlot;
    }

    /** Ready to eat the best food you have, or null if you have none worth eating. */
    public static Eat bestFood(Player player, boolean starving) {
        int slot = Items.bestFoodSlot(player, starving);
        return slot < 0 ? null : new Eat(slot);
    }

    @Override
    public boolean interruptOnDamage() {
        return false;
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        LocalPlayer player = mc.player;
        Inventory inventory = player.getInventory();
        phaseTicks++;
        switch (phase) {
            case SELECT -> {
                food = inventory.getItem(foodSlot).getItem();
                previousSlot = inventory.getSelectedSlot();
                foodLevelBefore = player.getFoodData().getFoodLevel();
                if (foodSlot < Items.HOTBAR_SIZE) {
                    inventory.setSelectedSlot(foodSlot);
                } else {
                    int hotbar = Items.emptyHotbarSlot(inventory);
                    swappedInto = hotbar >= 0 ? hotbar : previousSlot;
                    Items.swapWithHotbar(mc, foodSlot, swappedInto);
                    inventory.setSelectedSlot(swappedInto);
                }
                enter(Phase.START);
            }
            case START -> {
                if (phaseTicks < SWAP_SETTLE_TICKS) {
                    return null;
                }
                if (player.getMainHandItem().getItem() != food) {
                    return outcome(player, "failed", "The food didn't reach your hand.");
                }
                mc.gameMode.useItem(player, InteractionHand.MAIN_HAND);
                // Holding the key keeps the game from cancelling the eating on the next tick.
                mc.options.keyUse.setDown(true);
                enter(Phase.EATING);
            }
            case EATING -> {
                if (!player.isUsingItem()) {
                    boolean ate = player.getFoodData().getFoodLevel() > foodLevelBefore;
                    return outcome(player, ate ? "ate" : "failed", ate ? null : "The game wouldn't let you eat.");
                }
                if (phaseTicks > MAX_EAT_TICKS) {
                    return outcome(player, "failed", "Eating took too long.");
                }
                mc.options.keyUse.setDown(true);
            }
        }
        return null;
    }

    @Override
    public void stop(Minecraft mc) {
        LocalPlayer player = mc.player;
        if (player == null) {
            return;
        }
        if (player.isUsingItem()) {
            mc.gameMode.releaseUsingItem(player);
        }
        if (swappedInto >= 0 && player.containerMenu == player.inventoryMenu) {
            Items.swapWithHotbar(mc, foodSlot, swappedInto);
        }
        if (previousSlot >= 0) {
            player.getInventory().setSelectedSlot(previousSlot);
        }
    }

    private Map<String, Object> outcome(LocalPlayer player, String result, String reason) {
        return Json.obj(
                "result", result,
                "food", food == null ? null : Describe.itemId(food),
                "food_level", player.getFoodData().getFoodLevel(),
                "reason", reason);
    }

    private void enter(Phase next) {
        phase = next;
        phaseTicks = 0;
    }
}
