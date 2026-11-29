package mcmcp.game.actions;

import java.util.List;
import java.util.Map;
import mcmcp.game.Action;
import mcmcp.game.Controls;
import mcmcp.mcp.Json;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;

/**
 * Holds keys for a number of ticks. With no keys, this is simply waiting. Keys are set again every
 * tick because the game releases them on its own, for example when a screen opens or closes.
 */
public final class HoldKeys implements Action {
    private final List<String> keys;
    private final int ticks;
    private final boolean interruptOnDamage;
    private boolean mouseWasGrabbed;
    private boolean forcedMouseFlag;
    private int elapsed;

    public HoldKeys(List<String> keys, int ticks, boolean interruptOnDamage) {
        this.keys = keys;
        this.ticks = ticks;
        this.interruptOnDamage = interruptOnDamage;
    }

    @Override
    public boolean interruptOnDamage() {
        return interruptOnDamage;
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        if (elapsed >= ticks) {
            return Json.obj("status", "done");
        }
        if (keys.contains("attack") && !forcedMouseFlag) {
            mouseWasGrabbed = mc.mouseHandler.isMouseGrabbed();
            forcedMouseFlag = true;
        }
        if (forcedMouseFlag) {
            Controls.setMouseGrabbedFlag(mc.mouseHandler, true);
        }
        for (String name : keys) {
            KeyMapping key = Controls.key(mc.options, name);
            key.setDown(true);
        }
        elapsed++;
        return null;
    }

    @Override
    public void stop(Minecraft mc) {
        if (forcedMouseFlag) {
            Controls.setMouseGrabbedFlag(mc.mouseHandler, mouseWasGrabbed);
        }
    }
}
