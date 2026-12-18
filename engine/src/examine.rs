//! A close look at a brain while it plays alone. Nothing is changed in the brain: plasticity is
//! switched off for the look, and nothing is saved.
//!
//! It answers four questions:
//! - which kinds of neuron are firing, and how much;
//! - do the inner neurons each say something of their own, or all rise and fall together;
//! - where does each control's push come from: the inputs, their partners, or the inner neurons;
//! - in the spots the brain gets itself into, how often does it do what the teacher would.
//!
//! It can also cut the inner neurons off first, so that what they add or spoil shows.

use crate::brain::{Brain, CONTROL_COUNT};
use crate::controls::{CONTROLS, FIRST_CONTROLS};
use crate::practice::{teacher, teacher_alone, Happened, Practice};
use crate::record::*;
use crate::session::Session;

/// A running average and spread of one number.
#[derive(Clone, Copy, Default)]
struct Tally {
    count: f64,
    sum: f64,
    squares: f64,
}

impl Tally {
    fn add(&mut self, value: f64) {
        self.count += 1.0;
        self.sum += value;
        self.squares += value * value;
    }
    fn mean(&self) -> f64 {
        if self.count > 0.0 { self.sum / self.count } else { 0.0 }
    }
    fn variance(&self) -> f64 {
        if self.count > 0.0 { (self.squares / self.count - self.mean() * self.mean()).max(0.0) } else { 0.0 }
    }
    fn spread(&self) -> f64 {
        self.variance().sqrt()
    }
}

/// How one key compares with the teacher's use of it, tick by tick.
#[derive(Clone, Copy, Default)]
struct KeyTally {
    both: f64,
    teacher_only: f64,
    brain_only: f64,
    neither: f64,
}

/// How the brain's turning along one line compares with the teacher's.
#[derive(Clone, Copy, Default)]
struct TurnTally {
    /// Ticks in which the teacher would turn.
    wanted: f64,
    same_way: f64,
    wrong_way: f64,
    not_at_all: f64,
    /// Ticks in which the teacher would hold still.
    still: f64,
    turned_anyway: f64,
}

const SENDER_KINDS: [&str; 4] = ["inputs", "partners", "inner pushers", "inner holders"];

fn percent(part: f64, whole: f64) -> String {
    if whole <= 0.0 { "-".to_string() } else { format!("{:.0}%", part / whole * 100.0) }
}

/// Who has the controls during a look.
#[derive(Clone, Copy, PartialEq)]
pub enum Driver {
    /// The brain plays alone, so it is seen in the spots it gets itself into.
    Brain,
    /// The teacher plays and the brain only answers, so it is seen in the teacher's spots, as in a
    /// lesson. The view is knocked about once in this many ticks, as lessons do; 0 is never.
    Teacher { knock_every_ticks: i32 },
}

/// Plays these worlds and reports what was seen of the brain.
pub fn examine(mut brain: Brain, world_seeds: &[u64], ticks: i64, without_inner: bool, driver: Driver) -> String {
    let mut out = String::new();
    brain.settings.plasticity = 0.0;
    let inner = brain.free_inner();
    if without_inner {
        let mut all = brain.conns();
        for c in all.iter_mut() {
            if inner.contains(&(c.from as usize)) {
                c.strength = 0.0;
            }
        }
        brain.set_conns(all);
        out.push_str("The inner neurons are cut off for this look: nothing they send arrives.\n");
    }
    let neurons = brain.neurons();
    let inputs = brain.sense_count;
    // What kind of sender each neuron is: 0 input, 1 partner, 2 inner pusher, 3 inner holder.
    let kind_of = |i: usize| -> usize {
        if i < inputs {
            0
        } else if brain.partner_of[i] >= 0 {
            1
        } else if brain.sign[i] > 0.0 {
            2
        } else {
            3
        }
    };
    let kinds: Vec<usize> = (0..neurons).map(kind_of).collect();
    // Every connection into each control, as (sender, signed strength).
    let mut into: Vec<Vec<(u32, f32)>> = vec![Vec::new(); CONTROL_COUNT];
    for c in brain.conns() {
        let k = brain.control_of[c.to as usize];
        if k >= 0 {
            into[k as usize].push((c.from, c.strength * brain.sign[c.from as usize]));
        }
    }

    let mut session = Session::new(brain);
    let mut logs = 0;
    let mut teacher_logs = 0;
    let mut spikes_by_kind = [Tally::default(); 4];
    let mut control_spikes = [Tally::default(); CONTROL_COUNT];
    let mut each_inner = vec![Tally::default(); inner.len()];
    let mut inner_total = Tally::default();
    let mut input_total = Tally::default();
    let mut inner_times_input = 0.0f64;
    let mut drive = [[Tally::default(); 4]; CONTROL_COUNT];
    let mut keys = [KeyTally::default(); 3];
    let key_bits = [FORWARD_BIT, JUMP_BIT, ATTACK_BIT];
    let mut turns = [TurnTally::default(); 2];
    let mut all_ticks = 0.0f64;

    for &seed in world_seeds {
        let mut world = Practice::new(seed);
        if let Driver::Teacher { knock_every_ticks } = driver {
            world.knock_view_every(knock_every_ticks);
        }
        let view = world.view();
        session.brain.settle();
        if let Err(why) = session.new_world(&view) {
            return why;
        }
        let mut happened = Happened::default();
        for _ in 0..ticks {
            let tick = world.observe(if driver == Driver::Brain { THE_BRAIN } else { YOU });
            let did = session.step(&view, &tick, false, Some(happened));
            let would = teacher(&view, &tick);
            all_ticks += 1.0;

            let spikes = &session.brain.last_spikes;
            let mut by_kind = [0.0f64; 4];
            for i in 0..neurons {
                if session.brain.control_of[i] < 0 {
                    by_kind[kinds[i]] += spikes[i] as f64;
                }
            }
            for kind in 0..4 {
                spikes_by_kind[kind].add(by_kind[kind]);
            }
            for k in 0..CONTROL_COUNT {
                control_spikes[k].add(spikes[session.brain.control_neurons[k]] as f64);
            }
            let mut inner_now = 0.0f64;
            for (at, &i) in inner.iter().enumerate() {
                each_inner[at].add(spikes[i] as f64);
                inner_now += spikes[i] as f64;
            }
            inner_total.add(inner_now);
            input_total.add(by_kind[0]);
            inner_times_input += inner_now * by_kind[0];
            for k in 0..CONTROL_COUNT {
                let mut from_kind = [0.0f64; 4];
                for &(from, strength) in &into[k] {
                    let fired = spikes[from as usize];
                    if fired > 0.0 {
                        from_kind[kinds[from as usize]] += (strength * fired) as f64;
                    }
                }
                for kind in 0..4 {
                    drive[k][kind].add(from_kind[kind]);
                }
            }

            for (at, bit) in key_bits.iter().enumerate() {
                let brain_on = did.keys >> bit & 1 != 0;
                let teacher_on = would.keys >> bit & 1 != 0;
                match (teacher_on, brain_on) {
                    (true, true) => keys[at].both += 1.0,
                    (true, false) => keys[at].teacher_only += 1.0,
                    (false, true) => keys[at].brain_only += 1.0,
                    (false, false) => keys[at].neither += 1.0,
                }
            }
            for (at, (wanted, done)) in [(would.turn_yaw, did.turn_yaw), (would.turn_pitch, did.turn_pitch)].iter().enumerate() {
                if wanted.abs() > 0.5 {
                    turns[at].wanted += 1.0;
                    if done.abs() <= 0.05 {
                        turns[at].not_at_all += 1.0;
                    } else if done.signum() == wanted.signum() {
                        turns[at].same_way += 1.0;
                    } else {
                        turns[at].wrong_way += 1.0;
                    }
                } else {
                    turns[at].still += 1.0;
                    if done.abs() > 0.05 {
                        turns[at].turned_anyway += 1.0;
                    }
                }
            }
            happened = world.act(if driver == Driver::Brain { &did } else { &would });
        }
        logs += world.logs_chopped();
        teacher_logs += teacher_alone(seed, ticks);
    }

    if driver == Driver::Brain {
        out.push_str(&format!(
            "Alone in {} worlds, {:.1} minutes each: {} logs, where the teacher chops {} ({}).\n",
            world_seeds.len(),
            ticks as f64 / 1200.0,
            logs,
            teacher_logs,
            percent(logs as f64, teacher_logs as f64)
        ));
    } else {
        out.push_str(&format!(
            "The teacher drove in {} worlds, {:.1} minutes each, and the brain only answered. What follows is the brain in the teacher's spots.\n",
            world_seeds.len(),
            ticks as f64 / 1200.0
        ));
    }

    out.push_str("\nSpikes a tick, by kind of neuron:\n");
    let count_of = |kind: usize| kinds.iter().enumerate().filter(|(i, k)| **k == kind && session.brain.control_of[*i] < 0).count();
    for kind in 0..4 {
        let count = count_of(kind);
        out.push_str(&format!(
            "  {:<14} {:>6} neurons  {:>8.1} spikes a tick  ({:.2} each)\n",
            SENDER_KINDS[kind],
            count,
            spikes_by_kind[kind].mean(),
            if count > 0 { spikes_by_kind[kind].mean() / count as f64 } else { 0.0 }
        ));
    }

    if !inner.is_empty() {
        let rates: Vec<f64> = each_inner.iter().map(|t| t.mean()).collect();
        let silent = rates.iter().filter(|r| **r < 0.05).count();
        let flat_out = rates.iter().filter(|r| **r > 10.0).count();
        let mut sorted = rates.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        // If every inner neuron rose and fell on its own, the spread of their total would be
        // what their own spreads add up to. The more they move together, the bigger it is.
        let own: f64 = each_inner.iter().map(|t| t.variance()).sum();
        let spreads: f64 = each_inner.iter().map(|t| t.spread()).sum();
        let together = if spreads * spreads - own > 1e-9 { (inner_total.variance() - own) / (spreads * spreads - own) } else { 0.0 };
        let with_input = {
            let covariance = inner_times_input / all_ticks.max(1.0) - inner_total.mean() * input_total.mean();
            let scale = inner_total.spread() * input_total.spread();
            if scale > 1e-9 { covariance / scale } else { 0.0 }
        };
        out.push_str(&format!(
            "\nThe {} inner neurons:\n  spikes a tick each: lowest {:.2}, middle {:.2}, highest {:.2}\n  silent (under 0.05 a tick): {}    firing flat out (over 10 a tick): {}\n  how much they rise and fall together: {:.2}  (0 is each on its own, 1 is all as one)\n  how closely their total follows how busy the input layer is: {:.2}  (1 is exactly)\n",
            inner.len(),
            sorted[0],
            sorted[sorted.len() / 2],
            sorted[sorted.len() - 1],
            silent,
            flat_out,
            together,
            with_input
        ));
    }

    out.push_str("\nWhat reaches each control in a tick, by where it comes from (push above 0, hold below), and how much it swings:\n");
    out.push_str(&format!("  {:<11} {:>7}  {:>20} {:>20} {:>20} {:>20}\n", "control", "spikes", "inputs", "partners", "inner pushers", "inner holders"));
    for k in 0..CONTROL_COUNT {
        // The teacher uses only the first few, and a control that never fired has nothing to show.
        if k >= FIRST_CONTROLS && control_spikes[k].mean() == 0.0 {
            continue;
        }
        let part = |kind: usize| format!("{:>+9.1} ± {:<8.1}", drive[k][kind].mean(), drive[k][kind].spread());
        out.push_str(&format!(
            "  {:<11} {:>7.2}  {:>20} {:>20} {:>20} {:>20}\n",
            CONTROLS[k],
            control_spikes[k].mean(),
            part(0),
            part(1),
            part(2),
            part(3)
        ));
    }

    out.push_str("\nAgainst what the teacher would have done in the very same spot:\n");
    for (at, name) in ["Forward", "Jump", "Attack"].iter().enumerate() {
        let key = keys[at];
        out.push_str(&format!(
            "  {:<8} the teacher would press it in {} of ticks. When it would, the brain does in {}. When it would not, the brain presses it anyway in {}.\n",
            name,
            percent(key.both + key.teacher_only, all_ticks),
            percent(key.both, key.both + key.teacher_only),
            percent(key.brain_only, key.brain_only + key.neither)
        ));
    }
    for (at, name) in ["Turning left or right", "Looking up or down"].iter().enumerate() {
        let turn = turns[at];
        out.push_str(&format!(
            "  {:<22} the teacher would in {} of ticks. Then the brain goes the same way in {}, the wrong way in {}, not at all in {}. When the teacher would hold still, the brain turns anyway in {}.\n",
            name,
            percent(turn.wanted, all_ticks),
            percent(turn.same_way, turn.wanted),
            percent(turn.wrong_way, turn.wanted),
            percent(turn.not_at_all, turn.wanted),
            percent(turn.turned_anyway, turn.still)
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Start;
    use crate::inputs::Input;
    use crate::settings::Settings;

    #[test]
    fn a_look_changes_nothing_and_reports_every_part() {
        let brain = Brain::new(Input::new(32, 18, 2, 1), 4, true, Start::Sparse, 1, Settings::default());
        let before = brain.conns();
        let report = examine(brain.clone(), &[1001], 60, false, Driver::Brain);
        for part in ["Alone in 1 worlds", "by kind of neuron", "The 4 inner neurons", "What reaches each control", "Against what the teacher"] {
            assert!(report.contains(part), "missing: {part}\n{report}");
        }
        assert_eq!(brain.conns(), before);
        assert!(examine(brain.clone(), &[1001], 60, true, Driver::Brain).contains("cut off"));
        assert!(examine(brain, &[1001], 60, false, Driver::Teacher { knock_every_ticks: 20 }).contains("teacher drove"));
    }

    #[test]
    fn a_tally_gives_the_average_and_the_spread() {
        let mut tally = Tally::default();
        for value in [2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0] {
            tally.add(value);
        }
        assert_eq!(tally.mean(), 5.0);
        assert!((tally.spread() - 2.0).abs() < 1e-9);
    }
}
