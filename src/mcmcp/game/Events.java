package mcmcp.game;

import java.lang.reflect.Field;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.HashMap;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import mcmcp.mcp.Json;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.components.ChatComponent;
import net.minecraft.client.multiplayer.chat.GuiMessage;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.tags.DamageTypeTags;
import net.minecraft.world.damagesource.DamageSource;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.player.Inventory;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;

/**
 * Collects what happened since the agent last looked: damage, death, respawning, chat, reflexes
 * and hostile mobs coming near. The agent can't watch between calls, so the MCP server attaches
 * these to the next tool result. Everything reported here also goes to the {@link EventLog}, along
 * with inventory changes, which are logged only.
 *
 * Events are kept for a while rather than handed out once, and each client has its own place in
 * them, so two agents sharing the game don't take each other's events. Each client has two
 * cursors: read-only tools move only the "seen" one, so looking around doesn't hide an event from
 * the next action's result.
 */
public final class Events {
    private static final int KEEP = 300;
    private static final int MAX_CLIENTS = 32;
    /** Health changes this soon after a new player object are the server catching up, not damage. */
    private static final int JOIN_SYNC_TICKS = 20;
    /** Only a damage source this fresh belongs to the health drop we just saw. */
    private static final int FRESH_SOURCE_TICKS = 10;

    private record Entry(long seq, Map<String, Object> event, long nanos) {}

    private static final class Cursor {
        long reported;
        long seen;

        Cursor(long at) {
            reported = at;
            seen = at;
        }
    }

    // Guarded by the class lock: written on the game thread, read by HTTP threads.
    private static final Deque<Entry> recent = new ArrayDeque<>();
    private static long lastSeq;
    private static final Map<String, Cursor> cursors = new LinkedHashMap<>(16, 0.75f, true) {
        @Override
        protected boolean removeEldestEntry(Map.Entry<String, Cursor> eldest) {
            return size() > MAX_CLIENTS;
        }
    };

    // Game thread only.
    private static int tickCounter;
    private static LocalPlayer lastPlayer;
    private static int ticksWithPlayer;
    private static float lastHealth;
    private static boolean attackedThisTick;
    private static Entity lastAttacker;
    private static int lastAttackTick;
    private static boolean wasDead;
    private static GuiMessage lastChatSeen;
    private static boolean chatInitialised;
    private static Field chatMessagesField;
    private static Map<Item, Integer> lastInventory;

    private Events() {}

    /** A client connected. It hears about events from now on. */
    public static synchronized void addClient(String client) {
        cursors.put(client, new Cursor(lastSeq));
    }

    /**
     * Events this client hasn't had yet. Actions pass consume true. Read-only tools pass false,
     * which shows each event once without stopping the next action from reporting it as well.
     * A client we haven't met starts from now.
     */
    public static synchronized List<Map<String, Object>> since(String client, boolean consume) {
        Cursor cursor = cursors.computeIfAbsent(client, key -> new Cursor(lastSeq));
        long from = consume ? cursor.reported : cursor.seen;
        List<Map<String, Object>> events = new ArrayList<>();
        long oldest = recent.isEmpty() ? lastSeq + 1 : recent.getFirst().seq();
        if (from + 1 < oldest) {
            events.add(Json.obj("type", "missed", "count", oldest - from - 1));
        }
        long now = System.nanoTime();
        for (Entry entry : recent) {
            if (entry.seq() > from) {
                // Positions in an event are from when it happened, which can be a while ago.
                Map<String, Object> copy = new LinkedHashMap<>(entry.event());
                copy.put("seconds_ago", Math.round((now - entry.nanos()) / 1e8) / 10.0);
                events.add(copy);
            }
        }
        cursor.seen = lastSeq;
        if (consume) {
            cursor.reported = lastSeq;
        }
        return events;
    }

    /** Tells the agent about something, and logs it. Safe from any thread. */
    static void report(Map<String, Object> event) {
        synchronized (Events.class) {
            recent.addLast(new Entry(++lastSeq, event, System.nanoTime()));
            while (recent.size() > KEEP) {
                recent.removeFirst();
            }
        }
        EventLog.write(event);
    }

    /** Whether something hit you this tick: a mob, a player, a projectile or an explosion. */
    static boolean attackedThisTick() {
        return attackedThisTick;
    }

    /** Whatever last hit you, if that was within the given number of ticks. */
    static Entity recentAttacker(int withinTicks) {
        return lastAttacker != null && tickCounter - lastAttackTick <= withinTicks ? lastAttacker : null;
    }

    /** Called by {@link Ticker} once per game tick, before reflexes and the current action run. */
    static void tick(Minecraft mc) {
        tickCounter++;
        trackHealth(mc.player);
        trackChat(mc);
        trackInventory(mc.player);
    }

    private static void trackHealth(LocalPlayer player) {
        attackedThisTick = false;
        if (player != lastPlayer) {
            // Respawning creates a new player object. That isn't damage, and its inventory starts fresh.
            if (lastPlayer != null && wasDead) {
                report(Json.obj("type", "respawned", "health", Describe.round(player.getHealth())));
            }
            lastPlayer = player;
            ticksWithPlayer = 0;
            lastHealth = player.getHealth();
            lastInventory = null;
            lastAttacker = null;
            wasDead = false;
            return;
        }
        ticksWithPlayer++;
        float health = player.getHealth();
        if (health < lastHealth) {
            DamageSource source = player.getLastDamageSource(FRESH_SOURCE_TICKS);
            // A new player starts at full health until the server sends the real value, as when
            // you join a world you died in. No damage source means it was that, not a hit.
            boolean catchingUp = source == null && ticksWithPlayer <= JOIN_SYNC_TICKS;
            if (!catchingUp) {
                reportDamage(source, lastHealth - health, health);
            }
        }
        lastHealth = health;
        boolean dead = player.isDeadOrDying();
        if (dead && !wasDead) {
            report(Json.obj("type", "death", "text", "You died. Call respawn to continue."));
        }
        wasDead = dead;
    }

    private static void reportDamage(DamageSource source, float amount, float health) {
        Entity by = source == null ? null : source.getEntity();
        if (source != null && (by != null || source.is(DamageTypeTags.IS_EXPLOSION))) {
            attackedThisTick = true;
            if (by != null) {
                lastAttacker = by;
                lastAttackTick = tickCounter;
            }
        }
        report(Json.obj(
                "type", "damage",
                "amount", Describe.round(amount),
                "health", Describe.round(health),
                "source", source == null ? null : source.getMsgId(),
                "by", by == null ? null : Describe.entityRef(by)));
    }

    /** New messages go at the front of the list, so walk from the front to the last one already seen. */
    private static void trackChat(Minecraft mc) {
        List<GuiMessage> messages = chatMessages(mc.gui.hud.getChat());
        GuiMessage newest = messages.isEmpty() ? null : messages.getFirst();
        if (chatInitialised) {
            Deque<GuiMessage> unseen = new ArrayDeque<>();
            for (GuiMessage message : messages) {
                if (message == lastChatSeen) {
                    break;
                }
                unseen.addFirst(message);
            }
            for (GuiMessage message : unseen) {
                report(Json.obj("type", "chat", "text", message.content().getString()));
            }
        }
        lastChatSeen = newest;
        chatInitialised = true;
    }

    /**
     * Logs what came into and left the inventory: pickups, crafting, eating, drops. Only for the
     * log, since the agent can call inventory itself and this would be noisy in its results.
     */
    private static void trackInventory(LocalPlayer player) {
        Map<Item, Integer> now = countItems(player.getInventory());
        if (lastInventory != null && !now.equals(lastInventory)) {
            Map<String, Object> gained = new LinkedHashMap<>();
            Map<String, Object> lost = new LinkedHashMap<>();
            for (Item item : now.keySet()) {
                int change = now.get(item) - lastInventory.getOrDefault(item, 0);
                if (change > 0) {
                    gained.put(Describe.itemId(item), change);
                }
            }
            for (Item item : lastInventory.keySet()) {
                int change = lastInventory.get(item) - now.getOrDefault(item, 0);
                if (change > 0) {
                    lost.put(Describe.itemId(item), change);
                }
            }
            EventLog.write(Json.obj(
                    "type", "inventory",
                    "gained", gained.isEmpty() ? null : gained,
                    "lost", lost.isEmpty() ? null : lost));
        }
        lastInventory = now;
    }

    private static Map<Item, Integer> countItems(Inventory inventory) {
        Map<Item, Integer> counts = new HashMap<>();
        for (int slot = 0; slot < inventory.getContainerSize(); slot++) {
            ItemStack stack = inventory.getItem(slot);
            if (!stack.isEmpty()) {
                counts.merge(stack.getItem(), stack.getCount(), Integer::sum);
            }
        }
        return counts;
    }

    /** The game has no public getter for the chat history, so this reads the private field. */
    @SuppressWarnings("unchecked")
    private static List<GuiMessage> chatMessages(ChatComponent chat) {
        try {
            if (chatMessagesField == null) {
                chatMessagesField = ChatComponent.class.getDeclaredField("allMessages");
                chatMessagesField.setAccessible(true);
            }
            return (List<GuiMessage>) chatMessagesField.get(chat);
        } catch (ReflectiveOperationException e) {
            throw new IllegalStateException("ChatComponent.allMessages not found. Did the game version change?", e);
        }
    }
}
