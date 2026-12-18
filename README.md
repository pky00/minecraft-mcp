> **This branch is a backup. Nothing is being worked on here.**
>
> It holds the project as it stood on 2026-12-18, just before it was scrapped to start over.
>
> What this branch contains:
>
> - **The engine** (`engine/`, Rust): runs a brain of spiking neurons that is fed the game's rays, its hotbar, its hands and the menu that is open, and has 26 controls. It teaches a brain from a scripted teacher in a practice world or from a recording of a player, and can run one against the game.
> - **The recorder** (`recorder/`, Java): the agent that runs inside Minecraft 26.3. It casts the 576 rays, records every control and every item slot, records a world by its name with no engine running, and presses the keys a brain asks for.
> - **`LOGBOOK.md`**: every recording, run, experiment and decision up to this day, with the numbers.
> - **`Lessons.md`**: what the brain is meant to become and why, with what was measured on the way.
> - **`docs/TEST-PLAN.md`** and **`docs/inside-the-brain.pptx`**.
>
> What it does not contain:
>
> - **The saved brains** (`brain/state/`, 267 MB) and **the recordings** (`brain/recordings/`, 242 MB). They are kept on Peter's PC, in `backup\2026-12-18_rust-engine_not-on-github`.
> - **The test world** (`worlds/Brain`), because its files carry a Minecraft account ID. It is kept in the same place.
> - **The commit history**, which also held the test world. The branch starts here.
> - **The two earlier stages of the project.** They are in the branches `backup-cpp-spiking-brain-2026-11-29` and `backup-mcp-agent-and-steve1`.
>
> Where the text below says that work happens on `master`, read this branch. `master` was never pushed.

# A brain that learns to play Minecraft by watching

Two programs that talk to each other on this computer:

- **The recorder** (`recorder/`, Java) runs inside Minecraft Java 26.3. Twenty times a second it turns what you see into numbers, a grid of 32 by 18 rays that each report the block they hit and how far away it is, adds what your controls did, and sends that to the engine. When a brain is playing, the recorder presses the keys the brain asks for.
- **The engine** (`engine/`, Rust) runs a brain: a network of spiking neurons that is fed the rays, is always running whether or not a world is open, learns while it runs, and can grow and drop neurons and connections. A brain is a file. The engine makes one, teaches it, lets it play, and saves what it has become as a new brain that remembers where it came from.

| File | What it is for |
|---|---|
| `Lessons.md` | What the brain is meant to do and why, with what was measured on the way |
| `LOGBOOK.md` | Every recording, run, experiment and decision, with its numbers |
| `docs/TEST-PLAN.md` | Every scenario as a command to run, and what its result would tell us |
| `docs/inside-the-brain.pptx` | One real tick of the first brain, followed from the game and back |

## Where things stand

The engine is built and its 68 checks pass. **A brain fed the rays chops about half of what its teacher does when it plays alone**, measured on two brains over sixteen worlds each. It gets there by being coached, which means it plays while the teacher corrects it, and then finishing its lessons at a low rate of copying. A brain that only watches the teacher chops under a fifth. The link to the game has been tested against a stand-in for the recorder, and not yet against Minecraft.

A brain can also be played a recording of a person, over and over. **It does not yet redo a recording exactly.** Played a 23-second recording a thousand times, it answers each view with the same keys in 99.4% of ticks and with turns close to the player's, and gets everything right in about 82% of ticks. On a five-minute recording it gets the keys right in 95% of ticks and hardly learns the turning. `LOGBOOK.md` has the numbers.

## Build

The engine needs Rust, from rust-lang.org. It uses no outside libraries.

```
cd engine
cargo build --release
cargo test
```

That writes `engine\target\release\engine.exe`. `cargo test` runs the checks in about ten seconds.

The recorder needs Minecraft 26.3 to have been started once from the official launcher:

```
recorder\build.cmd
```

It writes `build\minecraft-recorder.jar`.

## Run the engine

`engine help` lists every command and option. `engine settings` lists every setting with what it means.

| Command | What it does |
|---|---|
| `engine new --out FILE` | Makes a new brain, fed the rays, with everything connected to everything. |
| `engine practice --state FILE --script "..."` | Teaches and tests a brain in the practice world. No game needed. |
| `engine watch --state FILE` | Runs the brain with the game, on its own clock. It watches you play and copies you. |
| `engine play --state FILE` | The same, and the brain plays. Touch the keyboard or mouse and it lets go. |
| `engine er --state FILE` | Evolution Rounds: copies the brain, lets every copy play, keeps the best. |
| `engine examine FILE` | A close look at a brain while it plays alone. Changes and saves nothing. |
| `engine info FILE` | What a saved brain is and where it came from. |
| `engine index FOLDER` | The family tree of the brains saved in a folder. |

A script for `practice` is a list of steps. Any step can end with settings to change first.

| Step | What happens |
|---|---|
| `teach MINUTES` | The teacher plays and the brain watches. |
| `coach MINUTES` | The brain plays and the teacher corrects it: for every view the teacher says what it would have done there. |
| `play MINUTES` | The brain plays alone, in worlds it has not had lessons in. |
| `dark MINUTES` | No world. The input layer holds darkness. |
| `replay PASSES` | A recording of someone playing, given with `--recording FILE`, is played to the brain that many times. It watches and copies. |
| `redo`, `redo N` | The brain is shown the recording's views in order with nothing changing in it, and each answer is compared with what was done next, tick by tick. With a number, the first N ticks that differ are listed. |
| `set` | Only changes settings. |
| `grow split`, `grow pair`, `grow single`, `drop` | Grows or drops neurons now. |

The lessons that gave the best brain so far, followed by five minutes alone in eight worlds:

```
engine practice --state brain\state\one.brain --knocks 3 --worlds 8 --script "teach 60; coach 60; coach 60 copying=0.1; coach 60 copying=0.02; play 5"
```

Playing a recording to a brain 300 times and checking its answers against the player's, tick by tick, with the first 50 ticks that differ listed:

```
engine practice --state brain\state\one.brain --recording brain\recordings\one.mcrec --set turn_spikes=6 --set turn_power=3 --set max_turn_degrees=16 --script "replay 300; redo 50"
```

The three settings give the turn controls more and finer sizes of turn than the default of 0, 1.11, 4.44 and 10 degrees a tick.

`engine examine FILE` plays a brain alone and reports what goes on inside it, and how often it does what the teacher would have done in the very same spot. That comparison is a steadier measure than counting logs, which swing a great deal from world to world.

While `watch` or `play` runs, a line typed into its window changes the brain as it runs: `randomness=0.05`, `plasticity=off`, `grow split`, `drop`, `play`, `watch`, `save`, `quit`.

A brain that has run is saved as a new file beside the one it was loaded from, and a line is added to `index.tsv` in that folder. Brains and recordings live in `brain\state` and `brain\recordings`, which are not in git.

## The practice world and the teacher

The practice world is a small field of trees and one-block steps inside the engine. It casts the same rays and builds the same records the game does. The teacher is a scripted player that walks to a log and chops it. It only ever gives lessons: when a brain plays, nothing presses a key but the brain's own control neurons.

## Set up the game

In the Minecraft launcher, edit your 26.3 installation, open More Options, and add this to the JVM arguments:

```
-javaagent:D:\Projects\minecraft-mcp\build\minecraft-recorder.jar
```

The recorder does nothing until an engine connects or a world that is to be recorded is opened, so the game runs as usual otherwise.

### Recording a world without the engine

Give a singleplayer world a name that starts with `Rec`, in capitals or not, for example `Rec survival`. Every time that world is opened the recorder writes everything to a new file in `brain\recordings`, named by the date, the time and the world, such as `2026-12-07_16-05_Rec-survival.mcrec`. It says so in the chat when it starts, and finishes the file when the world is closed. No engine and no command window are needed.

- The file is the same as one the engine records, so `replay` and `redo` read it.
- It holds the ray view, every control listed under "The controls", health and food, and for each tick every item in the open menu or the inventory, with its count, its wear and its place.
- Nothing typed is ever recorded. In a menu with a box to type in, such as an anvil or an open recipe book, only the mouse is. On any other screen, such as chat, a sign or the pause menu, nothing is.
- A world on a server is never recorded this way.
- An hour of play is about 393 MB.

`worlds\Brain` is the master copy of the world that brains are tested in. Before a run in the real game it is copied over the save of the same name, so every run starts from the same place.

Keep a brain off public servers.

## The controls

A brain has 26 controls: a player's hands on the keyboard and mouse.

| Controls | What they do |
|---|---|
| Forward, Back, Left, Right, Jump, Sneak, Sprint, Attack, Use | Held for as long as they fire |
| Drop, Inventory, Swap hands, Pick block | One press each time they start to fire |
| Turn left, Turn right, Look up, Look down | The mouse |
| Slot 1 to Slot 9 | Which hotbar slot to hold |

In a menu of item slots (the inventory, a chest, a crafting table) the same hands do what a player's do: the mouse moves the pointer, Attack and Use are its left and right button, Sneak is shift, and Inventory closes the menu. Chat, commands, screenshots, the camera keys and the pause menu are left out, and so is the scroll wheel inside menus.

## What a brain sees

Only what is on a player's screen, and nothing worked out for it.

| Part | Inputs |
|---|---|
| The rays | What each of 576 rays hit and how far away, and what the crosshair is on |
| The body | Looking up or down, off the ground, blocked, in water, hurt, and one that is always on |
| Hands and hotbar | The item in each hotbar slot, in the hand and in the other hand, with how many and how worn, and which slot is held |
| An open menu | Every slot around the pointer, as a grid with the slot under the pointer in the middle, and what is on the pointer |

Every block type and item type has a small code that each brain learns for itself. While a menu is open the rays are dark, because the menu is what a player looks at. The rest of the inventory is not shown until it is opened. Health and hunger are not shown as such, only being hurt.

A brain saved before it had all 26 controls or could see items opens with the new parts added and unconnected, and plays as it did.

## Where the earlier work is

Work happens on `master`. A saved state of the code is a branch whose README says it is a backup and what it holds.

| Branch | What it holds |
|---|---|
| `backup-rust-engine-2026-12-18` | The Rust engine and the recorder as they stood on 2026-12-18: a brain fed the rays, its hands and menus, with 26 controls, that learns from a teacher or from recordings of a player. |
| `backup-cpp-spiking-brain-2026-11-29` | The first brain: 37 spiking neurons in C++ and CUDA, fed 12 hand-made senses, that learned to chop trees by watching a scripted teacher. |
| `backup-mcp-agent-and-steve1` | The first project: an MCP server inside Minecraft for agents to play the game, and the scripts that ran the STEVE-1 model. |

What is not on GitHub is kept on Peter's PC in `backup\`, which git ignores: the saved brains, the recordings, the test world and the downloads of the first project.
