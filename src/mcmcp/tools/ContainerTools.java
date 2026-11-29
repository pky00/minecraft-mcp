package mcmcp.tools;

import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import mcmcp.game.ActionRunner;
import mcmcp.game.Describe;
import mcmcp.game.Game;
import mcmcp.game.Items;
import mcmcp.game.actions.Craft;
import mcmcp.game.actions.OneShot;
import mcmcp.mcp.Json;
import mcmcp.mcp.Tool;
import mcmcp.mcp.ToolError;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.client.gui.screens.recipebook.RecipeCollection;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.util.context.ContextMap;
import net.minecraft.world.entity.player.StackedItemContents;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.AbstractCraftingMenu;
import net.minecraft.world.inventory.ContainerInput;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.crafting.display.RecipeDisplayEntry;
import net.minecraft.world.item.crafting.display.ShapedCraftingRecipeDisplay;
import net.minecraft.world.item.crafting.display.ShapelessCraftingRecipeDisplay;
import net.minecraft.world.item.crafting.display.SlotDisplayContext;

/** Tools for inventories, containers and crafting. */
final class ContainerTools {
    private static final int ONE_SHOT_TICKS = 40;
    private static final int TICKS_PER_CRAFT = 40;
    private static final int MAX_RECIPES_LISTED = 100;
    private static final int INVENTORY_GRID = 2;

    private ContainerTools() {}

    static List<Tool> all() {
        return List.of(
                Tool.named("click_slot", "Clicks a slot in the current menu, using the slot numbers from screen_state. "
                                + "This covers anything the other tools don't: moving items, chests, furnaces. "
                                + "With no screen open, it acts on your own inventory menu.")
                        .intArg("slot", "Menu slot number")
                        .optInt("button", "0 is left click, 1 is right click. For swap mode, the hotbar slot 0-8. Default 0.")
                        .optStr("mode", "pickup (default), quick_move (shift-click), swap, clone, throw, quick_craft or pickup_all")
                        .run(ContainerTools::clickSlot),

                Tool.named("close_screen", "Closes the open screen or container. Also resumes the game from the pause menu.")
                        .run(args -> Game.inWorld(ContainerTools::closeScreen)),

                Tool.named("list_recipes", "Crafting recipes you've unlocked. You unlock them by collecting ingredients, "
                                + "so this list grows as you play. needs_crafting_table marks the 3x3 ones. "
                                + "Smelting isn't listed: use a furnace with interact_block and click_slot.")
                        .optBool("craftable_only", "Only show what you have the ingredients for. Default true.")
                        .readOnly()
                        .run(ContainerTools::listRecipes),

                Tool.named("craft", "Crafts an item using an unlocked recipe. Works with no screen open for 2x2 recipes. "
                                + "For 3x3 recipes, first open a crafting table with interact_block. "
                                + "Leftover ingredients go back into your inventory.")
                        .strArg("item", "Item id to craft, for example oak_planks")
                        .optInt("count", "How many items you want at minimum. Default 1.")
                        .run(ContainerTools::craft));
    }

    private static Map<String, Object> clickSlot(Tool.Args args) {
        int slot = args.i("slot");
        int button = args.i("button", 0);
        ContainerInput mode = parseMode(args.s("mode", "pickup"));
        return ActionRunner.run(new OneShot(
                mc -> {
                    AbstractContainerMenu menu = mc.player.containerMenu;
                    if (slot < 0 || slot >= menu.slots.size()) {
                        throw new ToolError("This menu has slots 0 to " + (menu.slots.size() - 1) + ".");
                    }
                    mc.gameMode.handleContainerInput(menu.containerId, slot, button, mode, mc.player);
                },
                mc -> Json.obj(
                        "status", "done",
                        "slot_now", Describe.item(mc.player.containerMenu.getSlot(slot).getItem()),
                        "carried", Describe.item(mc.player.containerMenu.getCarried()))), ONE_SHOT_TICKS);
    }

    /**
     * Runs straight away rather than as an action: actions wait for game ticks, and the pause menu
     * stops them, so an action could never close it.
     */
    private static Map<String, Object> closeScreen(Minecraft mc) {
        if (mc.gui.screen() instanceof AbstractContainerScreen<?>) {
            mc.player.closeContainer();
        }
        mc.gui.setScreen(null);
        return Json.obj("status", "done", "screen", Describe.screenName(mc.gui.screen()));
    }

    private static ContainerInput parseMode(String mode) {
        try {
            return ContainerInput.valueOf(mode.toUpperCase(Locale.ROOT));
        } catch (IllegalArgumentException e) {
            throw new ToolError("Unknown click mode: " + mode);
        }
    }

    private static Map<String, Object> listRecipes(Tool.Args args) {
        boolean craftableOnly = args.b("craftable_only", true);
        return Game.inWorld(mc -> {
            StackedItemContents available = playerItems(mc.player);
            ContextMap context = SlotDisplayContext.fromLevel(mc.level);
            List<Map<String, Object>> recipes = new ArrayList<>();
            for (RecipeDisplayEntry recipe : knownRecipes(mc.player)) {
                boolean craftable = recipe.canCraft(available);
                if (!isCrafting(recipe) || (craftableOnly && !craftable)) {
                    continue;
                }
                for (ItemStack result : recipe.resultItems(context)) {
                    if (recipes.size() < MAX_RECIPES_LISTED) {
                        recipes.add(Json.obj(
                                "item", Describe.itemId(result.getItem()),
                                "makes", result.getCount(),
                                "have_ingredients", craftable,
                                "needs_crafting_table", fits(recipe, INVENTORY_GRID, INVENTORY_GRID) ? null : Boolean.TRUE));
                    }
                }
            }
            return Json.obj("recipes", recipes);
        });
    }

    private static Map<String, Object> craft(Tool.Args args) {
        Item item = Items.byId(args.s("item"));
        int count = Math.max(1, args.i("count", 1));
        RecipeDisplayEntry recipe = Game.inWorld(mc -> findRecipe(mc, item));
        return ActionRunner.run(new Craft(recipe, item, count), TICKS_PER_CRAFT * count);
    }

    /**
     * Checks the recipe fits this grid before anything moves, so a 3x3 recipe in the 2x2 grid fails
     * with a clear message instead of half-placing its ingredients.
     */
    private static RecipeDisplayEntry findRecipe(Minecraft mc, Item item) {
        LocalPlayer player = mc.player;
        if (!(player.containerMenu instanceof AbstractCraftingMenu menu)) {
            throw new ToolError("The open screen can't craft. Close it, or open a crafting table with interact_block.");
        }
        StackedItemContents available = playerItems(player);
        ContextMap context = SlotDisplayContext.fromLevel(mc.level);
        boolean known = false;
        boolean anyFits = false;
        boolean needsBiggerGrid = false;
        for (RecipeDisplayEntry recipe : knownRecipes(player)) {
            boolean makesItem = isCrafting(recipe)
                    && recipe.resultItems(context).stream().anyMatch(result -> result.getItem() == item);
            if (!makesItem) {
                continue;
            }
            known = true;
            boolean fitsHere = fits(recipe, menu.getGridWidth(), menu.getGridHeight());
            anyFits |= fitsHere;
            if (!recipe.canCraft(available)) {
                continue;
            }
            if (fitsHere) {
                return recipe;
            }
            needsBiggerGrid = true;
        }
        if (needsBiggerGrid) {
            throw new ToolError(Describe.itemId(item) + " needs a crafting table. Open one with interact_block, then craft again.");
        }
        throw new ToolError(known
                ? "You don't have the ingredients for " + Describe.itemId(item) + "."
                        + (anyFits ? "" : " It also needs a crafting table.")
                : "No unlocked crafting recipe makes " + Describe.itemId(item)
                        + ". Collect its ingredients to unlock it, or arrange it by hand with click_slot.");
    }

    /** Crafting table and inventory recipes, as opposed to furnace, stonecutter or smithing ones. */
    private static boolean isCrafting(RecipeDisplayEntry recipe) {
        return recipe.display() instanceof ShapedCraftingRecipeDisplay
                || recipe.display() instanceof ShapelessCraftingRecipeDisplay;
    }

    private static boolean fits(RecipeDisplayEntry recipe, int width, int height) {
        return switch (recipe.display()) {
            case ShapedCraftingRecipeDisplay shaped -> shaped.width() <= width && shaped.height() <= height;
            case ShapelessCraftingRecipeDisplay shapeless -> shapeless.ingredients().size() <= width * height;
            default -> false;
        };
    }

    private static List<RecipeDisplayEntry> knownRecipes(LocalPlayer player) {
        List<RecipeDisplayEntry> recipes = new ArrayList<>();
        for (RecipeCollection collection : player.getRecipeBook().getCollections()) {
            recipes.addAll(collection.getRecipes());
        }
        return recipes;
    }

    private static StackedItemContents playerItems(LocalPlayer player) {
        StackedItemContents contents = new StackedItemContents();
        player.getInventory().fillStackedContents(contents);
        return contents;
    }
}
