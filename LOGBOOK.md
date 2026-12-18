# Logbook

What was recorded, which brains were saved, and what each experiment showed. Newest entry last.

Recordings live in `brain\recordings\` and brains in `brain\state\`. Neither folder is in git, so this file is the only record of what each one is. File names start with the date.

## The test world

`worlds\Brain` is the master copy of the test world (in git, commit `054d673`).

- Seed 64445142, survival, peaceful, cheats allowed.
- The player starts on block 4, 112, 3, facing south with the view level.
- Before a run, copy it over `%APPDATA%\.minecraft\saves\Brain` while the world is closed. That puts the trees back and the player on the start block.

## Recordings

| File | What it holds | Length | Notes |
|---|---|---|---|
| `2026-11-23_21-32_one-tree_clicks-mislabelled.mcrec` | Peter spawns, walks to the acacia tree, chops 4 logs | 494 ticks, 24.7 s | Left clicks are labelled "another program" (a recorder bug, fixed afterwards). Only usable with `--learn-from-programs`. |
| `2026-11-23_21-39_one-tree_clean.mcrec` | The same run again, 5 logs | 477 ticks, 23.9 s | Labels correct. The brain learns from 467 of the ticks. |
| `2026-11-23_22-25_brain-playing_live-test-1.mcrec` | The one-tree brain playing alone, then Peter taking over | 1,130 ticks, 56.5 s | 1,080 ticks are the brain's, 41 are Peter's. |
| `2026-11-23_22-39_many-trees_5-minutes.mcrec` | Peter going from tree to tree and chopping, from the master world | 6,235 ticks, 311.8 s, 27.8 MB | At least 44 logs, acacia and oak, chopped from about 18 different spots. All labelled as Peter's; the brain learns from 6,225 ticks. Strafing or backing on 137 ticks and turns faster than 10 degrees a tick on 88, neither of which the brain can do. Blocked on only 49 ticks. |
| `2026-11-23_22-55_brain-playing_live-test-2.mcrec` | The many-trees brain playing alone for two minutes | 2,496 ticks, 124.8 s, 11.2 MB | 98% of ticks are the brain's. It dies once, at 39 s, and respawns; the tick numbers restart there. |
| `2026-11-24_11-54_live-test-3_brain-and-peter-taking-turns.mcrec` | Ten minutes from the master world: the experiment 3 brain plays, Peter takes over when it stalls and chops, then hands back, five times | 12,053 ticks, 602.6 s, 53.8 MB | 74% of ticks are Peter's (about 80 logs), 26% the brain's (1 log). Also usable as a second long recording of Peter. |
| `2026-11-24_16-14_live-test-4_teacher-taught-brain-playing.mcrec` | The teacher-taught brain playing from the master world, learning switched off | 4,220 ticks, 211.0 s, 18.8 MB | 96.8% of ticks are the brain's: 42 logs. Peter took over twice, 124 ticks, to jump it past a step. |
| `2026-11-24_20-30_live-test-5_steps-and-knocks-brain-playing.mcrec` | The brain taught with steps and knocks playing from the master world, learning switched off | 6,209 ticks, 310.4 s, 27.7 MB | 96.9% of ticks are the brain's: 51 logs, 50 jumps, never stopped by a step for longer than 1.4 s. One standstill of 43 s at the edge of reach, which Peter ended. |
| `2026-11-24_21-07_live-test-6_well-inside-reach-brain-playing.mcrec` | The brain taught with the half-block margin on reach playing from the master world, learning switched off | 3,890 ticks, 194.5 s, 17.4 MB | 98.7% of ticks are the brain's: 40 logs, 22 jumps, no standstill, and no help from Peter. It walked off the ledge where live test 5 stood still. |
| `2026-11-25_13-38_live-test-7_aim-stays-with-the-log.mcrec` | The same brain as live test 6 playing from the master world with the aim staying with the log under the crosshair, learning switched off | 6,099 ticks, 304.9 s, 27.2 MB | 99% of ticks are the brain's: 55 logs, all in the first 249 s, with no dither on the ledge. Then it walked off a hillside under logs too high to reach and found no more. Peter took over at the end, when it was jumping against a wall. |
| `2026-11-25_14-28_live-test-8_too-high-logs-left-out.mcrec` | The same brain playing from the master world with logs too high to reach left out of the senses, learning switched off | 8,514 ticks, 425.7 s, 38.0 MB | 98% of ticks are the brain's: 98 logs in seven minutes, with no standstill, no circling and no fall. Peter moved the mouse five times, 157 ticks in all, and never moved the player. |
| `2026-12-07_14-49_live-test-9_one-tree-replay-brain_new-engine.mcrec` | The new engine's first run in the game: the brain overfitted on `one-tree_clean` playing from the master world, learning switched off | 2,329 ticks, 116.5 s, 10.4 MB | 2,274 ticks are the brain's and 46 Peter's, who moved the mouse twice. 3 logs. The file was saved as `2026-12-07_12-47-49_live.mcrec`, the engine's own name, which is in UTC. |
| `2026-12-18_15-31_RecMain.mcrec` | Peter playing survival from the start of a new world: wood, a crafting table, tools, stone, coal, iron, a furnace, food, a bed | 30,338 ticks, 25.3 min of play over 37 min, 158 MB | The first recording in the second format, with every control and the items. 30,124 ticks are his. The mouse buttons in menus are wrong in it (1,703 ticks): see 2026-12-18. **Deleted on 2026-12-18 at Peter's word.** |

## Brains

| File | Where it came from | Size |
|---|---|---|
| `2026-11-23_one-tree_300-passes.bin` | A fresh brain (seed 1) trained on `one-tree_clean` for 300 passes | 71 neurons, 274 connections, 140,100 ticks of learning |
| `2026-11-23_one-tree_300-passes_after-live-test.bin` | The one above after the live test, where it also learned from 41 ticks of Peter taking over | 71 neurons, 274 connections, 140,141 ticks of learning |
| `2026-11-23_many-trees_60-passes.bin` | A fresh brain (seed 1) trained on `many-trees_5-minutes` for 60 passes | 91 neurons, 270 connections, 373,500 ticks of learning |
| `2026-11-23_many-trees_60-passes_after-live-test.bin` | The one above after live test 2, where it also learned from 21 ticks of Peter at the respawn | 91 neurons, 270 connections, 373,521 ticks of learning |
| `2026-11-24_many-trees_60-passes_wall-sense_turns-in-degrees.bin` | A fresh brain (seed 1) with the "Wall ahead" sense and turns matched in degrees, trained on `many-trees_5-minutes` for 60 passes | 91 neurons, 296 connections, 373,500 ticks of learning |
| `2026-11-24_many-trees_wall-sense_after-live-test-3.bin` | The one above after live test 3, where it learned from 8,861 ticks of Peter taking over. That changed it a lot: see experiment 3. | 91 neurons, 308 connections, 382,361 ticks of learning |
| `2026-11-24_taught-by-teacher_20-minutes.bin` | A fresh brain (seed 4) that watched only the scripted teacher in the practice world for 20 minutes. The first brain to play well in the real game: live test 4. | 35 neurons, 116 connections, 23,999 ticks of learning |
| `2026-11-24_taught-by-teacher_after-live-test-4.bin` | The one above after live test 4. Same connections and strengths, but saved with learning switched off in its settings, so train further from the original. | 35 neurons, 116 connections, 24,123 ticks of learning |
| `2026-11-24_taught-by-teacher_steps-and-jumping_20-minutes.bin` | A fresh brain (seed 5) with the "Off the ground" sense that watched the teacher for 20 minutes in the practice world with steps. It jumps when a step stops it. See experiment 5. | 41 neurons, 149 connections, 23,999 ticks of learning |
| `2026-11-24_taught-by-teacher_steps-jumping-knocks_20-minutes.bin` | A fresh brain (seed 5) that watched the teacher for 20 minutes in the practice world with steps, with the teacher's view knocked every 15 seconds. It jumps, and it looks back up when it has lost the logs. 11 of 11 solo runs within 95% of the teacher. It played live test 5. See experiment 6. | 37 neurons, 118 connections, 23,999 ticks of learning |
| `2026-11-24_taught-by-teacher_steps-jumping-knocks_after-live-test-5.bin` | The one above after live test 5. Same connections and strengths, but saved with learning switched off in its settings, so train further from the original. | 37 neurons, 118 connections, 24,186 ticks of learning |
| `2026-11-24_taught-by-teacher_well-inside-reach_20-minutes.bin` | A fresh brain (seed 6) taught like the one from experiment 6, after a log came to count as in reach only half a block inside the player's reach. At least 95% of the teacher's logs in each of 15 solo runs. The one to try in the game next. See experiment 7. | 37 neurons, 122 connections, 23,999 ticks of learning |
| `2026-11-24_taught-by-teacher_well-inside-reach_after-live-test-6.bin` | The one above after live test 6. Same connections and strengths, but saved with learning switched off in its settings, so train further from the original. | 37 neurons, 122 connections, 24,040 ticks of learning |
| `2026-11-24_taught-by-teacher_well-inside-reach_after-live-test-7.bin` | `..._well-inside-reach_20-minutes.bin` after live test 7. Same connections and strengths, but saved with learning switched off in its settings, so train further from the original. | 37 neurons, 122 connections, 24,020 ticks of learning |
| `2026-11-24_taught-by-teacher_well-inside-reach_after-live-test-8.bin` | `..._well-inside-reach_20-minutes.bin` after live test 8. Same connections and strengths, but saved with learning switched off in its settings, so train further from the original. | 37 neurons, 122 connections, 24,156 ticks of learning |

The four brains from 2026-11-23 have the old "Blocked ahead" sense and were taught the square root of each turn. The program still loads them and they play exactly as they did. If one were trained further, it would learn turns by the new rule.

## 2026-11-23: day log

Everything done that day, in order. Times are from file and log timestamps where there was one.

**Before this.** The repo held an MCP server that let an agent play Minecraft through tools, plus an attempt at running the STEVE-1 model. The new direction: a brain of spiking neurons that watches Peter play and learns to play like him, starting very small (walk to trees and chop them).

| Time | What |
|---|---|
| | Moved the whole MCP-agent project and the STEVE-1 code into `backup\` (commit `3d5a97b`). |
| | Peter updated the NVIDIA driver from 610.78 to 621.24. With the older driver, programs built with the CUDA 13.4 toolkit compiled but refused to run. |
| 18:26 | Built the recorder (Java, runs inside the game) and the brain (C++ and CUDA). Commit `50c32a4`. |
| | The settings from the presentation did not learn in the practice world (0 logs alone). Found by experiment what does: learning rate 0.01 to 0.5; the tag fading in 100 ms instead of 1000; a control counting as fully on at 3 spikes a tick and held at 2; strongest connection 100 instead of 60; an all-or-nothing "Log out of reach" sense in place of a distance; added senses for "No log in view", "Looking up" and "Looking down"; a partner neuron for each sense that holds back instead of pushing; new connections to controls sprout from the sender with the most credit. That last one took it from 0 to about 120 logs. |
| | Practice world, seeds 1 to 10: the brain alone chops 121 to 143 logs in five minutes against the scripted teacher's 130 to 149, and 0 before watching. |
| | A second model reviewed the code. Ten findings, all fixed, among them: keys not read while streaming, the brain's own play labelled as the player's, a late pairing of view and controls in live mode, and weak self-tests. |
| 19:57 | Full test pass on the new driver: self-tests on CPU and GPU, practice seed 7 (121 logs against 142, identical on CPU and GPU), link tests with a stand-in game, and the recorder jar loaded as a real agent without the game. |
| | Moved the old agent's compiled output into `backup\build`. |
| 21:12 | Peter created the world "Brain". Copied it to `worlds\Brain` as the master and committed it (`054d673`). |
| 21:20 | First recording attempt. Nothing was recorded: the recorder had gone silent when the world was closed earlier. Found the cause in the game's jar, reproduced it with a stand-in game, fixed it (jar rebuilt 21:29). |
| 21:32 | Recording 1. The data was coherent, but left clicks were labelled "another program". Fixed (jar rebuilt 21:36). |
| 21:39 | Recording 2, clean. |
| | Trained a fresh brain on recording 2 for 300 passes. Experiment 1 below. |
| 22:25 | Live test: the brain played in the real game. This also confirmed the fix for going silent, since a world had been closed earlier in that game session. |
| | Gave the recordings and brains descriptive names and started this logbook. |
| 22:39 | Peter recorded 5.2 minutes of going from tree to tree. Checked: coherent, all labelled as his, 1.58 ms a tick to read the view, 3 missed ticks. |
| | Trained a fresh brain on it for 60 passes (123 seconds). Experiment 2 below. |
| 22:55 | Live test 2: the many-trees brain played in the real game for two minutes. Four logs, one death by falling. |

**Decisions made along the way.**

- A recording is stopped with Esc in the game and then `q` in the terminal. Pausing already stops ticks from being sent, so nothing after Esc is in the clip. An automatic stop was considered and not wanted.
- The world is reset from the master copy before every run. The world that was played is moved aside, not deleted.
- The brain's file for each experiment is kept, with a spare copy made before any run that could change it.
- Changing how turns are coded was shelved after experiment 1, because the brain turned enough in the live test. Experiment 2 brought it back.

**Still open.** The three recorder fixes and this logbook are not committed yet.

## 2026-11-23: first runs in the real game

Three recorder bugs showed up only in the real game. All three are fixed and confirmed there.

- **Went silent after a world was closed.** The game empties its task queue when you leave a world and the recorder's task went with it. Now a task that hasn't run after a second is posted again (`Ticker.java`).
- **Left clicks blamed on another program.** Minecraft 26.3 numbers the mouse buttons 1, 2, 3; the recorder assumed 0, 1, 2 (`UserInput.java`).
- **Timing line missing from the game's log.** It was printed in a way the game doesn't copy into its log (`Recorder.java`).

Reading the view costs 1.7 ms a tick, out of the 50 a tick has. A few ticks are missed per recording (6, 3 and 1 in the three so far), mostly while the world loads: when the game runs two ticks in one frame, the recorder only sees the second. The brain skips those when learning.

## 2026-11-23: experiment 1, overfit one clip

**Question.** Can the brain learn from one short clip of Peter walking to a tree and chopping it?

**Training.** A fresh brain, 300 passes over `one-tree_clean`, 27 seconds on the CPU.

```
brain\run.cmd replay brain\recordings\2026-11-23_21-39_one-tree_clean.mcrec --cpu --passes 300 --state brain\state\2026-11-23_one-tree_300-passes.bin
```

| Pass | 1 | 2 | 5 | 10 | 20 | 50 | 100 | 300 |
|---|---|---|---|---|---|---|---|---|
| Match | 47% | 60% | 68% | 73% | 75% | 78% | 80% | 80% |

Match by control at the end: Attack 94%, Forward 67%, Look down 31%, Look up 19%, Turn right 16%, Turn left 4%. Jump never happened in the clip.

The brain grew from 33 to 71 neurons (19 growth steps of 2) and from 49 to 274 connections. Growing did not raise the match.

**Live test.** The brain alone in the real game, from the master world:

- 0.5 to 4 s: walked forward and turned right about 20 degrees to face the tree.
- 4 to 8 s: crosshair on a log 3.1 blocks away, held attack until it broke.
- 8 to 10 s: looked up for the next log and walked in under the tree.
- 10 to 54 s: stuck, pressing forward into the trunk with the crosshair on a log, never attacking.

In the built-in practice world, which it had never seen, it chopped 3, 6 and 8 logs in five minutes (seeds 1 to 3) against the teacher's 135 to 140.

**What it showed.**

- It learns from real play: before training it did nothing; afterwards it walked to the tree, aimed and broke a log.
- It did not overfit. The brain has no memory, so things like the half-second pause at the start can never be matched.
- It learned "blocked ahead means walk forward" at full strength, and that being blocked holds attack back. In the clip Peter was only ever blocked while holding forward. That is the loop it got stuck in.
- It picked up other coincidences: attack is driven harder by "looking down" and "log to the left" than by "log at crosshair".
- The inner neurons do little. Only 4 of the 44 free ones strongly drive a control; most of what works is a direct link from a sense to a control.
- Turns are coded as the square root of their size, which shrinks rare mouse flicks when they are averaged. Live, the brain still turned enough, in steps of about one degree, so this is shelved.

## 2026-11-23: experiment 2, a long recording of many trees

**Question.** Does a longer, more varied recording fix what one clip got wrong, above all the "blocked means walk" loop?

**Training.** A fresh brain, 60 passes over `many-trees_5-minutes`, 123 seconds on the CPU.

```
brain\run.cmd replay brain\recordings\2026-11-23_22-39_many-trees_5-minutes.mcrec --cpu --passes 60 --state brain\state\2026-11-23_many-trees_60-passes.bin
```

| Pass | 1 | 2 | 7 | 20 | 60 |
|---|---|---|---|---|---|
| Match | 70% | 71% | 72% | 72% | 72% |

Match by control at the end: Attack 92%, Forward 66%, Jump 26%, Look down 18%, Turn left 17%, Turn right 15%, Look up 15%.

The brain grew from 33 to 91 neurons (29 growth steps) and ended with 270 connections. Again growing did not raise the match.

**Practice world.** It chopped 2, 2 and 0 logs in five minutes (seeds 1 to 3), fewer than the one-clip brain's 3, 6 and 8.

**Live test 2.** The brain alone in the real game for two minutes, from the master world (`live-test-2` recording):

| Time | What happened |
|---|---|
| 0 to 5 s | Walked forward towards the first acacia tree. |
| 5 to 10 s | Passed it on the left, looked down and attacked the grass. |
| 10 to 35 s | Walked about 100 blocks south-east, jumping now and then, crosshair mostly on grass. |
| 35 to 39 s | Walked off an edge at 66, 97, 74 and fell to y 37. The game log: "fell from a high place". |
| 40 s | Peter clicked Respawn; the brain took over again a second later. |
| 41 to 50 s | Walked south from the spawn point. |
| 50 to 59 s | Reached an oak tree at -4, 108, 35 and broke two logs (3.0 s and 3.3 s of attacking each). |
| 60 to 85 s | Wandered close by. For ten seconds it stood still looking straight down and dug at the ground. |
| 85 to 99 s | Reached an acacia at -3, 104, 49 and broke two logs. |
| 99 to 110 s | Kept attacking, now at dirt. |
| 110 to 125 s | Stuck walking into a dirt wall, blocked 80 to 100% of the time, until Peter stopped it. |

Four logs on two trees in two minutes, against one log in live test 1. It moved from tree to tree by itself, which the one-clip brain never did.

What went wrong, and why:

- **It walked past the first tree.** Its turns were too weak to line up in time.
- **It walked off a cliff.** It has no sense for a drop ahead, and nothing in a recording of someone who never falls can teach it one.
- **It digs at the ground.** Peter held attack 83% of the time, also between logs, so the brain attacks whenever logs are near, whatever the crosshair is on.
- **It ended in the "blocked means walk" loop again**, this time against dirt.

**What the wiring looks like.** Cleaner than experiment 1: the coincidences are gone and the right senses drive the right controls.

- Attack is driven by "Log at crosshair" at 99.5.
- Forward by "Log out of reach", "Blocked ahead" and "No log in view".
- Jump by "Blocked ahead".
- Turn right by "No log in view", which is Peter's way of searching.
- Turn left, Look up and Look down by "Log to the left", "Log above" and "Log below", but weakly (strengths 8 to 18).

**What it showed.** More data did not help, because the two things holding it back are in the design, not in the amount of data.

- **"Blocked ahead" echoes the player's own key.** It is read from the game's collision flag, which is only set while you walk into something. So in any recording, blocked always comes with forward held, and the brain learns "blocked means keep walking". Asked what it does with the crosshair on a log while blocked, the new brain still holds Forward (3.8 spikes a tick) and not Attack (0.7). The sense needs to say "there is a wall in front of me" from what the brain sees, not from what it is pressing.
- **Turning comes out too weak.** Peter turned on 32% of ticks, yet the brain's turn outputs are 0.2 to 0.65 spikes a tick, which is under half a degree. Turns are coded as the square root of their size and decoded by squaring, which shrinks an average of occasional turns. This was shelved after experiment 1; this run brings it back.
- Only 6 of the 64 free inner neurons strongly drive a control, and 13 have no outgoing connection.

Both can be changed and tested on the recordings that already exist, since a recording holds the whole ray view.

## 2026-11-24: day log

| What |
|---|
| Before building anything, measured on the long recording what a "wall ahead" sense read from the view would say, against the game's own blocked flag. |
| Gave new brains a "Wall ahead" sense in place of "Blocked ahead" (`senses.cpp`). Old brains keep "Blocked ahead". |
| Changed how turns are learned. First try: one spike worth a third of the fastest turn. Two of five practice runs collapsed, so that was dropped. Second try, kept: the player's and the brain's turns are compared in degrees, and a setting, `turn_power`, says how spikes become degrees. |
| A brain file now has one more setting. Files from before are recognised by their size and still load. |
| Rebuilt. Self-tests pass on CPU and GPU. Yesterday's brains play identically under the old and the new program. |
| Practice world with the teacher, five seeds, at three values of `turn_power`. |
| Retrained a fresh brain on the long recording, probed it, and ran it alone in the practice world. Experiment 3 below. |
| Measured how Peter actually turned when a log was off to one side. |
| 11:54: live test 3, ten minutes, with Peter taking over five times. Analysed it and compared the brain before and after. |
| Peter chose to stop patching the ten senses one at a time. Measured what his turns are aimed at before designing anything. A map of logs across the view turned out not to help; the reachable log nearest the crosshair did. |
| Built the "Aim" senses, "No log in reach", brought "Blocked ahead" back, and made the practice teacher play by the same rule. |
| Found that "Turn right" had never been connected to the sense for a log on the right. Changed how controls find new connections, how credit is counted, and how much turns weigh in learning; added half-second turn labels for recordings. Experiment 4 below. |
| Trained a brain with the scripted teacher only, to try in the real game. |
| Peter asked whether a low-resolution video stream would help. The recorder's 32 by 18 ray view already is one, with the block and its distance in place of colours. Feeding the whole grid to the brain in place of the 11 senses is left for later: measurement 1 of experiment 4 found no gain from it, and the open problem is learning from sparse turns, not what the brain is given. |
| 14:46: set up live test 4, the teacher-taught brain in the real game, with learning switched off. Section below. |
| 16:14: Peter ran live test 4. The brain broke 42 logs in three and a half minutes, alone but for two jumps from Peter. Named the recording, checked the brain was unchanged, and measured when Peter jumps in his own recordings. |
| Peter chose to teach jumping in the practice world. Gave it hills of one-block steps, gravity and jumping, and had the teacher jump when it is stopped. |
| The teacher then hopped in place for ever at some steps. Added the sense "Off the ground" and the teacher's rule to keep walking through a jump. New brains have 12 senses and start with 37 neurons. |
| Trained 15 seeds. Jumping is learned. A third of the brains play poorly for another reason, traced to a lesson the teacher almost never shows. Experiment 5 below. |
| Peter chose to add knocks: the teacher's view is thrown to a random direction now and then while the brain watches. The first knocked run showed the practice world could dead-end, so trees now regrow one at a time. |
| Compared four knock rates over 15 seeds and three test worlds each, at 20 and 60 minutes. The habit is cured; about one solo run in five still stalls for a new reason. Saved the most reliable brain. Experiment 6 below. |
| 20:28: Peter chose to try that brain in the game before fixing the stall. Set up live test 5, with learning switched off. Section at the end. |
| 20:36: Peter ran live test 5. The brain broke 51 logs in five minutes and jumped every step that stopped it. It stood still for 43 seconds once, at the very edge of reach of a trunk, until Peter moved it. Named the recording, checked the brain was unchanged, and traced the standstill. |
| Peter chose to fix the standstill. A log now counts as in reach only when it is half a block inside the player's reach: one threshold in `senses.cpp`, shared by the sense and the teacher. |
| Compared the old and the new program over 160 worlds, trained 15 fresh brains, and read the standstill's ticks again with the new sense. The teacher's stalls fell from 4 worlds in 160 to 1, and good solo runs of fresh brains rose from 34 of 44 to 44 of 45. Saved the most reliable brain. Experiment 7 at the end. |
| 21:06: Peter chose to try it in the game before the fuller fix. Set up live test 6, with learning switched off. Section at the end. |
| 21:10: Peter ran live test 6. The brain broke 40 logs in three and a quarter minutes with no help, and walked off the ledge where it had stood still. Named the recording, checked the brain was unchanged, and traced a 6-second dither on that ledge to the "Aim" senses pulling at the view while the crosshair is on a log. |
| Peter chose to fix the dither by having the "Aim" senses read nothing with the crosshair on a log. Built and measured it: the brain in hand played a little better, but 2 of 15 fresh brains trained with it were poor and longer training did not cure them. |
| Replaced it with a narrower change: with the crosshair on a log the aim points only at that log, and reads nothing if the log is a strip the rays miss. In the live test 6 recording the pull away from the log being chopped went from 23% of chopping ticks to none. The brain from experiment 7 needs no retraining. Fresh brains trained with it may be less reliable; that is not settled. Experiment 8 at the end. |
| 22:22: Peter chose to try it in the game before the bigger training comparison. Set up live test 7 with the same brain as live test 6, learning switched off. Section at the end. |

**Decisions.**

- "Wall ahead" counts anything solid, logs included. Leaving logs out brought the echo straight back.
- `turn_power` is 2 by default: one spike turns 1.1 degrees, two 4.4, three 10.
- "Blocked ahead" stays readable so the first brains keep working, but new brains don't get it.

**Still open.** Nothing from today or yesterday evening is committed: the three recorder fixes, today's eight changed brain source files, the updated README, and this logbook.

## 2026-11-24: experiment 3, a wall sense read from the view and turns matched in degrees

**Question.** Do the two design changes named at the end of experiment 2 remove the "blocked means walk" loop and make the brain aim?

### Change 1: "Wall ahead"

The sense is 1 when something solid lies within 0.8 blocks straight ahead, inside the body's width and between step height and the top of the head. It is worked out from the rays alone, so it doesn't depend on which keys are down.

Measured on `many-trees_5-minutes` before building it:

| Signal | Ticks it was on | Forward held | Attack held | Jump |
|---|---|---|---|---|
| The game's blocked flag (old sense) | 49 | 100% | 6% | 41% |
| Wall ahead, anything solid | 406 | 6% | 92% | 1% |
| Wall ahead, leaving out logs and leaves | 22 | 91% | 0% | 14% |

So the old flag only ever came with forward held, and the new sense mostly means "standing close to the trunk, chopping".

**Its limit.** It can't see a block one high at the player's feet when the view is level or tilted up from close by. In live test 1's stuck moment the brain was held by the trunk's bottom log while looking 20 degrees up, and "Wall ahead" reads 0 there. Only 5 to 19 of the 49 blocked ticks also read as a wall. With the blocked flag gone, nothing tells the brain it is against a low ledge, and Jump's match fell from 26% to 14%.

### Change 2: turns matched in degrees

Both the player's turn and the brain's are now measured as a share of the fastest turn (10 degrees a tick), and learning compares those. An average of occasional turns is no longer shrunk.

How a turn control's spikes become degrees is the setting `turn_power`. Practice world with the teacher, logs in five minutes after 20 minutes of watching:

| Seed | Teacher | Old program | `turn_power` 2 | `turn_power` 3 | `turn_power` 1 |
|---|---|---|---|---|---|
| 1 | 135 | 121 | 120 | 115 | 128 |
| 2 | 140 | 134 | 130 | 128 | 135 |
| 3 | 136 | 130 | 129 | 125 | 133 |
| 4 | 143 | 138 | 139 | 133 | 50 |
| 5 | 139 | 126 | 128 | 124 | 90 |

With `turn_power` 1 a single spike is 3.3 degrees, too coarse: in two runs the brain ended up standing still. 2 matches the old program, so that is the default.

### Retraining on the long recording

```
brain\run.cmd replay brain\recordings\2026-11-23_22-39_many-trees_5-minutes.mcrec --cpu --passes 60 --state brain\state\2026-11-24_many-trees_60-passes_wall-sense_turns-in-degrees.bin
```

216 seconds. Match 76% after the first pass, 78% at the end. That number can't be compared with experiment 2's 72%, because turns are now scored in degrees. By control: Attack 92%, Forward 65%, Look down 18%, Jump 14%, Turn left 10%, Turn right 9%, Look up 8%.

What the brain does for given senses, in spikes a tick (a key is held from 2):

| Situation | Experiment 2 brain | This brain |
|---|---|---|
| Crosshair on a log, log above, looking up (stuck in live test 1; the old brain also read "blocked") | Forward 2.45, Attack 1.80 | Forward 0.10, Attack 3.15 |
| Crosshair on a log, right against it | Forward 3.80, Attack 0.70 | Forward 0.15, Attack 4.15 |
| Against a wall, no log in view (stuck in live test 2) | walked into it | Forward 0.90, Turn right 0.50, Look down 1.05 |
| Log to the left, out of reach | Turn left 0.65 | Turn left 0.85 |
| Log to the right, out of reach | Turn right 0.20 | Turn right 0.00 |
| Log above | Look up 0.00 | Look up 0.45 |
| Log below | Look down 0.55 | Look down 1.25 |

Alone in the practice world it chopped 0, 1 and 7 logs in five minutes (seeds 1 to 3); the experiment 2 brain chopped 2, 2 and 0.

### Live test 3

Ten minutes in the real game from the master world, at 11:54 (`live-test-3` recording). Peter took the controls whenever the brain stalled, chopped for a while and handed back, five times. So this was not the brain alone: 74% of the ticks are Peter's.

| Time | Who | What happened |
|---|---|---|
| 0 to 20 s | brain | Walked forward with the first acacia off to its right ("Log to the right" 0.5 to 0.6) and never turned towards it. At 6.7, 110, 29.7 it walked into a one-block ledge and stayed there, forward held, for 14 seconds. "Wall ahead" read 0. |
| 20 to 277 s | Peter | Chopped about 40 logs on seven trees. |
| 277 to 311 s | brain | Crept forward, a key down 3 to 11% of the time. A log was in view, out of reach. |
| 311 to 428 s | Peter | About 22 logs. |
| 428 to 473 s | brain | Stood completely still for 40 seconds with a log in view to the left, out of reach. |
| 473 to 502 s | Peter | 5 logs. |
| 502 to 541 s | brain | Standing still, it attacked upwards at logs and leaves and broke one log. |
| 541 to 575 s | Peter | 4 logs. |
| 575 to 603 s | brain | Walked into another low ledge, jumped once and got up it, then stood still. |

The brain's own 3,184 ticks (159 seconds): no key 64% of the time, forward 22%, attack 13%. One log. Live test 2's brain broke four in 125 seconds.

Reading the view took 3.00 ms a tick in this session.

**Playing with take-overs retrained the brain while it ran.** In play mode the brain learns from every tick Peter has the controls, 8,861 of them here. Before and after, in spikes a tick (a key is held from 2):

| Situation | Before the session | After |
|---|---|---|
| Log out of reach | Forward 2.70 | Forward 1.00 |
| Log to the right, out of reach | Forward 3.15 | Forward 0.90 |
| No log in view | Forward 1.50, Turn right 0.30 | Forward 0.10, Turn right 1.15 |
| Crosshair on a log | Attack 2.30, Forward 0.75 | Attack 2.70 |

So after a few minutes of watching Peter stand still and chop, it no longer walked towards a log it could see. That is why it stood still in its later turns. Only its first 20 seconds show the brain as it was trained.

### What it showed

- **The "blocked means walk" loop at a trunk is gone**, in the probes. The live run never put it against a trunk, so that is not confirmed in the game.
- **Taking the blocked flag away left it stuck on low ledges instead.** Twice it walked into a one-block step and stayed. The wall sense can't see a block at its feet, and nothing else tells it to jump. This was the limit noted above, and it showed up in the first 20 seconds.
- **It still doesn't turn towards a log on its right**, so it walked past the first tree, as in live test 2.
- **Learning while it plays is too strong and pulls it towards whatever Peter did last.** One reason it unlearned walking: "Log out of reach" is on for any log more than 3.5 blocks away, but Peter reaches 4.5, so he often stands still and chops with that sense on.
- **Three rounds of fixes, same pattern.** Each fix to the hand-built senses has exposed the next gap. The ten senses were designed around the scripted teacher's way of playing, and Peter's play depends on things they don't carry.
- **Aiming is still weak, and the turn coding was not the main reason.** Measured on the recording, for the 1,094 ticks with a log in view and the crosshair off it:

| Nearest log is | Ticks | Turned towards it | Turned away from it |
|---|---|---|---|
| to the right | 448 | 0.88 degrees a tick | 0.79 |
| to the left | 312 | 1.70 | 0.71 |
| above | 629 | 0.73 | 0.42 |
| below | 161 | 4.04 | 0.24 |

  Peter's turning is only loosely tied to where the nearest log is, and to the right hardly at all. The brain's senses describe the nearest log and nothing else, so much of what he does with the mouse looks random to it. A likely reason, not measured: he picks a log to go for, and it is often not the nearest.
- **There is little to learn searching from.** The crosshair was on a log for 80% of the recording. No log was in view on only 169 ticks, and there Peter turned left and right about equally.
- Still only 7 of the 64 free inner neurons strongly drive a control.

**Ideas this points to.** Either the recordings follow a rule the senses can express (always go for the nearest log, always search by turning the same way), or the brain gets senses that show where logs are across the whole view, so it can learn which one Peter goes for.

## 2026-11-24: experiment 4, what Peter's turns are aimed at, and senses built on that

**Question.** After three rounds of patching, what do the senses need to carry for the brain to learn aiming from Peter's recordings?

Peter chose "design senses that show logs across the whole view". Before building that, it was measured.

### Measurement 1: does a map of logs across the view predict what Peter does?

The simplest model there is, a weighted sum of the senses, was fitted on one recording and tested on the other (`many-trees_5-minutes` and Peter's 8,791 own ticks in `live-test-3`). It is not the brain; it only asks whether the information is there.

| What is predicted | The ten senses | A log map, 8 by 6, near and far |
|---|---|---|
| Turn sideways, next half second (correlation) | 0.06 | 0.06 |
| Turn up or down, next half second (correlation) | 0.25 | 0.22 |
| Forward (0.5 is chance, 1 perfect) | 0.93 | 0.93 |
| Attack | 0.95 | 0.92 |
| Jump | 0.87 | 0.83 |
| Turned the same way as Peter, sideways | 47% | 52% |

**A log map is no better than the ten senses, and both are at chance for sideways turning.** So the log map was not built. The keys were already well predicted.

### Measurement 2: which log does Peter turn to?

Every "move of the aim" in both recordings: the crosshair is off a log and, within three seconds, on one. 94 found; in 53 of them Peter stood still and the turn led to a log that had been in view at the start. A typical move is 12 degrees in half a second.

| Rule | Picks the log Peter turned to |
|---|---|
| The reachable log nearest the crosshair | 75% |
| The reachable log nearest the crosshair, sideways only | 53% |
| The nearest log by distance (what the senses used) | 17% |
| The lowest reachable log | 9% |
| The highest reachable log | 9% |

**The senses were pointing at the wrong log.** With senses aimed by Peter's rule, the simple model turned the same way as Peter 60% of the time sideways (from 47%) and 79 to 82% up and down (from 71%). When no log is in reach, the nearest log by distance is the better guess of where he heads.

How much Peter turns, by where that log is (both recordings, 15,078 ticks; degrees a tick on average):

| Where the log to go for is | Ticks | Right | Left | Up | Down | Forward held |
|---|---|---|---|---|---|---|
| In reach, to the right | 124 | 2.25 | 0.03 | 0.68 | 1.39 | 20% |
| In reach, to the left | 131 | 0.55 | 1.93 | 0.50 | 0.49 | 6% |
| In reach, above | 326 | 0.33 | 0.59 | 1.33 | 0.36 | 22% |
| In reach, below | 325 | 0.79 | 0.19 | 0.15 | 1.65 | 3% |
| Out of reach, to the right | 948 | 0.91 | 0.50 | 0.43 | 0.38 | 64% |
| Out of reach, to the left | 635 | 0.45 | 1.21 | 0.58 | 0.54 | 54% |
| Crosshair on a log | 11,380 | 0.06 | 0.06 | 0.13 | 0.05 | 3% |
| No log in view | 403 | 0.65 | 0.38 | 0.45 | 1.07 | 14% |

The signal is clear, but it lives in very few ticks: the crosshair is on a log for three quarters of the time.

### What was built

- **Four "Aim" senses** (left, right, up, down) in place of the four "Log" senses. They point at the reachable log nearest the crosshair, or with none in reach at the nearest log.
- **"No log in reach"** in place of "Log out of reach". It uses Peter's real reach of 4.5 blocks; the old sense used 3.5, so it was on while he stood chopping.
- **"Blocked ahead" is back**, next to "Wall ahead". Without it nothing tells the brain it has stopped against a low step. New brains now start with 11 senses and 35 neurons.
- **The practice teacher** aims and walks by the same rule, so the senses describe what it does.
- **Three changes to how the brain learns**, each after finding a specific fault:
  - *Which controls look for new connections.* "Turn right" had no connection from the sense for "log to the right" in any brain so far. A control only looked for new senders when its average error was large, and turning, rare and small, never qualified. Now a control looks while it matches the player poorly, and credit is taken relative to how much the control is used.
  - *Credit per spike.* Credit went to whichever neuron fired most. It is now divided by how often the neuron fires, so a sense that fires seldom but at the right moments wins.
  - *Turns weigh as much as keys in learning.* One spike of a turn control is a ninth of its range, one spike of a key a third; turns were learning three times slower.
- **Half-second turn labels when learning from a recording** (`--look-ahead`, default 10 ticks). Each turn is taught as Peter's average over the next half second, because he turns in flicks and the brain can only give a steady answer.

Self-tests pass. All older brains play exactly as before.

### Results

**Practice world with the teacher**, logs in five minutes after 20 minutes of watching:

| Seed | New teacher | Brain |
|---|---|---|
| 1 | 128 | 114 |
| 2 | 139 | 127 |
| 3 | 129 | 130 |
| 4 | 137 | 134 |
| 5 | 130 | 128 |

The brain reaches 96% of the teacher (94% before today). The teacher itself chops slightly fewer logs than the old one (135 to 143), because it now stops at the edge of its reach.

**Trained on `many-trees_5-minutes`, scored frozen on Peter's ticks in `live-test-3`** (the score covers roughly the last minute of that recording):

| Brain | Overall | Forward | Jump | Attack | Turns and looks |
|---|---|---|---|---|---|
| Experiment 3 (wall sense, nearest log) | 58% | 32% | 0% | 83% | 4 to 15% |
| Aim senses, old learning rules | 66% | 38% | 5% | 88% | 3 to 15% |
| Final design, three brain seeds | 61 to 62% | 35 to 36% | 3 to 6% | 85 to 87% | 4 to 8% |

**Aiming, for three brains trained with the final design:**

| | Seed 1 | Seed 2 | Seed 3 |
|---|---|---|---|
| "Aim right" wired to Turn right (strength) | 15.7 | none | 13.8 |
| "Aim left" wired to Turn left | none | none | none |
| "Aim up" wired to Look up | 20.1 | 16.9 | 32.3 |
| "Aim down" wired to Look down | none | 2.0 | 9.9 |
| Turn right, log to the right and out of reach (spikes) | 0.10 | 0.05 | 0.60 |
| Turn left, log to the left and out of reach | 0.00 | 0.10 | 0.05 |
| Look up, log above | 1.00 | 0.75 | 1.10 |
| Look down, log below | 0.00 | 0.00 | 0.00 |
| Alone in the practice world, three worlds (logs) | 3, 10, 10 | 0, 1, 1 | 0, 0, 0 |

**For comparison, a brain taught only by the scripted teacher** (`2026-11-24_taught-by-teacher_20-minutes.bin`): Turn right 2.50, Turn left 1.65, Look up 1.50, Look down 1.40 spikes in the same situations, Attack 3.40 with the crosshair on a log, and 134 logs alone against the teacher's 137.

### What it showed

- **The design did not make the brain aim from Peter's recordings.** It looks up at a log above it. To the right it turns weakly in one brain of three; to the left and down, not at all. Alone in the practice world it is as poor as before.
- **The senses are no longer the obstacle.** They now carry the direction Peter turns in, and the practice teacher, which plays by the same senses, teaches the brain to aim in all four directions.
- **The obstacle is learning from sparse, uneven examples.** The teacher shows the same answer for the same view, on every tick. Peter's turning is in under a tenth of the ticks, and differs from one time to the next. The connections now form, but they settle at about half the strength a control needs to fire.
- **The three learning changes did not raise the held-out score** (61 to 62% against 66% without them, one brain against three). They were not tested one at a time. They did help in the practice world.
- **The keys are in good shape.** Attack matches 85 to 87% on play the brain never saw.

**Ideas this points to.**

- Try the teacher-taught brain in the real game. It is the first brain that aims, so it shows whether the engine can play at all when its lessons are consistent. It has never seen a log it can't reach or a step, so expect it to stand under a tree and to stick on ledges.
- If that works, teach aiming in the practice world and take the rest (jumping, when to walk) from Peter.
- Or record with a rule: always go for the nearest log you can reach, with a steady mouse rather than flicks.

### Brains from this experiment

| File | What it is |
|---|---|
| `2026-11-24_many-trees_40-passes_aim-senses_old-connection-rule.bin` | Aim senses, before the three learning changes. Scored 66% held out. |
| `2026-11-24_many-trees_40-passes_aim-senses_new-connection-rule.bin` | The same with the first learning change only. 65% held out. |
| `2026-11-24_many-trees_30-passes_aim-design-final.bin` | The final design, seed 1. 61% held out. |
| `2026-11-24_taught-by-teacher_20-minutes.bin` | Taught only by the practice teacher for 20 minutes, seed 4. Chops 134 logs alone in the practice world. |

## 2026-11-24: live test 4, the teacher-taught brain in the real game

**Question.** Can the engine play in the real game at all when its lessons were consistent? This brain has only ever watched the scripted teacher in the practice world.

**Setup, 14:46.**

- World: the save was replaced from the master copy (38 files, identical by SHA-256). The save it replaced was moved aside, not deleted.
- Brain: `2026-11-24_taught-by-teacher_20-minutes.bin` (35 neurons, 116 connections), copied to `2026-11-24_taught-by-teacher_after-live-test-4.bin` for the run, so the original stays as trained.
- Learning is switched off for this run: `learning_rate=0`, no rewiring, no growth. In live test 3 the brain learned from Peter's take-overs and changed while it was being tested. This time Peter can free it when it sticks without changing it.
- The working copy is saved on quit with those settings in it. Train further from the original, not from the copy.
- Command: `brain\run.cmd play --state brain\state\2026-11-24_taught-by-teacher_after-live-test-4.bin --set learning_rate=0 --set rewire_every_ticks=100000000 --set growth_patience_ticks=100000000`

**Expected.** It walks to a tree, turns to put the crosshair on a log and chops it. It has never seen a log it can't reach or a step in the ground, so it should stand under a tree once the low logs are gone, and stick on ledges.

**Result, 16:14.** Recording `2026-11-24_16-14_live-test-4_teacher-taught-brain-playing.mcrec`, 4,220 ticks, 211 seconds. The brain had the controls on 96.8% of the ticks. Peter took them twice, for 2.8 and 3.5 seconds.

- **42 logs broken**, acacia and oak, from 9 places, over 151 blocks of walking and 16 blocks downhill. A 43rd was 2.8 seconds in when the run ended. Each break is one unbroken 3.0 to 3.3 seconds of attack with the crosshair on the log.
- That is about 12 logs a minute. Peter's own five-minute recording has at least 44 in 312 seconds.
- The brain's keys: attack on 71% of its ticks, forward 21%, none 8%. It turned on 26% of them. It never pressed jump.
- Health stayed at 20.

Where it lost time:

| Time | What happened |
|---|---|
| 40.2 to 44.6 s | Walked into something for 4.5 s with forward held, turned 17 degrees and came free on its own. |
| 83.8 to 87.0 s | Blocked for 3.3 s, forward held, no jump. Peter took over and jumped it past. |
| 123 to 127 s | Looking 70 to 80 degrees up, it attacked a log overhead and broke it. |
| 128 to 134 s | Under the same tree looking straight up, forward held against the trunk, turning in a circle for 6 s. Then it came away on its own and walked to the next tree. 17 s without a log, the longest wait of the run. |
| 162.6 to 165.2 s | Blocked for 2.6 s, forward held, no jump. Peter took over and jumped it past. |

**Against what was expected.** Standing under a tree: it happened once and lasted 6 seconds, not for good. Sticking on ledges: yes, three times. It freed itself once by turning; Peter freed it twice after about 3 seconds, so whether it would have got out alone those times is not known.

**The brain did not change.** `info` prints the same 116 connections with the same strengths before and after. Only the count of learning ticks rose, by Peter's 124.

**What it showed.**

- The engine can play the real game. A brain of 35 spiking neurons and 116 connections walked to trees, aimed and chopped in a world it had never seen, with real trees and sloping ground, after learning only in the flat practice world.
- Nothing in play mode is scripted: `decide()` turns the control neurons' spikes into keys and turns, and that is all that is sent to the game.
- What it knows is a copy of the scripted teacher, which has three rules: crosshair on a log, attack; no log in view, turn right; otherwise turn to the log and walk if none is in reach. The 11 senses it reads are worked out by hand-written code, including which log to go for. So this proves the engine and the senses. It does not show learning from Peter.
- It does not jump because nothing taught it to: the teacher never jumps and the practice world is flat.

**Jumping, measured in Peter's recordings.** He jumps rarely: 20 presses in the five-minute recording, 10 in live test 3. And he jumps before he reaches a step, not after hitting it: "Blocked ahead" is on for only 23% and 8% of his jump ticks. No sense the brain has says a step is coming, so his jumps can't be learned from the present senses.

**Ideas this points to.**

- Put one-block steps in the practice world and have the teacher jump when it is blocked. The brain has "Blocked ahead" and would learn that the same way it learned the rest.
- To learn jumping the way Peter does it, the brain first needs a sense for a step ahead at foot level. "Wall ahead" only sees from 0.62 blocks up.

## 2026-11-24: experiment 5, steps in the practice world, and jumping

**Why.** In live test 4 the brain never jumped, because the teacher never does and the practice world was flat.

### What was built

- **Hills.** Each practice world now has six low hills of one or two levels, each level three blocks wide. From one block to the next the ground never rises or drops by more than one. Trees stand on whatever ground is under them.
- **Up and down.** The player has a height, falls off edges, and jumps with the game's own numbers: 0.42 blocks a tick at the start, gravity 0.08 a tick, 2% drag. The feet rise 1.25 blocks, which clears one step and not two.
- **The teacher jumps** when it is walking and the game says it has been stopped ("Blocked ahead").
- **A twelfth sense, "Off the ground"**, and a second rule for the teacher: off the ground, keep walking. Finding 1 below is why. New brains start with 37 neurons. Older brains load and play as before.
- `practice` now also prints how much of the time the player was jumping, and stopped by something.

### Finding 1: jumping when stopped is not enough

With only the jump rule, the teacher got stuck hopping in place in 3 of 5 training worlds and 2 of 5 test worlds (56 and 47 logs in five minutes, against about 130). At a step below a tree, a log comes into reach at the top of the jump. The teacher's rule is to stand still when a log is in reach, so it let go of forward in mid-air, dropped back and jumped again, for ever. A brain playing by those rules in the game would do the same.

Nothing the brain could sense told the top of a jump from standing on the ground, so the fix needed a sense: "Off the ground", the game's own flag turned round. With the rule "off the ground, keep walking", the teacher does not hop in place in any of the five training worlds and chops 127 to 134 logs in the five test worlds.

Brains trained before that fix had watched mostly hopping: four of five chopped 2 to 23 logs.

### Finding 2: the brain learns to jump

Fresh brains, 20 minutes of watching, then five minutes alone in a world they had not seen:

| | Flat world, the program before | World with steps |
|---|---|---|
| Teacher | 132 to 142 logs | 127 to 138 logs |
| Brains that reach 85% of the teacher | 10 of 10 (seeds 6 to 15) | 9 of 15 (seeds 1 to 15) |
| The others | none | 10, 10, 75, 70, 35 and 10 logs |

Fourteen of the fifteen brains are stopped by something under 2% of the time, and jump about as often as they are stopped. The fifteenth (seed 3) had grown two neurons just before its test, did not jump, and stood against a step for 90% of it.

The saved brain (seed 5) learned "Blocked ahead" pushes Jump (strength 15.4) and "Off the ground" pushes Forward (29.5), next to "No log in reach" pushes Forward (46.5).

Six more worlds, five minutes alone in each, logs chopped:

| World | Teacher | Jumping brain, seed 5 | Jumping brain, seed 2 | Flat-world brain from live test 4 |
|---|---|---|---|---|
| 1021 | 133 | 129 | 133 | 30 |
| 1022 | 115 | 35 | 35 | 0 |
| 1023 | 131 | 129 | 79 | 30 |
| 1024 | 130 | 115 | 119 | 23 |
| 1025 | 135 | 70 | 125 | 18 |
| 1026 | 136 | 137 | 132 | 25 |

The flat-world brain is stopped by a step 77 to 99.8% of the time. The jumping brains never more than 0.8%.

### Finding 3: why a third of the runs go wrong

It is not the steps: five of the six poor brains are stopped under 1% of the time. One was traced (seed 1). For 5,538 of its 6,000 ticks alone it had no log in view, was looking down, and kept turning right while nudging its view further down.

The teacher's lesson for that moment is to bring the view level. In 24,000 ticks of watching, the teacher had no log in view while looking up on 442 ticks, and showed "look down". It had no log in view while looking down on 75 ticks, and showed "look up". The brain learned the common half as a habit: with no log in view it looks down, whichever way it is already looking. Once it faces the ground there is nothing left to see, and it never comes out.

Every brain has this habit, the good ones and the flat-world brain from live test 4 included. Asked what they do with no log in view while looking fully down, all three that were asked answer turn right and look down, 0.65 to 0.9 spikes. In the flat world it rarely mattered, because logs are rarely below the player. On hills they are. The poor runs in the six-world table were not traced, but they are not stopped by steps either.

Training longer does not fix it. After 20, 40 and 60 minutes of watching: seed 1 chopped 10, 5 and 5 logs; seed 3 the same; seed 4 chopped 75, 4 and 39. The two good ones stayed good (seed 2: 124, 99, 124; seed 5: 133, 134, 135). Only these five seeds were run.

### Ideas this points to

- Give the lessons the missing half. Every so often during practice, knock the player's view to a random direction, as if the mouse had been bumped, and let the teacher show the way back. The brain would then see "looking down, no log in view, look up" as often as the opposite. This is a known cure for a copying learner that can't recover from a state its teacher never gets into.
- Then live test 5 with a jumping brain.

## 2026-11-24: experiment 6, knocking the teacher's view

**Why.** Experiment 5, finding 3: every brain looked further down once it had lost the logs while looking down, because the teacher almost never showed the way back.

### What was built

- **Knocks.** While the brain watches, the practice world throws the teacher's view to a random direction, any way round and anywhere from straight up to straight down, once every 15 seconds on average. `--knocks N` sets the seconds; 0 turns it off. The knock is not recorded as the teacher's own turn, so the brain sees the view jump and then what the teacher does about it. The solo tests have no knocks.
- **Trees regrow one at a time.** When a tree's last log is chopped, another tree comes up somewhere else, so there are always eight. Before, all eight regrew together once every log in the world was gone.
- `practice` prints how many times the teacher was knocked and how many logs it chopped while watched.

### Finding 1: the practice world could dead-end

The first knocked run: the teacher chopped 119 logs in 20 minutes, 117 of them in the first five. A knock had sent it off to another tree in the middle of one. Later it stood under the half-chopped one, with the last logs in the world above its head. Its search looks level and turns, so it never saw them, and no tree would regrow until they were gone. It turned on the spot for 15 minutes.

With trees regrowing one at a time there is always another to see. The teacher, watched for 20 minutes in six worlds:

| Knocks | Logs chopped |
|---|---|
| none | 557 to 585 |
| every 15 s | 489 to 508 |
| every 8 s | 440 to 469 |

Alone in 40 test worlds for five minutes, the teacher's median is 145 logs.

### Finding 2: knocks cure the habit

Fifteen fresh brains for each knock rate, each tested alone for five minutes in three worlds. A run is good at 85% of the teacher's logs or more. One of the 45 worlds is left out because the teacher itself stalls in it (see below).

| Knocks while watching | Good solo runs, 20 minutes | Brains that look up when looking down with no log in view | Good solo runs, 60 minutes |
|---|---|---|---|
| none | 29 of 44 | 0 of 15 | 32 of 44 |
| every 30 s | 35 of 44 | 15 of 15 | not run |
| every 15 s | 34 of 44 | 14 of 15 | 37 of 44 |
| every 8 s | 36 of 44 | 15 of 15 | 36 of 44 |

Asked what they do looking fully down with no log in view, brains taught without knocks answer "look down" (0.3 to 1.3 spikes, "look up" 0 to 0.15). Brains taught with knocks answer "look up" (1.5 to 2.3 spikes in 42 of 45, and never under 0.6).

The three knock rates are not told apart by these numbers. The default stays 15 seconds, which costs the teacher about 13% of its chopping.

### Finding 3: what still goes wrong

About one solo run in five. Three were traced and all three are the same: a log is in reach just below the crosshair, the brain is looking 20 to 35 degrees down, and it turns one spike up, one down, one left, one right, without ever putting the crosshair on the log. That lasted 3,776 to 4,893 of the 6,000 ticks.

The new lesson pulls against an old one. Asked what they do with a log just below the crosshair, those three brains answer "look down" (about 1 spike). Asked the same while looking down, they answer "look up" as much as "look down" (0.5 to 0.95 against 0.05 to 0.7). "Looking down, so look up" was meant for when no log is in view, and in these brains it also fires when one is. The brain that was saved does not do this (look down 0.9, look up 0).

Watching for 60 minutes does not change the share of good runs.

**Seen in passing, not fixed.** The teacher itself stalls in about 1 world in 40 (world 1001: 21 logs in five minutes). It stops walking the moment any log is in reach, so it can end up at the very edge of reach with the log at eye height gone. Then only a sliver of the log above and of the log below is in reach, thinner than one row of rays, and its aim hops between the two.

### The brain that was saved

`2026-11-24_taught-by-teacher_steps-jumping-knocks_20-minutes.bin`: seed 5, knocks every 15 seconds. Logs in five minutes alone against the teacher, in eleven worlds: 140/145, 143/146, 138/145, 143/144, 140/144, 140/143, 144/145, 138/145, 140/145, 145/147, 143/144.

What it answers:

| Situation | What it does, in spikes |
|---|---|
| Stopped by something while walking to a log | Forward 4.2, Jump 1.5 |
| Off the ground, crosshair on a log | Forward 2.35, Attack 3.6 |
| No log in view, looking fully down | Turn right 2.0, Look up 1.95 |
| No log in view, looking fully up | Turn right 1.45, Look down 1.7, Look up 0.6 |
| Log just below the crosshair, looking down | Look down 1.0 |
| Crosshair on a log | Attack 3.5 |

### Ideas this points to

- Live test 5 with this brain: does it jump steps in the game?
- Have the teacher walk until a log is well inside reach, not just inside. That removes the slivers behind both the teacher's own stall and, probably, the brain's.

## 2026-11-24: live test 5, the brain taught with steps and knocks in the real game

**Question.** Does what it learned in the practice world with steps carry over to the game: does it jump a step that stops it, and does it look back up after losing the logs?

**Setup, 20:28.**

- World: the save was replaced from the master copy (38 files, identical by SHA-256). The save it replaced, played since live test 4, was moved aside, not deleted.
- Brain: `2026-11-24_taught-by-teacher_steps-jumping-knocks_20-minutes.bin` (37 neurons, 118 connections), copied to `2026-11-24_taught-by-teacher_steps-jumping-knocks_after-live-test-5.bin` for the run, so the original stays as trained.
- Learning is switched off, as in live test 4: `learning_rate=0`, no rewiring, no growth. Peter can free it when it sticks without changing it.
- Program: `brain.exe` built 17:46 today, with the "Off the ground" sense. The recorder is the one the game has been running since yesterday 21:38; it has not changed.
- Command: `brain\run.cmd play --state brain\state\2026-11-24_taught-by-teacher_steps-jumping-knocks_after-live-test-5.bin --set learning_rate=0 --set rewire_every_ticks=100000000 --set growth_patience_ticks=100000000`

**Expected.** It chops about as fast as in live test 4 (12 logs a minute) and now jumps when a one-block step stops it. It jumps only after it has been stopped, later than Peter, who jumps before the step. After looking at the ground or the sky with no log in view it should come back level by itself. Not covered by its lessons: rises of two blocks, water, leaves in the way, and logs too high to reach. About one practice run in five of brains like it stalls with a log just below the crosshair; this brain did not in eleven practice worlds, but the game may bring it out.

**Result, 20:36.** Recording `2026-11-24_20-30_live-test-5_steps-and-knocks-brain-playing.mcrec`, 6,209 ticks, 310.4 seconds, 27.7 MB. The brain had the controls on 96.9% of the ticks. Peter took them five times, 187 ticks in all: 1.4 s at the start, 4.8 s and 1.3 s to free it from the standstill below, and two touches of 0.9 s.

- **51 logs broken** from 12 places, by the same count as live test 4. One stretch of attack lasted 6.7 s and was probably two logs. That is 9.9 a minute over the whole run and 11.8 a minute outside the 50 seconds lost to the standstill. Live test 4 was 11.9.
- **It jumps.** 50 presses, every one of them while blocked. It was blocked 36 times, on 2.8% of its ticks, never for longer than 1.4 s, and came free on its own every time. In live test 4 it was blocked three times for 2.6 to 4.5 s and Peter jumped it past twice.
- **It climbed a hillside:** 12 blocks up, from height 90 to 102, in 14 seconds (259.6 to 273.6 s), a jump at each step.
- The brain's keys: attack on 59% of its ticks, forward 19%, none 22%, jump on 89 ticks. Two thirds of the "none" is the standstill. It turned on 38% of them.
- It never looked more than 30 degrees down. It looked 60 degrees or more up on 10% of its ticks, at acacia logs overhead, and came back down on its own each time.
- Health stayed at 20.

Where it lost time:

| Time | What happened |
|---|---|
| 50.8 to 94.1 s | Stood on a ledge for 43 s with a trunk in front and below, its view going round a five-tick loop without ever landing on a log. Peter walked it off the ledge. Three blocks lower and two blocks on, it broke 7 logs of that tree. 57 s without a log, the longest wait of the run. |
| 171.8 to 180.4 s | Under an acacia looking 54 to 90 degrees up, walking and jumping against the trunk, then 3 s pressing nothing. It left on its own. 12 s without a log. |
| 255.8 to 283.1 s | Walking forward while looking straight up at logs overhead, it went over an edge and 12 blocks down a slope, unhurt. It climbed back up and walked on to the next tree. 27 s without a log. |

**The standstill.** At (-3.6, 108.0, 44.9), every five ticks the same: pitch 4.3, 7.6, 12.1, 13.2, 14.3 degrees down, then one turn of 10 degrees back up. The senses on those ticks: "Aim down" 0.62, 0.54, 0.46, 0.46, then "Aim up" 0.71. The crosshair was on nothing throughout, and "No log in reach" was off, so it did not walk.

- The log it aimed down at is part of a trunk about 4.2 blocks ahead and 1.7 below eye level, across the drop. The part of it within reach is a band from about 21 to 23.5 degrees below level. The rows of rays are 3.9 degrees apart. At 14.3 degrees down the rows on either side fall at 20.1 and 24.0 degrees, so no ray finds that band.
- On that tick the only log within reach that a ray does find is a strip of log up in the leaves, 5.5 rows above the crosshair, so the aim flips to "up", the brain looks up 10 degrees, and the lower band is back.
- To put the crosshair on the lower log it would have to look about 22 degrees down. It never gets past 14.3.
- This is the stall seen in the teacher in experiment 6: stopped at the very edge of reach, with a sliver thinner than a row of rays above and below. The brain has no memory, and learning was off, so nothing could end it.

**Against what was expected.** Jumping a step that stops it: yes, every time, and it took a whole hillside that way. Coming back level after looking at the ground or the sky: it never looked at the ground, and it came back from looking straight up each time, the longest after 8.6 s. The stall with a log just below the crosshair: yes, once, and it cost 50 seconds; the cause is the edge of reach, not the two lessons cancelling each other that experiment 6 found in other brains. Two-block rises, water and leaves in the way did not come up, or did not stop it.

**The brain did not change.** `info` prints the same 118 connections with the same strengths before and after. Only the count of learning ticks rose, by Peter's 187.

**What it showed.**

- What the brain learned on the practice world's steps carries over to real ground. Steps no longer need Peter.
- The stare-at-the-ground habit did not show.
- The edge of reach is now the costliest flaw: one standstill in five minutes of the game, and about 1 world in 40 for the teacher itself. "No log in reach" goes off the moment one ray finds a log 4.5 blocks away, and both the teacher and the brain stop walking on it.

**Ideas this points to.**

- The idea from experiment 6, now with a case from the game: count a log as in reach only when it is well inside reach, so the player walks a little closer before it stops. That needs the sense and the teacher changed together, and brains retrained.
- When it walks looking straight up it can't see the ground in front of it. Not a problem yet; it cost a fall of 12 blocks once.

## 2026-11-24: experiment 7, a log is in reach only when it is well inside reach

**Why.** In live test 5 the brain stood for 43 seconds at the very edge of a trunk's reach. Experiment 6 had seen the teacher stall the same way.

### What was changed

- One threshold in `look()` in `senses.cpp`. The log cells that count as within reach are now those at most 4.0 blocks away, half a block inside the player's reach of 4.5 (`WELL_INSIDE_REACH`). Before it was 4.5.
- That one test feeds three things: "No log in reach", so walking goes on for half a block longer; which cell the four "Aim" senses point at; and the teacher, which reads the same `Seen`.
- "Log at crosshair" is still the game's own word, at the full 4.5. A log between 4.0 and 4.5 away is chopped when the crosshair comes onto it. Until then the player keeps walking at it.
- Why half a block: with a log's nearest point 4.0 away, all of its near face is within 4.5, so the crosshair has a whole face to land on and not a sliver.
- Nothing else changed: the teacher's rules, the brain, and the file formats are the same. Brains taught since experiment 4 read the new sense without retraining, so they no longer play exactly as logged.

Self-tests pass on GPU and CPU. A copy of the old program was kept for the comparisons below.

### Finding 1: the teacher stalls less, but not never

The teacher alone for five minutes in 160 worlds, 1001 to 1160, with the old and the new program:

| | Before | After |
|---|---|---|
| Median logs | 145 | 149 |
| Worlds under 130 logs | 4 (21, 42, 96 and 128 logs) | 1 (62 logs) |
| All logs | 22,831 | 23,731 |

- The four stalls are gone: world 1001 went from 21 logs to 149, 1036 from 96 to 150, 1042 from 42 to 150, 1159 from 128 to 148.
- One new stall: world 1148, 142 logs before and 62 after. Traced: a four-tick loop between two logs, one about 20 degrees above level and one about 9 below. Each drops out of the logs counted as in reach just as the crosshair turns toward it, and the other takes the aim.
- So this is the same flaw, half a block further in. At 4.0 as at 4.5, which rays find the part of a log inside the limit changes as the view turns. The margin makes the stall rarer; it does not end it.

### Finding 2: the saved brain plays a little better without retraining

`2026-11-24_taught-by-teacher_steps-jumping-knocks_20-minutes.bin`, alone in the same 160 worlds:

| | Before | After |
|---|---|---|
| Median logs | 141 | 144 |
| Lowest | 124 | 134 |
| All logs | 22,597 | 23,082 |

More logs in 130 worlds, fewer in 17, never more than 7 fewer.

### Finding 3: fresh brains almost stop stalling

The same test as experiment 6: 15 seeds, 20 minutes of watching with knocks every 15 seconds, each brain alone for five minutes in three worlds. A run is good at 85% of the teacher's logs or more.

| | Good solo runs | At 95% of the teacher or more |
|---|---|---|
| Before (experiment 6) | 34 of 44 | not counted |
| After | 44 of 45 | 40 of 45 |

- The teacher is at 137 logs or more in all 45 of these worlds, so none is left out this time.
- Experiment 6 put the one-in-five stall down to two lessons pulling against each other ("looking down, so look up" against "log below, so look down"). That is now in doubt. The knocks and the lessons are the same here and the stall is all but gone, so most of it was the edge of reach.
- **The one poor run:** seed 9, 108 logs against the teacher's 149. It hops under a log that is overhead and between 4.0 and 4.5 away: it walks into the trunk, is blocked, jumps, attacks in the air, lands with the crosshair off the log, and does it again. It was off the ground on 26% of the ticks. A log overhead can't be walked closer to, so for such a log the margin only adds the walking and jumping.

### Finding 4: the live-test standstill, read again with the new sense

Forty of the standstill's ticks (1490 to 1529) from the live test 5 recording:

- On 10 of them the new sense reads "No log in reach". The saved brain answers that with Forward (3.7 spikes) and a look down.
- On the other 30 it now aims up, at a strip of log in the leaves overhead that is within 4.0 blocks. The trunk across the drop is between 4.0 and 4.5 away and is no longer aimed at from there.
- So it would have started walking, and the edge of the ledge was less than two blocks ahead. What it would have done after its first step can't be read from a recording.
- That strip overhead is in view on some ticks and hidden by leaves on others. A log that comes and goes behind leaves is a second way for the aim to hop, and the margin does nothing for it.

### The brain that was saved

`2026-11-24_taught-by-teacher_well-inside-reach_20-minutes.bin`: seed 6 of the fifteen, 37 neurons, 122 connections. Nine brains were tried in 12 further worlds (4001 to 4012); all nine chopped at least 92% of the teacher's logs in every one.

| Brain | Share of the teacher's logs over the 12 worlds | Lowest in any one world |
|---|---|---|
| Seed 6, saved | 98.6% | 95.9% |
| Seed 11 | 98.2% | 95.3% |
| Seed 12 | 98.1% | 92.9% |
| Seed 2 | 97.7% | 95.3% |
| The brain from experiment 6, not retrained | 96.5% | 92.6% |

In its first three worlds seed 6 chopped 145, 153 and 146 logs against the teacher's 149, 156 and 148.

What it answers:

| Situation | What it does, in spikes |
|---|---|
| Stopped by something while walking to a log | Forward 3.9, Jump 1.55 |
| Off the ground, crosshair on a log | Forward 2.4, Attack 3.1 |
| No log in view, looking fully down | Turn right 2.2, Look up 1.5 |
| No log in view, looking fully up | Turn right 1.95, Look down 1.5, Look up 0.1 |
| Log below the crosshair, looking down | Look down 1.2 |
| Crosshair on a log | Attack 3.45 |
| Crosshair on a log and stopped by something | Attack 3.45, Jump 1.15 |
| The standstill's reading: log down and left, none in reach | Forward 3.45, Look down 1.8, Turn left 1.1 |

The last but one is not what the teacher does: it never jumps with the crosshair on a log.

### Ideas this points to

- Judge reach by the block, not by the ray. Each cell of the view has the distance to 1/256 of a block and the face that was hit, so the block a ray hit can be worked out, and that block's nearest point to the eye is the same whichever ray found it. A log would then be in or out of reach as a whole, however the view is turned. It needs checking against recordings that the blocks come out right.
- A log that comes and goes behind leaves needs the senses to remember where it was. Neither the brain nor its senses remember anything from one tick to the next.
- A log overhead between 4.0 and 4.5 away costs hops. If it matters in the game, the margin could apply only to logs that walking can bring closer.

## 2026-11-24: live test 6, the half-block margin on reach in the real game

**Question.** Does the standstill of live test 5 stay away in the game, and does the margin cost anything there: hopping under logs overhead, or walking into trunks?

**Setup, 21:06.**

- World: the save was replaced from the master copy (38 files, identical by SHA-256), so the brain starts where it did in live tests 4 and 5. The save it replaced, played in live test 5, was moved aside, not deleted.
- Brain: `2026-11-24_taught-by-teacher_well-inside-reach_20-minutes.bin` (37 neurons, 122 connections), copied to `2026-11-24_taught-by-teacher_well-inside-reach_after-live-test-6.bin` for the run, so the original stays as trained.
- Learning is switched off, as in live tests 4 and 5: `learning_rate=0`, no rewiring, no growth.
- Program: `brain.exe` built 20:45 today, with the margin. The recorder is the one the game has been running since yesterday 21:38; it has not changed.
- Command: `brain\run.cmd play --state brain\state\2026-11-24_taught-by-teacher_well-inside-reach_after-live-test-6.bin --set learning_rate=0 --set rewire_every_ticks=100000000 --set growth_patience_ticks=100000000`

**Expected.** About as many logs as live test 5 outside its standstill, 11 to 12 a minute, and steps jumped as before. From the same start it should come to the ledge of live test 5 again after about 50 seconds, at (-3.6, 108, 44.9); there it should walk on off the ledge to the trunk and not stand. This is a different brain from live test 5, so its path may differ and it may never reach that spot. New things to look for: hops under a log overhead that is only just in reach, and any standstill with a log in view.

**Result, 21:10.** Recording `2026-11-24_21-07_live-test-6_well-inside-reach-brain-playing.mcrec`, 3,890 ticks, 194.5 seconds, 17.4 MB. The brain had the controls on 98.7% of the ticks. Peter had them for 42 ticks: 2.0 s at the start and one tick at 4.7 s. He never had to free it.

- **40 logs broken** from 10 places, by the same count as before. Two stretches of attack lasted 6.7 and 6.8 s and were probably two logs each. That is 12.3 a minute.
- **No standstill.** It came to the ledge of live test 5 at 46 s, and by 57 s it had walked off it and was chopping the trunk from below.
- It jumped 22 times, every time while blocked. It was blocked 12 times, on 1.5% of its ticks, never for longer than 1.0 s.
- The brain's keys: attack on 76% of its ticks, forward 19%, none 5%, jump on 38 ticks. It turned on 22% of them.
- It never looked more than 30 degrees down. It looked 60 degrees or more up on 8% of its ticks.
- Health stayed at 20.

The three runs start from the same place and take the same first trees, so their first 194.5 seconds compare like for like:

| | Logs in the first 194.5 s | Help from Peter |
|---|---|---|
| Live test 4 | 39 | Jumped it past a step twice |
| Live test 5 | 28 | Walked it off the ledge after 43 s |
| Live test 6 | 40 | None |

Where it lost time:

| Time | What happened |
|---|---|
| 46.2 to 52.6 s | On the ledge, 1.1 blocks short of where it stood in live test 5, its view went back and forth by one degree between two pitches for 6.4 s, attack going on and off. Then it stepped forward, looked 14 degrees down, broke a log of the trunk across the drop, and walked off the ledge. 10 s without a log. |
| 115.1 to 131.8 s | Under the acacia at (3.7, 104, 72), the same tree as in live test 5. Looking 57 to 90 degrees up, walking and jumping against the trunk, 18 of its 22 jumps. 17 s without a log, the longest wait of the run; it was 12 s here in live test 5. |
| 163.7 to 173.2 s | Walking 18 blocks to the next tree, 7 blocks down. 10 s without a log. |

**The dither on the ledge.** The two pitches are 5.6 and 4.4 degrees up.

- At 5.6 the crosshair is on the strip of log in the leaves overhead, 3.93 blocks away, so the game says "log at crosshair" and the brain attacks. But the strip is thinner than a cell of the view and no ray finds it. The only logs the rays find are the trunk's across the drop, 4.24 away and 4 to 6 rows below the crosshair, so "Aim down" reads 0.5 to 0.7 while the brain is attacking.
- Asked what it does with the crosshair on a log and "Aim down" at 0.6, this brain answers Attack 3.6 and Look down 0.3: one spike down every three ticks or so. That spike takes the crosshair off the strip.
- At 4.4 four rays do find the strip, 3.27 away and half a row above the crosshair. It is in reach, the aim points up at it, the brain looks up one spike, and it is back at 5.6.
- Attack was cut short 34 times in this run, against 5 in each of live tests 4 and 5. Nearly all are this. They cost 4 s of attacking in all.
- It ended when the brain happened to step forward on a tick with no log in reach. From 0.4 blocks further on, the trunk was within 4.0, and it turned to that.

The teacher never turns with the crosshair on a log. The brain has learned that only mostly: a strong "Aim" reading leaks through. On a whole face of a log one degree doesn't matter. On a strip it does.

**Under the acacia.** Sampled every half second from 115.5 to 126 s, 22 samples. On 12 the nearest log the rays found was 4.5 to 6.9 blocks away, beyond even the game's reach. That is the old trouble with logs overhead and not the margin. On 6 it was between 4.0 and 4.5 away, where the old rule would have stopped to aim and the new one walks on. On 4 it was within 4.0. So the margin may have cost a few of the 17 seconds. It did not cause them.

**Against what was expected.** The ledge: it walked on, as hoped, after 6.4 s of a new kind of dither. Hops under a log overhead that is only just in reach: at one tree, mixed in with logs it could not reach at all. A standstill with a log in view: none. Logs a minute: 12.3, a little over what was expected.

**The brain did not change.** `info` prints the same 122 connections with the same strengths before and after. The count of learning ticks rose by 41, for Peter's 42 ticks at the controls.

**What it showed.**

- The half-block margin does in the game what it did in practice: the standstill at the edge of reach did not come back, at the very spot where it happened.
- This is the first run in which Peter did not have to help.
- What is left at that spot is a log seen through leaves as a strip, which experiment 7 said the margin would not help. It cost 6 seconds here, not 43.

**Ideas this points to.**

- While the crosshair is on a log, have the four "Aim" senses read nothing. The aim is done at that moment, which is what the teacher's rule already says, and then nothing pulls the view off the log being chopped. It is a small change to the senses and needs brains retrained.
- Logs overhead and out of reach are now the biggest loss in a run: 17 of 194 seconds here.

## 2026-11-24: experiment 8, the aim stays with the log under the crosshair

**Why.** In live test 6 the brain dithered for 6 seconds on the ledge: the crosshair was on a strip of log while the "Aim" senses pointed at another log well below, and that pull took the view off the strip.

**How common it was.** A sample of 218 ticks of live test 6 with the crosshair on a log: on 51 of them, 23%, the "Aim" senses read more than their least, which means they pointed at a different log from the one being chopped. That came with the half-block margin: a log between 4.0 and 4.5 away can be at the crosshair and being chopped without being a log the aim may point at. On a whole face of a log the pull does no visible harm. On the strip it did.

### First try: the "Aim" senses read nothing with the crosshair on a log

This is what Peter approved. It was built and measured, and then replaced.

- The brain from experiment 7, not retrained, played a little better with it in 40 worlds: 5,917 logs against 5,848, lowest 140 against 135.
- Fifteen fresh brains trained with it, tested as in experiment 7: 40 good solo runs of 45, against 44 before. Two brains were poor.
- **Seed 1** chopped 9 logs in five minutes. With the crosshair on a log 30 degrees below level it looked up on 1,210 of 4,564 ticks and so never finished the log. With no "Aim" reading at all while attacking, nothing held against its "looking down, so look up" from the knock lessons.
- **Seed 4** stood against a step without jumping.
- Training both for 60 minutes did not cure them (seed 1: 8, 112 and 23 logs; seed 4: 94, 103 and 139).

### What was kept: the aim points only at the log under the crosshair

With the crosshair on a log, the aim points at the first of the four cells round the middle of the view that shows a log within the player's reach of 4.5, which is half a cell away at most. If none of the four does, the log under the crosshair is a strip too thin for the rays, and the "Aim" senses read nothing. It is in `look()` in `senses.cpp`. For an ordinary log this is the reading the brains have always had while chopping, "Aim" at its least in two directions.

Self-tests pass on GPU and CPU. The teacher does not read the aim with the crosshair on a log, so it plays exactly as before: 5,929 logs over 40 worlds with every version.

### Finding 1: in the recording, the pull is gone

- The same 218 ticks of live test 6 with the crosshair on a log: the "Aim" senses are at their least on 208, silent on 10, and stronger on none.
- The 46 sampled ticks of the ledge dither with the crosshair on the strip read "Log at crosshair" and nothing else from the aim. Before they read "Aim down" 0.64.
- The brain from experiment 7 answers that reading with Attack 3.45 and no turn.

### Finding 2: the brain from experiment 7 plays as well or better, without retraining

`2026-11-24_taught-by-teacher_well-inside-reach_20-minutes.bin`, alone for five minutes in each world:

| | Before | With the aim staying |
|---|---|---|
| 40 worlds (1001 to 1040), all logs | 5,848 | 5,872 |
| Lowest in those | 135 | 140 |
| 12 further worlds (4001 to 4012), share of the teacher's logs | 98.6% | 98.9% |
| Lowest share in those | 95.9% | 97.3% |

So this brain needs no retraining for the change, and none was saved.

### Finding 3: fresh brains trained with it may be less reliable

Fifteen seeds, 20 minutes, knocks every 15 seconds, three worlds each, the same seeds and worlds every time:

| | Good solo runs | Brains with a poor run | Of nine good-looking brains, poor in 12 further worlds |
|---|---|---|---|
| Margin only (experiment 7) | 44 of 45 | 1 of 15 | 0 of 9 |
| "Aim" silent at a log | 40 of 45 | 2 of 15 | not run |
| Aim stays with the log | 42 of 45 | 2 of 15 | 2 of 9 |

The four poor brains of the kept version, and what each does:

| Seed | Logs in its worst world | What it does |
|---|---|---|
| 9 | 94 of 153 | Stands against a step looking 44 degrees up at a log, pressing forward and jumping only now and then. |
| 14 | 39 of 148 | The stall of experiment 6: a log in reach just below the crosshair while looking 19 degrees down, turning one spike up and one down without landing on it. |
| 13 | 19 of 146 | Turns left while attacking, on 827 of 3,956 ticks, so it keeps slipping off the log. It follows the least "Aim" reading, which the teacher never does with the crosshair on a log. |
| 4 | 34 of 151 | Walks into something under a log overhead for 2,868 ticks, jumping half the time and getting nowhere. |

- Seed 13 is the one that may be down to the change. Before it, a fifth of the chopping ticks in the lessons had the "Aim" senses pointing hard at another log while the teacher only attacked. Those were strong lessons in "crosshair on a log, so don't turn". Now the aim is always at its least while chopping, and that lesson is fainter.
- The other three are kinds of failure seen before the change.
- Fifteen brains a version is too few to tell 1 poor brain from 4 with any confidence. It is enough to say this needs a bigger comparison before brains are trained with the new sense.
- **Three worlds do not certify a brain.** Seeds 13 and 4 chopped 96% to 99% of the teacher's logs in their first three worlds and collapsed in others. The counts of good runs in experiments 6 and 7 understate how many brains have a flaw somewhere.

**A correction to experiment 7.** It said the stall of experiment 6, two lessons pulling against each other, was in doubt. Seed 14 here does exactly that. It is real, and rarer than experiment 6 made it look.

### Where this leaves things

- The program has the aim staying with the log under the crosshair.
- The brain to play with is still the one from experiment 7. It was trained before the change and plays slightly better with it.
- No brain trained with the new sense was saved.

### Ideas this points to

- A bigger comparison of training with and without the change: 30 seeds, each brain in 8 or more worlds. About 40 minutes of computing.
- Make "crosshair on a log, so don't turn" a lesson the teacher gives on purpose, not one the brains used to get by accident from a stray reading.
- Test every brain that is to be saved in a dozen worlds or more.

## 2026-11-24: live test 7, the aim staying with the log, in the real game

**Question.** Is the dither on the ledge gone in the game, and does chopping go on as before now that the aim no longer points away from the log being chopped?

**Setup, 22:22.**

- World: the save was replaced from the master copy (38 files, identical by SHA-256), so the brain starts where it did in live tests 4, 5 and 6. The save it replaced, played in live test 6, was moved aside, not deleted.
- Brain: `2026-11-24_taught-by-teacher_well-inside-reach_20-minutes.bin`, the same brain as live test 6, copied to `2026-11-24_taught-by-teacher_well-inside-reach_after-live-test-7.bin` for the run.
- Learning is switched off, as before: `learning_rate=0`, no rewiring, no growth.
- Program: `brain.exe` built 21:31 today, with the aim staying with the log under the crosshair. This is the only thing that differs from live test 6. The recorder has not changed.
- Command: `brain\run.cmd play --state brain\state\2026-11-24_taught-by-teacher_well-inside-reach_after-live-test-7.bin --set learning_rate=0 --set rewire_every_ticks=100000000 --set growth_patience_ticks=100000000`

**Expected.** The same brain from the same start, so the same first trees and the same ledge at about 46 seconds. There it should attack the strip of log overhead without its view going back and forth, break it in about 3.3 seconds, and go on. Attack should be cut short far less often than the 34 times of live test 6. Logs a minute about as before, 12 or a little more. Not expected to change: the wait under the acacia at (3.7, 104, 72), where the logs overhead are out of reach.

**Result, 2026-11-25 13:44.** Peter ran it the next day, from 13:38. Recording `2026-11-25_13-38_live-test-7_aim-stays-with-the-log.mcrec`, 6,099 ticks, 304.9 seconds, 27.2 MB. The brain had the controls on 99% of the ticks. Peter had them for 20 ticks at 1.8 s, and took them at 304.9 s to end the run.

- **55 logs broken**, the last at 249.4 s. That is 13.2 a minute up to there, the best rate so far, and 10.8 a minute over the whole run.
- **No dither on the ledge.** It stood at (-3.4, 108, 43.9), the spot of live test 6, with the crosshair on the same strip of log 3.82 blocks away. Its view did not move for the 3.3 s the log took. Three logs broke on the ledge, at 45.7, 49.5 and 53.0 s, and by 57 s it was chopping the trunk from below.
- **Attack was cut short 5 times**, costing 1.1 s in all. It was 34 times in live test 6 and 5 in each of live tests 4 and 5.
- Up to 250 s it jumped 25 times and was blocked 21 times, never for longer than 0.85 s.
- It looked 60 degrees or more up on 18.6% of its ticks. It was 8% in live test 6.
- Health went from 20 to 19 once, on the way down a hillside.

From the same start, like for like:

| | Logs in the first 194.5 s | Logs in the first 250 s | Help from Peter |
|---|---|---|---|
| Live test 4 | 39 | run ended at 211 s | Jumped it past a step twice |
| Live test 5 | 28 | 43 | Walked it off the ledge after 43 s |
| Live test 6 | 40 | run ended at 194.5 s | None |
| Live test 7 | 41 | 55 | None, until he ended the run at the wall at 305 s |

Where it lost time, 88 of the 305 seconds:

| Time | What happened |
|---|---|
| 168.4 to 201.2 s | 33 s without a log. The acacias round (8, 104, 83) had only logs overhead left, 5.2 to 5.6 blocks away. It looked straight up and walked in circles under them for 21 s. When no log was in view any more it levelled, turned, and walked about 30 blocks to the next tree. |
| 249.4 to 255 s | The last log it could reach broke at (-35.9, 103, 59.9). The tree's other logs were overhead, the nearest 4.9 blocks away. It walked on under them looking up, was looking straight up within 1.5 s, and kept walking: 12 blocks along and 17 down a hillside, from y 102 to 85. |
| 255 to 289.8 s | Climbed back up the hillside, jumping, towards logs 5 to 20 blocks away, looking 46 to 90 degrees up for most of it. It passed under the same kind of log, 5.4 to 6.9 away overhead, at about 267 s. |
| 289.8 to 304.9 s | 15.2 s at (-29.3, 104, 37.3) walking and jumping against a wall at least two blocks high, with logs 9 to 12 blocks away up beyond it. "Wall ahead" and "Blocked ahead" both read 1. The aim was within half a cell of the logs, so it hardly turned. Peter took the controls. |

**Why it circles and walks away under a log overhead.** Three things, and the practice world has none of them: its trunks are 5 blocks tall, so every log can be reached from the foot of the tree, and its steps are one block.

- **Looking straight up, "up" in the view is behind.** The game does not turn the view past straight up. Once the brain is there, a log in the top half of the view is behind it. "Look up" does nothing, "Forward" carries it away from the log, and turning left or right only spins the log round the middle of the view. At 251.0 s the log was 5.8 blocks away and "Aim up" read 0.56. Half a second of walking later it was 8.7 away and "Aim up" read 0.69, and by 252.8 s it was 14.8 away.
- **A log too high to reach is still the log to go for.** At 175 s the nearest log was 5.4 blocks away and about 4.7 above the eyes. No walking on that ground brings it within 4.5. The brain has no memory, so it cannot give up on it.
- **The half-block margin, overhead.** At 250.5 s the nearest log was 4.38 blocks away: within the game's reach, not within 4.0. So "No log in reach" read 1 and the brain walked on. Walking cannot bring a log overhead closer than its height, so it walked out from under it. Experiment 7 listed this as an idea to watch. This is the first time it cost a tree.

**Against what was expected.** The ledge: as hoped, no back and forth, 3.3 s a log. Attack cut short: 5 times against 34. Logs a minute: 13.2 while it had trees, over the 12 expected. The wait under an acacia: at another tree, and worse than expected, 21 s of circling and then the walk off the hillside.

**The brain did not change.** `info` prints the same 122 connections with the same strengths before and after. The count of learning ticks rose by 21, for Peter's 20 ticks at the controls.

**What it showed.**

- The aim staying with the log does in the game what it did on the recording: the dither is gone at the very spot, and chopping is no longer cut short.
- The brain played 249 seconds alone at the best rate so far.
- Every lost second is now a log it can see and cannot get to: overhead and too high in three of the four stretches, behind a wall in the last.

**Ideas this points to.**

- A log too high to reach from the ground should not be a log to go for. Its height above the eyes can be worked out from the ray's direction and distance. Left out of the choice, the tree counts as done, "No log in view" reads 1 when nothing else is there, and the brain's own search takes it to another tree. The practice world needs trees taller than the reach to test this, and to teach it.
- Overhead, count a log as in reach at the game's full 4.5, since walking cannot bring it closer. The margin is for logs ahead.
- A wall taller than a step: neither the senses nor the teacher has anything for a way round. This is a bigger piece of work.

## 2026-11-25: day log

| What |
|---|
| 13:38: Peter ran live test 7. The brain broke 55 logs in the first 249 seconds with no help and no dither on the ledge; attack was cut short 5 times against 34. Then it walked off a hillside under logs too high to reach, climbed back, and ended jumping against a wall, where Peter took over. Named the recording, checked the brain was unchanged, and traced the lost 88 seconds. Result in the live test 7 section above. |
| Peter chose to fix it: a log too high to reach is left out of the senses, and a log overhead counts as in reach at the game's full reach. Gave the practice world trees of 4 to 9 logs, so that it has logs too high to reach, and a new rule for keeping trees coming. |
| Measured the teacher and the brain in hand over 160 tall-tree worlds, with and without the change on 40 of them. Replayed live tests 6 and 7 with the new senses. Trained 15 fresh brains. The brain in hand needs no retraining; fresh brains came out less reliable. Experiment 9 below. |
| 14:24: Peter chose to try it in the game. Set up live test 8 with the same brain as live tests 6 and 7, learning switched off. Section at the end. |
| 14:28: Peter ran live test 8. The brain broke 98 logs in seven minutes, 13.8 a minute, and was never stuck: no circling, no fall, no wall. Nine of the logs were overhead at the edge of reach, which it had never gone for before. Named the recording and checked the brain was unchanged. |
| Peter asked why brains taught with tall trees fail to jump at a step. Traced it: the jump lesson is rare, and 20 minutes of watching leaves "stopped, so jump" at the edge of pressing the key. Sixty minutes cures most of it. Nothing in the program was changed. Experiment 10 at the end. |
| Peter chose to make 60 minutes the length of a lesson. `practice` now watches for 60 minutes when `--minutes` is not given (`main.cpp`); it was 20. Rebuilt at 15:16, self-tests pass on GPU and CPU. A run with no `--minutes` takes 22 seconds and gives the same brain as the 60-minute run of seed 1 in experiment 10: 123 connections, 148 logs against the teacher's 149. |
| Peter asked for everything to be committed: `309e9d6`, 14 files, on `master`. Not pushed. |
| Peter asked for the presentation to be remade so that he can see the network, the arithmetic inside it and the data it is fed. Made `docs/inside-the-brain.pptx`, 19 slides, which follow record 2,507 of live test 8 from the game to a key press with the brain in use. Its numbers come from a Python copy of the senses and of the neuron's step, which was checked against the program first: the same answers to four probes, the same readings on 80 ticks, and the same keys and turns as the recording on 212 of 218 ticks. The older deck in `backup/docs` is untouched. |
| Working that out showed a wrong sentence in experiment 10 about what holds Jump back. Corrected there. |

**Decisions.**

- A log is judged too high by its whole block, not by the point a ray hit, so a log is all there or all gone.
- The brain to play with stays the one from experiment 7. No fresh brain was saved.
- A lesson is 60 minutes by default, after experiment 10.

**Still open.** Everything up to the 60-minute default is committed as `309e9d6`. Not committed: the presentation `docs/inside-the-brain.pptx`, and the logbook lines written after that commit. The scripts that build the presentation are in a temporary folder and not in the project.

## 2026-11-25: experiment 9, logs too high to reach

**Why.** In live test 7 the brain lost 88 of 305 seconds to logs it could see and not get to: it circled under them, walked off a hillside under them, and pushed against a wall towards them.

### What was changed

In the senses (`look()` in `senses.cpp`), two things:

- **A log too high to reach is not a log to go for.** If a log's underside is further above the eyes than the player's reach of 4.5, no walking on that ground brings any of it within reach. Such a log is left out of everything `look()` works out: the nearest log, the aim, "No log in view". With nothing else in view the brain's own search takes over. The underside is found from where the ray hit and which face of the block, with the eyes taken to be 1.62 above the feet. Judging the whole block keeps a log from showing as a strip: standing on a full block, a log's underside is 4.38 or 5.38 above the eyes, never in between.
- **A log overhead counts as in reach at the full reach.** Walking can bring a point no nearer than it is high. So a log counts as in reach when it is within 4.0, as before, or when it is within 4.5 and within half a block of as near as walking gets. For a log less than 3.5 above the eyes nothing changes.

The teacher's rules are unchanged. It reads the same senses.

In the practice world (`practice.cpp`):

- **Trees are 4 to 9 logs tall**, picked evenly. They were all 5. From the foot of a tree the player reaches the seventh log and no higher, so a tree in three keeps a log or two out of reach.
- **A new tree comes up when a tree loses its first log**, not its last. Before, a tree had to be felled to be replaced, and a tree with a log nobody can reach would never be. There are always 8 whole trees. Up to 4 started trees are kept; when there are more, the one started first goes.
- The practice worlds are therefore all new. World numbers from earlier experiments do not mean the same worlds.

Self-tests pass on GPU and CPU.

### Finding 1: the practice world now shows the fault, and the change cures it

The teacher and the brain from experiment 7 (not retrained), five minutes alone in each of worlds 1001 to 1040:

| | Teacher, all logs | Teacher, median and lowest | Brain, all logs | Brain, median and lowest |
|---|---|---|---|---|
| Trees of 5 logs, senses as in live test 7 | 5,929 | 149, 137 | 5,872 | 147, 140 |
| Trees of 4 to 9, senses as in live test 7 | 3,756 | 105, 12 | 4,858 | 126, 68 |
| Trees of 4 to 9, with the change | 5,986 | 150, 141 | 5,859 | 147, 139 |

- With tall trees and the old senses the teacher itself fails, in 15 of 40 worlds under 100 logs. It is the fault of live test 7, reproduced.
- With the change both are back to what they were with short trees.

Over 160 tall-tree worlds (1001 to 1160) with the change:

| | All logs | Median | Lowest | Worlds under 130 |
|---|---|---|---|---|
| Teacher | 23,895 | 149 | 141 | 0 |
| Brain from experiment 7, not retrained | 23,378 | 146 | 135 | 0 |

- The brain chops 97.8% of the teacher's logs. It is at 95% or more in 144 of the 160 worlds and never under 92.5%.
- The teacher did not stall once. In experiment 7 it stalled in 1 world of 160.
- In 12 further worlds (4001 to 4012) the brain chops 98.5% of the teacher's logs, 94.7% at the least.

The highest logs do get chopped. A five-minute recording of the teacher in world 1: 150 logs, about 10 of them with the crosshair 4.2 to 4.6 blocks above the eyes and about 16 at 3.3 to 4.2. It never attacked while looking 80 degrees or more up. With the old senses in the same world: 141 logs, and 58 ticks of attacking while looking that far up.

### Finding 2: live test 7, read again with the new senses

The recording is of what the old senses led to, so this only shows what the brain would have been told at each moment.

| Moment in live test 7 | Old senses | New senses |
|---|---|---|
| 168.4 to 169.1 s, 15 ticks, just after the last log under the acacia | "No log in reach", so it walked on under the log | A log in reach, 1 to 3 rows above the crosshair |
| 169.2 s on, the circling | "No log in reach" | The same: by then it had walked past |
| 250.5 s, the log 4.38 blocks away overhead | "No log in reach", so it walked off the hillside | A log in reach, half a cell left and one row up |
| 250.8 to 251.5 s, falling down the hillside | "Aim up" 0.53 to 0.69 | "No log in view" |
| 265.0 s, climbing back | "Aim" and "No log in reach" | "No log in view" |
| 290.0 to 304.5 s, at the wall, all 291 ticks | "Aim" and "No log in reach" | "No log in view" on all 291, in the air or not |

So each of the three stretches starts differently. The logs beyond the wall were too high, so the brain would have searched and not pushed.

What the brain from experiment 7 answers to the new readings, asked with `probe`:

| Reading | Answer |
|---|---|
| Crosshair on a log, looking straight up, no "Aim" reading | Attack 3.35, no turn |
| A log in reach a little above and left, looking straight up | Turn left 0.95, Look up 1.6, no Forward |
| No log in view, looking straight up | Turn right 1.95, Look down 1.5 |
| No log in view, at a wall, blocked, looking straight up | Turn right 1.75, Look down 1.4, Forward 0.75, Jump 1.15 |

**Live test 6's wait under the acacia is mostly not this.** Of 33 samples from 115.5 to 131.5 s, "No log in reach" read 1 on 18 with the old senses and on 15 with the new, and no log there was too high. That tree's logs can be reached; the brain was in the wrong place for them.

### Finding 3: fresh brains taught in the tall-tree world are less reliable

Fifteen seeds, 20 minutes, knocks every 15 seconds, three worlds each, as before. The worlds are new, so this is not like for like with the earlier rows.

| | Good solo runs | Brains with a poor run | Of nine good-looking brains, poor in 12 further worlds |
|---|---|---|---|
| Margin only, trees of 5 (experiment 7) | 44 of 45 | 1 of 15 | 0 of 9 |
| Aim stays with the log, trees of 5 (experiment 8) | 42 of 45 | 2 of 15 | 2 of 9 |
| Too-high logs left out, trees of 4 to 9 | 37 of 45 | 6 of 15 | 3 of 9 |

- 36 of the 45 runs are at 95% of the teacher or more. The six poor brains are seeds 4, 7, 8, 9, 10 and 13; their worst runs are 0, 26, 96, 119, 90 and 17 logs against about 150.
- Of the other nine, seeds 3, 12 and 15 have a poor world among 12 more: 18, 97 and 55 logs.
- Six brains are good in all 15 of their worlds: seeds 1, 2, 5, 6, 11 and 14, at 96.3% to 99.6% of the teacher in the 12 further worlds.

What the poor ones do:

| Seeds | What it does |
|---|---|
| 4, 7, 3, 12, 15 | Stands against a step with a log ahead, pressing forward. Jump gets one spike, which is not enough to press the key. Stopped by something on 36% to 100% of its ticks. |
| 13 | Looks down while attacking a log overhead, on 1,699 ticks, when the "Aim" senses are silent. It never finishes the log. |
| 10 | The stall of experiment 6: a log in reach just below the crosshair, one spike up and one down. |

- Standing at a step without jumping was a known flaw. It is now the common one, in 5 of 15 brains. Why it is commoner in the tall-tree world has not been traced.
- Seed 13's flaw is the one the first try of experiment 8 showed. A log overhead at the edge of reach often leaves the "Aim" senses silent while it is chopped.
- Whether it is the taller trees or the changed senses that costs the reliability is not separated: there is no build with new senses and short trees.

### Where this leaves things

- The program has both sense changes, and the practice world has tall trees.
- The brain to play with is still the one from experiment 7, `2026-11-24_taught-by-teacher_well-inside-reach_20-minutes.bin`. It was taught with trees of 5 logs and the senses of that time, and it plays the tall-tree worlds as well as the teacher's rules allow: 172 worlds, none poor.
- No brain taught with the change was saved.

### What the change does not do

- **Looking straight up is still a trap.** A log in the top half of the view is behind the player there. The change keeps the brain from walking into it: the teacher never did in 160 worlds. It does not get a brain out once it is in.
- **A wall taller than a step** is untouched. In live test 7 the logs beyond the wall happened to be too high.
- **Higher ground.** A log too high from where the player stands may be in reach from a hill beside it. The brain ignores it until it happens to stand higher.
- **The older brains** that read "Log to the left" and its three partners lose too-high logs as well. None of them is in use.

### Ideas this points to

- Trace why brains taught in the tall-tree world so often fail to jump at a step, before any brain is taught there for use.
- Live test 8 with the brain in hand and the new program, to see the three stretches of live test 7 go differently in the game.

## 2026-11-25: live test 8, logs too high to reach left out, in the real game

**Question.** With logs too high to reach left out of the senses, does the brain stop circling under them and walking off after them, and what does it do when a tree has only such logs left?

**Setup, 14:24.**

- World: the save was replaced from the master copy (38 files, identical by SHA-256), so the brain starts where it did in live tests 4 to 7. The save it replaced, played in live test 7, was moved aside, not deleted.
- Brain: `2026-11-24_taught-by-teacher_well-inside-reach_20-minutes.bin`, the same brain as live tests 6 and 7, copied to `2026-11-24_taught-by-teacher_well-inside-reach_after-live-test-8.bin` for the run.
- Learning is switched off, as before: `learning_rate=0`, no rewiring, no growth.
- Program: `brain.exe` built 14:12 today, with the two sense changes of experiment 9. This is the only thing that differs from live test 7. The recorder has not changed; the game has been running it since 2026-11-23 21:38.
- Command: `brain\run.cmd play --state brain\state\2026-11-24_taught-by-teacher_well-inside-reach_after-live-test-8.bin --set learning_rate=0 --set rewire_every_ticks=100000000 --set growth_patience_ticks=100000000`

**Expected.** The same brain from the same start, so the same first trees, and the ledge at about 46 seconds without a dither. About 13 logs a minute while it has trees. Its path can part from live test 7's at the first log that now reads differently, so it may never come to the same acacias. Where a log is overhead and within the game's reach, it should stop under it, look up and chop it. Where a tree has only logs too high left, it should turn right, level its view and go to another tree.

New things to look for:

- **Standing and turning with no log in view.** The search the brain was taught turns on the spot and does not walk. In the practice world a whole tree is always in view. In the game, if every tree in sight is chopped down to logs too high to reach, or stands on ground 7 or more blocks above the player, the brain will turn for ever. This is the cost of the change if it shows.
- Looking straight up with a log behind it. The change should keep it out of that; it cannot get it out.
- A log left that could have been reached, because it read as too high from lower ground.
- At a wall with no log in view it should turn away, not push.

**Result, 14:36.** Recording `2026-11-25_14-28_live-test-8_too-high-logs-left-out.mcrec`, 8,514 ticks, 425.7 seconds, 38.0 MB. The brain had the controls on 98% of the ticks.

- **98 logs broken**, by the same count as before, and two of the attack stretches were probably two logs each. That is 13.8 a minute over seven minutes.
- **It was never stuck.** The longest it went without breaking a log was 11.6 s, and Peter had the mouse for 4.5 s of that. Every other gap over 5 s is a walk to the next tree or one of the two below.
- It jumped 16 times and was blocked 15 times, on 0.6% of its ticks, never for longer than 0.5 s. It was 8.9% of its ticks in live test 7.
- Health stayed at 20.
- Attack was cut short 11 times, costing 5.5 s. Peter's mouse cut two of them.
- The ledge at 46 s: four logs at 3.3 s each, no dither.

**Peter's five turns at the mouse.** At 81.1, 83.5, 93.5, 101.5 and 423.1 s, 157 ticks in all. He turned the view and pressed no key, so the player never moved by his hand. The brain was walking or chopping each time, not stuck.

From the same start, like for like:

| | Logs in the first 194.5 s | First 250 s | First 304.9 s | Whole run |
|---|---|---|---|---|
| Live test 5 | 28 | 43 | 51 | 51 in 310 s |
| Live test 6 | 40 | | | 40 in 194.5 s |
| Live test 7 | 41 | 55 | 55 | 55 in 305 s |
| Live test 8 | 45 | 58 | 70 | 98 in 426 s |

**What the changed senses did in this run.**

- **Logs overhead at the edge of reach got chopped.** About 9 logs were broken with the crosshair 4.2 to 4.6 blocks above the eyes. In live test 7 there were none: such a log could never count as in reach.
- **Trees with only logs too high left were left.** After the last log at the trees of 124.8 s and 191.7 s, the old senses would have read "Aim up" and "No log in reach" for a log overhead, as they did where live test 7 began to circle. The new ones read "No log in view". The brain looked down, turned, and had the next tree in view within half a second.
- On every tenth tick of the run, 851 samples: the old and new senses differ on 16. On 2 a log was left out as too high, on 4 a log overhead counted as in reach, on 10 the aim pointed at another log.
- "No log in view" read 1 on 10 of the 851 samples, about 5 seconds of searching in the whole run. It never stood turning with nothing in view.

Where it was slow:

| Time | What happened |
|---|---|
| 152.6 to 164.9 s | At (-2.1, 103, 81.4), two logs straight overhead. Looking 76 to 90 degrees up it stood and turned for 2.6 and 2.5 s before each one, where a log takes no time to aim at lower down. About 5 s lost. Looking straight up, turning left or right only spins the view, so the aim is slow there. It chopped both. |

**Against what was expected.** The ledge: no dither. Logs a minute: 13.8 over the whole run, against 13 expected while it had trees. A log overhead within reach: it stopped under it, looked up and chopped it, about 9 times. A tree with only logs too high left: it turned and went on, every time. Standing and turning with no log in view: not seen. Looking straight up with a log behind it: not seen; the two slow aims at 153 and 159 s are the nearest thing. A wall: it met none.

**The brain did not change.** `info` prints the same 122 connections with the same strengths before and after. The count of learning ticks rose by 157, for Peter's 157 ticks at the controls.

**What it showed.**

- The two sense changes do in the game what they did in practice. The brain played seven minutes without once being stuck, the first run of which that is true.
- Whether the change is what kept it from circling cannot be read off one run, because its path parted from live test 7's before the acacias. What can be read off is that the old senses would have pointed it at a log too high at two trees, and that it chopped 9 logs the old rule never let it go for.
- The risks named beforehand did not show: no turning on the spot for ever, no tree on higher ground left. One run in one place does not rule them out.

**Ideas this points to.**

- Aiming straight up is slow, about 2.5 s a log. It is the same geometry as the trap: at 90 degrees up, left and right no longer move the crosshair towards the log.
- The brain is still the one taught with trees of 5 logs. Brains taught in the tall-tree world are less reliable, and that is the open problem before anything is taught there for use.
- A wall taller than a step is still untested with the new senses.

## 2026-11-25: experiment 10, why brains taught with tall trees stand at a step

**Why.** In experiment 9, five of fifteen brains taught in the tall-tree world stood against a step without jumping in some world. Nothing in the program was changed here; this is a trace.

### Finding 1: the poor brains almost jump

Asked with `probe` what they do when stopped by something with a log not yet in reach, in spikes of the Jump control:

| | Jump spikes |
|---|---|
| The brain in use, and good tall-tree brains (seeds 1, 2, 6, 11) | 1.40 to 1.55 |
| Poor tall-tree brains (seeds 3, 4, 7, 12, 15) | 0.40 to 1.20 |

- A key counts as pressed from 2 spikes in a tick. At 1.5 on average a brain reaches 2 on some ticks and jumps within a few. At 1.0 it gives one spike every tick and never presses.
- It makes almost no difference which way the brain looks: looking level, 36 degrees up or 18 down, the answers are the same or within 0.2 spikes. So it is not a matter of looking up at a high log.
- **No brain gives the 3 spikes the teacher shows.** The best give half. Jumping is at the edge in every brain.

### Finding 2: the jump lesson is rare, and 20 minutes does not finish it

What the 15 lessons of 20 minutes hold, 24,000 ticks each:

| | Trees of 5 | Trees of 4 to 9 |
|---|---|---|
| Jumps by the teacher, all 15 lessons | 655 | 625 |
| Fewest and most in one lesson | 16 and 81 | 17 and 64 |
| Ticks with the jump key down, of 360,000 | 1,765 | 1,590 |
| Stopped without jumping, of the ticks stopped | 239 of 2,004 (11.9%) | 285 of 1,875 (15.2%) |
| Brains that answer "stopped" with 1.0 spikes or fewer | 1 of 15 | 5 of 15 |

- The jump key is down on under half a percent of a lesson. Each jump is about three ticks of lesson.
- The strength of "Blocked ahead" to Jump after 20 minutes is 7.3 to 14.5. It takes about 13 for 1.5 spikes.
- The lessons with the fewest jumps give the weakest link: seed 4 with 17 jumps has 7.3, seed 8 with 19 has 9.4. Seed 4 was also the one that would not jump in the first try of experiment 8. Its lesson world has few steps in the teacher's way, with either kind of tree.
- The link is not all of it. In the brains that jump, "No log in reach" pushes Jump as well. Per tick, with both senses on: the brain in use gets 61 from "Blocked ahead" and 23 from "No log in reach"; seed 1 gets 56 and 24. Seed 7 gets 48 and 13 and answers 0.95. Seed 3 gets 58 from "Blocked ahead" and has no connection from "No log in reach" to Jump at all, and answers 0.9.
- **Corrected the same evening.** This bullet first said seed 3's Jump was held back by the partners of "Looking up" and "Log at crosshair". That was wrong. A partner fires only when its own sense does, and neither of those senses is on when the brain stands stopped at a step. It came to light while working out the presentation below.

### Finding 3: sixty minutes of watching cures most of it

The same 15 seeds in the tall-tree world, watching for 60 minutes:

| | 20 minutes | 60 minutes |
|---|---|---|
| Strength of "Blocked ahead" to Jump | 7.3 to 14.5 | 12.4 to 17.8 |
| Answer to "stopped", Jump spikes | 0.4 to 1.55 | 1.4 to 1.8 in 14 brains, 1.0 in one |
| Good solo runs in three worlds each | 37 of 45 | 43 of 45 |
| Good solo runs in 12 further worlds each | 3 of 9 brains had a poor one | 176 of 180 runs |
| Brains good in every world they were tried in | 6 of 15 | 11 of 15 |

- All six brains with a poor run at 20 minutes are good in their three worlds at 60, or close: seed 4 goes from 0 logs to 146 of 148, seed 7 from 26 to 145 of 148, seed 13 from 17 to 150 of 156, seed 8 from 96 to 125 of 150.
- The link grew in every brain. That is what an unfinished lesson looks like, and not a limit it had settled at.
- Four brains have a poor world at 60 minutes. Seed 14 stands at a step, in two worlds (its answer fell from 1.5 to 1.0 spikes although its link grew, 13.1 to 14.5). Seeds 2 and 4 both stall in world 4005 on a log in reach just below the crosshair while looking 30 degrees down, turning 4.4 degrees left, then right. Seed 8 does the same more briefly in one world, 125 logs of 150. That is the stall of experiment 6, not jumping.
- At 60 minutes the best answer is still 1.8 spikes, under the 2 the key needs.

### Finding 4: why it is commoner with tall trees is not settled

- It is not fewer jump lessons: 625 jumps against 655.
- It is not that the tall-tree brains meet the fault more: the same weak answer exists with trees of 5. The brain of seed 4 taught there answers 0.5 spikes, and still jumped in its three test worlds, stopped under 2% of the time. Other senses that are on at a step gave it the rest.
- Two things differ a little. The teacher is stopped without jumping on 15% of its stopped ticks against 12%, mostly in the air with the crosshair on a log. And it jumps while looking 30 degrees or more up about twice as often (31 of 169 jumps against 18 of 187, in the four lessons looked at). Neither was tested by itself.
- With 15 brains a side, 5 against 1 could be partly chance.

### Where this leaves things

- Standing at a step is an unfinished lesson. It is cured by more of the lesson, not by a change to the senses or the teacher.
- A brain to be taught in the tall-tree world for use should watch for 60 minutes and be tried in a dozen worlds or more. Sixty minutes takes under a minute to compute.
- The brain in use is not affected. It answers 1.55 spikes and jumped every step in live tests 5 to 8.

### Ideas this points to

- Make 60 minutes the length of a lesson by default. Done the same day: see the day log.
- More jump lessons a minute: more hills in the practice world, so that every lesson holds a hundred jumps or more whatever its seed. This goes at the cause, and is not tested.
- The stall on a log just below the crosshair is now the commonest flaw left at 60 minutes: 3 of 15 brains.

## 2026-11-26: day log

| What |
|---|
| Began walking Peter through `docs/inside-the-brain.pptx`, one slide at a time. Stopped after the first point, when he asked how often the brain gives commands. |
| That turned into a talk about what the brain should become: always alive on its own clock, a fully connected start, plasticity from four sources that can be switched while it runs, a pleasure system outside the brain, Evolution Rounds, and an index of brains. Nothing was built. It is all written in `Lessons.md`, with what was measured along the way. |

**Decisions.**

- The word is plasticity, not elasticity.
- Plasticity and Evolution Rounds are two separate functionalities. Plasticity changes a brain while it lives; Evolution Rounds choose between brains.
- `Lessons.md` holds what is learned and wanted. How to build it is planned later.

**Still open.** Not committed: `Lessons.md`, `docs/inside-the-brain.pptx`, and the logbook lines written since `309e9d6`.

## 2026-11-27 to 2026-11-29: day log

| What |
|---|
| Went on with the walk-through of `docs/inside-the-brain.pptx`: points 2 to 6 of 19 (the one rule and the folders, the record, the ray view, the 12 numbers, how the rays become the aim). It stands after point 6. |
| Peter asked about the eyes: depth, leaves hiding blocks, mobs and items, a bigger grid, how far it sees. Answered from the code and from live test 8. In that recording some cell held a mob or item on 706 of 1,703 ticks sampled (dropped items, an armadillo, a chicken), and none of it reaches the brain. |
| Peter said the 12 senses are too specific to logs, and that he wants the brain fed something general like the 576 rays. Written into `Lessons.md` as want 8, with a new section on the eyes. Nothing was built. |
| Peter asked whether everything could be moved to Rust. Sized it up: the brain program is 4,444 lines of C++, 245 of them the GPU part; the recorder is 1,040 lines of Java. Rust is not installed on this machine. Nothing was installed or changed. |
| Peter asked about cuda-oxide for the GPU part. Looked it up in NVIDIA's documentation: it supports Windows 11 and CUDA Toolkit 13.0 or newer, and is early alpha (first release May 2026). Not tried. Not known whether it can match the CPU's numbers exactly, as the CUDA build does today. |
| The move to Rust is written into `Lessons.md` as want 9, at Peter's word. |
| Walk-through points 7 to 11 (a number becomes spikes, the network, the table of connections, this tick in the network, one neuron's millisecond). It stands after point 11. |
| Peter asked how a neuron becomes a pusher or a holder (fixed when it is made, one free inner neuron in five a holder), then proposed growing by pairs and by splitting. Written into `Lessons.md` as want 10. Nothing was built. |

**Decisions.**

- Peter wants the brain fed the rays, not senses made for logs (2026-11-29). How and when is not planned.
- Peter wants to explore moving the brain program to Rust, with cuda-oxide for the GPU (2026-11-29). Whether and when is not decided. The recorder stays Java either way, since it runs inside the game.
- Peter wants three ways to grow new neurons, each with its own switch, to be tried alone and mixed: splitting a neuron in two, adding a pusher and a holder together, and adding one neuron at a time as today (2026-11-29).
- Peter wants the brain to be able to drop neurons (2026-11-29). Today none is ever removed. Written into `Lessons.md` as want 11.
- Words: growing adds neurons, dropping removes one, sprouting adds a connection, pruning removes one (2026-11-29).
- Peter wants dropping neurons and the three ways to grow in the engine as switches (2026-11-29).

## 2026-11-29: the new engine is started

Walk-through points 12 to 18 were done (Forward's voltage, pushes and holds, spikes to keys, the whole tick, the teacher, learning, the four clocks). One point is left, slide 19. Then Peter said: build the new engine, and afterwards make a test plan for every scenario.

**Decisions, all Peter's, 2026-11-29.**

- The new engine is written in Rust. Claude installs Rust from rust-lang.org: `rustup-init.exe`, 12.8 MB, then about 140 MB of compiler and tools (stable 1.100.1).
- The brain is fed the rays, and every block type gets a code the brain learns for itself. Nothing is pointed out to it as a log. The 12 log senses stay as a switch, to compare against.
- Git: always work on `master`. To save the state of the code at a point, make a new branch, say in its README that it is a backup and what it contains, and push it to origin.
- The `backup/` folder goes into a backup branch and is then deleted from master.
- Everything as it stands today goes into a second backup branch. Then what is no longer needed, such as the C++ engine, is deleted from master.
- No 12 senses, said later the same day: the brain gets the raw rays and nothing else, with nothing kept to compare against. Claude had carried the senses into the new engine as a switch for testing, and took them out again.

## 2026-11-29: the new engine, built

### Git and tools

| What | Result |
|---|---|
| Committed the notes on `master` | `b523054` |
| Branch `backup-mcp-agent-and-steve1`: our 57 files from `backup/`, at the top level, with a note in its README | `5c85934`, pushed to origin |
| Removed those files from `master` | `3782f6e`. The 4.3 GB of downloads (STEVE-1 and MineCLIP code, the Python environment, the weights) stay on disk in `backup/`, ignored, as Peter chose |
| Branch `backup-cpp-spiking-brain-2026-11-29`: the C++ brain, the 18 saved brains, the recorder, the logbook, the lessons and the presentation, with a note in its README | `a9177e0`, pushed to origin |
| Removed the C++ brain from `master` | `224fe0a`. `build\brain.exe`, the brains in `brain\state` and the recordings stay on disk, ignored |
| Installed Rust | 1.100.1, from `rustup-init.exe` on rust-lang.org, its checksum checked against the published one |

Two things about the pushed branches that are not what "everything" would mean:

- **They have no history and no test world.** The repository on GitHub is public. The test world's four player files are named after Peter's Minecraft account ID, and its `level.dat` carries the same ID inside. Peter chose to leave the player files out. Because `level.dat` has it too, and a world without `level.dat` does not load, the whole of `worlds/Brain` was left out, along with the earlier commits that contain it. Both branches were checked for the ID before pushing: none.
- **`master` is not pushed**, and can't be as it stands, since its history holds the test world. The world is complete on disk and in `master`'s local history.

The second push stopped for a GitHub sign-in, which Peter completed.

### What was built

The engine is in `engine/`: 6,421 lines of Rust in 14 files, with no outside libraries, and 49 tests.

| File | What it holds |
|---|---|
| `record.rs` | The records the game sends, byte for byte |
| `practice.rs` | The practice world and the teacher, carried over from the C++ |
| `look.rs` | What the teacher sees. No brain is fed any of it |
| `controls.rs` | The seven controls, and a player's keys and turns as numbers |
| `inputs.rs` | The input layer: rays, a learned code for every block type, three bands of distance, the body |
| `brain.rs` | Neurons, connections, the four sources of plasticity, the output layer |
| `structure.rs` | Balancing, pruning, sprouting, the three ways to grow, dropping |
| `pleasure.rs` | The pleasure system, outside the brain |
| `session.rs` | A brain meeting a world: lessons, playing alone, darkness, upkeep |
| `file.rs` | Saving and loading, and the brain index |
| `er.rs` | Evolution Rounds |
| `link.rs` | The brain on its own clock, with the game |
| `settings.rs` | Every setting, by name |
| `main.rs` | The commands |

**The carry-over is exact.** The Rust teacher chops the same number of logs as the C++ teacher in all eight test worlds tried, over 6,000 ticks each: 149, 147, 152, 148, 150, 153, 151, 146. That covers the world, the rays, the seeing code and the teacher.

**What is tested by `cargo test`**, among the 49: a reading of 1 fires its input at 3, 9, 16, 23, 30, 38 and 46 ms, as in the first brain; a push of 48.4 fires a rested neuron on its second millisecond; a split changes nothing the brain does; a pair changes nothing the brain does; pruning off removes nothing; plasticity off leaves a brain unchanged by a lesson; in darkness nothing changes unless that is switched on; every save is a new brain whose parent is the one before; an Evolution Round gives the same result on one thread or four; and the brain runs on its own clock against a stand-in for the game, copies what it watches and keeps its output layer sent.

**Not tested: the link against Minecraft itself.** Only against a stand-in that speaks the recorder's side.

### Speed

A brain fed the rays has 13,859 neurons and 186,993 connections: 6,923 inputs, a partner for each, 6 inner neurons and 7 controls.

| Change | Speed, against real time |
|---|---|
| Every neuron stepped every millisecond | 1 to 4 times |
| Only neurons with something to do are stepped; connections whose sender has been quiet are passed over | 11 to 22 times |
| An input or a partner sleeps as soon as nothing drives it, and is caught up when it wakes | 24 to 50 times |

An hour of lessons takes about two and a half minutes.

### Does a brain fed the rays learn to chop? Weakly, so far

Each brain started from nothing, watched the teacher in practice world 1, then played alone for five minutes in each of worlds 1001 and 1002. The teacher chops 296 logs there.

| Run | Lessons | Match with the teacher | Logs alone |
|---|---|---|---|
| A. Connections start at 2 to 8, every correction applied in full | 60 min, view knocked every 15 s | 80% (Attack 97%, Forward 76%, the turns 9% to 35%, Jump 0%) | 1 |
| B. Connections start weak, corrections shared out | 20 min, knocked every 15 s | 80% (Attack 93%, Forward 76%, the turns 23% to 47%, Jump 10%) | 1 |
| C. As B | 60 min, knocked every 3 s | 79% (Attack 97%, Forward 82%, the turns 26% to 52%, Jump 40%) | 10 |

- **A: it stood still and held attack.** Before any lesson this brain was already walking 41% of the time, jumping 55% and turning 91%. Every neuron heard 13,852 others at strengths made for a neuron that hears three.
- **Two fixes after A.** A fully connected brain now starts weak in proportion to how many connections a neuron has (the same scale is used for what a sprout starts at and what counts as too weak to keep). And a correction is shared out among the connections that were active, so thousands together correct a neuron by about as much as a handful would. After them a new brain is silent until taught.
- **B: still 1 log.** The teacher holds attack 70% of the time and turns in 5% of ticks, so most of a lesson says "attack".
- **C: 10 logs.** Knocking the view every 3 seconds puts far more searching, aiming and walking into a lesson. In two other one-minute plays this brain chopped 6 logs (the teacher 28) and 9 logs, so it chops at the start and then gets stuck.
- **Claude's reading, not proven:** every ray has to learn its own meaning for every control, so this brain needs many times the lessons the 12 senses did.
- **Three four-hour lessons were run side by side** to test that, each from the same new brain, with the view knocked every 3 seconds:

| Run | Wiring | Match with the teacher | Logs alone | Connections at the end | Time to compute |
|---|---|---|---|---|---|
| D | No growing; pruning and sprouting on | 81% (Attack 99%, Forward 81%, Jump 80%, the turns 31% to 54%) | 31 | 55,697 of 186,993 | 841 s for the lesson, 17 times real time |
| E | No growing, no pruning, no sprouting | 78% (Attack 97%, Forward 76%, Jump 26%, the turns 36% to 53%) | 20 | 186,993 | 998 s, 14 times real time |
| F | Everything on, growing included | 81% (Attack 99%, Jump 91%, Forward 82%, the turns 30% to 56%) | 41 | 830,755 | 1,450 s, 10 times real time |

- **Two worlds were too few to score these, and Claude read too much into them.** On the two worlds above it looked as if more lessons helped: 10 logs after one hour, then 20, 31 and 41 after four. Scored again over eight worlds they had never seen (1020 to 1027, three minutes each, the teacher chops 720):

| Brain | Lessons | Inner neurons | Logs alone over 8 worlds | Share of the teacher |
|---|---|---|---|---|
| C | 1 hour | 18 | 60 | 8% |
| D | 4 hours | 6 | 62 | 9% |
| E | 4 hours | 6 | 70 | 10% |
| F | 4 hours | 64 | 120 | 17% |

- **More lessons alone did not show.** C, D and E score the same within what one brain each can tell, although D and E had four times the lessons.
- **The brain that grew is clearly ahead.** F has 64 inner neurons where the others have 6 or 18, and chops about twice as much. It is one brain, so it is a lead to follow, not a finding. F's lesson took 24 minutes to compute against 14 and 17, because each grown neuron hears 13,852 others.
- **Scores swing a great deal from world to world.** In one world C chopped 35 logs in two minutes where the teacher chops 58, which is 60%. In others it chops almost nothing. A brain is scored over eight worlds from now on.
- **It is still far from the teacher.** The turns are the weak part in every run: no turn control matches the teacher better than 56%.

### How many inner neurons: 6, 64 and 256

To follow the lead from brain F, three new brains were made with a fixed number of inner neurons and no growing. Each had an hour of lessons with the view knocked every 3 seconds, then played alone for three minutes in each of eight worlds (1001 to 1008), where the teacher chops 718 logs.

| Inner neurons | Connections at the start | Match with the teacher | Logs alone | Share of the teacher | Lesson time to compute |
|---|---|---|---|---|---|
| 6 | 186,993 | 78% | 53 | 7% | 135 s, 27 times real time |
| 64 | 994,469 | 75% | 110 | 15% | 276 s, 13 times |
| 256 | 3,715,493 | 76% | 14 | 2% | 598 s, 6 times |

- **64 inner neurons chop twice what 6 do.** That agrees with brain F, which grew to 64 and scored 17%. Two brains now say the same thing.
- **256 is far worse than either.** So it is not "the more the better". Why 256 fails is not known. Its match with the teacher during lessons is the same as the others', so the lesson looks the same from outside and the difference only shows when the brain plays alone.
- **What this does to the GPU question.** Claude had recommended putting big brains on the GPU first, if 256 beat 64. It did not. Until it is known why, a brain bigger than this has no use for the GPU.
- The brains are in `brain\state` as `2026-11-29_rays_inner-6_...`, `inner-64_...` and `inner-256_...`.

### Why 256 inner neurons fail, and what is really wrong

Peter said to find out why. A command was added for it, `engine examine FILE`, which plays a brain alone with plasticity off and reports what happens inside. With `--without-inner` it cuts the inner neurons off first. The three brains above were examined over the same eight worlds, three minutes each.

**Logs alone, with the inner neurons and with them cut off:**

| Inner neurons | As it is | Inner neurons cut off |
|---|---|---|
| 6 | 53 | 22 |
| 64 | 110 | 112 |
| 256 | 14 | 47 |

**What the inner neurons deliver to the controls in a tick:**

| Inner neurons | From the inner pushers, to every control | From the inner holders |
|---|---|---|
| 6 | 0.0 | Turn right -66, Look down -52, Look up -9 |
| 64 | 0.0 | Turn right -23, Look down -15, Look up -8 |
| 256 | 0.0 | Turn right -60, Look up -37, Look down -23, Jump -11, Attack -9 |

**Against what the teacher would have done in the very same spot:**

| | 6 inner | 64 inner | 256 inner |
|---|---|---|---|
| Attack, when the teacher would | 100% | 100% | 100% |
| Attack, when the teacher would not | 2% | 2% | 21% |
| Forward, when the teacher would | 46% | 92% | 55% |
| Jump, when the teacher would | 1% | 0% | 0% |
| The teacher would turn left or right in | 80% of ticks | 80% | 87% |
| Then the brain turns the same way | 13% | 11% | 8% |
| the wrong way | 11% | 6% | 5% |
| not at all | 75% | 83% | 88% |

What this says:

- **The inner neurons compute nothing.** In all three brains the inner pushers fire one or two spikes a tick each and deliver exactly nothing: every connection from an inner pusher to a control has ended at zero. Only the holders have an effect, and it is a steady brake, mostly on the turns. An inner neuron fires all the time whatever is in view, so learning treats it as a constant: a pusher that is always on is wrong for a control that is mostly off, and is driven to zero, while a holder that is always on is kept as a brake.
- **Why 256 fails.** It has 52 such holders, and their brakes add up. It turns least of the three, 0.08 spikes a tick on each turn control, and with the inner neurons cut off it goes from 14 logs to 47.
- **64 is not better because of its inner neurons.** Cut off, it scores the same: 112 against 110. So the difference between the 6 and the 64 brain is a difference between two brains, which start from different random strengths, and not an effect of the inner neurons. The "lead" from brain F is withdrawn.
- **The real fault is that no brain can aim.** In the spots a brain gets itself into, the teacher would be turning in 80% of ticks. The brain turns the right way hardly more often than the wrong way, and mostly not at all. Attack is perfect, because the game itself says what the crosshair is on. So a brain chops the logs that happen to come under its crosshair, and its score is mostly how much it happens to wander.
- **Jump is never learned** in any of them.
- Scoring brains by logs alone hid all of this. The table against the teacher is the better measure from now on.

**Brain F again, and lessons with far more aiming in them.** The first attempt at these checks did not run: Claude's command lost its file locations. They were run again.

| Brain | Logs alone, worlds 1001 to 1008 | Turns the same way as the teacher | The wrong way | Not at all |
|---|---|---|---|---|
| F, grown to 64 inner, 4 hours, knocked every 3 s | 87 | 17% | 14% | 70% |
| F with its inner neurons cut off | 55 | 10% | 4% | 86% |
| New brain, 1 hour, knocked every second | 27 | 10% | 10% | 80% |
| New brain, 4 hours, knocked every second | 50 | 33% | 18% | 50% |

- **F scores 87 here and scored 120 on worlds 1020 to 1027.** So even eight worlds leave a wide swing, which is one more reason not to rank brains by logs.
- **Four hours of lessons packed with aiming give the first real sign of aiming**: the right way twice as often as the wrong way, left and right. Up and down is still worse than chance: 22% the right way, 39% the wrong way.

**What the brain did learn, read from the brain taught four hours with the view knocked every second** (`engine info FILE --connections 45`):

- **It worked out by itself which block matters.** Every block type's code started as three random numbers. After the lessons: `oak_log` 0.99, 1.00, 0.99. `grass_block` 0.16, 0.17, 0.12. `oak_leaves` 0.21, 0.22, 0.14. Nothing told it that logs were the point. Grass and leaves have sunk to about where an input stops firing at all.
- **The three numbers of a code all learned the same thing.** So a code of three says no more than a code of one.
- **Everything that does not depend on where a ray is, it learned as the first brain did.** Its strongest connections: off the ground pushes Forward (58). The always-on input pushes Turn right (33), which is the search. The block at the crosshair pushes Attack (three connections, 54 together), and its partner holds back Forward, both turns and both looks, which is "stop and chop". Blocked ahead pushes Jump (16) and Forward (18). Looking up pushes Look down (11).
- **Aiming is the part it has only in patches.** Rays on the right do push Turn right: row 6 column 24, row 0 column 31, row 0 column 24, row 6 column 23. But they are single rays here and there, each with its own strength, and most rays have learned nothing. One ray, row 9 column 4, pushes Look up at 44, which is a fluke.

**Claude's reading.** To aim, the brain needs to know for each of 576 rays, at three distances, which way that ray means to turn. Each ray learns that alone, from the few moments it showed a log while the teacher was turning. Everything else is learned from every tick, which is why everything else came out right. This fits what was measured, and is not proven.

**A brain was given 12 more hours of the same lessons, to 16 in all,** to see whether aiming keeps improving with lessons alone. It did not:

| Lessons, view knocked every second | Logs alone | Turns the same way as the teacher | The wrong way | Not at all | Turn match during lessons |
|---|---|---|---|---|---|
| 1 hour | 27 | 10% | 10% | 80% | left 47%, right 52% |
| 4 hours | 50 | 33% | 18% | 50% | left 44%, right 57% |
| 16 hours | 19 | 1% | 1% | 98% | left 45%, right 57% |

- Alone, the 16-hour brain has stopped turning altogether.
- Its match on the turns during lessons did not move from 1 hour to 16. So lessons were never what it was short of, and Claude's reading above, that each ray is starved of lessons, is not the main cause.

**The check that settled it: the same brains with the teacher driving.** `engine examine` was given `--teacher-drives`: the teacher plays, with its view knocked every second, and the brain only answers. That shows the brain in the teacher's spots, as in a lesson, where the earlier table showed it in its own.

| Brain | Where | Turns the same way | The wrong way | Not at all |
|---|---|---|---|---|
| 4 hours, knocked every second | the teacher's spots | 68% | 10% | 21% |
| | its own spots | 33% | 18% | 50% |
| 16 hours, knocked every second | the teacher's spots | 68% | 7% | 25% |
| | its own spots | 1% | 1% | 98% |
| 64 inner, 1 hour, knocked every 3 s | the teacher's spots | 61% | 13% | 26% |
| | its own spots | 11% | 6% | 83% |

In the teacher's spots these brains also press Forward when the teacher would in 90% to 94% of ticks, and Attack in 100%.

- **The brain has learned to aim.** In the teacher's spots it turns the right way six to ten times as often as the wrong way.
- **It only knows the teacher's spots.** Playing alone, its own small mistakes take it to places the teacher never goes, and there it has had no lesson. With raw rays a place a little off the teacher's path lights up different inputs altogether, so nothing learned on the path carries over. The 12 senses hid this: "the log is to the right" reads the same wherever the player stands.
- **This is the fault.** It is a known weakness of learning by copying, and it has a known remedy that changes nothing about what the brain is fed: give lessons in the brain's own spots. The brain drives, the teacher says what it would do there, and the brain learns from the difference. Not built. It is Peter's to decide.
- It would matter for learning from Peter too. A brain that only watches him play will know only the places he goes. `engine play` already has the remedy for that: the brain drives, and he takes over when it goes wrong.

### 2026-12-01: coached lessons, where the brain drives and the teacher corrects

Peter said to build it. `coach MINUTES` is now a step in a practice script. The brain plays in the lesson world, and for every view the teacher says what it would have done in that very spot. The brain learns from the difference to what its own controls did. The teacher presses nothing. Two tests cover it, and all 55 pass.

Four brains were made from the same new brain (6 inner neurons, view knocked every 3 seconds), then examined alone over worlds 1001 to 1008, where the teacher chops 718 logs.

| Lessons | Logs while being coached | Logs alone | Alone: turns the same way | The wrong way | Not at all |
|---|---|---|---|---|---|
| 2 hours watching | | 123 | 9% | 5% | 85% |
| 1 hour watching, 1 hour coached | 772 in the hour | 48 | 27% | 19% | 54% |
| 2 hours coached | 1,641 in two hours | 13 | 31% | 7% | 62% |
| 1 hour watching, 4 hours coached | 2,909 in four hours | 100 | 13% | 13% | 74% |

- **Coaching did not fix playing alone.** No coached brain plays alone better than the brain that only watched.
- **While it is being coached, the brain plays well.** The teacher chops about 1,060 logs an hour in that world. The brain, driving every tick with the teacher only correcting, chopped 772 in an hour, 1,641 in two and 2,909 in four: about 70% to 77% of the teacher. The same brains alone chop 2% to 14%.
- **So the brain can play, as long as it is still being corrected.** Once the corrections stop, it soon stops chopping. Claude's reading, not proven: alone it reaches some spot where it does not turn, and with nothing changing in the brain it stays there for good. One such spot eats the rest of the three minutes, which is why "not at all" is so high. While coached, a spot like that is corrected within a few ticks.
- **The 123 logs of the brain that only watched are luck.** It turns the right way in 9% of the ticks where the teacher would. This is the swing in logs again.
- A follow-up was started: the same lessons ending with a much lower rate of copying, to see whether what the brain keeps at the end is the trouble.

**Coaching with a slow finish works.** Three of the brains above were given more lessons with the rate of copying turned down from 0.5 to 0.1 and then 0.02 (`coach 60 copying=0.1; coach 60 copying=0.02`). Each was examined alone on two sets of eight worlds, 1001 to 1008 and 1020 to 1027, where the teacher chops 718 and 720 logs.

| Lessons | Logs alone, first set | Second set | Alone: Forward when the teacher would | Turns the same way | The wrong way | Not at all |
|---|---|---|---|---|---|---|
| 2 hours watching | 123 | 65 | 25%, 11% | 9%, 10% | 5%, 6% | 85%, 84% |
| 2 hours watching, then 2 hours watching slowly | 70 | 42 | 13%, 10% | 5%, 1% | 4%, 1% | 90%, 98% |
| 1 hour watching, 1 coached, then 2 hours coached slowly | **337** | **387** | 74%, 87% | 36%, 34% | 19%, 11% | 45%, 55% |
| 1 hour watching, 4 coached, then 1 hour coached slowly | **255** | **349** | 83%, 81% | 31%, 35% | 13%, 15% | 56%, 50% |

- **Coached brains with a slow finish chop about half of what the teacher does when they play alone:** 47% and 54% for one, 36% and 48% for the other. Every brain before them was between 2% and 17%.
- **It takes both.** A slow finish without coaching gave 10% and 6%. Coaching without a slow finish gave 2% to 14%.
- **It holds on a second set of worlds**, which the swing in logs made necessary to check. The watching-only brain that scored 123 on the first set scored 65 on the second.
- **What it says about the cause.** Two things were wrong, and both had to be put right. The brain had only ever been taught in the teacher's spots, and coaching teaches it in its own. And at the usual rate of copying, what a brain is left with when a lesson ends is its answer to the last few seconds; a slow finish leaves it with something that holds for all the spots. That second part is Claude's reading of the result.
- **Still short of the teacher.** Alone these brains still do not turn in about half the ticks where the teacher would, and looking up and down is right only a little more often than wrong.
- The best brain is `brain\state\2026-12-01_rays_teach-60_coach-60_then-slow-coach-120.brain`. It was given four more hours of slow coached lessons to see how far this goes.

**Four more hours of the same did not go further.** While coached it chopped 3,090 logs in the four hours, about 73% of the teacher. Alone afterwards:

| | Logs alone, first set | Second set |
|---|---|---|
| Before the four hours | 337 | 387 |
| After | 220 | 345 |

- So this way of teaching levels off at about 40% to 50% of the teacher. The drop is within the swing between sets of worlds, so it is "no better", not "worse".
- What is left to fix is the same as before: alone, the brain does not turn in about half the ticks where the teacher would, and looking up and down is right about as often as wrong (26% and 31% against 24% and 25%).
- The brain is `brain\state\2026-12-01_rays_teach-60_coach-60_then-slow-coach-120_and-240-more.brain`. The one before it is still the best.

### Where a tick's time goes

Peter asked why a run uses one core. Measured with `--timing`, three minutes of lessons and two of play:

| | Stepping the neurons | The connections' notes | Copying | Upkeep | The practice world |
|---|---|---|---|---|---|
| Brain C, a lesson | 40% | 22% | 24% | 7% | 5% |
| Brain C, playing | 70% | 15% | 0% | 0% | 7% |
| Brain F, a lesson | 26% | 24% | 37% | 11% | 2% |
| Brain F, playing | 72% | 17% | 0% | 1% | 5% |

- **Stepping the neurons is a chain**: each millisecond needs the one before. That part is hard to split.
- **The notes and copying are not a chain.** They go over every connection once a tick, and each connection can be done apart from the others. In a lesson they are 46% to 61% of the time. That is the part more cores, or the GPU, could take. Claude had told Peter that splitting would gain little, before measuring. For lessons that was wrong.

### Multithreading for lessons

Peter said to build it. The two passes over every connection, the notes and the copying, are now cut into 16 runs that are shared among cores. `engine practice --threads N` sets how many; the default is up to 8. Evolution Rounds do not use it, since they already run one copy on each core.

The 16 runs are the same however many cores do them, so the brain comes out the same to the last bit. A test checks that.

Timed on a three-minute lesson:

| Cores | Brain C, 248,455 connections | Brain F, 830,755 connections |
|---|---|---|
| 1 | 5.7 s, 32 times real time | 14.7 s, 12 times |
| 2 | 4.9 s | 11.1 s |
| 4 | 4.7 s | 9.5 s |
| 8 | 4.8 s, 38 times real time | 9.1 s, 20 times |

- **The gain is 1.2 times for the smaller brain and 1.6 times for the bigger one.** Claude had estimated up to 2.
- **Why it is not more.** Each pass is well under a millisecond of work, so waking the other cores costs a good part of what they save. Stepping the neurons, 34% to 45% of the time now, stays on one core. So does upkeep, up to 18%, and part of copying: working out what was asked of each input for the block codes.
- **It pays more the bigger the brain is**, and more inner neurons is the best lead for a brain that chops.

### cuda-oxide, for the GPU

Peter chose cuda-oxide, NVIDIA's tool for writing GPU code in Rust, over a CUDA kernel called from Rust.

| Step | State |
|---|---|
| What this machine already had | The driver (621), CUDA Toolkit 13.4 with what cuda-oxide asks of it, Visual Studio Community 2026 with the C++ tools, the Windows SDK |
| cuda-oxide's source | Cloned from github.com/NVIDIA/cuda-rust to `D:\Projects\cuda-rust`, 43 MB, Apache-2.0 |
| vcpkg | Cloned from github.com/microsoft/vcpkg to `C:\vcpkg`, and its own program fetched, with its usage reports switched off |
| libffi, built with vcpkg | Started |
| Rust 1.99.1 | The compiler is in, beside 1.100.1. Its extra parts were still downloading |
| Visual Studio's Clang tools | Peter's to install, as it needs administrator rights. The first command Claude gave him failed: the installer refuses `--passive` unless it is started as administrator (exit code 5007). A second command that asks for administrator rights first was given |

Read in its source: cuda-oxide has add and multiply operations that are never merged into one step, which is what the GPU needs to give the same numbers as the CPU.

**It works on this machine.** Later the same evening:

| Step | Result |
|---|---|
| Rust 1.99.1 with rust-src, rustc-dev, llvm-tools, rust-analyzer, clippy, rustfmt | Installed beside 1.100.1 |
| Visual Studio's Clang tools | Installed by Peter with the second command: Clang 22.1.3 |
| The 193 Rust libraries cuda-oxide depends on | Fetched from crates.io, 128 MB |
| `cargo install --locked --path crates/cargo-oxide` | Built in 46 s: cargo-oxide 0.4.0 |
| `cargo oxide doctor` | "Environment looks good": the RTX 4070 (compute capability 8.9, driver 621.24), CUDA 13.4, libNVVM, nvJitLink, the toolchain's own llc (LLVM 23.1.1) and Clang's files all found |
| `cargo oxide setup` | Its compiler part built in 1 min 37 s |
| `cargo oxide run vecadd` | NVIDIA's vector-add example ran on the GPU: "SUCCESS: All 1024 elements correct" |

- The commands are run from `D:\Projects\cuda-rust\cuda-oxide`, in Visual Studio's developer shell, with `CUDA_TOOLKIT_PATH` set to the CUDA folder and `LIBCLANG_PATH` to Visual Studio's `VC\Tools\Llvm\x64\bin`.
- libffi, which the Windows instructions ask for, was still building when all of this passed. None of these steps needed it.
- **Nothing of the engine runs on the GPU yet.** This is the tool working, not the brain.
- **Where the brains are.** At first they were saved in a temporary folder. Peter asked why they were being thrown away, and they were not meant to be. All ten are now in `brain\state`, named by what they are, with their lines in `index.tsv` there. `engine index brain\state` prints the family tree.

### Other things tried once

- **Evolution Round, small.** 8 copies of brain C, 1 world, 1 minute, randomness 0.2. The parent chopped 9 logs, the copies averaged 3.8, none beat the parent, and the parent was kept. The mechanism works; this randomness only did harm.
- **Switches on a running brain.** In one run: own activity at 0.02 took brain C from 6 logs a minute to 4, with 8,255 spikes a tick against 3,024. Randomness at 0.1 on top took it to 0, jumping 98% of the time. Splitting, pairing and single growth each added their neurons. In darkness the brain fired 19 spikes a tick and turned in 85% of ticks. After this run, own activity and randomness were scaled to the brain's size, like the other strengths. That scaling has not been tried on a brain yet.

**Decisions.** None of Peter's beyond those above. The choices inside the engine are Claude's: three bands of distance (within reach, near, far), a code of 3 numbers, a partner for every input, shared corrections, and the scale for a fully connected brain.

**Still open.**

- A brain fed the rays chops at about a sixth of the teacher at best: 120 logs against 720, over eight worlds.
- The link has not been run against Minecraft.
- Nothing of the engine is committed: `engine/`, `docs/TEST-PLAN.md`, and the edits to `README.md`, `Lessons.md`, `LOGBOOK.md` and `.gitignore`.
- Peter asked for the GPU to be built too, and asked why one run uses one core. Neither is done. Where a tick's time goes has not been measured.
- The test plan is in `docs/TEST-PLAN.md`. None of it has been run as a plan.

**Still open.** Not committed: `Lessons.md`, `docs/inside-the-brain.pptx`, and the logbook lines written since `309e9d6`.

## 2026-12-04: can a brain be overfitted on Peter's recording?

Peter asked whether a brain can be overfitted on a recording of him so that it redoes everything he did exactly. Until today the new engine could not learn from a recording at all.

`9453362` on `master` holds the engine as it stood before this: "Build the new engine in Rust, fed the raw rays". Nothing below is committed.

### What the two recordings ask of a brain

| Recording | Ticks of Peter's | Keys he held | Ticks he turned left or right | Up or down | Largest turn in a tick |
|---|---|---|---|---|---|
| `2026-11-23_21-39_one-tree_clean` | 467 (23 s) | Forward 18%, Attack 78% | 12%, half of them under 0.45° | 14%, half under 1.05° | 15.3° |
| `2026-11-23_22-39_many-trees_5-minutes` | 6,225 (5 min 11 s) | Forward 15%, Attack 83%, Jump 1.4%, Left 1.5%, Right 0.7%, Back 0.1% | 27%, half under 0.6° | 26%, half under 0.6° | 45.9° |

- **His turns come in steps of 0.15°**, which is probably one count of his mouse.
- **The brain has no control for Back, Left or Right.** It has seven: Forward, Jump, Attack and the four turns. In the five-minute recording he used one of those three keys in 141 ticks, 2.3%.
- **Some ticks cannot be told from the view.** Where two ticks have exactly the same view and he did different things, nothing that answers from the view alone can get both right. One-tree: 1 tick for keys, 5 for keys and turns (1.1%). Five minutes: 40 for keys, 204 for keys and turns (3.3%). In the one-tree recording 278 of the 467 ticks have the same view as the tick before, because he stands still while he chops.

### What was built

- **`replay PASSES`**, a step in a practice script. The recording given with `--recording FILE` is played to the brain that many times. It is the same lesson as watching live: the controls in one record are the answer to the view in the record before. Every pass starts with the brain at rest. A test checks that a recording of a lesson leaves exactly the brain the lesson left.
- **`redo`**, the check. A copy of the brain with all plasticity off is shown the recording's views in order, and each answer is compared with what Peter did next. `redo 50` also lists the first 50 ticks that differ. A test checks that a brain scores every tick right against a recording of its own playing.
- **What the check can and cannot say.** It always shows the brain Peter's views, whatever the brain answers. In the game the first different answer would change every view after it. So this is "does it answer each of his views as he did", not "would it chop the same tree". The second needs the link to the game.
- **When a tick counts as right.** Every one of the nine keys as he had it, and both turns as close to his as the brain's output layer can get. A turn control counts spikes, so the brain can only turn by a few fixed sizes.
- **Two new settings, `turn_spikes` and `max_turn_degrees`**, which give the turn controls a fineness and a range of their own. They used to share `fully_on_spikes` with the keys and a fixed 10°. The defaults are what the engine did before, 3 and 10, so every earlier brain behaves as it did. With them a brain turns by 0, 1.11°, 4.44° or 10° a tick, and Peter's usual turn is 0.15° to 1°.
- 60 tests pass.

### The one-tree recording: keys yes, turns roughly, exactly no

A new brain each time (6 inner neurons, fully connected), played the recording 300 times.

| Run | Output layer and settings | Every key right | Both turns right | Everything right | Longest stretch all right | Turned the same way as him, left/right and up/down | Mean gap a tick |
|---|---|---|---|---|---|---|---|
| A | As it stood: turns of 0, 1.11°, 4.44°, 10° | 98.9% | 92.1% | 91.2% | 68 ticks | 43%, 64% | 0.05°, 0.17° |
| B | Finer: `turn_spikes=6 turn_power=3 max_turn_degrees=16`, turns of 0, 0.07°, 0.59°, 2°, 4.74°, 9.26°, 16° | 99.4% | 82.7% | 82.2% | 64 ticks | 83%, 82% | 0.05°, 0.12° |
| C | B, with no pruning and no growing | 98.9% | 76.4% | 76.0% | 61 ticks | 88%, 78% | 0.05°, 0.24° |
| D | B, with the last 100 passes at copying 0.1 and then 0.02 | 98.9% | 79.9% | 79.2% | 64 ticks | 88%, 87% | 0.05°, 0.13° |
| E | B, with `tag_fade_ticks=1` | 99.4% | 68.1% | 67.7% | 66 ticks | 88%, 94% | 0.05°, 0.14° |
| F | B, played 1,000 times: 400 at copying 0.5, then 200 each at 0.2 and 0.1, then 100 each at 0.05 and 0.02 | 99.4% | 81.8% | 81.4% | 65 ticks | 93%, 88% | 0.04°, 0.13° |

His own turning averages 0.10° a tick left and right and 0.47° up and down, so that is the gap a brain that never turned would have.

- **The keys are learned almost exactly:** 462 to 464 of 467 ticks. The misses are the three ticks where he starts to walk after standing still, and the last two where he lets go of Attack. The view had not changed in either, so the brain had nothing to go by.
- **The turns are his in shape and not exact.** With the finer output layer the brain turns the same way as he does in 82% to 88% of the ticks where he turns. In his two fast looks down and up it follows him tick by tick: he looked down by 7.95°, 10.05°, 8.70°, 2.55° and the brain by 4.74°, 16.00°, 9.26°, 2.00°. Added up over the 23 seconds, its aim is never more than 3° to the side and 6° up or down from his (run D).
- **Run A's 92% is the coarse output layer flattering itself.** With steps of 0, 1.11° and up, doing nothing is "as close as it can get" to most of his small turns. It turns the same way as him in only 43% and 64% of his turning ticks. The gap in degrees and the share turned the same way are the fair comparison between output layers.
- **What the wrong ticks are** (run D, 97 of them): about half are one stray spike on a turn control, a turn of 0.07° where he was still. Most of the rest are a turn one step too big or too small. Five are the keys above.
- **It never redoes more than a few seconds in a row exactly.** The longest stretch with every tick right was 61 to 70 ticks at the end of each run, about 3.5 seconds, and 95 ticks at best in one check on the way.
- **A thousand passes get no further than three hundred.** Run F stayed between 80% and 87% of ticks right from pass 425 to pass 1,000, at every rate of copying. Its aim, added up, is never more than 2.5° to the side and 6.4° up or down from his.
- **Why it levels off there.** Claude's reading, from the list of wrong ticks and from how copying works, not tested further. A turn control can only make a few sizes of turn, and copying teaches it to match his turn in degrees on average, not to pick the nearest size. Where his turn lies between two sizes the brain is pushed up from the smaller and down from the bigger, for ever. And one spike more or less on a control is a different size of turn.
- **Scores wobble from check to check** at the usual rate of copying, by up to 10 points. The brain is still being changed by the last ticks it saw.

### The five-minute recording: keys mostly, turning hardly

A new brain each time, played the recording 100 times. One was then given 40 more passes at a low rate of copying.

| Run | Output layer and settings | Every key right | Everything right | Longest stretch all right | Turned the same way as him, left/right and up/down | Mean gap a tick | His turns added up, and the brain's |
|---|---|---|---|---|---|---|---|
| A | As it stood: turns of 0, 1.11°, 4.44°, 10° | 94.0% | 63.8% | 72 ticks | 40%, 46% | 0.40°, 0.44° | -245° and -517°; -44° and -632° |
| B | Finer and wider: `turn_spikes=8 turn_power=3 max_turn_degrees=30`, turns of 0, 0.06°, 0.47°, 1.58°, 3.75°, 7.32°, 12.66°, 20.1°, 30° | 94.3% | 24.1% | 63 ticks | 60%, 50% | 0.45°, 0.46° | -245° and -1,501°; -44° and -152° |
| B2 | B, then 20 passes at copying 0.1 and 20 at 0.02 | 94.7% | 33.7% | 80 ticks | 60%, 60% | 0.27°, 0.34° | -245° and -385°; -44° and -227° |
| C | B, with no pruning and no growing | 92.5% | 30.0% | 80 ticks | 56%, 55% | 0.44°, 0.65° | -245° and -760°; -44° and 1,532° |

His own turning averages 0.46° a tick left and right and 0.47° up and down, which is the gap a brain that never turned would have.

- **Keys: 94% to 95% of ticks.** Of the 327 ticks with a wrong key in run B2, 141 at most are ticks where he held Back, Left or Right, which the brain has no control for. Forward is the same as his in 98.5% of ticks, Attack in 98.0%, Jump in 99.8% (77 of his 86 jumps).
- **Turning is hardly learned.** After 100 passes at the usual rate the brain's turns are no nearer his than not turning at all (run B: 0.45° and 0.46° against 0.46° and 0.47°), and added up they are far off: it turned 1,501° to the left where he turned 245°.
- **A slow finish helps, and not enough.** Forty passes at a low rate brought the gap down to 0.27° and 0.34°. The brain still turns the same way as him in only 60% of the ticks where he turns, and its aim, added up, wanders up to 149° to the side and 185° up or down from his.
- **Keeping every connection does not help.** Run C, with pruning off, did no better than B on keys or turns. Runs A and B had been pruned from 186,993 connections to 85,552 and 67,449.
- **Run A's 64% is the coarse output layer again**: doing nothing counts as right for most of his small turns.
- **The longest stretch redone exactly is 4 seconds.**
- **Why turning is not learned here when it was on one tree** is not known. Claude's guess, not tested: his turn depends on what he means to do next, which is not in the view, and many of his views differ only by a turn too small to change how often any input fires, so the brain cannot tell them apart and learns their average.

### What this says

- **No brain here redoes a recording of Peter exactly.** The nearest is the one-tree recording: every key right in 99.4% of ticks, turns close to his, 81% to 84% of ticks right in everything, and never more than about 5 seconds in a row.
- **Keys can be overfitted, turning cannot yet.** That is the same weak spot as with the teacher, where brains playing alone did not turn in half the ticks the teacher would.
- **Three things stand between this and "exactly"**, each a decision for Peter:
  1. The brain has no control for Back, Left, Right, Sneak, Sprint or Use.
  2. A turn control can make only a few sizes of turn, and his turns come in steps of 0.15°. No setting of the present output layer can say his turns exactly.
  3. The check is on his views. Whether the brain would redo the recording in the game can only be seen in the game, and the link has not been run against Minecraft.

**Brains.** All ten are in `brain\state`, named `2026-12-04_rays_replay-one-tree_...` and `2026-12-04_rays_replay-five-minutes_...` by passes and settings, with their lines in `index.tsv`. The nearest to his recording are `2026-12-04_rays_replay-one-tree_1000-passes_finer-turns_rate-in-stages.brain` and `2026-12-04_rays_replay-five-minutes_140-passes_finer-turns_slow-finish.brain`.

**Speed.** A pass over a recording of the real game runs 14 to 27 times faster than real time with four cores, at 4,600 to 7,800 spikes a tick. The practice world gives about 3,000.

**Decisions.** None of Peter's yet. Claude's, to be able to run the test: the two turn settings, and counting a turn as right when it is as close as the output layer can get.

**Still open.** Not committed: `engine/src/replay.rs`, the edits to `brain.rs`, `controls.rs`, `main.rs`, `session.rs` and `settings.rs`, and the edits to `README.md`, `Lessons.md`, `docs/TEST-PLAN.md` and this logbook.

## 2026-12-07: getting ready for the new engine's first run in the game

Peter asked to test an overfitted brain in Minecraft: restore the test world, then launch the game and run the brain.

- **The test world is restored.** `worlds\Brain` was put over `%APPDATA%\.minecraft\saves\Brain` with the game closed, and the save is now the same as the master, file for file (38 files). The save as it was left on 2026-11-25, after live test 8, was copied aside first, into Claude's temporary folder.
- **Both of Peter's recordings start on the start block of this world**: 4.50, 112.00, 3.50, yaw -3.75, pitch -0.15. So a brain overfitted on one of them is shown, at first, the views it learned from.
- **The recorder is ready.** `build\minecraft-recorder.jar` is from 2026-11-23 21:36 and no source file is newer. The 26.3 installation in the launcher still has it in its JVM arguments. Port 25598 and the greeting match the engine's.
- **A fault found by reading the recorder, before any run: the brain would turn three to five times too far in the game.** The new engine sends what its output layer carries every 10 ms, about five messages a game tick, and each says how far to turn in a tick. The recorder's `Pilot` turns the view once for every message it sees, which is once a frame at most. The first engine sent one message a tick, so this never showed. The engine's own link test uses a stand-in for the game that does not turn anything, so it could not show it either. Keys are not affected: a key is just held or let go.
- **Not fixed yet.** Peter's rule is to report and ask first. Claude's suggestion: the recorder turns the view once a game tick, by what the latest message says, and goes on setting the keys as messages arrive. Sending one message a tick from the engine instead would need no new recorder, and would make the brain answer every view one tick late, which is not how it learned.
- **Peter said to fix it.** `Pilot.java` now sets the keys as each answer arrives, as before, and turns the view once a game tick, by the newest answer, and only if a new one has come since the last turn. An engine that sends one answer a tick is treated as it always was. The note on the protocol in `BrainLink.java` says so.
- **The new jar is not built yet.** `recorder\build.cmd` stopped before touching the old jar: three files that Minecraft 26.3 now asks for are not on disk, `lwjgl-freetype-3.4.3-mojang-2.15.0` and its two Windows parts, 2.5 MB in all. The launcher refreshed 26.3's list of files on 2026-11-27 and fetches them the next time 26.3 is started. The game's own jar is unchanged. The build refuses to compile against anything but the full set, and that check was left as it is.
- **The change compiles.** Checked by compiling the recorder's sources into a temporary folder against the 72 files that are on disk. `build\minecraft-recorder.jar` is still the one from 2026-11-23, and a copy of it is kept in Claude's temporary folder.
- **Next.** Peter starts 26.3 once from the launcher and closes it, Claude builds the jar, and then the test can run.
- **The new recorder jar is built**, 2026-12-07 14:14, after Peter started 26.3 once from the launcher and closed it, which fetched the three files. The jar holds the changed `Pilot`. The test world was not opened: the save is still the same as the master, file for file.
- **The new engine and the real recorder have now met, without the game.** The jar was loaded as the agent of a plain Java program, and `engine play` connected to it: the recorder printed "A brain connected", the engine "Connected to the game", and on `quit` both let go. The brain ran 4.9 seconds of its own time in 4.9 seconds, 98 ticks of darkness. No world was open, so no record and no answer went either way. Turning is still untested: it needs the game.

### Live test 9: the overfitted one-tree brain in the game

Peter ran it. The engine was started first and waited, then he opened the restored `Brain` world and let go of the keyboard and mouse. The brain was `2026-12-04_rays_replay-one-tree_1000-passes_finer-turns_rate-in-stages.brain`, with `plasticity=0`, so nothing in it changed. Recording: `2026-12-07_14-49_live-test-9_one-tree-replay-brain_new-engine.mcrec`.

The first command Claude gave him failed: it joined two commands with `;`, which a Command Prompt window does not understand. Given as two lines it ran.

**The link works.** This is the first time the new engine has run against Minecraft.

- 2,329 records in 116.5 seconds. The brain had the controls in 2,274 of them.
- **The turning fault is gone.** Every turn the brain made in the game is one of the sizes its output layer can make, or two of them against each other: 0.07°, 0.59°, 2°, 4.74°, 9.26°, 0.52°, 1.41°, 1.93°. None is a multiple. Before the fix each would have been applied three to five times.
- **In the game the brain does what it does offline.** The recording was relabelled so that the brain's own ticks count as a player's, and the same brain was checked against it with `redo`. Keys the same in 99.2% of 2,191 ticks. Turns the same way in 82% of the ticks with a turn left or right and 58% up or down, and added up the two agree to within 4° and 12°. The turns differ by a spike here and there, because in the game a stretch of brain time is not exactly 50 ms.
- 42 game ticks have no record, in 21 places, most while the world was loading.

**What the brain did.**

| Time | What happened |
|---|---|
| 0 to 8.9 s | It had the controls and did nothing. It stood on the start block with the view as the world gave it. |
| 8.9 s | Peter moved the mouse 4.5° to the right. |
| 9.5 to 15 s | The brain walked to the acacia tree by itself, turning right about 8° on the way, and stopped at 1.75, 21.45. Peter's recording ends at 1.97, 21.38, a quarter of a block away. It began to attack when the log came into reach, at 4.25 blocks. |
| 17.4 s | The first log broke. |
| 17.4 to 46.5 s | It went on attacking the air where the log had been, with the view level, for 29 seconds. |
| 46.5 s | Peter moved the mouse 12° down, onto the next log. |
| 47.8 to 55 s | The brain attacked it, looked further down by itself, from 17° to 39°, and broke two more logs, at 51.0 s and 54.9 s. |
| 55 s to the end | No more logs. It attacked the ground and the air, turned 30° to the right over ten seconds, took a few short steps, and stood attacking the air for the last 27 seconds. |

- **3 logs in 116 seconds, with two touches from Peter.** He chopped 5 in 23 seconds.
- **It does not redo the recording in the game.** Where it got going it did what he did: the same walk to the same spot, attacking as the log comes into reach, looking down at the lower logs.
- **Both stops are places where Peter did something new while the view had not changed.** He started to walk from a view that had stood still for 12 ticks. After the first log broke he went on attacking the air for six ticks with the view unchanged, and then looked down by 8°, 10°, 9° and 3°. In the recording each of those is one tick against several with the very same view where the right answer was to carry on, and the brain learned to carry on. Each stop ended the moment Peter changed the view a little.
- **Why the check did not show this.** The check feeds the brain Peter's views whatever it answers, so there the view starts to move because he moved, and the brain only has to follow. In the game nothing moves until the brain does. These are the ticks counted on 2026-12-04 as ones the view alone cannot settle: 5 of 467 in this recording. Offline they cost 1% of the ticks. In the game each one is a standstill.
- **A first reading of Claude's was wrong and is not kept:** that he looked down before the log broke, going by the cracks on it. His recording shows he looked down 0.3 seconds after it broke.

**After the run.** The `Brain` save now holds the world as the brain left it. It has to be restored again before the next run. The game and the engine are closed.

**Still open.** Not committed: everything under "Still open" for 2026-12-04, and the edits to `recorder/src/recorder/Pilot.java` and `BrainLink.java`.

## 2026-12-07: recording a world by its name, without the engine

Peter wants to start a new world and have everything he does in it recorded, without starting the engine in a command window each time. He asked whether a world with a certain name could start the recording. Until now only the engine wrote recordings, and the recorder in the game did nothing until an engine connected.

**Decided by Peter.** Build it into the recorder, and record any singleplayer world whose name starts with `Rec`. `Brain` was not used as the word, so that test runs are not recorded twice.

**What was built**, in `recorder/src/recorder`:

- **`Tape.java`, new.** It writes a header and then every record to a file, exactly the bytes a connected brain is sent. One file each time the world is opened, in `brain\recordings`, named by date, time and the world's name, for example `2026-12-07_16-05_Rec-survival.mcrec`. The disk has a thread of its own, so the game never waits for it. If the disk falls a minute behind, records are left out and counted, not piled up in memory. The file is finished when the world is closed, and also if the game is quit from inside a world.
- **`Recorder.java`.** A record is now made when a brain is connected or the open world is one to record, and goes to whichever of the two is there. When recording starts, one line in the chat says so, with the file's name. A world's name is read from the singleplayer world behind it, so a world on a server is never recorded this way. Moving between dimensions of one world keeps the same file and writes a new header.
- **`Agent.java`.** Works out where recordings go from where the jar is: the jar is in the project's `build` folder, and recordings go to `brain\recordings` beside it.
- **What a recording holds is unchanged:** the ray view, the nine game keys, the mouse turns, the hotbar slot, health and food. It does not hold what is done in the inventory or a crafting screen, typed text, or which item is held. Peter was told.
- **Size.** 4,676 bytes a tick, about 337 MB an hour of play. Drive D had 454 GB free.

**Checked.**

- The recorder compiles against all of Minecraft 26.3's files.
- `Tape` was run in a plain Java program and fed a real recording, `one-tree_clean`, header and 477 records. The file it wrote is the same as that recording, byte for byte. Opening again in the same minute starts a second file ending in `_2`. Names that start with `Rec`, `rec` or `REC` are recorded, and `Brain`, `My Rec` and an empty name are not.
- **Not checked yet:** anything inside the game. That the chat line shows, that the file starts when a world named `Rec...` is opened and is finished when it is closed, can only be seen there.
- **The jar is built**, 2026-12-07 15:07, once Peter had closed the game, which was open and held the old jar. It holds `Tape`. Loaded as the agent of a plain Java program it printed where recordings go, `D:\Projects\minecraft-mcp\brain\recordings`, the engine connected to it and let go as before, and with no world open it made no file.
- **Next.** Peter starts 26.3, makes a world whose name starts with `Rec`, and plays. That run is the first test inside the game.

## 2026-12-16: the first world recorded by its name, and why it lagged

**Recording by name works in the game.** Peter opened a new world, `RecMain`. The chat line showed, and the file `2026-12-16_12-21_RecMain.mcrec` was finished when the world was closed: 804 records over 51 seconds, 793 of them his. The engine reads it.

**Peter said it lagged a lot, and asked whether the recording is too heavy and could be a background task.** Nothing was changed. What was measured:

| | |
|---|---|
| Reading the view, on the thread that draws the game | 6.65 ms a tick on average over the first 200 records. In the sessions still in the game's logs it was between 1.6 and 12.1 ms |
| Writing the file | Already on a thread of its own |
| Game ticks with no record, because the game froze for longer than a tick | 220 of 1,024, in 90 freezes of about 100 to 500 ms. 98 of them in the first 10 seconds, 16 in the fifth 10 seconds |
| The same in live test 9, an old world, with 10.76 ms a tick | 43 of 2,372, all in the first 15 seconds |

- **The long freezes are mostly the game building a new world**, at a render distance of 16. They fade as it finishes, and an old world with a heavier recorder has none after the start. Over the first 200 records the recorder took 1.3 seconds, and the freezes lost about 6.5, so it can be a fifth of them at most. There is no run of a new world without the recorder to compare with.
- **The recorder does add a steady stutter.** Casting the 576 rays holds up one frame in every tick, 20 times a second, by 6.65 ms. A frame at 60 a second has 16.7 ms.
- A Flutter build of Peter's, with Gradle, started at 12:21:46, during the recording. How much it took from the game is not known.
- **It can be moved to the background.** Read in the game's own code: blocks and chunks can be read from another thread. The one thing that can't is a block's extra data, which only an open shulker box or a moving piston needs for its shape.
- **Suggested, not built:** each tick the game's thread notes only where the player is, where they look, the keys and where the mobs are, and a thread of the recorder's own casts the rays and writes the record.

### The rays are cast in the background

Peter said to move it. In `recorder/src/recorder`:

- **`RayThread.java`, new.** One thread and one queue for the heavy work. Everything goes through it in the order it happened, so a header comes before its records and a file is finished only after its last record. At most 10 records wait, half a second. Past that a tick is left out and counted, because the rays see the blocks as they are when they are cast.
- **`RayView.java`.** Split in two. `look` runs on the game's thread and notes the eye, the view and the boxes of the mobs. `write` casts the rays and runs on the new thread. The ray code itself is the same.
- **`Recorder.java`.** Reads the body and the controls on the game's thread as before, and hands the rest over. The game's log now says what a tick costs on the game's thread and in the background, on average and at most, after 200 records and again for the whole file when the world is closed.
- **`Tape.java`.** One object for each file, so a late record of one world can't end up in the next world's file. **`BrainLink.java`** sends a message only to the connection it was made for, for the same reason.
- **For a brain that plays**, a record now reaches the engine after the rays are done, as before, but the game no longer waits for it.

**Checked in a plain Java program**, with Minecraft 26.3's own blocks and chunk storage and a made-up world:

- The old and the new ray code gave the same 4,608 bytes in all 3,000 views, 749 of them with a mob in view and 702 with the eye under water.
- 1,000 records and two headers went through the thread and into a file in order, byte for byte.
- With the thread stuck on purpose, 10 records waited and the rest were left out. After a record that failed on purpose, it carried on.
- 26,079 views were cast while 49,558,000 blocks were changed under them from another thread. None failed.
- Casting one view took 1.2 to 2.0 ms there, and handing it over 0.01 to 0.04 ms. The cost inside the game is not measured yet.

### The second recording of RecMain, still with the old recorder

Peter opened `RecMain` again at 12:49 and said it was much better, and still a bit laggy. Recording: `2026-12-16_12-49_RecMain.mcrec`, 1,129 records over 63 seconds, 1,070 of them his.

- **It was not the new recorder.** The game had been opened again at 12:43:12, before the new jar was in place, and the log has the old recorder's line, 6.00 ms a tick. What made it better was the world: this time most of it was already built.
- **Two faults of Claude's in installing the jar.** The first build waited for the game to close, and the game was open again before it could swap the jar. A watcher was then started to swap it the moment the file was free. It passed an empty name to Windows on every try and could never have worked. Claude took its first refusal for the game holding the file. It was found on reading its output, and the corrected one was tested on dummy files first, one locked and one free.

| Seconds after opening | Ticks lost, first recording | Second recording |
|---|---|---|
| 0 to 10 | 98 | 63 |
| 10 to 20 | 43 | 8 |
| 20 to 30 | 41 | 32 |
| 30 to 40 | 21 | 14 |
| 40 to 50 | 16 | 13 |
| 50 on | 1 in 3 s | none in 13 s |

- **What is left is the world loading.** After 50 seconds no tick was lost, though he was running 6 blocks a second into new ground.
- **Memory is not the cause.** The game used 1.6 GB of its 4, and its memory cleaning had paused it for about a thousandth of a second in all.
- **The render distance is 16 chunks, and the recorder's rays end at 48 blocks, which is 3 chunks.** Lowering it changes nothing in a recording. 16 means 1,089 chunks to load, 10 means 441.
- **The new jar is in place**, swapped in on 2026-12-16 when Peter closed the game. It is the same file that was tested. Its cost inside the game is still to be read from the next session's log.

### The third recording of RecMain: the new recorder, measured in the game

Recording: `2026-12-16_12-55_RecMain.mcrec`, 2,280 records over 2 minutes, 2,270 of them his. Peter said it is better.

| | Old recorder, 12:49 | New recorder, 12:55 |
|---|---|---|
| Time taken from the game, a tick | 6.00 ms over the first 200 records | 0.34 ms over the first 200, 0.08 ms over all 2,280 |
| In the background | | 4.50 ms a tick, 142.7 at most, while the world loaded |
| Ticks lost in the first 10 s | 63 | 46 |
| Ticks lost from 10 to 50 s | 67 | 39 |
| Ticks lost after 50 s | 0 in 13 s | 1 in 68 s |

- **The stutter from the recorder is gone**: 0.08 ms of a tick's 50. No tick was left out because the rays were behind.
- **What is left is the world loading in the first 40 seconds.** The render distance was still 16.
- **Peter asked whether it had made a new world. It had not.** It makes a new recording each time the world is opened. The three recordings are one world: each starts exactly where the one before ended.

**The RecMain recordings are gone.** Peter asked for them to be deleted on 2026-12-16: he is making the world again and will play in it, to train a brain on. `2026-12-16_12-21_RecMain.mcrec`, `12-49` and `12-55` were moved to the Recycle Bin. A fourth, `2026-12-16_13-01_RecMain.mcrec`, 316 records of the same old world, was moved there too when he said to delete all of them. No recording of the old world is left in `brain\recordings`.

## 2026-12-16: every control a player has

Peter asked why the brain was missing controls. The answer: a leftover from the first brain, which had only what chopping trees takes. He said to add everything. He held off playing until the new recorder was in.

**The 26 controls.** Forward, Back, Left, Right, Jump, Sneak, Sprint, Attack, Use (held); Drop, Inventory, Swap hands, Pick block (pressed once); Turn left, Turn right, Look up, Look down (the mouse); Slot 1 to 9. The first seven keep their old places in the list.

**In the recorder.**

- **`Taps.java`, new.** Looks on every frame for presses too short for a look once a tick to see. Opening the inventory and closing any menu count as the Inventory key, told by what happened and not by looking for the key.
- **`Menus.java`, new.** The menus made of item slots. Writes every slot's item, count, wear and place, the pointer, and what is on it. Moves the pointer and clicks for a brain, without moving Peter's own cursor.
- **Nothing typed is recorded.** In an anvil, the creative menu, or with the recipe book open, only the mouse is looked at. On any screen that isn't a menu of slots, nothing is, and the brain lets go.
- **`Pilot.java`** presses all of them. A fault found on the way: the brain could hold Attack but never click it. The game mines by the hold and hits a mob by the click, so no brain so far could have hit a mob.
- **The recording format has a second version**, `MCBRHDR2`: 5,460 bytes a tick where it was 4,676, about 393 MB an hour, and the names of 1,658 items in the header. The engine reads both versions, so every earlier recording still works.

**In the engine.**

- **The hotbar slot in hand counts as held the whole time**, not only at the moment it is chosen. It is something a brain can learn from every tick and not from one in a thousand. The slots are left out of the overall match, since one of them is always right.
- **Brain files list their controls.** A file from before opens with the other 19 added, silent and unconnected.
- **Ticks in a menu are not learned from**, nor the tick that closes it, because the brain is shown the rays and nothing of the menu.
- **The practice world** has no hotbar and only knows Forward, Jump, Attack and the turns. The rest do nothing there.

**Checked.**

- 64 tests pass. One makes a seven-control file and checks that the brain that comes out fires exactly as the one that went in.
- **Three saved brains, 4 worlds of 3 minutes each, on the old engine and the new:** 135, 148 and 62 logs on both, with the same spikes. Against his two recordings they score the same, with one tick fewer compared: the one in which a screen closed.
- **The recorder's own writers and the engine's reader agree**, tried with Minecraft's registries in a plain Java program: keys, slots and menu ticks came out as they went in. What is in a slot could not be tried there, because the game makes no items without a world.
- The jar was installed at 13:24 with the game closed. It loads, and the new engine connects to it.
- **Not checked:** pressing any of the new controls in the game.

### The brain sees its hands, its hotbar and menus

Peter said yes to letting it see them. Nothing changed in the recorder: it already recorded all of it.

- **New inputs, 2,169 of them, after the old 6,923.** Nine hotbar slots, the hand and the other hand, each an item's code (3 numbers), how many and how worn; which slot is held; a menu open; what is on the pointer; and a grid of 21 by 25 menu slots around the pointer, each a code and how many. A count is given as its cube root, so that one item is already a quarter and not a 64th.
- **An empty slot is an item type of its own**, since a place to put something is worth seeing.
- **Item types get learned codes**, random at first, when they are first seen.
- **With a menu open the rays and the crosshair are dark.** Claude's choice.
- **Ticks in a menu are now learned from**, and so are opening and closing it. Other screens are still left out, and so are menus in recordings from before they were recorded.
- **A brain is now 18,216 neurons** (9,092 inputs, a partner for each, 6 inner, 26 controls), and a fully connected new one has 591,166 connections where it had 186,993. A lesson runs at 8 times real time on 8 cores with another run going, against about 23 before.
- **Brain files are at version 3.** Both earlier versions still open. The old neurons keep their order, so a brain from before comes out firing exactly as it did.

**Checked.** 68 tests pass.

- The three saved brains chopped 135, 148 and 62 logs again, as on the old engine, with the same spikes. The one-tree replay brain scores the same.
- **A menu can be learned.** An inventory of 36 slots with an axe in one, sticks in about a fifth, and the pointer anywhere. The player brings the pointer to the axe and clicks. After 6,000 ticks of chance layouts, with the last 2,000 at a lower rate, the brain was examined on 1,000 new ones with nothing changing in it. Toward the axe 666 of 874 times (76%), away 67 (8%). Clicked when on it 279 of 359 (78%), and beside it 2 of 641. This is now one of the tests.
- **A new brain still learns a recording:** one-tree, 20 passes, every key right in 97.4% of ticks.
- **The other 19 controls cost a lesson nothing.** Two new brains, with 7 and with 26 controls, taught by the teacher for 30 minutes: matches of 74% and 75%.

`brain\state\2026-12-16_rays-and-items_26-controls_new.brain` is a new brain with all of it, for training on Peter's next recording.

**Not checked:** anything of this in the game, and real crafting.

### A fresh brain learns the new keys

A new brain with 26 controls, made before it could see items, was played the five-minute recording 40 times: 20 at copying 0.5 and 20 at 0.1, with the finer turns.

| Key | Ticks Peter held it | The brain held it | Both |
|---|---|---|---|
| Left | 95 | 58 | 48 |
| Right | 42 | 36 | 27 |
| Back | 4 | 2 | 2 |

- **It learns the keys it did not have.** On this recording no earlier brain could get these 141 ticks right.
- **Every key right in 92.7% of ticks**, after 40 passes. The seven-control brains reached 94% to 95% after 100 to 140.
- **Turning is no better:** 0.49 and 0.45 degrees from his a tick, where not turning at all is 0.46 and 0.47.
- **Growing more than doubled it for nothing to show.** With growing on it went from 6 to 64 inner neurons, the limit, and to 1,107,178 connections, and ran at 6 to 7 times real time. For training on his next recording growing is better switched off (`grow_single=0`), as inner neurons have not helped any brain yet.

## 2026-12-18: Peter's first long recording, and a fault in it

**Peter asked on the way whether a pause shows in a recording.** It does not. The recorder makes a record when the player's tick count moves, and the game stops ticking the world and the player while it is paused. Read in the game's code. If the world is open to LAN the game does not pause, and those ticks are recorded and not learned from.

**The recording.** `2026-12-18_15-31_RecMain.mcrec`, made in a new world (the save folder is `RecMain (1)`, beside the old `RecMain`). The file is exactly one header and 30,338 whole records, and the engine reads all of it: 29,847 ticks are his and follow on.

| | |
|---|---|
| Length | 30,338 ticks, 25.3 minutes of play, between 15:31 and 16:08. The rest was paused |
| Whose | 30,124 his, 214 nobody's (seven stretches at screens that aren't menus) |
| Ticks with no record | 660, of which 444 in the first minute, while the new world was built |
| Held keys, share of his ticks | Forward 56%, Attack 26%, Jump 16%, Left 9%, Right 9%, Use 6.5%, Back 1.5%, Sneak 0.9%, Sprint 0.1% |
| Pressed | Inventory 27 times, Swap hands 2. Drop and Pick block never |
| Hotbar | Slot 1 41% of the time, 2 35%, 3 9%, 4 9%, 8 4%. Changed 59 times |
| In hand | Stone pickaxe 9.5 min, stone axe 5.3, sticks 2.4, dirt 2.2, nothing 1.8, wooden pickaxe 1.8, birch log 1.4 |
| Turning | Left or right in 48% of ticks in the world, half of them over 1.35 degrees, 158 over 30. Up or down in 42% |
| Menus | 1,703 ticks (1.4 min) in 21 visits: the inventory or a crafting table 10 times, a furnace 8, three others once each |
| Items | 36 kinds in the inventory or a menu |
| Mined, by time attacking | Stone 85 s, coal ore 76, hay 55, birch log 49, grass 39, iron ore 37 |
| Travelled | 1,147 blocks from the start, between heights 15 and 81. Health never under 17 |

- **The recorder cost the game 0.07 ms a tick**, 76 at most, and 2.74 ms in the background.
- **He sprints half the time he walks**, going by his speed, and held the sprint key in 33 ticks. Sprinting goes on after the key is let go, so the brain is not shown that it is sprinting, and has 7 presses to learn it from.
- **The items are all there and right.** His first crafting can be followed slot by slot: 17 birch logs into the grid, 64 planks out, a crafting table, sticks, a wooden pickaxe, and later a stone one.

**The fault: the mouse buttons in menus.** In its 1,703 menu ticks the left button reads as never pressed, and the right as held in 1,512.

- **Cause.** The game keeps a flag for each mouse button, and the recorder read those. Read in the game's code today: the flags are only kept up to date while no screen is open. With a screen open, a click goes to the screen and the flags stay as they were. So the right button read as held for as long as a furnace or a table opened with it was open, and the left never read as held. Claude took the flags to be the buttons when it wrote the menu part on 2026-12-16, and did not check.
- **It also means** a brain could not have been given the controls in a menu opened with the right button, because the stuck flag looked like Peter's hand on the mouse.
- **Fixed in the recorder.** With a screen open it now asks the game for the button being held, which the game keeps for dragging whatever is open. The jar was rebuilt and installed at 16:11 with the game closed. Not tried in the game.
- **New recordings say so.** A spare byte in a record's menu part is now 1. This recording has 0 there.
- **What can be got back from this recording.** A click changes what is in the slots, and that is recorded. Of the 112 menu ticks in which items changed, about 80 are plainly one click: 32 a stack picked up, 20 put down, 11 a stack moved with shift, 6 one item put down with the right button, 4 swapped, and so on. About 15 are the furnace working or something landing in the inventory. About 15 are a drag over several slots or a double click, where the change says a click ended and not when it began.
- **Peter decided: delete it.** Asked whether to leave its menu ticks out or to work the clicks out from the items, he said to delete the recording. It was moved to the Recycle Bin, and nothing was trained on it. No recording of a `Rec` world is left. The world it was made in, `RecMain (1)`, was not touched.

**One pass over it** with nothing changing in the brain took 102 seconds, 15 times real time.

## 2026-12-18: the whole project saved, before starting over

**Peter asked about making recordings from videos of other people playing.** Looked up, nothing built. What was pressed can be guessed from video: OpenAI's VPT did it for Minecraft and released its model. What was seen cannot be had that way: the brain is fed rays and items, not pixels, and turning a picture into those would be a project of its own. Claude advised training on his own recording first.

**Peter decided, 2026-12-18.** Scrap everything and start over. Before that, save the entire project on a branch and push it to origin. Asked what the public branch should hold, he chose the code and the notes only, and said that everything not uploaded should be backed up on this PC in a folder git ignores.

**What was saved.**

- **`378df3d` on `master`:** everything since 2026-12-01 in one commit, 30 files.
- **The branch `backup-rust-engine-2026-12-18`, pushed to origin.** The code and the notes: `engine/`, `recorder/`, `docs/`, `LOGBOOK.md`, `Lessons.md`, `README.md`. Its README says it is a backup and what it holds. Like the two backups before it, it has no history and no test world, because the world's files and the history that holds them carry a Minecraft account ID.
- **`backup\2026-12-18_rust-engine_not-on-github` on this PC,** 531 MB, ignored by git. The 57 files of `brain\state`, the 12 recordings of `brain\recordings`, the test world `worlds\Brain`, the recorder jar and the engine as built, and Claude's scripts for reading recordings with the outputs of the training runs. The three big folders were compared with their originals file by file, and are the same. A `README.txt` in it says what each part is.
- **Checked before anything was pushed:** none of the code, the notes, the brains or the recordings holds the account ID, the Windows user name, an e-mail address or a token.
- **`master` itself is not pushed**, as before.

**Nothing has been scrapped yet.** The working folder is as it was, with its own copies of the brains and recordings.

**To know before scrapping.** The launcher's 26.3 installation starts the game with `build\minecraft-recorder.jar`. If the `build` folder goes, Minecraft 26.3 will not start until that line is taken out of its JVM arguments, or the jar is back.
