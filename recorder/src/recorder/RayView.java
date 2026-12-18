package recorder;

import java.io.ByteArrayOutputStream;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.tags.BlockTags;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.level.BlockGetter;
import net.minecraft.world.level.ClipContext;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.HitResult;
import net.minecraft.world.phys.Vec3;
import net.minecraft.world.phys.shapes.CollisionContext;

/**
 * What the player sees, as numbers instead of pixels. A grid of rays is cast from the eye through
 * the view, one per cell, and each ray reports what it hit: which block, how far away, which face,
 * and whether a mob or other entity was in front of it. Where a cell sits in the grid says which
 * direction its ray went, so angles don't need storing.
 *
 * The view is always the same shape, 16:9 and 70 degrees tall, whatever your window and FOV
 * setting are, so the brain's eyes don't change when you resize the window.
 *
 * Each cell is 8 bytes: block number, distance to it, the face that was hit, entity type plus one
 * (0 for none) and the distance to that entity. Distances are in 256ths of a block.
 *
 * It is done in two steps. {@link #look} runs on the game's thread and notes where the eye is,
 * where it points and where the mobs are. {@link #write} casts the rays, which is the slow part,
 * and runs on {@link RayThread}. Blocks are safe to read from there: the game keeps its chunks in a
 * table made for reading from any thread. The one thing it won't give another thread is a block's
 * extra data, so a shulker box that is open and a block that a piston is moving are seen as whole
 * blocks.
 */
final class RayView {
    static final int WIDTH = 32;
    static final int HEIGHT = 18;
    static final int CELL_BYTES = 8;
    private static final double FOV_DEGREES = 70;
    private static final double ASPECT = 16.0 / 9.0;
    /** Rays stop here. Further things read as nothing, like fog. */
    private static final double MAX_DISTANCE = 48;
    private static final double DISTANCE_STEPS_PER_BLOCK = 256;
    /** The distance written when a ray hits nothing. */
    private static final int NOTHING = 0xFFFF;
    private static final int NO_FACE = 6;
    /** Recordings from before menus were recorded have a 1 here, and nothing about items. */
    private static final byte[] HEADER_MAGIC = "MCBRHDR2".getBytes(StandardCharsets.US_ASCII);
    private static final int HEADER_FIXED_BYTES = 44;

    private static final int IS_LOG = 1;
    private static final int IS_LEAVES = 2;
    private static final int IS_AIR = 4;
    private static final int IS_FLUID = 8;

    private RayView() {}

    /** A mob or other entity as it stood at one tick: its box, and its type's number. */
    record Body(AABB box, int number) {}

    /** All that casting the rays needs to know about one tick. Nothing in it changes afterwards but the blocks. */
    record Scene(BlockGetter level, Vec3 eye, float yaw, float pitch, boolean eyeInFluid, CollisionContext viewer, List<Body> near) {}

    /** Notes what the rays need to know about this tick. Game thread only, and quick. */
    static Scene look(Minecraft mc) {
        LocalPlayer player = mc.player;
        ClientLevel level = mc.level;
        Vec3 eye = player.getEyePosition();
        boolean eyeInFluid = !level.getFluidState(BlockPos.containing(eye)).isEmpty();
        return new Scene(level, eye, player.getYRot(), player.getXRot(), eyeInFluid,
                CollisionContext.of(player), bodiesWithinRange(level, player));
    }

    /** Casts the grid of rays and writes its cells, row by row from the top left. Any thread. */
    static void write(Scene scene, ByteBuffer out) {
        BlockGetter level = scene.level();
        Vec3 eye = scene.eye();

        // The view's own axes. Yaw 0 looks south (+z) and grows turning right; pitch grows looking down.
        double yaw = Math.toRadians(scene.yaw());
        double pitch = Math.toRadians(scene.pitch());
        Vec3 forward = new Vec3(-Math.sin(yaw) * Math.cos(pitch), -Math.sin(pitch), Math.cos(yaw) * Math.cos(pitch));
        Vec3 right = new Vec3(-Math.cos(yaw), 0, -Math.sin(yaw));
        Vec3 up = right.cross(forward);
        double halfHeight = Math.tan(Math.toRadians(FOV_DEGREES / 2));
        double halfWidth = halfHeight * ASPECT;

        // Water and lava are surfaces you see, unless your eyes are inside them.
        ClipContext.Fluid fluid = scene.eyeInFluid() ? ClipContext.Fluid.NONE : ClipContext.Fluid.ANY;
        List<Body> near = scene.near();
        int air = BuiltInRegistries.BLOCK.getId(Blocks.AIR);

        for (int row = 0; row < HEIGHT; row++) {
            double v = (1 - 2 * (row + 0.5) / HEIGHT) * halfHeight;
            for (int column = 0; column < WIDTH; column++) {
                double u = (2 * (column + 0.5) / WIDTH - 1) * halfWidth;
                Vec3 direction = forward.add(right.scale(u)).add(up.scale(v)).normalize();
                Vec3 end = eye.add(direction.scale(MAX_DISTANCE));

                int block = air;
                int distance = NOTHING;
                int face = NO_FACE;
                double nearest = MAX_DISTANCE;
                BlockHitResult hit = level.clip(new ClipContext(eye, end, ClipContext.Block.VISUAL, fluid, scene.viewer()));
                if (hit.getType() == HitResult.Type.BLOCK) {
                    nearest = hit.getLocation().distanceTo(eye);
                    block = BuiltInRegistries.BLOCK.getId(level.getBlockState(hit.getBlockPos()).getBlock());
                    distance = steps(nearest);
                    face = hit.getDirection().get3DDataValue();
                }

                int entity = 0;
                int entityDistance = NOTHING;
                for (Body other : near) {
                    Optional<Vec3> point = other.box().clip(eye, end);
                    if (point.isPresent()) {
                        double away = point.get().distanceTo(eye);
                        if (away < nearest) {
                            nearest = away;
                            entity = other.number() + 1;
                            entityDistance = steps(away);
                        }
                    }
                }
                out.putShort((short) block).putShort((short) distance).put((byte) face)
                        .put((byte) entity).putShort((short) entityDistance);
            }
        }
    }

    /** An entity type's number, kept to what fits in a cell's one byte after adding one. */
    static int entityNumber(Entity entity) {
        return Math.min(BuiltInRegistries.ENTITY_TYPE.getId(entity.getType()), 254);
    }

    private static int steps(double distance) {
        return (int) Math.min(Math.round(distance * DISTANCE_STEPS_PER_BLOCK), NOTHING - 1);
    }

    private static List<Body> bodiesWithinRange(ClientLevel level, LocalPlayer player) {
        List<Body> near = new ArrayList<>();
        // Bounding boxes can reach a little past an entity's own position.
        double reach = MAX_DISTANCE + 4;
        for (Entity entity : level.entitiesForRendering()) {
            if (entity != player && !entity.isSpectator() && entity.distanceToSqr(player) < reach * reach) {
                near.add(new Body(entity.getBoundingBox(), entityNumber(entity)));
            }
        }
        return near;
    }

    /**
     * What the brain needs to read the records that follow: the grid's shape, the size of a
     * record, and the game's tables of block, entity and item names, so a number in a record can be
     * turned back into a name. Each block also gets a byte of flags (log, leaves, air, fluid).
     * Built inside a world, because the game only knows which blocks are logs once one is loaded.
     */
    static byte[] header(double reach, int recordBytes) {
        int blocks = BuiltInRegistries.BLOCK.size();
        int entities = BuiltInRegistries.ENTITY_TYPE.size();
        int items = BuiltInRegistries.ITEM.size();
        byte[] flags = new byte[blocks];
        ByteArrayOutputStream names = new ByteArrayOutputStream();
        for (int i = 0; i < blocks; i++) {
            Block block = BuiltInRegistries.BLOCK.byId(i);
            BlockState state = block.defaultBlockState();
            flags[i] = (byte) ((state.is(BlockTags.LOGS) ? IS_LOG : 0)
                    | (state.is(BlockTags.LEAVES) ? IS_LEAVES : 0)
                    | (state.isAir() ? IS_AIR : 0)
                    | (state.getFluidState().isEmpty() ? 0 : IS_FLUID));
            writeName(names, BuiltInRegistries.BLOCK.getKey(block));
        }
        for (int i = 0; i < entities; i++) {
            EntityType<?> type = BuiltInRegistries.ENTITY_TYPE.byId(i);
            writeName(names, BuiltInRegistries.ENTITY_TYPE.getKey(type));
        }
        for (int i = 0; i < items; i++) {
            writeName(names, BuiltInRegistries.ITEM.getKey(BuiltInRegistries.ITEM.byId(i)));
        }

        int total = HEADER_FIXED_BYTES + flags.length + names.size();
        ByteBuffer out = ByteBuffer.allocate(total).order(ByteOrder.LITTLE_ENDIAN);
        out.put(HEADER_MAGIC).putInt(total).putInt(recordBytes)
                .putShort((short) WIDTH).putShort((short) HEIGHT)
                .putFloat((float) FOV_DEGREES).putFloat((float) ASPECT).putFloat((float) MAX_DISTANCE)
                .putFloat((float) reach)
                .putShort((short) blocks).putShort((short) entities)
                .putShort((short) items).putShort((short) Menus.SLOTS)
                .put(flags).put(names.toByteArray());
        return out.array();
    }

    /** One length byte, then the name. Vanilla names are written without the minecraft: prefix. */
    private static void writeName(ByteArrayOutputStream out, Identifier id) {
        String name = id.getNamespace().equals("minecraft") ? id.getPath() : id.toString();
        byte[] bytes = name.getBytes(StandardCharsets.UTF_8);
        int length = Math.min(bytes.length, 255);
        out.write(length);
        out.write(bytes, 0, length);
    }
}
