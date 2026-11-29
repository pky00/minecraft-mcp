package mcmcp.game;

import java.util.concurrent.ThreadLocalRandom;

/**
 * Timing that makes the bot look like a person at the controls rather than a script. Each delay
 * is a little random, because exact repeats look robotic. Values are in game ticks, 20 a second.
 */
public final class Human {
    private Human() {}

    /** The pause between seeing the target and acting on it: 150 to 350 ms. */
    public static int reactionTicks() {
        return between(3, 7);
    }

    /** The minimum gap between attack swings, on top of the weapon recharging: about two hits a second. */
    public static int swingGapTicks() {
        return between(8, 12);
    }

    /** The gap between inventory clicks: 200 to 400 ms. */
    public static int clickGapTicks() {
        return between(4, 8);
    }

    private static int between(int min, int max) {
        return ThreadLocalRandom.current().nextInt(min, max + 1);
    }
}
