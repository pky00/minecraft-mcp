package mcmcp.game.actions;

import java.util.List;
import java.util.Map;
import mcmcp.game.Action;
import mcmcp.game.Describe;
import mcmcp.game.Human;
import mcmcp.game.Items;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.world.inventory.AbstractCraftingMenu;
import net.minecraft.world.inventory.ContainerInput;
import net.minecraft.world.inventory.Slot;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.crafting.display.RecipeDisplayEntry;

/**
 * Crafts through the recipe book, the same as clicking a recipe in the game, then shift-clicks the
 * result into the inventory. It repeats this one batch at a time until it has made enough, with
 * human-sized gaps between clicks. At the end, success or not, it shift-clicks anything left in
 * the crafting grid back into the inventory: the 2x2 grid in your inventory keeps its items until
 * the inventory screen closes, which never happens when crafting with no screen open.
 */
public final class Craft implements Action {
    private static final int RESULT_WAIT_TICKS = 20;
    private static final int SETTLE_TICKS = 2;

    private enum Phase { PLACE_RECIPE, TAKE_RESULT, SETTLE, CLEAR_GRID }

    private final RecipeDisplayEntry recipe;
    private final Item item;
    private final int wanted;
    private int before = -1;
    private Phase phase = Phase.PLACE_RECIPE;
    private int phaseTicks;
    private int clickGap = Human.clickGapTicks();
    private int nextGridSlot;
    private Map<String, Object> outcome;

    public Craft(RecipeDisplayEntry recipe, Item item, int wanted) {
        this.recipe = recipe;
        this.item = item;
        this.wanted = wanted;
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        LocalPlayer player = mc.player;
        if (!(player.containerMenu instanceof AbstractCraftingMenu menu)) {
            return Json.obj("status", "failed", "reason", "The crafting menu closed.");
        }
        if (before < 0) {
            before = Items.count(player, item);
        }
        phaseTicks++;
        switch (phase) {
            case PLACE_RECIPE -> {
                if (phaseTicks >= clickGap) {
                    mc.gameMode.handlePlaceRecipe(menu.containerId, recipe.id(), false);
                    enter(Phase.TAKE_RESULT);
                }
            }
            case TAKE_RESULT -> {
                ItemStack result = menu.getResultSlot().getItem();
                if (!result.isEmpty() && phaseTicks >= clickGap) {
                    mc.gameMode.handleContainerInput(
                            menu.containerId, menu.getResultSlot().index, 0, ContainerInput.QUICK_MOVE, player);
                    enter(Phase.SETTLE);
                } else if (result.isEmpty() && phaseTicks > RESULT_WAIT_TICKS) {
                    outcome = Json.obj("status", "failed", "made", Items.count(player, item) - before,
                            "reason", "No result appeared, so the ingredients probably ran out.");
                    enter(Phase.CLEAR_GRID);
                }
            }
            case SETTLE -> {
                if (phaseTicks >= SETTLE_TICKS) {
                    int made = Items.count(player, item) - before;
                    if (made >= wanted) {
                        outcome = Json.obj("status", "done", "item", Describe.itemId(item), "made", made);
                        enter(Phase.CLEAR_GRID);
                    } else {
                        enter(Phase.PLACE_RECIPE);
                    }
                }
            }
            case CLEAR_GRID -> {
                return clearGrid(mc, menu);
            }
        }
        return null;
    }

    /** One shift-click per gap, through each grid slot once, then the result. */
    private Map<String, Object> clearGrid(Minecraft mc, AbstractCraftingMenu menu) {
        List<Slot> grid = menu.getInputGridSlots();
        while (nextGridSlot < grid.size() && !grid.get(nextGridSlot).hasItem()) {
            nextGridSlot++;
        }
        if (nextGridSlot >= grid.size()) {
            if (grid.stream().anyMatch(Slot::hasItem)) {
                outcome.put("note", "Some items stayed in the crafting grid because your inventory is full.");
            }
            return outcome;
        }
        if (phaseTicks >= clickGap) {
            quickMove(mc, menu, grid.get(nextGridSlot));
            nextGridSlot++;
            phaseTicks = 0;
            clickGap = Human.clickGapTicks();
        }
        return null;
    }

    /** Ending early, say on a timeout: put everything back at once rather than leave it in the grid. */
    @Override
    public void stop(Minecraft mc) {
        if (mc.player != null && mc.player.containerMenu instanceof AbstractCraftingMenu menu) {
            for (Slot slot : menu.getInputGridSlots()) {
                if (slot.hasItem()) {
                    quickMove(mc, menu, slot);
                }
            }
        }
    }

    private static void quickMove(Minecraft mc, AbstractCraftingMenu menu, Slot slot) {
        mc.gameMode.handleContainerInput(menu.containerId, slot.index, 0, ContainerInput.QUICK_MOVE, mc.player);
    }

    private void enter(Phase next) {
        phase = next;
        phaseTicks = 0;
        clickGap = Human.clickGapTicks();
    }
}
