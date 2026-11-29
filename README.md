> **This branch is a backup. Nothing is being worked on here.**
>
> It holds the first project in this repository, as it stood when it was set aside on 2026-11-23. In the working copy these files sat in a folder called `backup/` until 2026-11-29, when they were moved to this branch. Here they are at the top level. The branch has no earlier history.
>
> What this branch contains:
>
> - **The MCP agent** (`src/mcmcp/`, Java): a Java agent that puts an MCP server inside Minecraft, so that an AI agent can play the game. Built with `build.cmd`. `WALKTHROUGH.md` explains the code.
> - **The STEVE-1 runner** (`steve/`): our own scripts for setting up and running the STEVE-1 model: `setup.cmd`, `run.cmd`, `worker.py`, `requirements.txt`.
> - **`docs/neuron-brain.pptx`**: the first presentation about the spiking brain.
>
> What it does not contain, because these were downloads and never ours: the STEVE-1 and MineCLIP code, the Python environment and the model weights, about 4.3 GB. `steve/setup.cmd` downloads them again.
>
> The work that followed, a spiking brain that learns to play by watching, is in the branch `backup-cpp-spiking-brain-2026-11-29`.

# minecraft-mcp

A Java agent that puts an MCP server inside Minecraft: Java Edition, so Claude Code can play as you. You start the game from the official launcher with your own account and open a world, then tell Claude what to do. It uses only the game's own code and the Java runtime the game ships with: no mod loader, no libraries, no screen scraping.

**Status:** tested in a 26.3 world, including the reflexes and digging. The eat reflex hasn't been exercised yet. WALKTHROUGH.md point 20 lists what has and hasn't been tested.

## Setup

1. Install version 26.3 with the official launcher and start it once, so its files are downloaded. You don't need to install Java.
2. Build the agent jar:

   ```bash
   build.cmd
   ```

3. In the official launcher, open Installations and create or edit an installation pinned to **26.3**, not "Latest release", because the jar is compiled against 26.3. Under More options, add this to the JVM arguments:

   ```text
   -javaagent:D:\Projects\minecraft-mcp\build\minecraft-mcp.jar
   ```

   To use a port other than 25599, add it after an `=`, as in `...minecraft-mcp.jar=25600`.

4. Register the server with Claude Code once:

   ```bash
   claude mcp add --scope user --transport http minecraft http://127.0.0.1:25599/mcp
   ```

## Play

1. Start the 26.3 installation from the launcher and open a world.
2. Press F3+P once, so the game doesn't pause when you switch to Claude Code. The setting is saved.
3. Start a Claude Code session and tell it what to do. Claude Code connects when a session starts, so if the game wasn't running then, reconnect with `/mcp`.

The bot plays as you, in your world, so it can change your saves. It can technically join servers too, but keep it to your own worlds: botting on public servers can get your account banned.

While Claude is playing, reflexes act on their own: fighting back, fleeing creepers or when health is low, eating, swimming up for air, and glancing around while idle. They only run during Claude's actions or within two minutes of its last tool call, so they leave you alone when you play yourself. Ask Claude to turn any of them off with `set_reflexes`. `walk_to` only digs when asked, so it won't tunnel through your builds by accident.

## Event log

Whenever you're in a world on this installation, whether or not Claude is connected, everything is written to `%APPDATA%\.minecraft\logs\minecraft-mcp\`. Each world session gets its own folder, named with its start time and world, holding `events.jsonl` and any screenshots Claude took. The log records joining and leaving the world, damage and what caused it, death, respawning, chat, hostile mobs coming near, what the reflexes did, mobs coming into and out of view, inventory changes and every tool call. Other installations load no jar, so nothing is recorded there.

## Read more

[WALKTHROUGH.md](WALKTHROUGH.md) explains how the code works.
