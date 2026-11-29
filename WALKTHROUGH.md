# Code walkthrough

This explains the code one point at a time, big picture first. The deep dives follow the order work moves through the system, so nothing is used before it's explained.

**Status:** tested in a real 26.3 world, including the reflexes, digging and the fixes from the diamond test, with the results in point 20. The eat reflex and a few situations haven't been exercised yet.

## Plan

**Big picture**

1. What this is and why it's built this way
2. One tool call, start to finish
3. The pieces and how they talk
4. Where things live
5. The rules behind the design

**Deep dives**

6. The agent jar: getting into the game
7. Startup: getting in without breaking anything
8. The MCP server
9. Getting onto the game thread
10. The Ticker: a per-tick callback without patching
11. Actions, the ActionRunner and reflexes
12. Turn mode (optional, off by default)
13. Events, sightings and the session log
14. Seeing: the sense tools
15. Walking
16. Moving like a person: aiming, mining and fighting
17. Placing, right-clicking, looking and respawning
18. Inventory and crafting
19. Opening a world on request
20. Building, testing, and what's still unverified

---

# Big picture

## 1. What this is and why it's built this way

An AI agent can't play Minecraft on its own: it has no hands and no eyes in the game. This project gives it both by running an MCP server inside the game, so Claude Code gets tools like `observe`, `walk_to` and `mine`. You start the game normally with your own account and open a world, then tell Claude what to do. The constraint is that it relies on nothing except the game's own code: no Fabric or Forge, no Baritone, no screen control, not even a JSON library.

That works because Java lets you attach a *Java agent* to any program: a jar named in one JVM argument, whose code runs just before the program's own `main`, in the same JVM. You add that argument to your installation in the official launcher, so the game starts with your account as usual, and our code ends up alongside Minecraft, able to call its classes directly. Since 26.1 Mojang ships the game unobfuscated, so we compile against `client.jar` using real names like `net.minecraft.client.Minecraft`, with no mapping tools.

The hard part isn't the plumbing. The agent thinks in seconds while the game runs in real time at 20 ticks a second, so most of the design exists to bridge that gap. Tools describe goals instead of keypresses, actions stop when the player gets hurt, and every result reports what happened since the last call. The bot also moves at a human pace, so it looks like a person playing rather than a script. An optional turn mode can freeze the world while the agent thinks.

Next: one tool call, start to finish.

## 2. One tool call, start to finish

Take `mine`. The agent asks for one block to be broken, and its call stays open until the block is gone. Three parties are involved: the agent, an HTTP thread from our server's pool, and the game's main thread, which Minecraft names "Render thread". Only the game thread ever touches game state. The HTTP thread just hands work over and waits.

```text
Agent            HTTP thread                     Game thread ("Render thread")
  | POST tools/call |                                |
  | name: mine      |                                |
  |---------------->| ActionRunner.run(new Mine(pos))|
  |                 |--- begin, via mc.submit ------>| current = Mine
  |                 |   then waits on a future       |
  |                 |                                | each tick: Ticker.pulse
  |                 |                                |   -> ActionRunner.tick -> Mine.tick
  |                 |                                |      turn to the block, pause, hold attack
  |                 |                                |   -> the game's own code breaks it
  |                 |                                | block changed: Mine returns "broken"
  |                 |<-- future completes -----------| keys released, ok added
  |<----------------| adds this client's new events |
```

In code: the tool is registered at [ActionTools.java:53](src/mcmcp/tools/ActionTools.java:53), and its handler calls [ActionRunner.run](src/mcmcp/game/ActionRunner.java:59), which blocks. [Ticker.pulse](src/mcmcp/game/Ticker.java:41) calls [ActionRunner.tick](src/mcmcp/game/ActionRunner.java:157) once per game tick, and that calls [Mine.tick](src/mcmcp/game/actions/Mine.java:54) until it returns a result. The reply carries the result plus any events since the last call, so if a zombie hit the bot during the dig, the agent learns that from this same reply. Each step in the diagram is a deep dive later on.

Next: the pieces and how they talk.

## 3. The pieces and how they talk

Everything runs in one JVM, the one the official launcher starts. Our agent's `premain` runs first on the main thread, starts two background threads, and returns. Then Minecraft's `Main` runs on that same thread as it normally would.

```text
Official launcher (your account)
  └─ JVM: java -javaagent:minecraft-mcp.jar ... net.minecraft.client.main.Main
       ├─ main thread     runs Agent.premain, then becomes the game's "Render thread"
       ├─ Server thread   singleplayer's built-in server
       ├─ mcmcp-http      one per tool call, blocks until it's done
       └─ mcmcp-ticker    nudges the game thread every 5 ms

Claude Code ── HTTP POST ──► 127.0.0.1:25599/mcp  (mcmcp-http)
```

The threads only talk in a few ways, and none of them share game state directly. `mcmcp-http` hands work to the Render thread through the game's own task queue and waits on a future for the answer. `mcmcp-ticker` posts a small task to that same queue, which is how actions get a callback every tick. The Server thread is the built-in server that every singleplayer world runs. We only reach it when turn mode is on, through `server.execute`, to freeze and unfreeze the world.

The MCP transport is HTTP rather than stdio because Minecraft writes its log to stdout, which would corrupt a stdio stream. It also means the server only exists while the game is running, so start the game before your Claude Code session.

Next: where things live.

## 4. Where things live

```text
minecraft-mcp/
  build.cmd  java-env.cmd            find the game's Java, then build
  src/
    Build.java                       compiles and packs the agent jar
    build/         VersionProfile    build only: finds the game's jars
    mcmcp/
      agent/         Agent           entry point: premain
      mcp/           McpServer, Tool, ToolError, Json    (no Minecraft imports)
      game/          Game, Ticker, ActionRunner, Action, TurnMode, Events,
                     EventLog, Sightings, Threats, Reflexes, AgentActivity, Aim,
                     Human, Worlds, Controls, Items, Describe, Pathfinder
      game/actions/  WalkTo, Mine, Attack, Place, InteractBlock, Look, Craft,
                     HoldKeys, OneShot, and the reflexes' Fight, Flee, Eat, Glance
      tools/         Tools, WorldTools, SenseTools, ActionTools, ContainerTools
  build/                             not in git
    classes/                         compiled output
    minecraft-mcp.jar                the jar the launcher loads
```

The code under `mcmcp/` is in three layers. `mcp/` is a general MCP server that knows nothing about Minecraft, so you could reuse it for any other program. `game/` is how we control the game: getting onto its thread, running actions tick by tick, moving and aiming the player, with one class per kind of action in `game/actions/`. `tools/` is the thin layer between the two: each tool turns its arguments into an action, then turns the result into JSON for the agent.

At runtime nothing of ours is written anywhere. The game uses your normal `.minecraft` folder, your options and your worlds, so the bot plays in your saves. Only the build reads the game's files, from `%APPDATA%\.minecraft`: `versions\26.3` for the game jar and its library list, and `libraries` for the jars themselves. Java comes from the runtime the official launcher already downloaded. This project downloads nothing.

Next: the rules behind the design.

## 5. The rules behind the design

Most decisions in the code come from a handful of rules. Each one answers either a problem we had to solve or a choice about how the bot should play:

- **Only the JDK and the game.** Nothing to install or download, and nothing that breaks when a mod loader updates. That's why there's a hand-written JSON class, the JDK's built-in `HttpServer` and our own pathfinder.
- **Game state is only touched on the game thread.** Minecraft isn't thread-safe, so every other thread goes through `Game.call` (point 9).
- **Don't touch Minecraft's classes until the game has started up.** Touching one too early would run its static setup before the game's own startup has finished, and that could break the game (point 7).
- **Play like a player, at a person's pace.** Movement goes through held keys and mining through the attack key, so the game's own physics and rules apply. There's no teleporting, reach limits are respected, and attacks need the crosshair on the target. The view eases between directions instead of snapping, actions pause briefly before acting, and attacks and clicks are spaced out (point 16).
- **Goals, not keypresses.** The agent is too slow for frame-by-frame control, so a tool like `walk_to` runs until it finishes or something interrupts it.
- **Real time by default, but never blind.** The world keeps moving while the agent thinks, so reflexes handle what can't wait, like fighting back, an attack they don't handle stops the current action, and every result reports what happened since the last call. Freezing between calls is opt-in.
- **Your account, your worlds.** The bot plays as you, in worlds you open, so it can change your saves. It could technically join servers too, but botting on public servers can get the account banned.

These rules pull against each other in places. "Play like a player" made mining harder: we have to hold the real attack key, which led to the mouse-grab trick in point 16. "Only the game's code" means we read two private fields by name, which may break when Mojang updates the game.

Next, starting the deep dives: the agent jar.

---

# Deep dives

## 6. The agent jar: getting into the game

The official launcher builds the `java` command for your installation from `versions/26.3/26.3.json`: the library jars, the JVM settings and your login. It then adds whatever is in the installation's JVM arguments. With `-javaagent:...minecraft-mcp.jar` there, the JVM opens our jar before running anything else and reads its manifest, which names `Premain-Class: mcmcp.agent.Agent`. It adds the jar to the classpath next to the game's own jars and calls [Agent.premain](src/mcmcp/agent/Agent.java:27) on the main thread. When that returns, Minecraft's `Main` runs as it always does.

```text
java <the launcher's JVM args> -javaagent:D:\...\minecraft-mcp.jar   <- the one line you add
     -cp <libraries;26.3.jar> net.minecraft.client.main.Main
     --username <you> --accessToken <your token> ...
       |
       |- 1. Agent.premain(args)   record the main thread, start our threads, return
       '- 2. Main.main(args)       the game, exactly as it starts without us
```

Because the launcher does the logging in, the game has your real account and settings, and our code never sees your token. `premain` has to be careful, because an exception thrown from it would stop the game from starting, so [it catches everything](src/mcmcp/agent/Agent.java:33) and only logs. An optional port goes after an `=`, as in `-javaagent:...jar=25600`. Pin the installation to 26.3: the jar is compiled against that version, and "Latest release" would move to 26.4 when it comes out.

Next: startup, getting in without breaking anything.

## 7. Startup: getting in without breaking anything

[premain](src/mcmcp/agent/Agent.java:27) is short. It records the main thread, then [starts the MCP server and the Ticker](src/mcmcp/agent/Agent.java:43) from a background thread and returns, so the game's startup isn't held up. Starting them from a daemon thread matters. Threads inherit daemon status from the thread that creates them, so the HTTP server's dispatcher thread becomes a daemon too. The game exits by returning from `main` and letting the JVM wind down, so a non-daemon thread would keep the game process alive after you quit. The HTTP server's timer threads are daemons already. These facts come from reading the game's and the JDK's bytecode.

The other risk is timing. Our threads are running before the game has set itself up, and an early `Minecraft.getInstance()` would run that class's static setup before the game's own startup has finished. A tool call during startup could break the game.

So [Game.started()](src/mcmcp/game/Game.java:31) waits for a signal. Minecraft's `Main` renames its thread to "Render thread" after startup and just before creating the client, and we can see that from outside without touching any game class. Before that, tools fail with "still starting". `Minecraft`'s own static setup could still run on one of our threads in the short window after the rename, but it's only a logger and a few constants, so that's harmless. Both facts come from the jar's bytecode.

Next: the MCP server.

## 8. The MCP server

MCP is JSON-RPC, and this server speaks the simplest allowed form: each POST holds one message and gets one plain JSON reply, with no streaming. [handle](src/mcmcp/mcp/McpServer.java:81) checks the request, and [respond](src/mcmcp/mcp/McpServer.java:128) routes it.

```text
initialize         protocol version, server info, usage instructions, and a new session id
tools/list         every tool's name, description, argument schema, and readOnlyHint
tools/call         runs a tool
ping               empty reply
notifications/*    no id, so 202 and no body
```

It binds to loopback, and [originAllowed](src/mcmcp/mcp/McpServer.java:106) rejects requests from web pages, which stops a site in your browser from driving the bot. Each call gets its own thread because a tool can block for a minute. There are two kinds of failure: an unknown method is a protocol error, while a tool that fails ([callTool](src/mcmcp/mcp/McpServer.java:166)) returns a normal result with `isError: true`, so the agent reads the message and can react.

`initialize` hands out an `Mcp-Session-Id` header, which clients send back on every request. Its only use is to give each client its own copy of the events (point 13). In the diamond test, the planner's `observe` calls took the damage events before the actor's next action could see them. A request without a session id, like a quick test script's, shares one default.

[Tool.java](src/mcmcp/mcp/Tool.java) is a small builder, so each tool reads as its name, description, arguments and [handler](src/mcmcp/mcp/Tool.java:94). [readOnly](src/mcmcp/mcp/Tool.java:85) marks tools that only look, which changes how they get events. [Json.java](src/mcmcp/mcp/Json.java) exists because the build reads the game's version file before any game library is available, and the server shares it so it doesn't depend on the game either. The server stays unaware of Minecraft: it asks an `EventSource` for this client's new events and [attaches them](src/mcmcp/mcp/McpServer.java:204) to every result.

Next: getting onto the game thread.

## 9. Getting onto the game thread

Tool calls arrive on HTTP threads, but the game's state isn't thread-safe. Reading the player's inventory from another thread could see it half-updated, and writing could corrupt it. So nearly all game access goes through one method.

[Game.call](src/mcmcp/game/Game.java:50) relies on the fact that `Minecraft` is itself a task queue. `mc.submit(task)` queues the task, the game runs it between frames, and the caller waits on a future for the result. The wait is capped at 10 seconds so a stuck game gives the agent an error rather than a hang. `Game.inWorld` adds a check that a world is loaded.

```java
Game.inWorld(mc -> mc.player.getHealth());   // from any thread
```

The one deliberate exception is the [status tool](src/mcmcp/tools/WorldTools.java:72), which reads a few simple fields directly. It has to answer while the game thread is busy, such as during world loading, and a slightly stale answer is fine there. Errors thrown on the game thread come back wrapped, so `Game.unwrap` digs out the original, which is how a `ToolError` reaches the agent with its message intact.

Next: the Ticker.

## 10. The Ticker: a per-tick callback without patching

Actions need to run once per game tick. A mod loader would give you an event for that, and we don't have one. The Java agent could patch `Minecraft.tick()`, but this avoids touching the game's code.

[pollLoop](src/mcmcp/game/Ticker.java:27) runs on a background thread and posts a small task to the game every 5 ms, if one isn't already waiting. That task, [pulse](src/mcmcp/game/Ticker.java:41), runs on the game thread, about once per frame. It always turns the view a little, and when `player.tickCount` has changed since last time, it also does the per-tick work:

```text
pulse                     (about once per frame)
  (no player?)            abort any action, stop aiming, stop here
  Aim.frame               ease the view toward where the action wants to look
  abortIfDead             end the action if you've died (a dead player stops ticking)
  (new tick?)
    EventLog.tick         start a log session on joining a world
    Events.tick           notice damage, death, chat and inventory changes
    Sightings.tick        notice mobs coming into and out of view
    Threats.tick          warn about hostile mobs within 16 blocks
    Reflexes.decide       fight, flee, eat or glance, pausing the agent's action
    TurnMode.apply        freeze or unfreeze, if turn mode is on
    ActionRunner.tick     advance the reflex, or else the agent's action
    Reflexes.afterActions hold jump on top, if you're running out of air
```

The order matters. Reflexes see this tick's damage before the action runner does, so they can take over from the action rather than it being interrupted. A task must never re-post itself, because the game drains its queue in a `while` loop and would never get out of it. That's why a separate thread does the posting. And `pulse` catches exceptions, so a bug on our side logs an error rather than taking the game down. Tasks run before the frame's game ticks, so what an action sets takes effect on the very next tick.

Next: actions, the ActionRunner and reflexes.

## 11. Actions, the ActionRunner and reflexes

An [Action](src/mcmcp/game/Action.java) is something the player does over several ticks. It has one main method: `tick` runs once per game tick and returns null to keep going, or a result to finish. This is what turns a goal into keypresses. `resume` is called when a reflex hands control back, so the action can pick up from wherever the player is now.

[ActionRunner](src/mcmcp/game/ActionRunner.java) runs the agent's actions one at a time. [run](src/mcmcp/game/ActionRunner.java:59) starts one from the HTTP thread, then waits on a future. If the game is paused or you're dead, [begin](src/mcmcp/game/ActionRunner.java:105) refuses straight away, because neither ticks, so the action would never run. Dying mid-action is caught on every pulse rather than every tick, for the same reason. Each tick, [tick](src/mcmcp/game/ActionRunner.java:157) checks these in order:

```text
reflex running?         -> advance the reflex instead; the agent's action waits
attacked?               -> finish: "You were attacked by zombie." (if the action allows it)
over max ticks?         -> finish: timeout
otherwise               -> action.tick(), finish if it returns a result
```

Only attacks interrupt: a mob, a player, a projectile or an explosion. Drowning, fire and starving used to as well, and in the diamond test that made drowning impossible to escape: ten `walk_to` calls in a row were cut off after 8 ticks each, until the player died. `Attack` opts out, since you expect to get hit in a fight. [finish](src/mcmcp/game/ActionRunner.java:260) releases every key, stops steering the view, adds `ok` (true for statuses in [SUCCESS](src/mcmcp/game/ActionRunner.java:30), unless the action set it itself), completes the future and re-applies turn mode. A timeout or interruption also gets `player_position`, since either can leave you anywhere. A second action arriving replaces the first. If no game tick happens for 30 seconds, as when you open the pause menu, the call ends with `timeout`.

**Reflexes.** The agent thinks between calls, which takes seconds. In the diamond test, a zombie took the player from 17 health to dead in seven seconds while the agent was still calling `observe`. [Reflexes](src/mcmcp/game/Reflexes.java) react on the game thread every tick instead. [decide](src/mcmcp/game/Reflexes.java:181) picks at most one:

```text
flee         a creeper within 6 blocks (10 if it's lit), a mob with over 40 health hitting you,
             health at 8 or less while threatened, or a fight without a real weapon
             -> run along a path until no hostile mob is within 16 blocks
fight        something hit you within 10 blocks, or a hostile, non-neutral mob is within 3
             blocks and visible -> best weapon in hand, Attack until it dies, gets away, or
             can't be hit for 5 seconds
eat          food at 14 or less (or under 18 and hurt), nothing hostile within 10 blocks, and
             the agent idle for a second, or straight away when starving -> best safe food
look_around  idle 3 to 8 seconds -> glance at a mob or nearby, then look back
swim         under water with less than 2/3 air -> hold jump, on top of whatever is running;
             still under water at half air -> swim to the nearest air and wait there until full
```

[startReflex](src/mcmcp/game/ActionRunner.java:129) pauses the agent's action, releasing its keys, and runs the reflex's own action ([Fight](src/mcmcp/game/actions/Fight.java), [Flee](src/mcmcp/game/actions/Flee.java), [Eat](src/mcmcp/game/actions/Eat.java) or [Glance](src/mcmcp/game/actions/Glance.java)). [endReflex](src/mcmcp/game/ActionRunner.java:241) reports what happened as a `reflex` event, even when death cut it short, and resumes the agent's action. Each start is also written to the log as `reflex_started` with its reason, which is how a fight against a zombie already burned down by daylight was explained in testing. An action the agent starts during a reflex waits for it to finish, except during a glance, which gives way at once. A glance also only starts three seconds after the agent's last call, and looks back where you were facing afterwards, so a `look_at` then `screenshot` isn't spoiled.

Swim has two steps because holding jump fails under a ceiling. In the armor run the player drowned under a stone overhang two blocks from an air pocket, jumping the whole time. The second step, [Surface](src/mcmcp/game/actions/Surface.java), searches for the nearest spot with the head out of water and goes there. It comes before fighting and fleeing, since drowning is the more certain death.

Testing shaped the thresholds. Fleeing at three hearts left too little to get away from a zombie. Fighting a spider with a wooden pickaxe cost four hearts, so without a sword or axe the player runs unless the mob is nearly dead. A flee that only ran from the mobs it first saw led into creepers, so it now runs from every hostile mob near, on every tick. When there's no way to run, as at the bottom of a shaft, flee reports `cornered`, and for the next three seconds fight gets a turn instead.

Reflexes are [armed](src/mcmcp/game/Reflexes.java:131) only while an agent is playing: during an action, or within two minutes of its last tool call. When you play yourself they leave you alone. They also do nothing in creative or spectator mode. `set_reflexes` turns each one on or off, and turning one off stops it if it's running. A few choices keep them safe: fight never starts on another player or a tamed pet, and never hits endermen or zombified piglins first. Eat skips foods with bad effects and golden apples, takes rotten flesh only when starving, and starts eating with the game's use-item call rather than right-click, so it can't open a chest by accident.

Next: turn mode.

## 12. Turn mode (optional, off by default)

The game runs in real time by default, so the world keeps moving while the agent thinks. A decision takes seconds, so a zombie can get dozens of free ticks. The defences are the reflexes and interrupts from point 11 and the events from point 13. Turn mode is the opt-in alternative: the agent calls `set_turn_mode` and the game becomes turn-based, using the system behind the vanilla `/tick freeze` command.

[TurnMode.apply](src/mcmcp/game/TurnMode.java:28) comes down to one line of logic: the world should be frozen when turn mode is on and no action is running. It compares that with the current state and flips it if they differ, posting the change to the Server thread with `server.execute`, because the freeze belongs to the server. It's safe to call any number of times, so it runs every tick and whenever an action starts or ends. With turn mode off, it unfreezes the world if needed and otherwise does nothing.

The catch with turn mode is that the freeze doesn't stop the player: `TickRateManager.isEntityFrozen` exempts players in the game's own code. So if the bot is burning, drowning or falling, that continues between calls, and hunger keeps ticking too. No keys are held between calls, so it won't walk off anywhere. The tool's description tells the agent this. It needs the built-in server, so it only works in singleplayer.

Next: events, sightings and the session log.

## 13. Events, sightings and the session log

Between calls the agent can't see anything, so [Events](src/mcmcp/game/Events.java) keeps the last 300 things that happened, and the MCP server adds new ones to each tool result as `events`. [trackHealth](src/mcmcp/game/Events.java:143) turns a health drop into a `damage` event with its `source` (like `mob` or `drown`) and, for attacks, `by`: which entity did it. It also reports `death` and `respawned`. A health drop in the first second with a new player object and no damage source is the server sending your real health, as when you join a world you died in, so it's [not counted](src/mcmcp/game/Events.java:164). [trackChat](src/mcmcp/game/Events.java:195) reads the game's private `allMessages` chat history by reflection, one of two private fields we read by name, so it may break when the game updates.

Each client has two cursors into the event list ([since](src/mcmcp/game/Events.java:90)). An action's result shows everything since the client's last action. A read-only tool's result shows only what that client hasn't seen yet, and doesn't use anything up. So when one agent watches with `observe` while another acts, the actor still hears about every hit. A single agent sees an event once in `observe` and again in its next action's result. Every event is delivered with `seconds_ago`, because the positions inside it are from when it happened. Without that, a planner saw one zombie in two places in the same reply: where it is now, and where it was when the warning fired.

[Threats](src/mcmcp/game/Threats.java) reports `hostile_near` once for each hostile mob that comes within 16 blocks, whether or not it's on screen. The diamond test showed why: zombies were first "seen" at 1.7 and 1.2 blocks, already hitting from behind. [Sightings](src/mcmcp/game/Sightings.java) checks five times a second which mobs and players are [on screen](src/mcmcp/game/Sightings.java:115): inside the camera's field of view, with a clear line of sight by the game's own raycast, and [visible](src/mcmcp/game/Sightings.java:138). That means within 8 blocks if it's in water (24 if you're under water too), and within 8 blocks in near-darkness unless you have night vision. Fish and squid are skipped, since they made up 189 of 204 sightings in an ocean. Sightings are logged only.

Everything also goes to a file. [EventLog](src/mcmcp/game/EventLog.java) runs whenever you're in a world on the installation with the jar, whether or not Claude is connected. [tick](src/mcmcp/game/EventLog.java:64) starts a session when you join a world, and the session ends when you leave.

```text
.minecraft/logs/minecraft-mcp/2026-11-08_18-30-02_TestMCP/
  events.jsonl              one JSON object per line
  screenshot_18-31-05-123.png
```

Each line has the time, game time, your position and a `type`: `world_joined`, `world_left`, `dimension_changed`, `damage`, `death`, `respawned`, `chat`, `hostile_near`, `reflex`, `reflex_started` (log only), `mob_seen`, `mob_lost` (gone, died or out of view for two seconds), `inventory` (items gained and lost, logged only), and `tool_call` (every agent call with its arguments, result and duration, through the MCP server's `CallLog` hook). Writes happen on a background thread and flush every line, so the game never waits on the disk and the log survives a crash.

Next: the sense tools.

## 14. Seeing: the sense tools

[SenseTools](src/mcmcp/tools/SenseTools.java) gives the agent its senses, and none of them change anything. In turn mode they also cost no game time, since they don't start an action. [observe](src/mcmcp/tools/SenseTools.java:87) is the main one: position, yaw brought back to between -180 and 180 (the game lets it grow without limit as you turn), health, food, held item, time of day, what the crosshair is on, any reflex running, and up to 30 entities within 32 blocks, including dropped items. `inventory` and `screen_state` list items. Note they use different slot numbers: `inventory` uses the player's inventory positions, while `screen_state` uses the current menu's, which are what `click_slot` needs.

[scan](src/mcmcp/tools/SenseTools.java:155) is how the agent finds things. It walks a cube around the player and reports block types with counts and the nearest positions. Reading every block would be an x-ray, so by default [isExposed](src/mcmcp/tools/SenseTools.java:199) only counts blocks with at least one open side, which approximates what a player could find by exploring. It's generous, since it includes open caves you can't see, and `exposed_only: false` turns it off. `nearby_entities` is similarly generous: it sees through walls. Tightening these is a game-design choice you may want to revisit.

[screenshot](src/mcmcp/tools/SenseTools.java:253) returns what's on the game window, using the game's own screenshot code, as an MCP image. It also saves the PNG in the session's log folder and returns its path as `log_copy`. The game can only write the image to a file, so the tool reads that file back to send it. The game's own downscaling refuses window sizes that don't divide evenly, so `downscale` takes the full image and resizes it with `NativeImage.resizeSubRectTo` instead. It waits up to 15 seconds and reports an error if nothing arrives, which is likely when the window is minimized.

Next: walking.

## 15. Walking

The game has pathfinding, but it's built for mobs and can't drive a player, so [Pathfinder](src/mcmcp/game/Pathfinder.java) is our own A*. [find](src/mcmcp/game/Pathfinder.java:165) searches block positions, where a position means "the feet are here", toward a `Goal`. There are three:

```text
near          feet within range blocks of x and z, and within 1 block of y      (walk_to)
withinReach   the block within 4 blocks of your eyes, and visible if needed     (mine, place, interact_block)
toAir         anywhere your head is out of the water, nearest first             (the swim reflex)
awayFrom      at least this far across the ground from every threat             (the flee reflex)
```

`near` used to be a cube, so `walk_to` with range 2 counted as arrived two blocks up or down without moving. [walkingMoves](src/mcmcp/game/Pathfinder.java:198) tries the eight neighbours:

```text
walk       next block has room for the body and a floor (cost 1, diagonal 1.4)
step up    one block higher, with headroom (cost +2 for the jump)
drop       walk off an edge, up to 3 blocks (cost +0.5 per block)
```

With `dig: true`, [diggingMoves](src/mcmcp/game/Pathfinder.java:237) adds a tunnel ahead, stairs up, stairs down and straight down, in the four straight directions. Each lists the blocks to break, top first, so the crosshair always has a clear line to the next one. [digCost](src/mcmcp/game/Pathfinder.java:298) prices a block by its hardness, four times more without the right tool, and refuses hazards, anything harder than 5 (obsidian), blocks next to water or lava, chests and other block entities, and crafting tables. Digging defaults to off because the bot plays in your real world and would tunnel through your house.

Water counts as standable at extra cost, and each step with your head under water costs as much as 20 steps on land, so a path goes round a lake or across its surface rather than along the bottom. Also, [hazards](src/mcmcp/game/Pathfinder.java:448) like lava, fire and cactus are never entered. It won't step into unloaded chunks, so a far goal returns a path to the closest point it reached. It doesn't know about doors or ladders, so a closed door counts as a wall.

[WalkTo.tick](src/mcmcp/game/actions/WalkTo.java:69) follows the path with [steer](src/mcmcp/game/actions/WalkTo.java:204). It turns toward the next step through `Aim` (point 16), and only holds forward while it's within 50° of facing the right way, so on a sharp corner it turns first, as a person would. It jumps if the step is higher or something's blocking, and sprints only on straight stretches with nothing to dig. When the next step has a block in the way, it stops and breaks it with a `Mine`, then [carries on](src/mcmcp/game/actions/WalkTo.java:124). Waypoints allow a block of height either way for jumps and drops in progress, so a step still holding blocks to dig doesn't count as reached. Testing found that without this, a step one block down was skipped before its block was broken. If it hasn't moved half a block in 30 ticks, or the next step has turned dangerous, it [replans](src/mcmcp/game/actions/WalkTo.java:153), up to three times, then reports `stuck`. The statuses are `arrived`, `partial` (got closer, more terrain may need loading), `no_path` (couldn't move at all, with a hint to try `dig: true`) and `stuck`. `mine`, `place` and `interact_block` use `withinReach` to walk there on their own, so the agent doesn't need a `walk_to` first.

Next: moving like a person.

## 16. Moving like a person: aiming, mining and fighting

Snapping the view to a target in one tick and acting instantly looks robotic. [Aim](src/mcmcp/game/Aim.java) fixes the turning: actions only say where to look ([at](src/mcmcp/game/Aim.java:30)), and [frame](src/mcmcp/game/Aim.java:70) moves the view part of the way there on every frame, quickly at first and easing off as it arrives. A 90° turn takes about 0.45 s and 180° about 0.65 s. [settled](src/mcmcp/game/Aim.java:51) says when it has arrived. [Human](src/mcmcp/game/Human.java) holds the other delays in one place, each slightly random: a reaction pause of 150 to 350 ms before acting, at least 400 to 600 ms between swings, and 200 to 400 ms between inventory clicks.

[Mine.tick](src/mcmcp/game/actions/Mine.java:54) first walks within reach and sight of the block if it needs to (point 15). Then it turns to the block, aiming at its middle, or at the nearest face it can see if the middle is hidden ([visiblePoint](src/mcmcp/game/Pathfinder.java:371)). Up close, as when digging stairs, a view only 0.2 blocks off centre would otherwise clip the block below first. It waits a reaction pause once the crosshair is on it, then holds the attack key and lets the game break it. It holds attack only while the crosshair is on that block, so nothing gets hit on the way past. Two traps shaped this. While the attack key is up, the game cancels any block break in progress every tick, so calling `continueDestroyBlock` ourselves wouldn't work. And the game only continues an attack while `mouseHandler.isMouseGrabbed()` is true, which it isn't while the window is in the background, so [setMouseGrabbedFlag](src/mcmcp/game/Controls.java:21) sets that private flag and restores it afterwards. Your real cursor isn't grabbed. [selectBestTool](src/mcmcp/game/Items.java:115) first gets the fastest tool you carry into your hand, swapping it onto the hotbar if it's in the main inventory. Crafting puts new tools there when the hotbar is full, and in the armor run a stone pickaxe sat in slot 35 while the player mined stone bare-handed, at 160 ticks a block instead of 23. `mine` refuses a block with lava behind it (`lava_behind`), and warns when breaking one lets water in, which is how that run's drowning started. If the crosshair settles on something else, it tries once from another spot, then ends `blocked`, and `blocked_by` names that block and gives its position, so the agent can mine it first.

[Attack.tick](src/mcmcp/game/actions/Attack.java:52) keeps turning toward the target, and chases by walking straight at it while roughly facing it, jumping obstacles but not pathfinding. Before each step it checks the [block ahead](src/mcmcp/game/actions/Attack.java:85) with `Pathfinder.safeToWalkInto`, so it won't follow a mob into lava or off a big drop. It swings only when [readyToSwing](src/mcmcp/game/actions/Attack.java:93) allows: the crosshair is on the target, the weapon is fully charged, the swing gap has passed, and the target's hurt flash is over. Hits during the flash do nothing, so waiting for it wastes no swings: in testing, a 10-health cow took exactly 10 bare-handed hits.

Next: placing, right-clicking, looking and respawning.

## 17. Placing, right-clicking, looking and respawning

Minecraft has no "place a block at X" operation: you click the face of a neighbouring block. [Place.tick](src/mcmcp/game/actions/Place.java:54) works like that. It checks the spot is free, [steps aside](src/mcmcp/game/actions/Place.java:147) if your body overlaps it, walks within reach if needed, [findFaceToClick](src/mcmcp/game/actions/Place.java:196) finds a solid neighbour, and [bringToHand](src/mcmcp/game/Items.java:71) gets the item into the main hand. Then it turns to that face while sneaking, so clicking a chest doesn't open it, waits a reaction pause, clicks, and checks a few ticks later whether the block appeared.

Stepping aside matters because the game won't place a block inside you, and you're 0.6 blocks wide: standing at x -713.27, your body reaches into the block at x -714. Every "refused" placement in the armor run was this. It shuffles out with the movement keys while sneaking, without turning, toward the standable neighbour furthest from the target. Walking to another block wasn't enough, because a walk counts as arrived once your feet cross into the next block, with your body still overlapping the old one.

[InteractBlock.tick](src/mcmcp/game/actions/InteractBlock.java:44) is the plain right-click: it walks within reach and sight if needed, turns to the block, and clicks after a reaction pause once the crosshair is on it, then reports which screen opened. If something is in the way it tries once from another spot, then ends `blocked` with `blocked_by`. `ok` is false when the block had nothing to do, like right-clicking stone. That's how the agent opens a chest or crafting table. [Look](src/mcmcp/game/actions/Look.java:33) backs `look_at`: it turns smoothly and finishes once settled. [HoldKeys.tick](src/mcmcp/game/actions/HoldKeys.java:35) sets keys again every tick because the game releases them itself, for example when a screen opens or closes. It backs `use_item`, `hold_keys` and `wait`, where waiting is just holding no keys.

[OneShot](src/mcmcp/game/actions/OneShot.java) is for quick things like selecting a hotbar slot or sending chat: do it, wait three ticks so the server responds, report. `close_screen` deliberately isn't an action: [closeScreen](src/mcmcp/tools/ContainerTools.java:91) runs straight away, because the pause menu stops ticks and an action could never close it. `pause_game` is the other half: it calls the game's own `pauseGame`, which opens the pause menu and stops a singleplayer world. [respawn](src/mcmcp/tools/ActionTools.java:149) isn't an action either, because a dead player doesn't tick. It sends the same request as the death screen's Respawn button, then checks every 100 ms until you're back, for up to 10 seconds. The game closes the death screen itself.

Next: inventory and crafting.

## 18. Inventory and crafting

Every inventory operation is a click on a menu slot. The player always has a menu open behind the scenes, even with no screen showing, so `click_slot` works without opening anything. Its numbering is the part to watch: in the player's own menu, slot 0 is the crafting result, 1 to 4 the grid, 5 to 8 armor, 9 to 35 the main inventory and 36 to 44 the hotbar. A chest or furnace has its own numbering, which is why `screen_state` lists slots. `click_slot` covers anything the higher-level tools don't, including furnaces, which have no tool of their own.

`craft` uses the recipe book, which saves the agent arranging items by hand. [findRecipe](src/mcmcp/tools/ContainerTools.java:143) looks through the unlocked crafting recipes (not furnace, stonecutter or smithing ones) for one that makes the item, that you have the ingredients for, and that [fits](src/mcmcp/tools/ContainerTools.java:186) the open grid. A 3x3 recipe with no crafting table open fails straight away, saying to open one, before anything moves. If you're short of ingredients as well, the message says both. `list_recipes` shows only crafting recipes too, with `have_ingredients` and `needs_crafting_table`. It used to list furnace recipes such as charcoal as craftable. Recipes unlock as you collect ingredients, so in a new world some won't be available yet.

[Craft.tick](src/mcmcp/game/actions/Craft.java:49) then repeats three phases until it has enough, with a random 200 to 400 ms gap before each click, and clears the grid at the end:

```text
PLACE_RECIPE  ask the server to fill the grid (like clicking a recipe)
TAKE_RESULT   wait for a result, then shift-click it into the inventory
SETTLE        wait 2 ticks, count what was made
CLEAR_GRID    shift-click anything left in the grid back, success or not
```

[CLEAR_GRID](src/mcmcp/game/actions/Craft.java:96) is there because the 2x2 grid in your inventory keeps its items until the inventory screen closes, which never happens when crafting with no screen open. In the diamond test, three cobblestone vanished into it for a minute. If the craft is cut short, `stop` puts everything back at once.

Next: opening a world on request.

## 19. Opening a world on request

You normally open your world yourself, and the bot plays whichever world is loaded. Until one is, `status` reports `phase: menu`, and the agent's instructions tell it to ask you to open one. The `open_world` tool is for when you'd rather say "open my world Gojo" in your prompt, and its description tells the agent to use it only when asked.

[Worlds.open](src/mcmcp/game/Worlds.java:18) calls the same code the game's menus use: `openWorld` if a world folder with that name exists, otherwise `createFreshLevel` with the given seed and mode, normal difficulty, and cheats only if asked for. The tool returns right away, because loading a world takes longer than a tool call should block, and the agent polls `status` until `phase` is `in_world`.

If opening fails, the game stays on the title screen. Other screens can appear too, such as a backup prompt for a world last played on another version, and `status` reports those as `screen`. Since these are your real saves, the backup prompt is worth answering yourself.

Next: building, testing, and what's still unverified.

## 20. Building, testing, and what's still unverified

`build.cmd` finds Java through [java-env.cmd](java-env.cmd), then runs [Build.java](src/Build.java:29) directly as source. Java can compile and run a source file in one step, and pull in others it refers to, so `Build` can reuse `VersionProfile` to get the game's classpath. It compiles `src/mcmcp` with the compiler built into the game's runtime, then [packs the jar](src/Build.java:62) with a manifest naming the agent class. It writes the jar to a temp file and swaps it in, and refuses with "close Minecraft" if the game has the old one open, because overwriting a jar a running game reads from could crash it. The code targets 26.3 only.

**Tested in a real 26.3 world.** The agent attaches through the launcher's JVM arguments, and the MCP handshake, tool list and errors work. `status`, `observe`, `scan_blocks`, `inventory`, `screen_state` and `screenshot` all work, and events report chat. `walk_to` works, including down from a tree, as do `mine`, picking up drops, 2x2 and 3x3 `craft`, `place`, `interact_block` on a crafting table, and `close_screen` on a container. `attack` killed a cow in exactly 10 hits after a 30-block chase. `chat`, `look_at`, `hold_keys`, `drop_item`, `use_item`, `click_slot` and switching turn mode on and off all work, with smooth turns taking 0.45 to 0.65 s. `pause_game` stops the world (the time of day stood still), actions then fail straight away with a clear message, and `close_screen` resumes it. While dead, actions are refused, and `respawn` brought the player back in 0.1 s. The event log wrote its session folder with `world_joined`, `damage` with sources, `death`, `respawned`, `mob_seen`, `mob_lost`, every `tool_call` and a saved screenshot.

**The diamond test.** Two Haiku agents, one planning and one playing, tried to get diamonds. They got to iron ore and died six times. Their 363 tool calls showed the problems this version fixes: damage interrupts that made drowning inescapable, hostile warnings only for mobs on screen, crafting losing ingredients in the grid, furnace recipes listed as craftable, `downscale` failing, a false damage event on joining dead, `walk_to`'s cube-shaped range, no way out of a hole, `blocked` without a position, failures without a clear flag, fish flooding the sightings, and one agent's `observe` taking the other's events. The reflexes come from the same test: most deaths came from reacting too slowly, not from the tools.

**Tested after the fixes,** with three rebuilds as testing turned up more:
- **Joining and events:** joining dead logged no false damage. Session ids, per-client events, `hostile_near` for mobs off screen, and damage naming the mob all work.
- **Walking:** `walk_to` gives `no_path` rather than a false `arrived` two blocks up. With `dig`, it got off a tree with no safe way down, dug 7 blocks down into a hill, and dug stairs 7 blocks back up.
- **Walking within reach:** `mine` broke a log 5.6 blocks away, `interact_block` opened a table from 9 blocks away, and `blocked_by` gave the leaves' position.
- **Crafting:** planks, sticks, a table and a pickaxe, with the grid empty after each one. A 3x3 recipe with no table failed cleanly with nothing moved, and `list_recipes` marks 3x3 recipes and lists no furnace ones.
- **Screenshot:** `downscale: 3` gave a 319x327 image at a window size the old code rejected.
- **Reflexes:**
  - **fight:** took over mid-`mine` and mid-`craft`, killed a zombie and a spider, and handed back.
  - **flee:** ran 60 blocks at low health, and fled a creeper at 5.1 blocks.
  - **swim:** brought the player up from y=52 each time air ran low, for 30 seconds with no damage.
  - **look_around:** glanced and turned back to within the 1.5° settle tolerance.

**The armor run.** The two agents ran again with a bigger goal: full diamond armor, with a base and a food farm on the way. The planner wrote a sound 8-phase plan. The actor got to stone tools and a furnace, drowned once, lost everything, and stopped at 402 calls with no armor. The log showed five problems, all fixed and then tested:
- **Tools in the main inventory:** with both pickaxes moved off the hotbar, `mine` swapped the stone one in and broke stone in 23 ticks.
- **Water:** breaking coal beside the lake returned "Water is flowing in from -726, 53, 138." With sneak held to keep the player sinking, the swim reflex swam up from y=49 three times and waited for full air, with no damage.
- **Stepping aside:** `place` into the player's own block shuffled out and placed it. In a 1x1 shaft it reported `in_the_way`.
- **Results:** a timeout gave `player_position`, events carried `seconds_ago`, yaw stayed within range, and a chest with no planks or table said both.

**A gap found while testing, not fixed:** reflexes stop two minutes after the agent's last call, so that they never interfere when you play yourself. A test ended with the player left in deep water. Swim kept it afloat for two minutes, then stopped, and it drowned 20 seconds later.

**Not yet exercised:** the eat reflex, since food stayed full, a fight giving up as `unreachable`, `mine` refusing lava, and `interact_block` retrying from another spot. Also `open_world`.
