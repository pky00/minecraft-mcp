package mcmcp.tools;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.TimeoutException;
import com.mojang.blaze3d.platform.NativeImage;
import mcmcp.game.ActionRunner;
import mcmcp.game.Describe;
import mcmcp.game.EventLog;
import mcmcp.game.Game;
import mcmcp.game.TurnMode;
import mcmcp.mcp.Json;
import mcmcp.mcp.Tool;
import mcmcp.mcp.ToolError;
import net.minecraft.client.Minecraft;
import net.minecraft.client.Screenshot;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Direction;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.inventory.AbstractContainerMenu;
import net.minecraft.world.inventory.Slot;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.EntityHitResult;
import net.minecraft.world.phys.HitResult;

/** Tools that look at the game without changing it. They don't start an action, so in turn mode they cost no game time. */
final class SenseTools {
    private static final int ENTITY_RADIUS = 32;
    private static final int MAX_ENTITIES = 30;
    private static final int MAX_SCAN_RADIUS = 48;
    private static final int MAX_BLOCK_TYPES = 40;
    private static final int POSITIONS_PER_TYPE = 5;
    private static final int DAY_LENGTH_TICKS = 24000;
    private static final long SCREENSHOT_TIMEOUT_SECONDS = 15;
    private static final int MAX_DOWNSCALE = 8;

    private SenseTools() {}

    static List<Tool> all() {
        return List.of(
                Tool.named("observe", "Your position, health, hunger, held item, time of day, what you're looking at, "
                                + "any reflex running, and nearby entities.")
                        .readOnly()
                        .run(args -> Game.inWorld(SenseTools::observe)),

                Tool.named("scan_blocks", "Lists block types around you with counts and their nearest positions. "
                                + "Air is skipped. By default only exposed blocks are included, meaning ones with an open side, "
                                + "so this doesn't see through solid ground.")
                        .optInt("radius", "Search radius in blocks, up to 48. Default 16.")
                        .optStrList("ids", "Only report these block ids, for example [\"oak_log\", \"iron_ore\"]")
                        .optBool("exposed_only", "Default true. Setting false sees through solid blocks, which is cheating.")
                        .readOnly()
                        .run(SenseTools::scanBlocks),

                Tool.named("inventory", "Everything you're carrying. Slots 0-8 are the hotbar, 9-35 the main inventory, "
                                + "36-39 armor and 40 the off hand.")
                        .readOnly()
                        .run(args -> Game.inWorld(SenseTools::inventory)),

                Tool.named("screen_state", "The open screen and the slots of the current menu. "
                                + "Slot numbers here are the ones click_slot takes. They differ from inventory slot numbers.")
                        .readOnly()
                        .run(args -> Game.inWorld(SenseTools::screenState)),

                Tool.named("screenshot", "A picture of what's on the game window right now. The game also keeps a copy "
                                + "in its log folder, given as log_copy.")
                        .optInt("downscale", "Divide the width and height by this, 1 to 8. Default 1.")
                        .readOnly()
                        .run(SenseTools::screenshot));
    }

    private static Map<String, Object> observe(Minecraft mc) {
        LocalPlayer player = mc.player;
        ClientLevel level = mc.level;
        Inventory inventory = player.getInventory();
        return Json.obj(
                "position", Describe.pos(player.position()),
                "yaw", Describe.yaw(player.getYRot()),
                "pitch", Describe.round(player.getXRot()),
                "dimension", level.dimension().identifier().getPath(),
                "health", Describe.round(player.getHealth()),
                "max_health", Describe.round(player.getMaxHealth()),
                "food", player.getFoodData().getFoodLevel(),
                "air", player.getAirSupply(),
                "xp_level", player.experienceLevel,
                "on_ground", player.onGround(),
                "in_water", player.isInWater(),
                "selected_hotbar_slot", inventory.getSelectedSlot(),
                "held_item", Describe.item(inventory.getSelectedItem()),
                "time_of_day", level.getOverworldClockTime() % DAY_LENGTH_TICKS,
                "raining", level.isRaining(),
                "screen", Describe.screenName(mc.gui.screen()),
                "world_frozen", TurnMode.frozen(mc),
                "reflex_running", ActionRunner.reflexName(),
                "looking_at", lookingAt(mc),
                "nearby_entities", nearbyEntities(player, level));
    }

    private static Map<String, Object> lookingAt(Minecraft mc) {
        HitResult hit = mc.hitResult;
        if (hit instanceof BlockHitResult block && block.getType() == HitResult.Type.BLOCK) {
            return Json.obj(
                    "kind", "block",
                    "id", Describe.blockId(mc.level.getBlockState(block.getBlockPos())),
                    "position", Describe.pos(block.getBlockPos()),
                    "face", block.getDirection().getName());
        }
        if (hit instanceof EntityHitResult entity) {
            return Json.obj("kind", "entity", "entity", Describe.entity(entity.getEntity(), mc.player));
        }
        return Json.obj("kind", "nothing");
    }

    private static List<Map<String, Object>> nearbyEntities(LocalPlayer player, ClientLevel level) {
        List<Entity> nearby = new ArrayList<>();
        for (Entity entity : level.entitiesForRendering()) {
            if (entity != player && entity.distanceTo(player) <= ENTITY_RADIUS) {
                nearby.add(entity);
            }
        }
        nearby.sort(Comparator.comparingDouble(entity -> entity.distanceTo(player)));
        return nearby.stream().limit(MAX_ENTITIES).map(entity -> Describe.entity(entity, player)).toList();
    }

    private record Found(int x, int y, int z, double distanceSq) {}

    private static Map<String, Object> scanBlocks(Tool.Args args) {
        int radius = Math.clamp(args.i("radius", 16), 1, MAX_SCAN_RADIUS);
        boolean exposedOnly = args.b("exposed_only", true);
        Set<String> wanted = args.has("ids") ? normalise(args.strings("ids")) : null;
        return Game.inWorld(mc -> scan(mc, radius, exposedOnly, wanted));
    }

    private static Set<String> normalise(List<String> ids) {
        Set<String> out = new HashSet<>();
        ids.forEach(id -> out.add(id.replace("minecraft:", "")));
        return out;
    }

    private static Map<String, Object> scan(Minecraft mc, int radius, boolean exposedOnly, Set<String> wanted) {
        ClientLevel level = mc.level;
        BlockPos centre = mc.player.blockPosition();
        Map<String, List<Found>> found = new LinkedHashMap<>();
        Map<String, Integer> counts = new LinkedHashMap<>();
        int minY = Math.max(centre.getY() - radius, level.getMinY());
        int maxY = Math.min(centre.getY() + radius, level.getMaxY());

        for (int y = minY; y <= maxY; y++) {
            for (int x = centre.getX() - radius; x <= centre.getX() + radius; x++) {
                for (int z = centre.getZ() - radius; z <= centre.getZ() + radius; z++) {
                    BlockPos pos = new BlockPos(x, y, z);
                    if (!level.isLoaded(pos)) {
                        continue;
                    }
                    BlockState state = level.getBlockState(pos);
                    if (state.isAir()) {
                        continue;
                    }
                    String id = Describe.blockId(state);
                    if (wanted != null && !wanted.contains(id)) {
                        continue;
                    }
                    if (exposedOnly && !isExposed(level, pos)) {
                        continue;
                    }
                    counts.merge(id, 1, Integer::sum);
                    found.computeIfAbsent(id, key -> new ArrayList<>())
                            .add(new Found(x, y, z, pos.distSqr(centre)));
                }
            }
        }

        List<Map<String, Object>> blocks = new ArrayList<>();
        counts.entrySet().stream()
                .sorted(Map.Entry.comparingByValue(Comparator.reverseOrder()))
                .limit(MAX_BLOCK_TYPES)
                .forEach(entry -> blocks.add(Json.obj(
                        "id", entry.getKey(),
                        "count", entry.getValue(),
                        "nearest", nearest(found.get(entry.getKey())))));
        return Json.obj("center", Describe.pos(centre), "radius", radius, "blocks", blocks);
    }

    private static boolean isExposed(ClientLevel level, BlockPos pos) {
        for (Direction direction : Direction.values()) {
            if (!level.getBlockState(pos.relative(direction)).isSolidRender()) {
                return true;
            }
        }
        return false;
    }

    private static List<Map<String, Object>> nearest(List<Found> positions) {
        return positions.stream()
                .sorted(Comparator.comparingDouble(Found::distanceSq))
                .limit(POSITIONS_PER_TYPE)
                .map(found -> Json.obj("x", found.x, "y", found.y, "z", found.z))
                .toList();
    }

    private static Map<String, Object> inventory(Minecraft mc) {
        Inventory inventory = mc.player.getInventory();
        List<Map<String, Object>> items = new ArrayList<>();
        for (int slot = 0; slot < inventory.getContainerSize(); slot++) {
            ItemStack stack = inventory.getItem(slot);
            if (!stack.isEmpty()) {
                Map<String, Object> entry = new LinkedHashMap<>(Json.obj("slot", slot));
                entry.putAll(Describe.item(stack));
                items.add(entry);
            }
        }
        return Json.obj("selected_hotbar_slot", inventory.getSelectedSlot(), "items", items);
    }

    private static Map<String, Object> screenState(Minecraft mc) {
        AbstractContainerMenu menu = mc.player.containerMenu;
        List<Map<String, Object>> slots = new ArrayList<>();
        for (Slot slot : menu.slots) {
            if (slot.hasItem()) {
                Map<String, Object> entry = new LinkedHashMap<>(Json.obj("slot", slot.index));
                entry.putAll(Describe.item(slot.getItem()));
                slots.add(entry);
            }
        }
        return Json.obj(
                "screen", Describe.screenName(mc.gui.screen()),
                "title", mc.gui.screen() == null ? null : mc.gui.screen().getTitle().getString(),
                "menu_slot_count", menu.slots.size(),
                "carried", Describe.item(menu.getCarried()),
                "slots", slots);
    }

    /**
     * Uses the game's own screenshot code, and keeps a copy in the session's log folder.
     * NativeImage can only write to a file, not hand over PNG bytes, so we read the file back.
     * The game's own downscaling refuses sizes that don't divide evenly, so we resize ourselves.
     */
    private static Tool.Image screenshot(Tool.Args args) throws Exception {
        int downscale = Math.clamp(args.i("downscale", 1), 1, MAX_DOWNSCALE);
        CompletableFuture<byte[]> png = new CompletableFuture<>();
        Path file = Game.call(mc -> {
            Path target;
            try {
                target = EventLog.screenshotPath(mc);
            } catch (IOException e) {
                throw new ToolError("Couldn't create the screenshot folder: " + e.getMessage());
            }
            Screenshot.takeScreenshot(mc.gameRenderer.mainRenderTarget(), image -> {
                try (image) {
                    if (downscale == 1) {
                        image.writeToFile(target);
                    } else {
                        int width = Math.max(1, image.getWidth() / downscale);
                        int height = Math.max(1, image.getHeight() / downscale);
                        try (NativeImage small = new NativeImage(image.format(), width, height, false)) {
                            image.resizeSubRectTo(0, 0, image.getWidth(), image.getHeight(), small);
                            small.writeToFile(target);
                        }
                    }
                    png.complete(Files.readAllBytes(target));
                } catch (Exception e) {
                    png.completeExceptionally(e);
                }
            });
            return target;
        });
        try {
            return new Tool.Image(png.get(SCREENSHOT_TIMEOUT_SECONDS, TimeUnit.SECONDS),
                    Json.obj("status", "ok", "log_copy", file.toString()));
        } catch (TimeoutException e) {
            throw new ToolError("No screenshot arrived. Rendering may be stopped because the window is minimized.");
        }
    }
}
