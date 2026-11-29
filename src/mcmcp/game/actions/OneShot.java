package mcmcp.game.actions;

import java.util.Map;
import java.util.function.Consumer;
import java.util.function.Function;
import mcmcp.game.Action;
import net.minecraft.client.Minecraft;

/**
 * Does one thing, waits a few ticks for the server to respond, then reports. Going through the
 * action runner means the world also runs during those ticks, even in turn mode.
 */
public final class OneShot implements Action {
    private static final int SETTLE_TICKS = 3;

    private final Consumer<Minecraft> act;
    private final Function<Minecraft, Map<String, Object>> report;
    private int elapsed;

    public OneShot(Consumer<Minecraft> act, Function<Minecraft, Map<String, Object>> report) {
        this.act = act;
        this.report = report;
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        if (elapsed == 0) {
            act.accept(mc);
        }
        return elapsed++ >= SETTLE_TICKS ? report.apply(mc) : null;
    }
}
