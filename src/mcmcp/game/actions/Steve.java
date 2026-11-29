package mcmcp.game.actions;

import com.mojang.blaze3d.platform.NativeImage;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;
import mcmcp.game.Action;
import mcmcp.game.Aim;
import mcmcp.game.Controls;
import mcmcp.game.Describe;
import mcmcp.game.TickRate;
import mcmcp.mcp.Json;
import mcmcp.steve.SteveLink;
import net.minecraft.client.Minecraft;
import net.minecraft.client.Screenshot;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.util.Mth;

/**
 * Hands the controls to STEVE-1 for a while. STEVE-1 is a model that plays from the screen the
 * way a person does: it sees a picture and chooses keys and a mouse movement, 20 times a second.
 * It runs in a separate program, the worker, and {@link SteveLink} carries frames and actions
 * between the two.
 *
 * Each game tick this captures the screen for the worker. Whenever the worker's next action
 * arrives, on any frame, it's applied at once. STEVE-1 learned in a simulator that waited for it,
 * so it always got one action per tick. Here the game doesn't wait, and with the game open the
 * model needs longer than a 50 ms tick. So while it runs, the world is slowed to the pace the
 * model keeps up with, see {@link #noteStepTime}. The view is also set to what the model was
 * trained on, a 16:9 picture 70 degrees tall at full brightness. Both are put back afterwards.
 *
 * Not supported yet: the inventory and crafting screens. STEVE-1 moves a cursor to use them, and
 * there's no cursor control here, so the inventory key is ignored and any container it opens is closed.
 */
public final class Steve implements Action {
    /** What the simulator renders, before the model's own downscale to 128x128. */
    private static final int FRAME_WIDTH = 640;
    private static final int FRAME_HEIGHT = 360;
    private static final int TRAINED_FOV = 70;
    /** The widest the game's FOV setting goes. */
    private static final int MAX_FOV = 110;
    private static final double FULL_BRIGHTNESS = 1.0;
    /** STEVE-1's own default for how strongly the prompt steers it. */
    private static final double PROMPT_STRENGTH = 6.0;
    private static final int WORKER_WAIT_TICKS = 100;
    private static final double WIDE_SCREEN = 16.0 / 9.0;
    private static final double NORMAL_TICK_MS = 50;
    /** The slowest the world is taken: 4 ticks a second. */
    private static final double SLOWEST_TICK_MS = 250;
    /** How much longer a tick is made than the slowest recent step, so one that runs a little long still fits. */
    private static final double HEADROOM = 1.15;
    private static final int STEPS_REMEMBERED = 20;
    private static final int REPACE_EVERY_STEPS = 5;
    /** A step this long means the game was paused or stalled, which says nothing about the model's speed. */
    private static final double STALLED_STEP_MS = 1000;
    /** The tick length the last run settled on, as the starting point for the next one. */
    private static double lastTickMs = 100;
    private static final List<String> KEYS =
            List.of("forward", "back", "left", "right", "jump", "sneak", "sprint", "attack", "use");

    private final String prompt;
    private final int ticksToRun;
    private final Set<String> held = new HashSet<>();
    private SteveLink.Job job;
    private int ticks;
    private int steps;
    private int missedTicks;
    private boolean actedSinceLastTick;
    private final double[] recentStepMs = new double[STEPS_REMEMBERED];
    private int stepsTimed;
    private double totalStepMs;
    private long frameSentNanos;
    private long startedNanos;
    private boolean canSetPace;
    private float savedTickRate;
    private float tickRate;
    private int savedFov;
    private double savedGamma;
    private boolean mouseWasGrabbed;
    private int viewWidth;
    private int viewHeight;
    private String viewNote;

    public Steve(String prompt, int ticksToRun) {
        this.prompt = prompt;
        this.ticksToRun = ticksToRun;
    }

    @Override
    public Map<String, Object> tick(Minecraft mc) {
        if (job == null) {
            begin(mc);
        }
        ticks++;
        if (!SteveLink.taken()) {
            if (ticks > WORKER_WAIT_TICKS) {
                return Json.obj("status", "no_worker",
                        "note", "The STEVE-1 worker didn't pick the job up. Ask the user to start it with steve\\run.cmd.");
            }
            return null;
        }
        if (ticks > ticksToRun) {
            return result(mc, "done");
        }
        if (mc.gui.screen() instanceof AbstractContainerScreen<?>) {
            mc.player.closeContainer();
            mc.gui.setScreen(null);
        }
        if (actedSinceLastTick) {
            // The picture captured below is the one the model's next action answers.
            frameSentNanos = System.nanoTime();
        } else if (steps > 0) {
            missedTicks++;
        }
        actedSinceLastTick = false;
        // The game lets go of keys by itself, for example when a screen closes.
        held.forEach(name -> Controls.key(mc.options, name).setDown(true));
        matchView(mc);
        capture(mc);
        return null;
    }

    /** Runs every frame, not just every tick, so an action is applied the moment it arrives. */
    @Override
    public void frame(Minecraft mc) {
        if (job == null) {
            return;
        }
        Map<String, Object> action = SteveLink.takeAction();
        if (action != null) {
            apply(mc, action);
        }
    }

    /** A reflex had the controls, so the step that was under way took far longer than the model needs. */
    @Override
    public void resume(Minecraft mc) {
        frameSentNanos = 0;
    }

    @Override
    public void stop(Minecraft mc) {
        if (job == null) {
            return;
        }
        SteveLink.end();
        TickRate.set(mc, savedTickRate);
        mc.options.fov().set(savedFov);
        mc.options.gamma().set(savedGamma);
        Controls.setMouseGrabbedFlag(mc.mouseHandler, mouseWasGrabbed);
    }

    private void begin(Minecraft mc) {
        savedFov = mc.options.fov().get();
        savedGamma = mc.options.gamma().get();
        mouseWasGrabbed = mc.mouseHandler.isMouseGrabbed();
        mc.options.gamma().set(FULL_BRIGHTNESS);
        matchView(mc);
        startedNanos = System.nanoTime();
        canSetPace = TickRate.canSet(mc);
        savedTickRate = TickRate.get(mc);
        tickRate = savedTickRate;
        setTickLength(mc, lastTickMs);
        job = SteveLink.start(prompt, PROMPT_STRENGTH);
    }

    /**
     * Keeps the world's pace matched to the model's. A step is the time from capturing a picture
     * to applying the action chosen from it, and it has to fit inside one tick for the model to
     * get one action per tick. So the tick is made a little longer than the slowest recent step,
     * and never shorter than the game's normal 50 ms.
     */
    private void noteStepTime(Minecraft mc, double stepMs) {
        if (stepMs > STALLED_STEP_MS) {
            return;
        }
        recentStepMs[stepsTimed % STEPS_REMEMBERED] = stepMs;
        stepsTimed++;
        totalStepMs += stepMs;
        if (stepsTimed % REPACE_EVERY_STEPS == 0) {
            double slowest = 0;
            for (int i = 0; i < Math.min(stepsTimed, STEPS_REMEMBERED); i++) {
                slowest = Math.max(slowest, recentStepMs[i]);
            }
            setTickLength(mc, slowest * HEADROOM);
        }
    }

    private void setTickLength(Minecraft mc, double tickMs) {
        if (!canSetPace) {
            return;
        }
        lastTickMs = Mth.clamp(tickMs, NORMAL_TICK_MS, SLOWEST_TICK_MS);
        // Rounded down to half a tick a second, so small changes in step time don't keep resetting it.
        float rate = (float) (Math.floor(2 * 1000 / lastTickMs) / 2);
        if (rate != tickRate) {
            tickRate = rate;
            TickRate.set(mc, rate);
        }
    }

    /**
     * Sets the game's FOV so that the 16:9 slice the model is sent is 70 degrees tall, as in its
     * training. The game's FOV is the angle from the top of the window to the bottom. In a window
     * taller than 16:9 the slice leaves out the top and bottom, which would make it a zoomed-in
     * view, so the FOV is widened by exactly as much as the slice takes away. A slice out of the
     * middle of a wider view is the same picture as a narrower view, so nothing is distorted.
     * Checked every tick, in case the window is resized during a run.
     */
    private void matchView(Minecraft mc) {
        int width = mc.getWindow().getWidth();
        int height = mc.getWindow().getHeight();
        if (width == viewWidth && height == viewHeight) {
            return;
        }
        viewWidth = width;
        viewHeight = height;
        int fov = TRAINED_FOV;
        viewNote = null;
        int sliceHeight = Math.min(height, width * 9 / 16);
        if (sliceHeight > 0 && sliceHeight < height) {
            double halfTrained = Math.toRadians(TRAINED_FOV / 2.0);
            double needed = Math.toDegrees(2 * Math.atan(Math.tan(halfTrained) * height / sliceHeight));
            fov = (int) Math.min(Math.round(needed), MAX_FOV);
            if ((double) width / height < WIDE_SCREEN - 0.05) {
                boolean tooTall = needed > MAX_FOV + 0.5;
                viewNote = "The window is " + width + "x" + height + ", taller than the 16:9 view the model was "
                        + "trained on, so it was sent the middle slice, " + (tooTall ? "zoomed in and " : "")
                        + "without the hotbar. A 16:9 window will work better.";
            }
        }
        mc.options.fov().set(fov);
    }

    private void apply(Minecraft mc, Map<String, Object> action) {
        LocalPlayer player = mc.player;
        Aim.release();
        for (String name : KEYS) {
            boolean down = isOn(action, name);
            if (down) {
                held.add(name);
            } else {
                held.remove(name);
            }
            Controls.key(mc.options, name).setDown(down);
        }
        // The game only keeps breaking a block while it thinks the mouse is grabbed.
        Controls.setMouseGrabbedFlag(mc.mouseHandler, true);
        if (action.get("camera") instanceof List<?> camera && camera.size() == 2) {
            float pitch = ((Number) camera.get(0)).floatValue();
            float yaw = ((Number) camera.get(1)).floatValue();
            player.setXRot(Mth.clamp(player.getXRot() + pitch, -90f, 90f));
            player.setYRot(player.getYRot() + yaw);
        }
        for (int slot = 1; slot <= 9; slot++) {
            if (isOn(action, "hotbar." + slot)) {
                player.getInventory().setSelectedSlot(slot - 1);
            }
        }
        if (isOn(action, "drop")) {
            mc.gameMode.dropItem(player, false);
        }
        if (frameSentNanos != 0) {
            noteStepTime(mc, (System.nanoTime() - frameSentNanos) / 1e6);
            frameSentNanos = 0;
        }
        steps++;
        actedSinceLastTick = true;
    }

    private static boolean isOn(Map<String, Object> action, String name) {
        return action.get(name) instanceof Number number && number.intValue() == 1;
    }

    /** Reads the screen back, crops the middle to 16:9, shrinks it and hands it over as RGB bytes. */
    private void capture(Minecraft mc) {
        long capture = SteveLink.nextCapture();
        Screenshot.takeScreenshot(mc.gameRenderer.mainRenderTarget(), image -> {
            try (image) {
                int width = image.getWidth();
                int height = image.getHeight();
                int cropWidth = Math.min(width, height * 16 / 9);
                int cropHeight = Math.min(height, width * 9 / 16);
                try (NativeImage small = new NativeImage(image.format(), FRAME_WIDTH, FRAME_HEIGHT, false)) {
                    image.resizeSubRectTo((width - cropWidth) / 2, (height - cropHeight) / 2, cropWidth, cropHeight, small);
                    int[] pixels = small.getPixelsABGR();
                    byte[] rgb = new byte[pixels.length * 3];
                    for (int i = 0; i < pixels.length; i++) {
                        int pixel = pixels[i];
                        rgb[i * 3] = (byte) pixel;
                        rgb[i * 3 + 1] = (byte) (pixel >> 8);
                        rgb[i * 3 + 2] = (byte) (pixel >> 16);
                    }
                    SteveLink.frame(capture, rgb);
                }
            } catch (RuntimeException e) {
                System.err.println("[minecraft-mcp] STEVE-1 frame capture failed: " + e);
            }
        });
    }

    private Map<String, Object> result(Minecraft mc, String status) {
        double gameSeconds = ticks / 20.0;
        double realSeconds = (System.nanoTime() - startedNanos) / 1e9;
        String paceNote = canSetPace ? null
                : "This isn't a singleplayer world, so the game couldn't be slowed to the model's pace.";
        return Json.obj(
                "status", status,
                "prompt", prompt,
                // Game time. The world ran slower than normal, so the clock says real_seconds.
                "seconds", Describe.round(gameSeconds),
                "real_seconds", Describe.round(realSeconds),
                "game_speed", realSeconds > 0 ? Describe.round(gameSeconds / realSeconds) : null,
                "model_steps", steps,
                // Ticks where the model's answer came too late, so the previous keys stayed down.
                "missed_ticks", missedTicks,
                // From capturing a picture to applying the action chosen from it, on average.
                "step_ms", stepsTimed > 0 ? Describe.round(totalStepMs / stepsTimed) : null,
                "position", Describe.pos(mc.player.position()),
                "note", viewNote == null ? paceNote : paceNote == null ? viewNote : viewNote + " " + paceNote);
    }
}
