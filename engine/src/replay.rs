//! Lessons from a recording, and the check of how exactly a brain redoes one.
//!
//! A recording is what the recorder sent while someone played, written down as it arrived: a
//! header, then one record for every game tick. Played back to a brain it is the same lesson the
//! brain would have had watching live. A record carries the view at that moment and the controls
//! that were used in the tick that led to it, so the controls in one record are the answer to the
//! view in the record before it.
//!
//! Nothing here can show whether a brain would redo a recording in the game. The check shows the
//! brain the recording's own views in order, whatever the brain answers, and compares each answer
//! with what was done. In the game the first different answer would change every view after it.

use crate::brain::Brain;
use crate::controls::{key_bit, players_decision, Decision, CONTROLS};
use crate::record::*;
use crate::session::{Session, STILL_DEGREES};
use crate::settings::Settings;
use std::fmt::Write as _;
use std::path::Path;

/// The part of a recording made in one world: its header and the records that followed.
pub struct World {
    pub view: View,
    pub ticks: Vec<Tick>,
}

pub struct Recording {
    pub worlds: Vec<World>,
}

impl Recording {
    pub fn read(path: &Path) -> Result<Recording, String> {
        let file = std::fs::File::open(path).map_err(|why| format!("can't open {}: {why}", path.display()))?;
        let mut source = Plain(std::io::BufReader::new(file));
        let (mut view, mut tick, mut raw) = (View::default(), Tick::default(), Vec::new());
        let mut worlds: Vec<World> = Vec::new();
        loop {
            match read_message(&mut source, &mut view, &mut tick, &mut raw) {
                Message::Header => worlds.push(World { view: view.clone(), ticks: Vec::new() }),
                Message::Tick => match worlds.last_mut() {
                    Some(world) => world.ticks.push(tick.clone()),
                    None => return Err(format!("{}: a record came before any header", path.display())),
                },
                Message::End => break,
                Message::Bad(why) => return Err(format!("{}: {why}", path.display())),
            }
        }
        worlds.retain(|world| !world.ticks.is_empty());
        if worlds.is_empty() {
            return Err(format!("{} holds no records", path.display()));
        }
        Ok(Recording { worlds })
    }

    pub fn ticks(&self) -> usize {
        self.worlds.iter().map(|world| world.ticks.len()).sum()
    }
}

/// What playing a recording to a brain once came to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pass {
    pub ticks: i64,
    /// The ticks whose controls were someone's worth copying.
    pub copied: i64,
    /// Spikes fired by the whole brain, added up.
    pub spikes: f64,
}

/// Plays a recording to the brain once, as a lesson. The brain answers each view for itself and
/// learns from the difference to what was done. It starts from rest, so that every playing of the
/// same recording begins the same way.
pub fn replay(session: &mut Session, recording: &Recording) -> Result<Pass, String> {
    let mut pass = Pass::default();
    session.brain.settle();
    for world in &recording.worlds {
        session.new_world(&world.view)?;
        for tick in &world.ticks {
            let may_copy = session.lessons.worth_copying(tick);
            session.step(&world.view, tick, may_copy, None);
            pass.ticks += 1;
            pass.copied += may_copy as i64;
            pass.spikes += session.brain.spikes_last_tick() as f64;
        }
    }
    Ok(pass)
}

/// One key, counted over the ticks compared.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeyTally {
    /// Ticks the player held it.
    pub yours: i64,
    /// Ticks the brain held it.
    pub brains: i64,
    /// Ticks both did.
    pub both: i64,
    /// Ticks in which the brain did as the player did, held or not.
    pub same: i64,
}

/// Turning one way or the other, left and right or up and down, over the ticks compared.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TurnTally {
    /// Ticks in which the player turned.
    pub you_turned: i64,
    /// Of those, the ticks in which the brain turned the same way.
    pub same_way: i64,
    /// Ticks in which the player kept still.
    pub you_still: i64,
    /// Of those, the ticks in which the brain kept still too.
    pub both_still: i64,
    /// Ticks in which the brain's turn was as close to the player's as its output layer can get.
    pub as_close: i64,
    /// The degrees between the two turns, added up.
    pub apart: f64,
    /// The size of the player's turns, added up. A brain that never turned would be this far apart.
    pub yours: f64,
    /// Where all the turns add up to, for the player and for the brain.
    pub your_sum: f64,
    pub brain_sum: f64,
    /// The furthest apart those two running sums ever were.
    pub furthest: f64,
}

impl TurnTally {
    /// Counts one tick. Says whether the brain's turn was as close as it can get.
    fn add(&mut self, yours: f32, brains: f32, steps: &[f32]) -> bool {
        let brain_turned = brains.abs() > STILL_DEGREES;
        if yours.abs() > STILL_DEGREES {
            self.you_turned += 1;
            self.same_way += (brain_turned && (brains > 0.0) == (yours > 0.0)) as i64;
        } else {
            self.you_still += 1;
            self.both_still += !brain_turned as i64;
        }
        self.apart += (brains - yours).abs() as f64;
        self.yours += yours.abs() as f64;
        self.your_sum += yours as f64;
        self.brain_sum += brains as f64;
        self.furthest = self.furthest.max((self.your_sum - self.brain_sum).abs());
        let as_close = (brains - yours).abs() <= (nearest_step(yours, steps) - yours).abs() + 1e-3;
        self.as_close += as_close as i64;
        as_close
    }
}

/// The turns a brain's output layer can make in one tick, in degrees, smallest first: one for
/// every number of spikes a turn control can count.
pub fn turn_steps(settings: &Settings) -> Vec<f32> {
    let full = settings.turn_spikes.max(1.0);
    let mut steps = Vec::new();
    let mut spikes = 0.0f32;
    while spikes < full {
        steps.push((spikes / full).powf(settings.turn_power) * settings.max_turn_degrees);
        spikes += 1.0;
    }
    steps.push(settings.max_turn_degrees);
    steps
}

/// The turn the output layer can make that is nearest to this one, turning the same way.
pub fn nearest_step(degrees: f32, steps: &[f32]) -> f32 {
    let size = degrees.abs();
    let mut nearest = 0.0f32;
    for &step in steps {
        if (step - size).abs() < (nearest - size).abs() {
            nearest = step;
        }
    }
    if degrees < 0.0 { -nearest } else { nearest }
}

/// A tick the brain did not answer as the player did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Difference {
    /// Which of the ticks compared, counting from 1.
    pub at: i64,
    /// The game's own number for the tick.
    pub tick: u32,
    pub yours: Decision,
    pub brains: Decision,
}

/// A recording compared with a brain's answers to it, tick by tick.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Redo {
    /// Records in the recording.
    pub records: i64,
    /// The ticks compared: the ones a lesson would copy.
    pub compared: i64,
    /// Ticks in which every key was as the player had it.
    pub keys_right: i64,
    /// Ticks in which both turns were as close to the player's as the output layer can get.
    pub turns_right: i64,
    /// Ticks in which the hotbar slot in hand was the player's.
    pub hand_right: i64,
    /// How often the player changed slots.
    pub hand_changes: i64,
    last_hand: u8,
    /// Ticks in which keys, turns and the slot in hand all were.
    pub all_right: i64,
    /// The most ticks in a row that were all right.
    pub longest_run: i64,
    run: i64,
    /// The first tick compared that was not all right, counting from 1.
    pub first_wrong: Option<i64>,
    /// In the order of `KEY_NAMES`.
    pub keys: [KeyTally; KEY_COUNT],
    /// Left and right.
    pub yaw: TurnTally,
    /// Up and down.
    pub pitch: TurnTally,
    /// The turns the brain's output layer can make.
    pub steps: Vec<f32>,
    /// Every tick that was not all right, in order.
    pub differences: Vec<Difference>,
}

impl Redo {
    /// Compares one tick. The slots are the ones in hand, not the ones asked for.
    fn compare(&mut self, number: u32, yours: &Decision, brains: &Decision) {
        self.compared += 1;
        let hand_right = yours.slot == brains.slot;
        self.hand_right += hand_right as i64;
        self.hand_changes += (self.last_hand != 0 && yours.slot != self.last_hand) as i64;
        self.last_hand = yours.slot;
        let mut keys_right = true;
        for bit in 0..KEY_COUNT {
            let you = yours.keys >> bit & 1 != 0;
            let brain = brains.keys >> bit & 1 != 0;
            let key = &mut self.keys[bit];
            key.yours += you as i64;
            key.brains += brain as i64;
            key.both += (you && brain) as i64;
            key.same += (you == brain) as i64;
            keys_right &= you == brain;
        }
        let yaw_right = self.yaw.add(yours.turn_yaw, brains.turn_yaw, &self.steps);
        let pitch_right = self.pitch.add(yours.turn_pitch, brains.turn_pitch, &self.steps);
        self.keys_right += keys_right as i64;
        self.turns_right += (yaw_right && pitch_right) as i64;
        if keys_right && yaw_right && pitch_right && hand_right {
            self.all_right += 1;
            self.run += 1;
            self.longest_run = self.longest_run.max(self.run);
        } else {
            self.run = 0;
            if self.first_wrong.is_none() {
                self.first_wrong = Some(self.compared);
            }
            self.differences.push(Difference {
                at: self.compared,
                tick: number,
                yours: *yours,
                brains: *brains,
            });
        }
    }

    fn share(&self, count: i64) -> f64 {
        if self.compared > 0 { count as f64 / self.compared as f64 } else { 0.0 }
    }

    /// The check in one line.
    pub fn brief(&self) -> String {
        format!(
            "of {} ticks, every key right in {:.1}%, both turns as close as the brain can get in {:.1}%, all of it in {:.1}%; longest stretch all right {} ticks",
            self.compared,
            self.share(self.keys_right) * 100.0,
            self.share(self.turns_right) * 100.0,
            self.share(self.all_right) * 100.0,
            self.longest_run
        )
    }

    /// The whole check, as text, with the first `listed` ticks that differ.
    pub fn report(&self, listed: usize) -> String {
        let mut out = String::new();
        let count = |count: i64| format!("{count} of {} ticks ({:.1}%)", self.compared, self.share(count) * 100.0);
        let _ = writeln!(
            out,
            "The recording against the brain's answers, tick by tick: {} records, {} of them a player's and compared.",
            self.records, self.compared
        );
        let _ = writeln!(out, "  Everything right        {}", count(self.all_right));
        let _ = writeln!(out, "  Every key right         {}", count(self.keys_right));
        let _ = writeln!(out, "  Both turns right        {}   (right: as close to the player's turn as the output layer can get)", count(self.turns_right));
        let _ = writeln!(
            out,
            "  Longest stretch with everything right: {} ticks ({:.1} s). {}",
            self.longest_run,
            self.longest_run as f64 / 20.0,
            match self.first_wrong {
                Some(tick) => format!("The first difference is at tick {tick}."),
                None => "There is no difference anywhere.".to_string(),
            }
        );
        let _ = writeln!(out, "  Key        player held   brain held   both   the same in");
        for bit in 0..KEY_COUNT {
            let key = &self.keys[bit];
            let has_control = CONTROLS.iter().any(|control| key_bit(control) == Some(bit as u32));
            if !has_control && key.yours == 0 {
                continue;
            }
            let _ = writeln!(
                out,
                "  {:<9}  {:>11}   {:>10}   {:>4}   {:>5.1}%{}",
                KEY_NAMES[bit],
                key.yours,
                key.brains,
                key.both,
                self.share(key.same) * 100.0,
                if has_control { "" } else { "   (the brain has no control for this key)" }
            );
        }
        let _ = writeln!(
            out,
            "  The hotbar slot in hand is the player's in {}. The player changed slots {} time{}.",
            count(self.hand_right),
            self.hand_changes,
            if self.hand_changes == 1 { "" } else { "s" }
        );
        let _ = writeln!(
            out,
            "  Turn        player turned   brain the same way   both still   mean gap   mean of player's   added up: player, brain   furthest apart"
        );
        for (name, turn) in [("left/right", &self.yaw), ("up/down", &self.pitch)] {
            let of = |part: i64, whole: i64| if whole > 0 { format!("{:.0}%", part as f64 / whole as f64 * 100.0) } else { "-".to_string() };
            let _ = writeln!(
                out,
                "  {:<10}  {:>13}   {:>18}   {:>10}   {:>7.2}°   {:>15.2}°   {:>11.1}°, {:>6.1}°   {:>13.1}°",
                name,
                turn.you_turned,
                of(turn.same_way, turn.you_turned),
                of(turn.both_still, turn.you_still),
                self.share(1) * turn.apart,
                self.share(1) * turn.yours,
                turn.your_sum,
                turn.brain_sum,
                turn.furthest
            );
        }
        let steps: Vec<String> = self.steps.iter().map(|step| format!("{step:.2}")).collect();
        let _ = writeln!(out, "  The turns the output layer can make in a tick, in degrees: {}", steps.join(", "));
        if listed > 0 && !self.differences.is_empty() {
            let keys = |held: u16| -> String {
                let names: Vec<&str> = (0..KEY_COUNT).filter(|&bit| held >> bit & 1 != 0).map(|bit| KEY_NAMES[bit]).collect();
                if names.is_empty() { "no key".to_string() } else { names.join("+") }
            };
            let hands = |d: &Difference| -> String {
                if d.yours.slot == d.brains.slot { String::new() } else { format!("   slot {}, {}", d.yours.slot, d.brains.slot) }
            };
            let _ = writeln!(out, "  The first {} of {} ticks that differ (turns in degrees: right and down are positive):", listed.min(self.differences.len()), self.differences.len());
            let _ = writeln!(out, "    tick    player: keys, left/right, up/down          brain: keys, left/right, up/down");
            for d in self.differences.iter().take(listed) {
                let _ = writeln!(
                    out,
                    "    {:>4}    {:<22} {:>6.2} {:>6.2}          {:<22} {:>6.2} {:>6.2}{}",
                    d.at,
                    keys(d.yours.keys),
                    d.yours.turn_yaw,
                    d.yours.turn_pitch,
                    keys(d.brains.keys),
                    d.brains.turn_yaw,
                    d.brains.turn_pitch,
                    hands(d)
                );
            }
        }
        out
    }
}

/// Shows a brain a recording's views in order and compares each answer with what was done next.
/// The brain is a copy with all plasticity off, starting from rest, so nothing about the brain
/// handed in changes.
pub fn redo(brain: &Brain, recording: &Recording) -> Result<Redo, String> {
    let mut copy = brain.clone();
    copy.settings.plasticity = 0.0;
    let mut redo = Redo { steps: turn_steps(&copy.settings), ..Redo::default() };
    let mut session = Session::new(copy);
    session.brain.settle();
    for world in &recording.worlds {
        session.new_world(&world.view)?;
        // What the brain answered to the view before this one.
        let mut answer: Option<Decision> = None;
        // The slot in the brain's hand: the player's to begin with, then whichever it asked for last.
        let mut in_hand = world.ticks.first().map_or(0, |tick| players_decision(tick).slot);
        for tick in &world.ticks {
            let worth = session.lessons.worth_copying(tick);
            if let (true, Some(decision)) = (worth, answer) {
                if decision.slot != 0 {
                    in_hand = decision.slot;
                }
                redo.compare(tick.fixed.tick, &players_decision(tick), &Decision { slot: in_hand, ..decision });
            }
            answer = Some(session.step(&world.view, tick, false, None));
            redo.records += 1;
        }
    }
    Ok(redo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Start;
    use crate::inputs::Input;
    use crate::practice::{teacher, Practice};
    use crate::session::teach;
    use std::path::PathBuf;

    fn brain(start: Start) -> Brain {
        Brain::new(Input::new(32, 18, 2, 1), 4, true, start, 1, Settings::default())
    }

    fn write(name: &str, bytes: &[u8]) -> PathBuf {
        let path = std::env::temp_dir().join(format!("engine-test-{}-{name}.mcrec", std::process::id()));
        std::fs::write(&path, bytes).unwrap();
        path
    }

    /// What the teacher does in a practice world, written down exactly as the recorder sends it.
    fn record_the_teacher(seed: u64, ticks: usize, name: &str) -> PathBuf {
        let mut world = Practice::new(seed);
        let view = world.view();
        let mut bytes = pack_header(&view);
        for _ in 0..ticks {
            let tick = world.observe(YOU);
            bytes.extend(pack_tick(&tick));
            world.act(&teacher(&view, &tick));
        }
        write(name, &bytes)
    }

    fn strengths(brain: &Brain) -> Vec<f32> {
        brain.conns().iter().map(|c| c.strength).collect()
    }

    #[test]
    fn a_recording_reads_back_as_it_was_written() {
        let path = record_the_teacher(5, 40, "reads-back");
        let recording = Recording::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let world = Practice::new(5);
        assert_eq!(recording.worlds.len(), 1);
        assert_eq!(recording.ticks(), 40);
        assert_eq!(recording.worlds[0].view.block_names, world.view().block_names);
        assert_eq!(recording.worlds[0].ticks[0], world.observe(YOU));
        assert!(Recording::read(Path::new("no-such-file.mcrec")).is_err());
    }

    #[test]
    fn a_recording_of_a_lesson_teaches_what_the_lesson_taught() {
        let path = record_the_teacher(5, 200, "same-lesson");
        let recording = Recording::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();

        let mut live = Session::new(brain(Start::Sparse));
        let mut world = Practice::new(5);
        live.brain.settle();
        live.new_world(&world.view()).unwrap();
        teach(&mut live, &mut world, 200);

        let mut replayed = Session::new(brain(Start::Sparse));
        let before = strengths(&replayed.brain);
        let pass = replay(&mut replayed, &recording).unwrap();
        assert_eq!(pass.ticks, 200);
        assert_eq!(pass.copied, 199, "every record but the first follows on from one before");
        assert_ne!(before, strengths(&replayed.brain));
        assert_eq!(strengths(&live.brain), strengths(&replayed.brain));
    }

    #[test]
    fn a_brain_redoes_its_own_playing_exactly_and_is_left_unchanged() {
        // Taught a little first, so that it presses and turns.
        let mut session = Session::new(brain(Start::Full));
        let mut world = Practice::new(5);
        session.new_world(&world.view()).unwrap();
        teach(&mut session, &mut world, 600);
        let taught = session.brain.clone();

        // It plays alone from rest with nothing changing in it, and that is written down as if a
        // person had played it.
        session.brain.settings.plasticity = 0.0;
        session.brain.settle();
        let mut world = Practice::new(6);
        let view = world.view();
        session.new_world(&view).unwrap();
        let mut bytes = pack_header(&view);
        for _ in 0..300 {
            let tick = world.observe(YOU);
            bytes.extend(pack_tick(&tick));
            let decision = session.step(&view, &tick, false, None);
            world.act(&decision);
        }
        let path = write("own-playing", &bytes);
        let recording = Recording::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();

        let before = strengths(&taught);
        let redo = redo(&taught, &recording).unwrap();
        assert_eq!(redo.records, 300);
        assert_eq!(redo.compared, 299);
        assert!(redo.keys.iter().any(|key| key.yours > 0), "the brain pressed something");
        assert_eq!(redo.all_right, 299);
        assert_eq!(redo.longest_run, 299);
        assert_eq!(redo.first_wrong, None);
        assert!(redo.differences.is_empty());
        assert_eq!(redo.yaw.apart, 0.0);
        assert_eq!(before, strengths(&taught));
        assert_eq!(taught.ticks, 600, "the check ran on a copy");
    }

    #[test]
    fn a_brain_that_does_nothing_is_right_only_where_the_player_did_nothing() {
        let path = record_the_teacher(5, 300, "does-nothing");
        let recording = Recording::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        let mut silent = brain(Start::Sparse);
        let cut: Vec<_> = silent.conns().into_iter().filter(|c| !silent.learns[c.to as usize]).collect();
        silent.set_conns(cut);

        let redo = redo(&silent, &recording).unwrap();
        let forward = redo.keys[FORWARD_BIT as usize];
        assert!(forward.yours > 0);
        assert_eq!((forward.brains, forward.both), (0, 0));
        assert_eq!(forward.same, redo.compared - forward.yours);
        assert!(redo.yaw.you_turned > 0);
        assert_eq!(redo.yaw.same_way, 0);
        assert_eq!(redo.yaw.both_still, redo.yaw.you_still);
        assert!((redo.yaw.apart - redo.yaw.yours).abs() < 1e-6, "its gap is the whole of the player's turning");
        assert!(redo.all_right < redo.compared);
        assert_eq!(redo.first_wrong, Some(1), "the teacher walks from the first tick");
        assert_eq!(redo.differences.len() as i64, redo.compared - redo.all_right);
        assert_eq!(redo.differences[0].brains, Decision::default());
        assert!(redo.report(3).contains("ticks that differ"));
    }

    #[test]
    fn a_turn_is_right_when_no_step_of_the_output_layer_is_nearer() {
        let settings = Settings::default();
        let steps = turn_steps(&settings);
        assert_eq!(steps.len(), 4);
        assert!((steps[1] - 10.0 / 9.0).abs() < 1e-5 && (steps[2] - 40.0 / 9.0).abs() < 1e-5 && steps[3] == 10.0);
        assert_eq!(nearest_step(0.4, &steps), 0.0);
        assert_eq!(nearest_step(-3.0, &steps), -steps[2]);
        assert_eq!(nearest_step(25.0, &steps), 10.0);

        let mut turn = TurnTally::default();
        assert!(turn.add(0.4, 0.0, &steps), "nothing is the nearest the brain can get to 0.4");
        assert!(!turn.add(0.4, steps[1], &steps));
        assert!(turn.add(-3.0, -steps[2], &steps));
        assert!(!turn.add(-3.0, steps[2], &steps), "the wrong way");
        assert_eq!((turn.you_turned, turn.same_way, turn.as_close), (4, 2, 2));

        // A finer and wider output layer has more steps to be right with.
        let mut finer = Settings::default();
        finer.turn_spikes = 10.0;
        finer.max_turn_degrees = 30.0;
        let steps = turn_steps(&finer);
        assert_eq!(steps.len(), 11);
        assert!((steps[1] - 0.3).abs() < 1e-5 && steps[10] == 30.0);
    }
}
