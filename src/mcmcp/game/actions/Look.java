package mcmcp.game.actions;

import java.util.Map;
import mcmcp.game.Action;
import mcmcp.game.Aim;
import mcmcp.game.Describe;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.world.phys.Vec3;

/** Turns smoothly to face a point or a direction, and finishes once it gets there. */
public final class Look implements Action {
    private final Vec3 point;
    private final float yaw;
    private final float pitch;

    private Look(Vec3 point, float yaw, float pitch) {
        this.point = point;
        this.yaw = yaw;
        this.pitch = pitch;
    }

    public static Look at(Vec3 point) {
        return new Look(point, 0, 0);
    }

    public static Look direction(float yaw, float pitch) {
        return new Look(null, yaw, pitch);
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        LocalPlayer player = mc.player;
        if (point != null) {
            Aim.at(player, point);
        } else {
            Aim.face(yaw, pitch);
        }
        if (!Aim.settled(player)) {
            return null;
        }
        return Json.obj(
                "status", "done",
                "yaw", Describe.yaw(player.getYRot()),
                "pitch", Describe.round(player.getXRot()));
    }
}
