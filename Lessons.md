# Lessons

What came out of talking the brain through: how it works today, what Peter wants it to become, and what is known, suspected and undecided about each idea.

This is not a plan. How to build any of it is planned later. Add to it as the understanding grows.

Each line says whose it is: **Peter** for what he asked for or decided, **Claude** for a view or recommendation, **Measured** for something checked against the code or the brain. The brain measured is the one in use, `2026-11-24_taught-by-teacher_well-inside-reach_20-minutes.bin`.

Started 2026-11-26.

## How the first brain worked

These are the facts the ideas started from, all measured on the first brain. That brain was written in C++ and fed 12 hand-made senses. It is kept in the branch `backup-cpp-spiking-brain-2026-11-29`. The engine on `master` is new and is fed the rays.

- **The game owns the clock.** The brain only computes when a record arrives from the game (`live` in `brain/src/main.cpp`). It takes its 50 steps of one millisecond in a burst of well under a millisecond, then is frozen until the next record. With no world loaded it is stopped, not idling.
- **It answers 20 times a second.** One answer of 20 bytes for every record: which keys to hold, and how far to turn. The recorder holds those keys until the next answer. In live test 8 the answer to a record showed up in the very next record on 212 of 218 ticks checked.
- **It already steps 1,000 times a second of game time.** Only the answers go out 20 times a second.
- **Speed is not the limit.** The CPU runs this brain about 190 times faster than real time: 60 minutes of lessons in 19 seconds. The GPU is not needed for a brain this size.
- **Inputs receive from no neuron, and outputs send to none.** This is enforced when connections are made (`can_send` and `make_brain` in `brain/src/brain.cpp`).
- **The input layer holds its values within a tick.** Each reading is held on its sense neuron while the brain takes its 50 steps.
- **The output is not a held value.** The answer is worked out once per record, by counting each control's spikes over those 50 steps.
- **Nothing changes without someone to copy.** Every change the brain makes follows the difference between the player or teacher and the brain: the nudges to strengths, pruning, sprouting and growing. With nobody to copy there is no difference, so nothing changes. That is why the brain came out of every live test identical.
- **With no input it is silent.** All 12 readings at zero for a second: 0 spikes. Nothing in this network fires without a push from a sense.
- **Activity does not keep itself going.** With the input cut after a second of activity: 2 more spikes, then silence.
- **There are no loops in this brain.** Inner neurons may connect to each other, so loops can form. This brain has three such connections (P1 to P3 at 8.0, P4 to H1 at 13.0, H1 to H2 at 7.2) and no loop.
- **One spike alone fires the next neuron only from a strength of about 23.** Below that, several spikes have to arrive together.
- **"No log in view" reading 1, alone, makes it search.** Turn right 2.25 spikes a tick and Look down 0.75.
- **A new brain starts sparse.** Three random connections into each neuron that learns, about 50 in all. The taught brain has 110 learned connections and 12 fixed wires. A neuron may receive at most 12.
- **A connection's note of having been active fades in a tenth of a second.** That note is the tag, which learning reads. A log takes 3.3 seconds to break by hand.
- **The recorder reports health, and no rewards.** It does not report what is in the inventory, or that a block broke.

### The eyes

What the game sends, and how little of it reaches the brain. All measured, on record 2,507 of live test 8 unless said otherwise.

- **The eye has 576 receptors.** Peter's picture of it, and the right one. They are 576 lines from the eye, in 18 rows of 32, each with a fixed direction set by its place in the grid. The fan is fixed to the head and turns with it. Each line is about 4.5 degrees from the next.
- **A line has no thickness, and reports one block.** It reports the first block it touches: which block, how far, which face. Nothing is blended. A block that sits between two lines is not seen.
- **Depth is exact, and it is in the record.** Every line gives its distance in 256ths of a block. No guessing and no second eye is needed, because the game knows where every block is.
- **Almost none of the depth reaches the brain.** Peter noticed there is no depth perception. The brain gets two yes/no answers from distance, "No log in reach" and "Wall ahead". It cannot tell a log 6 blocks away from one 30 away.
- **Far things fall between the lines.** The gap between lines grows by about 0.08 of a block for every block of distance. Looking along a wall 2 blocks to the side, its first 3 blocks get eleven columns of lines, and everything from 17 to 48 blocks ahead gets none. Worked out from the ray formula, not from a recording.
- **Rays stop at 48 blocks.** A number Claude chose. The record could store 255. At 48 blocks one cell is 3.7 blocks wide, so a trunk there is hit about one time in four. A ray that hits nothing is walked the whole way, and 403 of the 576 hit nothing.
- **Leaves hide what is behind them.** Peter noticed this too. A line stops at the first leaf: 80 of the 576 are leaves. How often that hides a log the brain needed is not measured.
- **Mobs and dropped items are in the record.** Each cell has a second slot for the nearest mob or item in front of the block, with its kind and distance. The block slot ignores them, so a mob never hides the block behind it. In live test 8 some cell held one on 706 of 1,703 ticks sampled: dropped items, an armadillo, a chicken. Only the kind is given: "item", not which item.
- **A mob can slip between the lines, but not close up.** A mob 0.6 wide is always hit within 7.7 blocks, a chicken within 5.1, a dropped item within 3.2. Further out it is chance. Worked out from the grid and the game's sizes, not measured.
- **The brain is told nothing about mobs or items.** None of the 12 senses uses them. A log with a mob in front of it is skipped.
- **The grid's size is two constants** in `recorder/src/recorder/RayView.java`. The brain reads the size from the header. At 64 by 36 a record is 18.5 KB against 4.7, and the game casts four times the rays. What that costs the game is not measured.
- **The 576 cells never reach a neuron.** Hand-written code (`look` in `brain/src/senses.cpp`) boils them down to 12 numbers: 4,676 bytes in, 12 numbers out. Six are yes/no and six are graded.
- **Claude's code picks the tree, not the brain.** It drops logs too high to reach, takes the nearest log ray, gathers the rays of that trunk, and hands over the direction of its middle. The brain learns only to turn that way, walk and attack.

## What the new engine has shown

Measured on brains fed the rays, in the practice world, from 2026-11-29 to 2026-12-01. The numbers and tables are in `LOGBOOK.md`.

- **A brain fed raw rays works out by itself which block matters.** Every block type's code starts as three random numbers, and nothing is pointed out as a log. After four hours of lessons the code of `oak_log` was 0.99, 1.00, 0.99, and the codes of grass and leaves had sunk to about 0.15, which is where an input stops firing at all.
- **The three numbers of a code all learned the same thing.** A code of three says no more than a code of one, so far.
- **It learns everything that does not depend on where a ray is, as the first brain did.** Walk while off the ground, turn right when nothing else says otherwise (the search), attack what the crosshair is on and stop walking and turning while doing it, jump when blocked.
- **A brain that has learned to aim still cannot aim when it plays alone.** In the teacher's situations it turns the right way 61% to 68% of the time and the wrong way 7% to 13%. In the situations it gets itself into, the right way 1% to 33%. Copying only teaches the situations the teacher gets into. A brain's own small mistakes take it off that path, and with raw rays a spot a little off the path lights up different inputs altogether. The 12 senses hid this, because "the log is to the right" reads the same wherever the player stands.
- **More lessons do not fix that.** 1, 4 and 16 hours of lessons packed with aiming gave the same match with the teacher on the turns, and alone the 16-hour brain had stopped turning.
- **Inner neurons have learned nothing but a brake.** An inner neuron fires all the time, whatever is in view, so learning treats it as a constant. Every connection from an inner pusher to a control ended at zero. The inner holders are kept as a steady brake on the turns. With 256 inner neurons the brakes add up and the brain almost stops turning. With 64, cutting the inner neurons off changes nothing.
- **Counting logs misleads.** A brain's logs swing widely from world to world. Two worlds made four hours of lessons look three times better than one hour, and over eight worlds they were the same. Even over eight worlds one brain scored 120 on one set and 87 on another. What does not swing is comparing the brain with what the teacher would have done in the very same spot, which is what `engine examine` reports.
- **Own activity and randomness upset a taught brain within a minute**, at rates of 0.02 and 0.1. They have since been scaled to the brain's size, and that has not been tried.
- **Speed.** A brain fed the rays, with 13,859 neurons, runs 24 to 57 times faster than real time on one core. Sharing a lesson's work among 8 cores makes it 1.2 to 1.6 times faster. For one brain of this size the GPU would gain little, because very little happens in any one millisecond.

**Three readings of Claude's did not survive a check.** Each came from a score, and each was written down as a lead before it was tested: "more lessons help", "more inner neurons help", and "each ray is starved of lessons". The lesson for the work: look inside the brain with `engine examine` before believing a score.

**Peter decided, 2026-12-01.** Build lessons in which the brain drives and the teacher corrects it: for every view the teacher says what it would have done in that very spot, and the brain learns from the difference. It changes nothing about what the brain is fed. It is built, as the step `coach` in a practice script.

**Measured, 2026-12-01: coaching works, with a slow finish.**

- **Coached, then finished at a low rate of copying, a brain fed raw rays chops about half of what the teacher does when it plays alone.** Two brains, each on two sets of eight worlds: 47% and 54%, and 36% and 48%. Every brain before them was between 2% and 17%.
- **It takes both.** Coaching at the usual rate throughout gave 2% to 14% alone. A slow finish on a brain that only watched gave 6% to 10%.
- **While it is being coached, the brain plays at 70% to 77% of the teacher**, driving every tick itself. So it can play as long as it is still being corrected.
- **At the usual rate of copying, what a brain is left with when a lesson ends is its answer to the last few seconds.** That is Claude's reading of why the slow finish matters. It is the same thing Peter asked for in want 4, from the other side: a high rate while it learns, a low one when it is only running.
- **Still short of the teacher.** Alone, these brains do not turn in about half the ticks where the teacher would.

**Measured, 2026-12-04: a brain does not yet redo a recording of Peter exactly.** He asked whether one can be overfitted on his recording. The engine can now be played a recording (`replay`) and checked against it tick by tick (`redo`).

- **His keys can be overfitted.** On 23 seconds of him chopping one tree, played 300 to 1,000 times, the brain holds the same keys as he did in 99.4% of ticks. The misses are where he pressed or let go of a key while the view had not changed.
- **His turning cannot, yet.** On the same recording the brain turns the same way as he does in 82% to 93% of the ticks where he turns, close to his in size, and never exactly for more than about 5 seconds in a row. On five minutes of him it gets the keys right in 95% of ticks, and its turns are little nearer to his than not turning.
- **The output layer cannot say his turns.** A turn control counts spikes, so it makes a few sizes of turn. His turns come in steps of 0.15 degrees.
- **Turning is the weak spot again**, as it was with the teacher.

**Claude.** The same holds for learning from Peter. A brain that only watches him will know only the places he goes. `engine play` already works the other way round: the brain drives, and Peter takes over when it goes wrong, and the brain learns from what he does then.

## What Peter wants

### 1. A brain that is always alive

**Peter.** The brain stays independent of its input. As long as it is loaded it computes, at a constant speed of its own, faster than the game's 20 ticks a second, with neurons firing at each other.

- The input layer does not take input; it holds input and passes it on. Before a world is loaded it holds a constant value that stands for darkness. Once the player is in a world, what the player sees fills it.
- The output layer works the same way: it always carries values, and the game reads them.
- Input neurons have no neurons feeding them. Output neurons feed no neurons.

**Measured.** The last point is already true. The real change is who owns the clock: today the game does.

**Peter.** A brain can die, in the sense that no neuron fires, when its loops are too weak to fire the neurons they connect to. In theory a brain can keep itself alive with no input layer connected at all.

**Claude.** Agreed. It takes loops that push hard enough, with holders to keep the activity from running away. Today's brain has neither.

**Peter, corrected Claude here.** A constant input is still input. If darkness is a real reading, the brain is being driven the whole time.

**Measured.** Right. With today's senses the natural darkness is "No log in view" reading 1, and the brain answers it by searching. Claude had assumed darkness meant all zeros, which gives silence.

### 2. Learning from the player on that clock

**Peter.** Input and output still meet the game 20 times a second. Between two of those moments, what the player did in that stretch is the right answer for what the brain was shown during it.

**Measured.** That is the pairing the brain already uses: the controls in a record are the player's answer to the view in the record before. It carries over to a free-running clock unchanged.

### 3. A fully connected start

**Peter.** From now on a brain starts as a clump of neurons fully connected to each other. If it later loses connections and neurons through plasticity, that is fine.

**Measured.** For a brain of today's size that is about 384 connections: every neuron that may send, to every neuron that may receive. The limit of 12 into one neuron would have to go.

**Claude.** Doable. The risk is the starting strengths: too strong and everything fires flat out, too weak and the brain is dead from the first step. The right strength has to be found by trying. The practice world can measure whether such a brain still learns to chop.

### 4. Plasticity

**Peter.** The brain can form new connections and sprout new neurons by itself, without learning from the player.

- High while it learns from the player, so that it converges on how he plays.
- A slow rate whenever it is just loaded and running.
- A switch to turn it off completely while the brain sees darkness.
- A switch to turn it on or off in general, at any time while the brain runs.

**The word.** Peter asked whether it should be elasticity or plasticity. **Claude:** plasticity. Elastic means it springs back to its old shape; plastic means it changes and keeps the change. It is also the word used for real brains.

**The sources.** What a change follows. Each has its own rate, where zero is off. Any mix can be on, and each can be changed while the brain runs.

| Source | Follows | State |
|---|---|---|
| Copying | The player or the teacher | Exists today |
| Own activity | Which neurons fire together | New |
| Randomness | Nothing: small random changes | New |
| Pleasure | The pleasure system outside the brain | New |

What was said about each new one:

- **Own activity.** Connections that keep helping their receiver fire grow, unused ones fade, new ones sprout between neurons active together. The parts for this exist in the brain already. Peter asked whether this is not random. **Claude:** no, it follows a fixed rule, and the same inputs give the same changes. But it is aimless: it strengthens whatever the brain already does, with no idea whether that is good.
- **Randomness.** Peter's idea. **Claude:** by itself it is slow forgetting, since random changes to a taught brain mostly make it worse. It becomes useful with a judge: try a small random change, keep it if things got better. That is how a brain would explore.
- **Own activity plus randomness.** Peter's idea. **Claude:** they fit. Activity says where to change, randomness says which way. Together they are still aimless and still need a judge.
- **The judge.** Either the pleasure system, inside one brain's life, or Evolution Rounds, between brains.

**Peter.** Some parts of the brain could be more plastic than others.

**Claude.** A good idea for a different problem, which is forgetting. Connections that have been strong for a long time would change slowly, and new ones fast. That protects chopping while the rest explores. It does not tell the brain which action earned a reward.

### 5. A pleasure system outside the brain

**Peter.** The reward should be a pleasure system of sorts, perhaps one that sits outside the brain.

**Claude.** Outside is right. A brain cannot work out from nothing what is good; something has to tell it. In animals that part is wired in, not learned.

How Claude would shape it:

- **What it is.** A small piece of ordinary code that watches each record and gives one number a tick, from pain to pleasure. It is not neurons, so what the brain wants can be read and changed.
- **What sets it off, to start.** A log breaking is pleasure. Losing health is pain. Both can be read from what the recorder already sends.
- **A praise key.** One key for "good" and one for "bad" while Peter watches it play, so he can shape it without playing himself.
- **How the brain uses it.** The learning rule stays, with pleasure in the place of "difference from the teacher". Connections that were just active get stronger after pleasure and weaker after pain.

**The memory problem.** Peter raised it: only breaking the block is rewarded, not the aiming and walking that led to it. A log takes 3.3 seconds to break, and a connection's note of having been active fades in a tenth of a second.

**Claude's recommendation**, two things together:

- **Pleasure for progress, not only the break.** A little for a log coming closer, a little for the crosshair landing on it, the most for the break. Only net progress should count, or the brain learns to walk towards a tree and away from it for ever.
- **A slow note on each connection**, lasting seconds, next to the fast one. Then the walking and aiming of the last few seconds are still marked when the reward comes.

**Peter.** Would transformers or LSTMs help, as in LLMs?

**Claude.** No. They are memory inside a network, so they answer "it does not remember earlier ticks", not "which action earned the reward". They are also a different machine: no spikes, no growing or pruning, and trained by a method that needs the whole network to be smooth maths. Taking them means replacing this brain, which is roughly what STEVE-1 in `backup/` is. The spiking way to get memory is loops that keep activity going.

### 6. Evolution Rounds

**Peter.** Run a brain 1,000 times with randomness and choose the best by some criterion, such as the most logs gathered. Call it Evolution Rounds, ER. It is a functionality of its own, separate from plasticity.

**Claude.** Agreed, and the split is cleaner than what Claude had proposed. Plasticity changes a brain while it lives. ER chooses between brains from outside: it takes one brain, makes many copies, lets each live a round with whatever plasticity switches are set, scores them, and keeps the best.

- **ER makes the memory problem disappear.** Nobody has to work out which action earned the log. A brain whose changes made it aim or walk better ends with more logs, and that is all that is counted.
- **ER needs randomness on.** It is the only thing that makes one copy differ from another. So ER needs no mechanism of its own for changing brains.
- **The pleasure system can be the score.** The same definition of good can teach one brain during its life and rank the copies in a round. Logs gathered is one such definition.
- **Only in the practice world.** A thousand copies of Minecraft cannot be run.
- **Speed.** This machine has 14 cores, and a brain plays five minutes in a second or two. Claude's estimate, not yet measured: 1,000 brains in three worlds each in about five minutes a round.

### 7. The brain index

**Peter.** With plasticity on, the brain that is unloaded is not the one that was loaded. Save the unloaded brain too, and make its origin traceable: what each brain started as, what it ran on, and what it was saved as.

**Claude.** Today that record is kept by hand in `LOGBOOK.md`. The program would keep it on every run. Each saved brain would record its parent, what it ran on, which plasticity sources were on at what rates, and its score. ER's family tree is the same record.

### 8. Feed it the rays, not senses made for logs

**Peter, 2026-11-29.** The 12 senses are very specific to cutting logs, and that is not what he wants. He wants to give the brain something general, like the 576 rays, and have it work things out from those.

**Claude.** He is right, and it is the main limit of what was built. The senses were the short way to a super mini brain: 12 ready-made facts are what let 37 neurons learn to chop in an hour of lessons. The price is that Claude's code does the seeing and picks the tree, and the brain learns only what to press.

What it takes:

- **Each ray becomes a few numbers, not one.** A neuron takes "how much", not "which one". Distance is a how-much. "Which block" is not, since block number 437 is not more than block 12, so it has to be split into a yes/no for each kind of block. With six numbers a ray (how near, log, leaves, other block, fluid, mob or item) that is about 3,500 inputs against 12.
- **A much bigger brain.** Those inputs wired straight to the 7 controls are about 24,000 connections against 122 today, before any inner neurons. The limit of 12 connections into one neuron has to go, which the fully connected start already asks for.
- **Slow lessons.** An hour of lessons takes 19 seconds today. Claude expects minutes to hours, and the GPU to be needed. A guess, not measured.
- **The body senses stay.** Looking up or down, on the ground, blocked: they are general, and not about logs.

**Not known.** Whether today's learning rule copes with 3,500 raw inputs. Claude expects the direct part to work: "a log ray on the right means turn right" is a simple link, and there would be one for each ray. Whether the inner neurons learn anything useful on top is unproven, and that is already the weak part of the rule.

**How general.** A yes/no for "log" on each ray still points at logs. The fully general way makes every block type its own thing and lets the brain find out which ones matter. Claude would do that second, as it is harder.

**Peter decided, 2026-11-29.** Every block type, learned: each of the block types the game knows gets a small code that the brain learns for itself. Nothing is pointed out to it as a log.

**Peter decided, 2026-11-29, later the same day.** There are no 12 senses any more. The brain is given the raw data, the rays, and nothing else. He does not want the two compared, and does not want the senses kept as a switch. Claude had kept them in the new engine as a switch for testing, and took them out. Hand-written seeing is left in two places only, both outside the brain: the practice world's teacher, which has to find a log to walk to, and the pleasure system.

**What gets better.** Each control would have a 32 by 18 picture of what it has learned to respond to. "Turn right" should show the right half of the view lit up.

**Claude's recommendation, overruled.** Claude had recommended building it as a second brain next to the first and comparing logs chopped. Peter overruled that: the first brain is gone from `master` and nothing is compared with it.

**Fixes for the eyes**, Claude's, for whenever the rays are fed in:

- Distance as a number. With the rays fed in directly, this comes for free.
- A second answer for each cell: the ray carries on through leaves and also reports what is behind them. That is 576 more rays a tick, and a little more than Peter sees, since he sees only through the gaps.
- A finer grid, and only then a longer reach. Looking further does not pay off with lines this far apart.

### 9. Move the brain program to Rust

**Peter, 2026-11-29.** Wants to explore changing everything that was built to Rust, with cuda-oxide for the GPU.

**Peter decided, 2026-11-29.** The new engine is written in Rust, and Claude installs Rust. It is built on the CPU first. The old C++ engine is kept in a backup branch and removed from master.

**Measured.**

- The brain program is 4,444 lines of C++, 245 of them the GPU part, which is CUDA. The recorder is 1,040 lines of Java.
- Rust is not installed on this machine. The CUDA Toolkit 13.4 and Visual Studio's C++ tools are. The GPU is an RTX 4070 Laptop with 8 GB.

**Claude.**

- **The brain program can move, all of it. The recorder cannot.** The recorder runs inside Minecraft, which is a Java program.
- **What is gained.** One build command in place of the Visual Studio and CUDA script. Easy use of all 14 cores, which Evolution Rounds need. A compiler that catches the memory mistakes C++ lets through.
- **What it costs.** Rewriting code that works and has been tested. The rewrite adds nothing Peter asked for. Most of the work is proving the Rust brain gives the same answers.
- **How it would be proven.** The same brain file and recording in, the same spikes and key presses out. The same seed in the practice world, the same logs chopped. The C++ program stays until Rust matches it.
- **When.** Before building anything else in this file. Otherwise the own clock, plasticity, Evolution Rounds and the brain fed by rays are written in C++ and then written again.

**cuda-oxide.** Looked up in NVIDIA's documentation on 2026-11-29, not tried.

- It is NVIDIA's own tool for writing GPU code as plain Rust functions, so the whole brain program would be one language.
- It supports Windows 11 and asks for CUDA Toolkit 13.0 or newer.
- It is experimental. The first release, 0.1, was in May 2026, and NVIDIA calls it early alpha.
- Its setup is heavier than plain Rust: one exact Rust version (1.99.1), Visual Studio's Clang tools, a library installed through vcpkg, and its own build tool compiled from source. Each is an install that needs Peter's go-ahead.
- **Not known:** whether it can be told not to merge a multiply and an add into one step. Today the GPU and the CPU give exactly the same numbers because the CUDA compiler is told that, and the self-test checks it.

**Claude's recommendation.** Move the brain to Rust on the CPU first, since the CPU already runs today's brain 190 times faster than real time. Add the GPU with cuda-oxide when the brain fed by rays is big enough to need it. If cuda-oxide cannot match the CPU's numbers, keep the 245 lines of CUDA and call them from Rust.

### 10. Three ways to grow new neurons, each with a switch

**Words.** Peter says sprouting for new neurons, but in the code today "sprouting" means a new connection. To keep them apart, the words agreed on 2026-11-29:

| Word | What it does | Today |
|---|---|---|
| Growing | adds neurons | exists, one way only |
| Dropping | removes a neuron | does not exist |
| Sprouting | adds a connection | exists |
| Pruning | removes a connection | exists |

Claude's suggested names for the three ways to grow: splitting, pairing and single growth. This section is about growing. Dropping is section 11.

**Measured: how it is today.**

- **A neuron is a pusher or a holder for life.** A pusher's spike raises the receiver's voltage and a holder's lowers it. Which one a neuron is gets fixed when it is made, and learning never changes it. Learning only changes how strongly each one is listened to.
- **Who is what.** The 12 senses are pushers. Each has a partner, a holder that fires whenever its sense does, so that one sense can push some controls and hold others back. Of the six free inner neurons four are pushers and two are holders: one in five is a holder, rounded up.
- **How it grows.** When learning has not improved for 6,000 lesson ticks, two inner neurons are added. Each is a holder one time in five, by chance. Each starts with three random incoming connections, and weak outgoing ones on trial.
- **New neurons start useless.** In the brain in use the six free inner neurons supply 9 of the 84 connections into the controls, the strongest at 14.1 out of 100. Nearly all the holding is done by the 12 partners.
- **No neuron is ever removed.** Only connections are.

**Peter, 2026-11-29.** Three ways to grow, each a switch that can be turned on or off whenever wanted, alone or together. He wants to train with only the first, only the second, only the third, and with mixes.

1. **Splitting.** A neuron splits into two. Both take the same incoming connections and give the same outgoing ones, with the strength halved so that the two together give the same result as the one did. With time they begin to differ, and make and drop connections of their own.
2. **A pusher and a holder together.** A new pair of the same value, made at the same moment.
3. **One neuron at a time**, a pusher or a holder by chance. This is today's way.

**Claude, on pairs.**

- It is what the partners already are for the senses, extended to every new inner neuron. It fixes the shortage of holders.
- If a pair starts with the same connections at the same strength, the push and the hold cancel exactly, so adding the pair changes nothing at first. Learning then grows one side or the other for each receiver.
- A pair gives exactly what one connection that can be positive or negative would give, at twice the neurons. Keeping the pusher and holder rule, as real brains have it, is Peter's call. Trying pairs keeps it.

**Claude, on splitting.** It is a known way to grow a network without breaking it, and it suits this brain better than what was built, because a split copy starts out already useful. Two details have to be right:

- **Only the outgoing strengths are halved.** Each copy keeps the full incoming strengths and the original's voltage and tiredness, so it fires exactly as the original did. Two spikes of half strength arriving together equal one of full strength.
- **Something has to break the tie.** Two identical neurons with identical inputs get identical nudges from learning and stay twins for ever. The copy needs something of its own, such as a small random nudge. That is the randomness source doing a real job.

**Claude, on how they fit the rest.**

- Splitting fits the fully connected start. With every connection there from the beginning, new connections are not needed: the brain prunes what is weak and splits what is overloaded.
- Only inner neurons can split or be added. Senses and controls are tied to the game. In today's brain the inner neurons do little, so all three ways pay off mainly in the brain fed by rays.

### 11. Dropping neurons

**Peter, 2026-11-29.** The brain should be able to drop neurons too. He asked why it cannot already. Want 3 had said as much: a brain may lose connections and neurons through plasticity.

**Measured.** No neuron is ever removed today. Only connections are pruned. A neuron that loses every outgoing connection stays in the brain, is still worked out every millisecond, and can still sprout new connections.

**Claude, on why it was not built.** A shortcut, not a decision. The brain was small, at most 64 inner neurons, so an idle neuron cost next to nothing. A neuron nobody listens to already does nothing, so it is dropped in effect. And removing one means renumbering every neuron after it and every connection that points at them, which is more code than leaving it. With a brain fed by rays, and with splitting adding neurons, idle neurons would pile up, so now it is needed.

**Claude, on what could make a neuron drop.** Suggestions, none decided:

- **Nobody listens to it.** It has no outgoing connections left.
- **It never speaks.** It has not fired for a long time, however its incoming connections were turned up.
- **It is a twin.** Two neurons that always fire together are merged into one, with their outgoing strengths added. That is splitting run backwards, and it changes nothing the brain does.

Dropping should be a switch like the others, on or off whenever wanted. Only inner neurons can be dropped: senses and controls are tied to the game.

### 12. Every control a player has

**Peter, 2026-12-16.** He asked why the brain was missing controls, and then: "add all missing controls, everything, EVERYTHING".

**Why they were missing.** A leftover. The first brain was made to walk to trees and chop them, and had the seven controls that takes. Claude carried the list into the new engine without asking whether it belonged there, as it had with the 12 senses.

**Built.** 26 controls: the nine keys that are held, the four that act at a press, the mouse, and the nine hotbar slots. They are a player's hands and not actions for a task, so in a menu the same controls point and click. The recorder records them all, and can press them all for a brain.

**Claude asked, since it changes the input:** the brain had the hands but not the eyes for some of it. It could press Slot 3, and could not tell that slot 3 was the axe. Should it see what it holds, its hotbar and its menus?

**Peter, 2026-12-16.** "Yes, let it see."

**Built, and how it was kept raw.**

- It is shown what is on a player's screen: the hotbar, both hands, and the slots of an open menu. The rest of the inventory is not shown until it is opened.
- An item type has a learned code, as a block type has. Nothing says what is a tool, what is food, or what can be crafted.
- The menu is a grid around the pointer, the way the rays are a grid around the crosshair. That makes pointing at a slot the same kind of problem as aiming at a log.
- **Claude's choice, for Peter to overrule:** while a menu is open the rays are dark. Otherwise the log behind the menu would go on saying "attack", and in a menu that is a click.

**Measured.** In a made-up inventory with an axe in one slot and sticks in others, a brain taught for five minutes brought the pointer toward the axe in 76% of new layouts and the wrong way in 8%, clicked when on it in 78%, and clicked beside it in 2 of 641.

## What Peter wants to be able to do

His own sequence, as the test of whether the pieces fit:

1. Load a brain and have it learn from him.
2. Leave it to learn from its own activity.
3. Turn a bit of randomness on.
4. Turn learning from its own activity off, keeping randomness on.
5. Take that brain, run it 1,000 times, and choose the best by a criterion.

Every step is a switch on a running brain, except the last, which is an Evolution Round.

## Tests named for later

- Disconnect the input layer suddenly while a brain is loaded, and see how it acts. On today's brain the answer is known: 2 more spikes, then silence.
- Plasticity off in darkness against plasticity on in darkness.
- Own activity or randomness in a single brain, with no ER and no pleasure. Claude expects a taught brain to get slowly worse, since nothing judges the changes. Worth running once to see it.
- Growing by splitting only, by pairs only, by one neuron at a time only, and by mixes of them: same lessons, same practice worlds, logs chopped.

## Warnings

- **Aimless change drifts.** Own activity and randomness have no idea of good or bad.
- **ER gets good at the practice world**, quirks included. Each brain needs several worlds, because one lucky world has misled before: three worlds did not certify a brain in experiments 8 and 9.
- **A reward gets farmed.** A brain learns to get the reward any way it can. Reward results, such as a log breaking, and not actions, such as holding attack.
- **Learning from reward alone is far slower than copying.** Copying the player stays the way to get a brain started.

## Not decided yet

- What darkness reads as: all zeros, "No log in view", or a reading of its own.
- How fast the brain's own clock runs against real time.
- The starting strengths of a fully connected brain, and how many neurons it starts with.
- What own activity strengthens and weakens, exactly, and what a random change is.
- What sets the pleasure system off, and by how much.
- The criterion for an Evolution Round, and how many copies and worlds.
- What the brain index records, and where it is kept.
- How big the learned code for a block type is, and how it is learned.
- The grid's size, how far the rays go, and whether a ray reports what is behind leaves.
- Whether the GPU part is written with cuda-oxide, and when.
- What sets growing off. Today it is no improvement for 6,000 lesson ticks.
- Which neuron splits. Claude's suggestion: the one being pulled two ways, whose connections keep getting nudged up and then down.
- How a split's tie is broken, and what a new pair or a new single neuron is connected to when it is made.
- What makes a neuron get dropped, and how long it is given first. Today none ever is.

## Order suggested for building

Claude's suggestion, which Peter accepted as an order and not yet as a plan.

1. The brain index
2. The plasticity switches, with randomness as the first new source
3. Evolution Rounds on top, in the practice world
4. Own activity
5. Pleasure

The brain's own clock, with its held inputs and outputs, is separate and can go in at any point.

**Claude, 2026-11-29.** If the brain program moves to Rust, that comes before all of these.

**Peter, 2026-11-29.** Build the new engine now, with all of the above in it, then make a test plan for every scenario. This file stays the record of what is wanted and why; the building is logged in `LOGBOOK.md`.
