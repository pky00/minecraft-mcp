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

**Still open.** Not committed: `Lessons.md`, `docs/inside-the-brain.pptx`, and the logbook lines written since `309e9d6`.
