> **This branch is a backup. Nothing is being worked on here.**
>
> It holds the project as it stood on 2026-11-29, just before the brain engine was rewritten in Rust.
>
> What this branch contains:
>
> - **The brain** (`brain/src/`, C++ and CUDA): the spiking brain of 37 neurons that learned to chop trees by watching a scripted teacher. With it are its practice world, the teacher, the 12 senses and the learning rule.
> - **The saved brains** (`brain/state/`): every brain file from the experiments. The one that was in use is `2026-11-24_taught-by-teacher_well-inside-reach_20-minutes.bin`.
> - **The recorder** (`recorder/`, Java): the agent that runs inside Minecraft, casts the 576 rays, sends the records and presses the keys the brain asks for.
> - **`LOGBOOK.md`**: every recording, run, experiment and decision up to this day.
> - **`Lessons.md`**: how this brain works, with what was measured, and what the next one should become.
> - **`docs/inside-the-brain.pptx`**: one real tick followed through the record, the senses, the network and back to the game.
>
> What it does not contain:
>
> - **The test world** (`worlds/Brain`), because its files carry a Minecraft account ID.
> - **The recordings** (`brain/recordings/`, 232 MB).
> - **The commit history**, which also held the test world. The branch starts here.
> - **The first project**, an MCP server for agents to play the game. That is in the branch `backup-mcp-agent-and-steve1`. Where the text below says it is kept in `backup/`, read that branch.

# A brain that learns to play Minecraft by watching

Two programs that talk to each other on this computer:

- **The recorder** (`recorder/`, Java) runs inside Minecraft Java 26.3. Twenty times a second it turns what you see into numbers, a grid of 32 by 18 rays that each report the block they hit and how far away it is, adds what your controls did, and sends that to the brain. When the brain is playing, the recorder presses the keys the brain asks for.
- **The brain** (`brain/`, C++ and CUDA) is a small network of spiking neurons. It watches the stream, compares what it would have pressed with what you pressed, and adjusts the strengths of its connections every tick. It grows new connections, drops ones that don't help, and adds neurons when it stops improving.

The earlier project, an MCP server for agents to play the game, is kept in `backup/`.

## Build

Both need Minecraft 26.3 to have been started once from the official launcher. The brain also needs Visual Studio with the C++ tools, the NVIDIA CUDA toolkit, and a graphics driver at least as new as that toolkit.

```
recorder\build.cmd
brain\build.cmd
```

They write `build\minecraft-recorder.jar` and `build\brain.exe`.

## Set up the game

In the Minecraft launcher, edit your 26.3 installation, open More Options, and add this to the JVM arguments:

```
-javaagent:D:\Projects\minecraft-mcp\build\minecraft-recorder.jar
```

The recorder does nothing until a brain connects, so the game runs as usual without one.

## Run

Start the game, open a world, then in a terminal:

```
brain\run.cmd watch
```

| Command | What it does |
|---|---|
| `watch` | Watches you play and learns from it. |
| `play` | The same, and the brain plays too. Touch the keyboard or mouse and it lets go at once; it takes the controls back after you have left them alone for a second, and it learns from what you did in between. |
| `record` | Only saves what the game sends, with no brain. |
| `replay FILE` | Learns from a saved recording, as fast as the computer allows. |
| `practice` | Tests the brain in a small built-in world with a scripted teacher. No game needed. |
| `selftest` | Checks the neuron, the CPU against the GPU, and the file formats. |
| `info` | Prints the saved brain: its neurons and every connection. |
| `probe "Log above=0.8"` | Asks the saved brain what it does for given sense readings. |
| `inspect FILE` | Shows what a recording holds, with a picture of the ray view at one tick. |

While watching or playing, press `p` to switch between the two, `s` to save and `q` to save and quit. `brain\run.cmd help` lists every option.

The brain is saved to `brain\state\brain.bin`. Watching and playing also save a recording under `brain\recordings\`, about 340 MB for an hour of play. Pass `--no-record` to skip that.

## What the brain can and can't do yet

It starts with 37 neurons: 12 senses (where the log to go for is, whether the crosshair is on it, whether any log is in reach, whether something is in the way, whether its feet are off the ground), a partner for each sense that holds back instead of pushing, 6 inner neurons, and 7 controls (forward, jump, attack, and turning each way). That is enough to learn walking up to a tree, jumping up a step on the way, and chopping it, and nothing else.

The practice world is a small made-up field of blocks inside the brain program, with trees of 4 to 9 logs and low hills of one-block steps. The program casts the same rays through it that the recorder casts in the game. In it the brain learns from an hour of watching the scripted teacher, which the computer gets through in about 20 seconds. While it watches, the teacher's view is knocked to a random direction every 15 seconds or so, so the brain also sees how to get back from places the teacher would never end up in by itself. Of 15 brains taught that way and then left alone for five minutes in three worlds each, 43 of the 45 runs chopped at least 85% as many logs as the teacher. Lessons used to be 20 minutes, which gave 37 of 45: the jump lesson is rare, under half a percent of what the brain watches, and 20 minutes leaves it at the edge of pressing the key. The brain in use was taught for 20 minutes, before the trees got taller, and plays them without retraining: 97.8% of the teacher's logs over 160 worlds, and never under 92%. That is a toy with a perfectly consistent teacher.

A log counts as in reach only when it is half a block inside the player's reach. At the very edge of reach only a sliver of a log can be reached, the rays find it on some ticks and miss it on others, and the aim never settles. The margin makes that rare. It still happens: the teacher itself stalls in about 1 practice world in 160.

While the crosshair is on a log, the aim senses point only at that log, so nothing pulls the view off the log being chopped. The brain in use was taught before that change and plays a little better with it. Whether brains taught with it come out as reliable is not settled yet.

A log too high to reach from the ground the player stands on is left out of the senses, as if it were not there, so the brain goes on to another tree and does not wait under it. A log overhead counts as in reach at the game's full reach, because walking can't bring it any nearer than it is high. The practice world has trees taller than the reach to test this: one tree in three keeps a log or two that can't be chopped.

A brain taught only in the practice world does play the real game: it chopped 51 logs in five minutes there and jumped every step in its way. Once in that run it stood still for 43 seconds, at the very edge of a log's reach, until it was moved. With the half-block margin, the next run walked on from that same ledge: 40 logs in three and a quarter minutes, with no help. With the aim staying on the log, the run after that chopped 55 logs in its first four minutes. Then it walked off a hillside under logs it could not reach and found no more. With logs too high to reach left out, the run after that chopped 98 logs in seven minutes and was never stuck. From recordings of a person in the real game the brain learns when to walk and when to attack, but not yet how to aim. `LOGBOOK.md` has every experiment so far, with its numbers.

It only reacts to the present tick, has no memory of where things were, and does not fight, eat or avoid danger. Keep it off public servers.
