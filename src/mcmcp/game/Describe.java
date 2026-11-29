package mcmcp.game;

import java.util.Map;
import mcmcp.mcp.Json;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.util.Mth;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.item.ItemEntity;
import net.minecraft.world.entity.monster.Enemy;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.Vec3;

/** Turns game objects into the small JSON shapes the agent reads. */
public final class Describe {
    private Describe() {}

    public static double round(double value) {
        return Math.round(value * 100.0) / 100.0;
    }

    /** The game lets yaw grow past 360 as you keep turning. This brings it back to -180 to 180. */
    public static double yaw(float yaw) {
        return round(Mth.wrapDegrees(yaw));
    }

    public static Map<String, Object> pos(BlockPos pos) {
        return Json.obj("x", pos.getX(), "y", pos.getY(), "z", pos.getZ());
    }

    public static Map<String, Object> pos(Vec3 pos) {
        return Json.obj("x", round(pos.x), "y", round(pos.y), "z", round(pos.z));
    }

    public static String blockId(BlockState state) {
        return shortId(BuiltInRegistries.BLOCK.getKey(state.getBlock()));
    }

    public static String itemId(Item item) {
        return shortId(BuiltInRegistries.ITEM.getKey(item));
    }

    public static Map<String, Object> item(ItemStack stack) {
        if (stack.isEmpty()) {
            return null;
        }
        return Json.obj(
                "id", itemId(stack.getItem()),
                "count", stack.getCount(),
                "durability_left", stack.isDamageableItem() ? stack.getMaxDamage() - stack.getDamageValue() : null);
    }

    public static String entityType(Entity entity) {
        return shortId(BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType()));
    }

    /** Just enough to name an entity and act on it. */
    public static Map<String, Object> entityRef(Entity entity) {
        return Json.obj("entity_id", entity.getId(), "type", entityType(entity));
    }

    public static Map<String, Object> entity(Entity entity, LocalPlayer viewer) {
        return Json.obj(
                "entity_id", entity.getId(),
                "type", entityType(entity),
                "name", entity instanceof Player ? entity.getName().getString() : null,
                "position", pos(entity.position()),
                "distance", round(entity.distanceTo(viewer)),
                "hostile", entity instanceof Enemy ? Boolean.TRUE : null,
                "health", entity instanceof LivingEntity living ? (Object) round(living.getHealth()) : null,
                "item", entity instanceof ItemEntity dropped ? item(dropped.getItem()) : null);
    }

    public static String screenName(Screen screen) {
        return screen == null ? null : screen.getClass().getSimpleName();
    }

    /** Vanilla ids are shown without the minecraft: prefix, and inputs work without it too. */
    private static String shortId(Identifier id) {
        return id.getNamespace().equals("minecraft") ? id.getPath() : id.toString();
    }
}
