# Test plan for the engine

Every scenario in `Lessons.md`, as something that can be run: the command, what to read off it, and what the answer would tell us. Results go in `LOGBOOK.md` as they come in.

Written 2026-11-29. Nothing below has been run unless it says so.

## How a test is read

Every test ends in the same three numbers, so tests can be compared.

| Number | What it is | Where it comes from |
|---|---|---|
| **Logs alone** | Logs the brain chops playing alone, next to what the teacher chops in the same worlds and time | the `play` line |
| **Match** | How closely the brain's controls follow the teacher's during a lesson, overall and for each control | the `teach` line |
| **Spikes a tick** | How busy the brain is. Near 0 is a dead brain. Many thousands is one firing flat out | every line |

Rules for all of them:

- **Eight worlds for any score that decides something.** Use `--worlds 8`. Two worlds have already misled once: they made four hours of lessons look three times better than one hour, and over eight worlds the two were the same.
- **Never the world the lessons were in.** `play` already uses other worlds than `teach`.
- **One thing changed at a time**, against a run with nothing changed.
- **Three brains for any claim**, made with `--seed 1`, `2` and `3`. One brain is an anecdote.
- **Every run saves its brain**, so the brain index shows what led to what. `engine index brain/state` prints the tree.

Commands are run from the project folder. `E` stands for `engine\target\release\engine.exe`.

## Stage 0. Checks that run by themselves

`cargo test` in `engine/` runs 49 checks in about ten seconds. They cover the parts that have a right answer:

| What is checked | Where |
|---|---|
| The teacher chops exactly what the C++ teacher did in eight worlds | `practice.rs` |
| A neuron fires at the milliseconds worked out by hand | `brain.rs` |
| Nothing feeds an input and a control feeds nothing | `brain.rs` |
| Copying strengthens an active pusher, weakens an active holder, leaves a silent one alone | `brain.rs` |
| A split changes nothing the brain does. A pair changes nothing the brain does | `structure.rs` |
| Pruning off removes nothing. A neuron nobody listens to is dropped | `structure.rs` |
| Plasticity off: a lesson leaves the brain unchanged | `session.rs` |
| In darkness nothing changes unless that is switched on | `session.rs` |
| Every save is a new brain whose parent is the one before | `file.rs` |
| An Evolution Round gives the same result on one thread or four | `er.rs` |
| The brain runs on its own clock against a stand-in for the game | `link.rs` |

Run these after every change to the engine. They say the machinery is right. They do not say a brain learns.

## Stage 1. Can a brain fed the rays learn to chop by copying?

**Everything after this stage needs a brain that chops.** Today's best chops 120 logs where the teacher chops 720, over eight worlds. Until this stage gives a brain worth having, the later stages can be run but will say little.

The base run, which every row below changes in one way:

```
E new --out brain\state\base-1.brain --seed 1
E practice --state brain\state\base-1.brain --seed 1 --worlds 8 --knocks 3 --script "teach 60; play 5"
```

| # | Question | What changes | Reading it |
|---|---|---|---|
| 1.1 | Do more lessons help? | `teach 60`, `240`, `960` | If logs alone rise with lesson time, the brain is short of lessons, not broken. If they stay flat, more time is not the answer. Run so far, one brain each, scored over 8 worlds where the teacher chops 720: 60 gave 60 logs, 240 gave 62 and 70. No gain from lesson time alone |
| 1.2 | Do lessons with more aiming in them help? | `--knocks 15`, `3`, `1` | Not a clean comparison yet: 15 gave 1 log after 20 minutes of lessons, 3 gave 10 after 60 |
| 1.3 | Does the size of a block's code matter? | `--code-size 1`, `3`, `6` on `new` | With 1, every block type is one number, and the brain can hardly tell a log from grass |
| 1.4 | Do inner neurons help or get in the way? | `--inner 0`, `6`, `64`, `128`, `256` on `new`, with `--set grow_single=0` | With 0 the brain is inputs wired straight to controls. Run so far, one brain each, an hour of lessons, 8 worlds where the teacher chops 718: 6 gave 53 logs, 64 gave 110, 256 gave 14. So 64 is better than 6, and 256 is worse than both. **Why 256 fails is the next thing to find out** |
| 1.5 | Are the partners needed? | `--no-partners` on `new` | Without them no input can hold a control back |
| 1.6 | Is learning the codes worth it? | `--set code_rate=0` | Codes then stay as random as they started |
| 1.7 | Does a fully connected start beat a sparse one? | `--start sparse` on `new` | A sparse brain has three connections into each neuron and has to sprout the rest |
| 1.8 | Does growing during lessons help? | `--set grow_single=0` | Run so far, one brain each, four hours of lessons, 8 worlds: 120 logs with growing, 62 and 70 without. The one that grew ended with 64 inner neurons. This is the best lead there is |
| 1.9 | Is the sharing of corrections set right? | `--set share_above=1`, `4`, `16` | Lower shares a correction out sooner |
| 1.10 | Does it keep chopping, or stop? | `play 1; play 5; play 20` | Run so far: 6 to 9 logs in the first minute, 10 in ten minutes. It gets stuck |

**What would count as done:** three brains that each chop at least 85% of what the teacher does over eight worlds. That was the bar the first brain was held to.

**What to do if no row gets there:** the brain needs something it does not have, and the candidates are in the last section.

## Stage 2. Always alive

| # | Question | Command | Reading it |
|---|---|---|---|
| 2.1 | Is a brain alive in darkness? | `--script "dark 5"` on a taught brain | Spikes a tick, and what the controls do. Run once, but on a brain that own activity and randomness had already upset: 19 spikes a tick, turning in 85% of ticks. One input is always on, so darkness is not silence |
| 2.2 | What happens when the input is cut suddenly? | `--script "play 2; dark 2"` | Spikes a tick before and after. Does it fall silent, settle, or run away |
| 2.3 | Can a brain keep itself going with no input at all? | Not possible yet | Needs a way to switch the always-on input off, and loops strong enough to carry activity |
| 2.4 | Does it run on its own clock with no game? | `E watch --state B`, with Minecraft closed | It should say it is waiting, and count ticks of darkness |
| 2.5 | Does it run with the game? | Stage 8 | |

## Stage 3. The four sources of plasticity

Each is a rate, where 0 is off. Start every run from the same taught brain, called `T` here, and compare with 3.0.

```
E practice --state T --seed 5 --worlds 8 --script "play 5; <the change>; play 30; set <everything off>; play 5"
```

The last `play 5` has all plasticity off, so it scores what the brain became, not what it was doing while changing.

| # | Source switched on | The change | What Claude expects |
|---|---|---|---|
| 3.0 | Nothing | `set plasticity=0` | The same score three times. This is the yardstick |
| 3.1 | Own activity alone | `set copying=0 own_activity=0.02` | Slowly worse: it strengthens whatever the brain already does |
| 3.2 | Randomness alone | `set copying=0 randomness=0.1` | Slowly worse: slow forgetting |
| 3.3 | Own activity and randomness | both | Worse, by more |
| 3.4 | Pleasure alone | `set copying=0 pleasure=0.05` | Unknown. This is the first one that is told what is good |
| 3.5 | Pleasure and randomness | both | Unknown. Randomness tries things, pleasure keeps the good ones |
| 3.6 | Copying and pleasure, during lessons | `teach 60 pleasure=0.05` | Pleasure does nothing here: it only teaches the brain about what the brain itself did |
| 3.7 | Rates | each of the above at a tenth and at ten times | Where each source starts to do harm |

One run tried so far, before the rates were scaled to the brain's size: own activity at 0.02 took a brain from 6 logs a minute to 4, and randomness at 0.1 on top took it to 0.

**Peter's own sequence**, as one command. It is the test of whether the pieces fit:

```
E practice --state brain\state\base-1.brain --seed 1 --worlds 8 --knocks 3 --script "teach 60; play 5; set copying=0 own_activity=0.02; play 20; play 20 randomness=0.05; play 20 own_activity=0; play 5 randomness=0"
E er --state <what that saved> --copies 1000 --worlds 3 --minutes 5 --set randomness=0.05
```

**Darkness.**

| # | Question | Command |
|---|---|---|
| 3.8 | Plasticity off in darkness | `--script "play 5; dark 30 own_activity=0.02; play 5 own_activity=0"`. The two scores should be the same |
| 3.9 | Plasticity on in darkness | the same with `--set plastic_in_darkness=1`. What a brain does to itself with nothing to look at |

## Stage 4. Growing, dropping, pruning, sprouting

Each is a switch. Lessons are the same in every row: `teach 240` with `--knocks 3`, then `play 5` in 8 worlds.

| # | What is on | Settings |
|---|---|---|
| 4.0 | No growing | `grow_single=0` |
| 4.1 | Single growth only, as the first brain had | the default |
| 4.2 | Splitting only | `grow_single=0 grow_split=1` |
| 4.3 | Pairing only | `grow_single=0 grow_pair=1` |
| 4.4 | Splitting and pairing | `grow_single=0 grow_split=1 grow_pair=1` |
| 4.5 | All three | `grow_split=1 grow_pair=1` |
| 4.6 | Any of the above, with dropping | add `dropping=1` |
| 4.7 | No pruning and no sprouting | `pruning=0 sprouting=0` |
| 4.8 | Growing sooner | `growth_patience_ticks=1200` |

Read off each: logs alone, how many neurons it ended with, how many it grew and dropped, and how strong the grown neurons' outgoing connections are (`E info B --connections 40`). A grown neuron whose outgoing connections are all weak did nothing, which is what happened in the first brain.

Two checks by hand, on a taught brain:

```
E practice --state T --worlds 8 --script "play 5; grow split; play 5"
E practice --state T --worlds 8 --script "play 5; grow pair; play 5"
```

Both pairs of scores should be nearly the same, since neither way of growing changes what the brain does at first.

## Stage 5. The pleasure system

| # | Question | How |
|---|---|---|
| 5.1 | Does it count log breaks rightly in the game? | Feed it the recording of live test 8, where 98 logs were chopped, and compare. Needs a small command that is not written yet |
| 5.2 | Can a brain farm it? | In every 3.4 and 3.5 run, compare pleasure with logs. Pleasure rising while logs do not is farming |
| 5.3 | Which part matters? | Run 3.4 with `pleasure_nearer=0`, then with `pleasure_on_target=0`, then with both |
| 5.4 | Does the slow note's length matter? | `slow_tag_fade_ticks=20`, `60`, `200`. A log takes 30 ticks to break in the practice world and 66 in the game |
| 5.5 | Praise by hand | Not built. Needs two keys in the recorder |

## Stage 6. Evolution Rounds

```
E er --state T --copies 100 --worlds 3 --minutes 5 --rounds 10 --set randomness=0.05
```

| # | Question | What changes |
|---|---|---|
| 6.1 | Does a round ever find a copy better than its parent? | `randomness=0.01`, `0.05`, `0.2`. Run once at 0.2 with 8 copies: none was better |
| 6.2 | How many copies does it take? | `--copies 10`, `100`, `1000` |
| 6.3 | Does it get good at the worlds, or at chopping? | After 10 rounds, score the winner and the first parent in 5 worlds neither has seen. **This is the test that matters.** A round's own score always goes up |
| 6.4 | How many worlds does a copy need? | `--worlds 1`, `3`, `5`, each judged by 6.3 |
| 6.5 | Logs or pleasure as the criterion? | `--criterion pleasure`, judged by logs in 6.3 |
| 6.6 | Rounds with own activity or pleasure on in each copy | add `--set own_activity=0.02` or `--set pleasure=0.05` |
| 6.7 | How long does a round take? | Read the seconds off each round, for 100 and 1,000 copies |

## Stage 7. The brain index

Run Peter's sequence from stage 3, then:

```
E index brain\state
E info <any brain in it>
```

The tree should show the new brain, the taught one under it, each step under that, and the Evolution Round's winner last, each with what it ran on. If any step can't be traced back to the brain made from nothing, that is a failure.

## Stage 8. The real game

Before each run: check the game is closed or the world is not open, copy `worlds\Brain` over the save of the same name, and keep a spare copy of the brain.

| # | Question | How |
|---|---|---|
| 8.1 | Does the link work with Minecraft? | `E watch --state B`, then open the world. It should say a world started and count records. **Never run yet** |
| 8.2 | Is its darkness real? | Close the world while it runs. It should go dark and keep running |
| 8.3 | Does it learn from Peter? | `E watch`, play for 20 minutes, quit. Then `E practice --state <saved> --script "play 5"` |
| 8.4 | Does it play? | `E play --state B`. Logs chopped in five minutes, and whether it was ever stuck |
| 8.5 | Do the switches work while it runs? | Type `randomness=0.05`, `grow split`, `watch`, `play`, `save` while it plays |
| 8.6 | Does a brain taught in the practice world know the game's blocks? | It will not at first. The practice world has 3 block types and the game has 1,286. Their codes start random. Watch how fast the codes of the game's logs move in 8.3 |

8.6 is a real gap, not a formality. A brain taught only in the practice world has learned a code for `oak_log`. An acacia log is a block it has never met.

## Stage 9. Speed

| # | Question | How |
|---|---|---|
| 9.1 | How fast is a lesson? | The `x real time` at the end of every line. Now 24 to 50 |
| 9.2 | Do runs side by side slow each other down? | Time one four-hour lesson alone, then three started together. Each should use a core of its own |
| 9.3 | What would more threads or the GPU buy? | Measure first: how much of a tick is stepping neurons, how much is learning. One brain's run is a chain of steps, so only Evolution Rounds use many cores today |

## What the engine can't do yet

Found while writing this plan. Each blocks a row above.

- Switch the always-on input off (2.3).
- Run the pleasure system over a recording (5.1).
- Praise keys (5.5).
- Merge two neurons that have become twins, the third reason for dropping in `Lessons.md`.

## If stage 1 does not get there

A brain fed the rays has to learn, for every ray and every control, what that ray means. That is tens of thousands of numbers learned from lessons in which the interesting moments are rare. If more lessons alone are not enough, these are the candidates, and each is a decision for Peter because each gives the brain something:

- **Nearby rays share what they learn.** When a connection from one ray changes, its neighbours' connections change a little too. It tells the brain that rays next to each other mean similar things, and nothing about logs.
- **A finer answer about what a block is.** A code of more numbers, or the game's own groups of blocks next to the learned code.
- **Lessons built to teach**, not to chop: a teacher that is put in front of every kind of view on purpose.
- **Lessons from Peter.** The `replay` step plays a recording of him to a brain, and `redo` checks its answers against his tick by tick. `LOGBOOK.md` for 2026-12-04 has the first results.
