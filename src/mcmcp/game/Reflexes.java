package mcmcp.game;

import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ThreadLocalRandom;
import java.util.concurrent.TimeUnit;
import mcmcp.game.actions.Attack;
import mcmcp.game.actions.Eat;
import mcmcp.game.actions.Fight;
import mcmcp.game.actions.Flee;
import mcmcp.game.actions.Glance;
import mcmcp.game.actions.Surface;
import mcmcp.mcp.Json;
import mcmcp.mcp.ToolError;
import com.mojang.blaze3d.platform.InputConstants;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.gui.screens.inventory.AbstractContainerScreen;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.Mob;
import net.minecraft.world.entity.NeutralMob;
import net.minecraft.world.entity.TamableAnimal;
import net.minecraft.world.entity.monster.Creeper;
import net.minecraft.world.entity.player.Player;

/**
 * Quick reactions that don't wait for the agent, which only thinks between tool calls and is far
 * too slow for a fight. In the diamond test a zombie took the player from 17 health to dead in
 * seven seconds while the agent was still calling observe.
 *
 * fight: hits back at whatever hits you, and at hostile mobs that come within three blocks.
 * flee: runs from creepers, from mobs too strong to fight, from fights without a real weapon,
 * and from any fight when health is low.
 * eat: eats when hungry and nothing hostile is near.
 * swim: swims up when you're running out of air, and finds the nearest air if a ceiling is in the way.
 * look_around: glances around while idle, as a person would, then looks back.
 *
 * fight, flee and eat pause the agent's current action and resume it after. They only act while
 * an agent is playing: from its first tool call until you touch the keyboard or mouse in the game,
 * and again from its next call. So they keep the player alive however long the agent stays quiet,
 * and never take over when
 * you play yourself. Game thread only, except where noted.
 */
public final class Reflexes {
    public static final List<String> NAMES = List.of("fight", "flee", "eat", "swim", "look_around");

    /** Four hearts. At three, one more zombie hit left too little to get away in testing. */
    private static final float LOW_HEALTH = 8;
    /** Ticks after the game grabs or releases the mouse in which cursor movement is the game's own. */
    private static final int CURSOR_SETTLE_TICKS = 2;
    private static final double THREAT_RADIUS = 16;
    private static final double THREATENED_DISTANCE = 6;
    private static final double FIGHT_BACK_DISTANCE = 10;
    private static final double CLOSE_HOSTILE_DISTANCE = 3;
    private static final double CREEPER_DISTANCE = 6;
    private static final double LIT_CREEPER_DISTANCE = 10;
    /**
     * Below this, run rather than fight. Bare hands are 2 and a wooden pickaxe 2.4: a zombie
     * takes 20 hits, and in testing a bare-handed fight with a spider cost four hearts. Any sword
     * or axe beats it.
     */
    private static final double MIN_WEAPON_DPS = 4;
    /** A mob this nearly dead is worth finishing even without a weapon. */
    private static final float FINISH_OFF_HEALTH = 6;
    /** Iron golems, ravagers and wardens: run, don't fight. */
    private static final float STRONG_MOB_HEALTH = 40;
    private static final int ATTACK_MEMORY_TICKS = 60;
    private static final int HUNGRY_FOOD = 14;
    private static final int STARVING_FOOD = 6;
    /** Health only comes back on its own at 18 food or more. */
    private static final int REGEN_FOOD = 18;
    private static final double SAFE_TO_EAT_DISTANCE = 10;
    private static final int IDLE_TICKS_BEFORE_EATING = 20;
    private static final int RETRY_EAT_TICKS = 200;
    private static final int CORNERED_TICKS = 60;
    private static final double SWIM_UP_BELOW_AIR = 2.0 / 3;
    /** By half air, jumping clearly isn't working, probably because of a ceiling: go and find air. */
    private static final double FIND_AIR_BELOW_AIR = 0.5;
    private static final int FIND_AIR_TICKS = 300;
    private static final int TRAPPED_TICKS = 40;
    /** No glancing within this long of a tool call, so a look_at then screenshot isn't spoiled. */
    private static final long QUIET_AFTER_CALL_NANOS = TimeUnit.SECONDS.toNanos(3);
    private static final double GLANCE_TARGET_DISTANCE = 16;

    private static final int FIGHT_TICKS = 300;
    private static final int FLEE_TICKS = 160;
    private static final int EAT_TICKS = 100;
    private static final int GLANCE_TICKS = 100;

    private static final Set<String> enabled = ConcurrentHashMap.newKeySet();

    static {
        enabled.addAll(NAMES);
    }

    private static boolean swimHeld;
    private static boolean swimReported;
    private static int idleTicks;
    private static int nextGlanceAt = glanceGap();
    private static int eatCooldown;
    private static int corneredCooldown;
    private static int trappedCooldown;
    private static double lastMouseX = Double.NaN;
    private static double lastMouseY;
    private static boolean lastMouseGrabbed;
    private static int cursorSettleTicks;
    /** A nanoTime. Starts as now, so reflexes begin with the agent's first call after the game is up. */
    private static long lastUserInputNanos = System.nanoTime();
    private static boolean wasArmed;

    private Reflexes() {}

    /** Safe from any thread. */
    public static Map<String, Object> states() {
        Map<String, Object> states = new LinkedHashMap<>();
        NAMES.forEach(name -> states.put(name, enabled.contains(name)));
        return states;
    }

    /** Turning a reflex off also stops it if it's running. */
    public static void set(Minecraft mc, String name, boolean on) {
        if (!NAMES.contains(name)) {
            throw new ToolError("Unknown reflex: " + name + ". They are " + String.join(", ", NAMES) + ".");
        }
        if (on) {
            enabled.add(name);
        } else {
            enabled.remove(name);
            ActionRunner.stopReflex(mc, name);
        }
    }

    private static boolean on(String name) {
        return enabled.contains(name);
    }

    /**
     * Armed while the agent is acting, or when its last call came after the last time you touched
     * the controls. There used to be a two-minute limit instead, and a player the agent had left
     * in deep water drowned 20 seconds after it ran out.
     */
    static boolean armed() {
        return ActionRunner.hasAgentAction() || AgentActivity.calledSince(lastUserInputNanos);
    }

    /**
     * Called by {@link Ticker} every tick: notices you pressing a bound key or mouse button, or
     * moving the mouse, while the game window has focus. This reads the real devices, which the
     * bot's own key presses don't touch, so only your hands count. Without focus nothing counts:
     * you can't be playing, and the cursor passing over the window on its way elsewhere isn't
     * you taking the controls. Also logs when the reflexes switch on or off.
     */
    static void watchForUser(Minecraft mc) {
        boolean moved = mouseMoved(mc);
        boolean input = mc.isWindowActive() && (moved
                || mc.mouseHandler.isLeftPressed() || mc.mouseHandler.isRightPressed() || mc.mouseHandler.isMiddlePressed()
                || anyBoundKeyHeld(mc));
        if (input) {
            lastUserInputNanos = System.nanoTime();
        }
        boolean armed = armed();
        if (armed != wasArmed) {
            EventLog.write(Json.obj("type", armed ? "reflexes_on" : "reflexes_off",
                    "reason", armed ? "the agent made a call" : "you took the controls"));
            wasArmed = armed;
        }
    }

    /**
     * Whether the cursor moved since the last tick because you moved the mouse. The game moves it
     * too: to the middle of the window whenever it grabs the mouse or lets it go, which happens
     * each time a screen opens or closes, including the ones the agent opens. That isn't you.
     */
    private static boolean mouseMoved(Minecraft mc) {
        double x = mc.mouseHandler.xpos();
        double y = mc.mouseHandler.ypos();
        boolean moved = !Double.isNaN(lastMouseX) && (x != lastMouseX || y != lastMouseY);
        lastMouseX = x;
        lastMouseY = y;
        boolean grabbed = mc.mouseHandler.isMouseGrabbed();
        if (grabbed != lastMouseGrabbed) {
            lastMouseGrabbed = grabbed;
            cursorSettleTicks = CURSOR_SETTLE_TICKS;
        }
        if (cursorSettleTicks > 0) {
            cursorSettleTicks--;
            return false;
        }
        boolean atMiddle = Math.abs(x - mc.getWindow().getScreenWidth() / 2.0) < 1
                && Math.abs(y - mc.getWindow().getScreenHeight() / 2.0) < 1;
        return moved && !atMiddle;
    }

    private static boolean anyBoundKeyHeld(Minecraft mc) {
        for (KeyMapping mapping : mc.options.keyMappings) {
            InputConstants.Key key = InputConstants.getKey(mapping.saveString());
            if (key.getType() == InputConstants.Type.KEYBOARD && key.getValue() > 0 && InputConstants.isKeyDown(key.getValue())) {
                return true;
            }
        }
        return false;
    }

    /** Creative and spectator players can't be hurt, so there's nothing to react to. */
    private static boolean vulnerable(LocalPlayer player) {
        return !player.getAbilities().invulnerable;
    }

    /** Called by {@link ActionRunner} when a reflex's action ends. */
    static void ended(String name, Map<String, Object> result) {
        Object outcome = result == null ? null : result.get("result");
        if (name.equals("eat")) {
            eatCooldown = "ate".equals(outcome) ? 0 : RETRY_EAT_TICKS;
        } else if (name.equals("swim") && "trapped".equals(outcome)) {
            trappedCooldown = TRAPPED_TICKS;
        } else if (name.equals("flee") && "cornered".equals(outcome)) {
            // Running didn't work, so let the fight reflex have a go.
            corneredCooldown = CORNERED_TICKS;
        }
    }

    /** Called by {@link Ticker} before any action ticks: lets go of jump if swim was holding it. */
    static void beforeActions(Minecraft mc) {
        if (swimHeld) {
            mc.options.keyJump.setDown(false);
            swimHeld = false;
        }
    }

    /**
     * Called by {@link Ticker} after actions tick. Swimming up is layered on top of whatever is
     * running rather than taking over, so a walk out of the water carries on while it rises.
     */
    static void afterActions(Minecraft mc) {
        LocalPlayer player = mc.player;
        boolean lowOnAir = player.isUnderWater() && player.getAirSupply() < player.getMaxAirSupply() * SWIM_UP_BELOW_AIR;
        if (lowOnAir && on("swim") && armed() && vulnerable(player) && mc.gui.screen() == null) {
            mc.options.keyJump.setDown(true);
            swimHeld = true;
            if (!swimReported) {
                Events.report(Json.obj("type", "reflex", "reflex", "swim", "result", "swimming_up", "air", player.getAirSupply()));
                swimReported = true;
            }
        } else if (!player.isUnderWater()) {
            swimReported = false;
        }
    }

    /** Called by {@link Ticker} once per tick, after events and before the action runner. */
    static void decide(Minecraft mc) {
        LocalPlayer player = mc.player;
        if (eatCooldown > 0) {
            eatCooldown--;
        }
        if (corneredCooldown > 0) {
            corneredCooldown--;
        }
        if (trappedCooldown > 0) {
            trappedCooldown--;
        }
        String running = ActionRunner.reflexName();
        boolean agentIdle = !ActionRunner.hasAgentAction() && (running == null || running.equals("look_around"));
        idleTicks = agentIdle ? idleTicks + 1 : 0;

        if (!armed() || player.isDeadOrDying() || mc.isPaused()) {
            return;
        }
        Screen screen = mc.gui.screen();
        if (screen != null && !(screen instanceof AbstractContainerScreen<?>)) {
            return;
        }
        if (vulnerable(player)) {
            if (findAir(mc, running)) {
                return;
            }
            if (fightOrFlee(mc, running)) {
                return;
            }
            if (running != null && !running.equals("look_around")) {
                return;
            }
            if (screen == null && maybeEat(mc, agentIdle)) {
                return;
            }
        }
        if (screen == null && running == null && agentIdle && on("look_around")
                && idleTicks >= nextGlanceAt && !AgentActivity.within(QUIET_AFTER_CALL_NANOS)) {
            glance(mc);
        }
    }

    /**
     * Drowning beats everything else. Holding jump (afterActions) handles open water; when that
     * hasn't brought air back by half, this walks or swims to the nearest place to breathe.
     */
    private static boolean findAir(Minecraft mc, String running) {
        LocalPlayer player = mc.player;
        if ("swim".equals(running)) {
            return true;
        }
        boolean drowning = player.isUnderWater() && player.getAirSupply() < player.getMaxAirSupply() * FIND_AIR_BELOW_AIR;
        if (!drowning || !on("swim") || trappedCooldown > 0) {
            return false;
        }
        closeContainer(mc);
        ActionRunner.startReflex(mc, "swim", "air is running out", new Surface(FIND_AIR_TICKS), FIND_AIR_TICKS + 20, false);
        return true;
    }

    /** True if fighting or fleeing is what's happening now. */
    private static boolean fightOrFlee(Minecraft mc, String running) {
        LocalPlayer player = mc.player;
        List<LivingEntity> hostiles = Threats.hostilesWithin(mc, THREAT_RADIUS);
        LivingEntity attacker = attacker(mc);
        boolean threatened = attacker != null
                || (!hostiles.isEmpty() && hostiles.getFirst().distanceTo(player) <= THREATENED_DISTANCE);

        LivingEntity target = null;
        String fightReason = null;
        if (attacker != null && attacker.distanceTo(player) <= FIGHT_BACK_DISTANCE) {
            target = attacker;
            fightReason = "it attacked you";
        } else {
            for (LivingEntity mob : hostiles) {
                if (mob.distanceTo(player) > CLOSE_HOSTILE_DISTANCE) {
                    break;
                }
                // Hitting an enderman or a zombified piglin first would only start a fight.
                if (!(mob instanceof NeutralMob) && !(mob instanceof Creeper) && Sightings.canSee(mc, mob)) {
                    target = mob;
                    fightReason = "it came close";
                    break;
                }
            }
        }

        String fleeReason = null;
        if (closeCreeper(player, hostiles)) {
            fleeReason = "a creeper is close";
        } else if (player.getHealth() <= LOW_HEALTH && threatened) {
            fleeReason = "health is low";
        } else if (attacker != null && attacker.getMaxHealth() > STRONG_MOB_HEALTH) {
            fleeReason = Describe.entityType(attacker) + " is too strong to fight";
        } else if (target != null && target.getHealth() > FINISH_OFF_HEALTH && Items.bestWeaponDps(player) < MIN_WEAPON_DPS) {
            fleeReason = "no weapon good enough to fight " + Describe.entityType(target);
        }
        if (fleeReason != null && on("flee") && corneredCooldown == 0) {
            if (!"flee".equals(running)) {
                closeContainer(mc);
                ActionRunner.startReflex(mc, "flee", fleeReason, new Flee(attacker, fleeReason, FLEE_TICKS), FLEE_TICKS + 20, false);
            }
            return true;
        }
        if ("flee".equals(running) || "fight".equals(running)) {
            return true;
        }
        if (target == null || !on("fight") || ActionRunner.agentAction() instanceof Attack) {
            return false;
        }
        closeContainer(mc);
        ActionRunner.startReflex(mc, "fight", fightReason, new Fight(target, fightReason, FIGHT_TICKS), FIGHT_TICKS + 20, false);
        return true;
    }

    /** What hit you recently, if it's worth reacting to. Not another player, and not someone's pet. */
    private static LivingEntity attacker(Minecraft mc) {
        Entity by = Events.recentAttacker(ATTACK_MEMORY_TICKS);
        if (!(by instanceof LivingEntity living) || !living.isAlive() || living.isRemoved() || by instanceof Player) {
            return null;
        }
        if (by instanceof TamableAnimal pet && pet.isTame()) {
            return null;
        }
        return living.distanceTo(mc.player) <= THREAT_RADIUS ? living : null;
    }

    private static boolean closeCreeper(LocalPlayer player, List<LivingEntity> hostiles) {
        for (LivingEntity mob : hostiles) {
            if (mob instanceof Creeper creeper) {
                double distance = creeper.distanceTo(player);
                if (distance <= CREEPER_DISTANCE || (creeper.getSwelling(1f) > 0 && distance <= LIT_CREEPER_DISTANCE)) {
                    return true;
                }
            }
        }
        return false;
    }

    /**
     * Eats when hungry: right away when starving, otherwise only once the agent has been idle for a
     * moment, so it doesn't keep pausing the agent's actions.
     */
    private static boolean maybeEat(Minecraft mc, boolean agentIdle) {
        LocalPlayer player = mc.player;
        if (!on("eat") || eatCooldown > 0) {
            return false;
        }
        int food = player.getFoodData().getFoodLevel();
        boolean starving = food <= STARVING_FOOD;
        boolean hungry = food <= HUNGRY_FOOD || (food < REGEN_FOOD && player.getHealth() < player.getMaxHealth());
        if (!hungry || (!starving && !(agentIdle && idleTicks >= IDLE_TICKS_BEFORE_EATING))) {
            return false;
        }
        if (player.isInWater() || player.isInLava() || player.containerMenu != player.inventoryMenu
                || !Threats.hostilesWithin(mc, SAFE_TO_EAT_DISTANCE).isEmpty()) {
            return false;
        }
        Eat eat = Eat.bestFood(player, starving);
        if (eat == null) {
            eatCooldown = RETRY_EAT_TICKS;
            return false;
        }
        ActionRunner.startReflex(mc, "eat", starving ? "starving" : "hungry", eat, EAT_TICKS, false);
        return true;
    }

    /** Half the time at a mob or player in view, otherwise somewhere near where you're facing. */
    private static void glance(Minecraft mc) {
        LocalPlayer player = mc.player;
        ThreadLocalRandom random = ThreadLocalRandom.current();
        idleTicks = 0;
        nextGlanceAt = glanceGap();
        Entity look = null;
        if (random.nextBoolean()) {
            double nearest = GLANCE_TARGET_DISTANCE;
            for (Entity entity : mc.level.entitiesForRendering()) {
                boolean interesting = entity instanceof Mob || (entity instanceof Player && entity != player);
                double distance = entity.distanceTo(player);
                if (interesting && entity.isAlive() && distance < nearest && Sightings.canSee(mc, entity)) {
                    look = entity;
                    nearest = distance;
                }
            }
        }
        float yaw = player.getYRot() + (float) random.nextDouble(-50, 50);
        float pitch = (float) random.nextDouble(-10, 15);
        ActionRunner.startReflex(mc, "look_around", null, new Glance(look, yaw, pitch, random.nextInt(10, 41)), GLANCE_TICKS, true);
    }

    /** Three to eight seconds of idling between glances. */
    private static int glanceGap() {
        return ThreadLocalRandom.current().nextInt(60, 161);
    }

    private static void closeContainer(Minecraft mc) {
        if (mc.gui.screen() instanceof AbstractContainerScreen<?>) {
            mc.player.closeContainer();
            mc.gui.setScreen(null);
        }
    }
}
