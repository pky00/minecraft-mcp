//! A brain: neurons, the connections between them, and how both change.
//!
//! Three clocks run here. Every millisecond each neuron steps (`step_ms`). Every game tick, or
//! whenever a record arrives, a stretch is closed: the spikes are counted into an answer and each
//! connection updates the notes it keeps about itself (`close_stretch`). Then whatever plasticity
//! is switched on changes the strengths (`learn_by_copying`, `learn_from_own_activity`,
//! `nudge_at_random`, `learn_from_pleasure`). The slowest clock, upkeep, changes the wiring and is
//! in `structure.rs`.

use crate::inputs::Input;
pub use crate::controls::CONTROL_COUNT;
use crate::controls::{amount_to_turn, is_turn, key_bit, Decision, CONTROLS, FIRST_SLOT, LOOK_DOWN, LOOK_UP, TURN_LEFT, TURN_RIGHT};
use crate::parallel;
use crate::settings::Settings;
use std::sync::Mutex;

pub const SENSE: u8 = 0;
pub const INNER: u8 = 1;
pub const CONTROL: u8 = 2;
/// A spike is delivered this many milliseconds later at most, less one.
pub const SLOTS: usize = 32;

/// A sender's spikes in a tick are counted into its connections' notes at this rate. It makes the
/// note about as large as it was in the first brain, where 0.5 proved a good rate for copying.
const NOTE_PER_SPIKE: f32 = 0.4;
/// Ticks over which a control's usual error is averaged.
const OFF_BY_WINDOW_TICKS: f32 = 200.0;
/// A control counts as in use at least this much when its errors are compared.
const LEAST_IN_USE: f64 = 0.02;
/// About a minute of learning.
const SCORE_FADE: f64 = 1.0 / 1200.0;
/// Ticks over which it is judged whether a neuron is being pulled two ways.
const PULL_WINDOW_TICKS: f32 = 600.0;

/// The connections are cut into this many runs for the passes that go over all of them. The
/// number is fixed, and does not follow how many cores there are, so that the sums come out the
/// same to the last bit whether one core does the runs or sixteen.
const RUNS: usize = 16;

/// Where to cut the senders so that each run has about the same number of connections.
fn cut_into_runs(out_first: &[u32]) -> Vec<usize> {
    let neurons = out_first.len() - 1;
    let total = out_first[neurons] as usize;
    let mut cuts = vec![0usize];
    for k in 1..RUNS {
        let wanted = (total * k / RUNS) as u32;
        let at = out_first.partition_point(|&first| first < wanted).min(neurons);
        cuts.push(at.max(*cuts.last().unwrap()));
    }
    cuts.push(neurons);
    cuts
}

/// One connection, as the wiring code sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conn {
    pub from: u32,
    pub to: u32,
    pub strength: f32,
    pub delay: u8,
    /// The tick it was made, for its trial.
    pub born: i64,
    pub tag: f32,
    pub slow_tag: f32,
}

/// How closely the brain's controls follow the player's, over about the last minute of learning.
/// For each control it compares how much both did (the overlap) with how much either did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Score {
    pub overlap: [f64; CONTROL_COUNT],
    pub either: [f64; CONTROL_COUNT],
    pub ticks: i64,
}

impl Score {
    pub fn add(&mut self, you: &[f32; CONTROL_COUNT], brain: &[f32; CONTROL_COUNT]) {
        for k in 0..CONTROL_COUNT {
            self.overlap[k] += (you[k].min(brain[k]) as f64 - self.overlap[k]) * SCORE_FADE;
            self.either[k] += (you[k].max(brain[k]) as f64 - self.either[k]) * SCORE_FADE;
        }
        self.ticks += 1;
    }

    /// Over all controls but the hotbar's slots, or -1 if neither side has done anything yet. One
    /// slot is always in hand, so counting them would make every match look good.
    pub fn matched(&self) -> f64 {
        let both: f64 = self.overlap[..FIRST_SLOT].iter().sum();
        let any: f64 = self.either[..FIRST_SLOT].iter().sum();
        if any > 1e-9 { both / any } else { -1.0 }
    }

    pub fn matched_control(&self, control: usize) -> f64 {
        if self.either[control] <= 1e-9 { -1.0 } else { self.overlap[control] / self.either[control] }
    }
}

/// Where a brain came from: the brain it was loaded as, and what has happened to it since.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lineage {
    /// This brain's own name in the index. Empty until it is first saved.
    pub id: String,
    /// The brain it was before it ran. Empty for a brain made from nothing.
    pub parent: String,
    /// What it has run on since it was loaded or made, one line each.
    pub history: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Brain {
    pub settings: Settings,
    pub input: Input,
    pub lineage: Lineage,

    // ---- what each neuron is
    pub role: Vec<u8>,
    /// 1 for a pusher, -1 for a holder. Fixed when the neuron is made.
    pub sign: Vec<f32>,
    /// Whether its incoming connections learn. An input's partner has one fixed wire and doesn't.
    pub learns: Vec<bool>,
    /// For an input's partner, the input neuron it follows. Otherwise -1.
    pub partner_of: Vec<i32>,
    /// For a control neuron, which control. Otherwise -1.
    pub control_of: Vec<i32>,
    /// The name of an inner or control neuron. Inputs and partners are named from the input.
    pub label: Vec<String>,
    /// The tick the neuron was made.
    pub made: Vec<i64>,
    /// The last tick it fired in.
    pub last_fired: Vec<i64>,
    /// For each neuron, a fixed random mix of the controls' errors (see `inner_signal`).
    pub feedback: Vec<f32>,

    // ---- each neuron's state, millisecond to millisecond
    pub voltage: Vec<f32>,
    pub charge: Vec<f32>,
    pub fatigue: Vec<f32>,
    pub drive: Vec<f32>,
    pub pause: Vec<u8>,
    /// Pushes on their way: for each neuron, what arrives in each of the coming milliseconds.
    pub pending: Vec<f32>,
    /// Spikes in the stretch being run.
    pub spikes: Vec<u32>,
    close_sum: Vec<f32>,

    // ---- kept from the last stretch, for learning and upkeep
    /// Spikes in the last stretch, as spikes per game tick.
    pub last_spikes: Vec<f32>,
    /// How close to firing it was on average in the last stretch, 0 to 1.
    pub last_close: Vec<f32>,
    /// What copying last asked of it: above 0, fire more; below 0, fire less.
    pub signal: Vec<f32>,
    signal_mean: Vec<f32>,
    signal_size: Vec<f32>,
    /// Its usual spikes per tick.
    pub rate: Vec<f32>,
    /// For a control neuron, its usual error.
    pub off_by: Vec<f32>,
    /// For each control and each neuron: how useful that neuron's spikes would have been to it.
    pub credit: Vec<f32>,
    pub score: Score,

    // ---- connections, grouped by the neuron that sends
    pub out_first: Vec<u32>,
    pub to: Vec<u32>,
    pub strength: Vec<f32>,
    pub delay: Vec<u8>,
    pub conn_born: Vec<i64>,
    pub tag: Vec<f32>,
    pub slow_tag: Vec<f32>,

    // ---- clocks
    pub clock_ms: u64,
    stretch_ms: u32,
    /// Every tick this brain has lived.
    pub ticks: i64,
    /// The ticks in which it learned by copying.
    pub learning_ticks: i64,
    /// The ticks in which any plasticity was at work. Trials and growing are timed by these.
    pub plastic_ticks: i64,
    pub random_state: u64,

    pub sense_count: usize,
    pub control_neurons: [usize; CONTROL_COUNT],
    fired: Vec<u32>,

    // ---- which neurons and connections need looking at
    /// The neurons with something to do. A neuron at rest with nothing on its way is asleep, and
    /// is not stepped until something wakes it.
    awake: Vec<u32>,
    is_awake: Vec<bool>,
    /// Milliseconds each neuron was stepped in the stretch being run.
    stepped: Vec<u32>,
    /// The time by which everything on its way to a neuron will have arrived.
    pending_until: Vec<u64>,
    /// Ticks in a row each neuron has not fired.
    quiet_ticks: Vec<u16>,
    /// For a sleeping neuron, the time it fell asleep.
    asleep_since: Vec<u64>,
    /// For each neuron, the notes of all its incoming connections added up, whichever way they point.
    note_mass: Vec<f32>,
    /// Whether every neuron that learns already hears every neuron that may send.
    pub fully_linked: bool,
    /// The senders at which the connections are cut into runs.
    run_cuts: Vec<usize>,
    last_total: f32,

    // ---- the output layer
    /// Each control's spikes in each of the last milliseconds, one game tick's worth.
    recent: Vec<[u16; CONTROL_COUNT]>,
    /// Each control's spikes over all of those milliseconds: the value the output layer carries.
    pub recent_sum: [u32; CONTROL_COUNT],
}

/// How a new brain is wired.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    /// Every neuron that may send is connected to every neuron that may receive.
    Full,
    /// Three random connections into each neuron that learns, as the first brain started.
    Sparse,
}

impl Brain {
    /// A brain with only its input layer: the input neurons and, if asked for, a partner for each,
    /// which is a holder that fires whenever its input does. It has no inner neurons and no
    /// controls yet.
    pub fn bare(input: Input, partners: bool, seed: u64, settings: Settings) -> Brain {
        let mut brain = Brain {
            settings,
            sense_count: input.count(),
            input,
            lineage: Lineage::default(),
            role: Vec::new(),
            sign: Vec::new(),
            learns: Vec::new(),
            partner_of: Vec::new(),
            control_of: Vec::new(),
            label: Vec::new(),
            made: Vec::new(),
            last_fired: Vec::new(),
            feedback: Vec::new(),
            voltage: Vec::new(),
            charge: Vec::new(),
            fatigue: Vec::new(),
            drive: Vec::new(),
            pause: Vec::new(),
            pending: Vec::new(),
            spikes: Vec::new(),
            close_sum: Vec::new(),
            last_spikes: Vec::new(),
            last_close: Vec::new(),
            signal: Vec::new(),
            signal_mean: Vec::new(),
            signal_size: Vec::new(),
            rate: Vec::new(),
            off_by: Vec::new(),
            credit: Vec::new(),
            score: Score::default(),
            out_first: vec![0],
            to: Vec::new(),
            strength: Vec::new(),
            delay: Vec::new(),
            conn_born: Vec::new(),
            tag: Vec::new(),
            slow_tag: Vec::new(),
            clock_ms: 0,
            stretch_ms: 0,
            ticks: 0,
            learning_ticks: 0,
            plastic_ticks: 0,
            random_state: 0x9E37_79B9_7F4A_7C15,
            control_neurons: [0; CONTROL_COUNT],
            fired: Vec::new(),
            awake: Vec::new(),
            is_awake: Vec::new(),
            stepped: Vec::new(),
            pending_until: Vec::new(),
            quiet_ticks: Vec::new(),
            asleep_since: Vec::new(),
            note_mass: Vec::new(),
            fully_linked: false,
            run_cuts: vec![0, 0],
            last_total: 0.0,
            recent: Vec::new(),
            recent_sum: [0; CONTROL_COUNT],
        };
        if seed != 0 {
            brain.random_state ^= seed.wrapping_mul(0xD134_2543_DE82_EF95);
        }
        let mut all: Vec<Conn> = Vec::new();
        for _ in 0..brain.sense_count {
            brain.add_neuron(SENSE, false, false, String::new());
        }
        if partners {
            for sense in 0..brain.sense_count {
                let partner = brain.add_neuron(INNER, true, false, String::new());
                brain.partner_of[partner] = sense as i32;
                all.push(Conn {
                    from: sense as u32,
                    to: partner as u32,
                    strength: brain.settings.partner_strength,
                    delay: 1,
                    born: 0,
                    tag: 0.0,
                    slow_tag: 0.0,
                });
            }
        }
        brain.set_conns(all);
        brain
    }

    /// Whether every input has a partner.
    pub fn has_partners(&self) -> bool {
        self.neurons() > self.sense_count && self.partner_of[self.sense_count] == 0
    }

    /// A new brain. `inner` is how many free inner neurons it starts with, and `partners` gives
    /// every input a holder that fires when it does.
    pub fn new(input: Input, inner: usize, partners: bool, start: Start, seed: u64, settings: Settings) -> Brain {
        let mut brain = Brain::bare(input, partners, seed, settings);
        let mut all = brain.conns();
        let holders = (inner as f32 * brain.settings.holder_share).ceil() as usize;
        for j in 0..inner {
            let holder = j >= inner - holders;
            let label = brain.next_label(holder);
            brain.add_neuron(INNER, holder, true, label);
        }
        for (k, name) in CONTROLS.iter().enumerate() {
            let neuron = brain.add_neuron(CONTROL, false, true, name.to_string());
            brain.control_of[neuron] = k as i32;
            brain.control_neurons[k] = neuron;
        }
        let neurons = brain.neurons();
        match start {
            Start::Full => {
                for to in 0..neurons {
                    if !brain.learns[to] {
                        continue;
                    }
                    for from in 0..neurons {
                        if from != to && brain.can_send(from) {
                            let strength = brain.random_strength();
                            let delay = brain.random_delay();
                            all.push(Conn { from: from as u32, to: to as u32, strength, delay, born: 0, tag: 0.0, slow_tag: 0.0 });
                        }
                    }
                }
            }
            Start::Sparse => {
                for to in 0..neurons {
                    if !brain.learns[to] {
                        continue;
                    }
                    let mut linked = vec![false; neurons];
                    for _ in 0..3 {
                        let Some(from) = brain.pick_sender(to, &linked, false) else { break };
                        let strength = brain.random_strength();
                        let delay = brain.random_delay();
                        all.push(Conn { from: from as u32, to: to as u32, strength, delay, born: 0, tag: 0.0, slow_tag: 0.0 });
                        linked[from] = true;
                    }
                }
            }
        }
        brain.set_conns(all);
        brain
    }

    pub fn neurons(&self) -> usize {
        self.role.len()
    }

    pub fn connections(&self) -> usize {
        self.to.len()
    }

    /// Inner neurons that aren't an input's partner: the ones growing adds and dropping removes.
    pub fn free_inner(&self) -> Vec<usize> {
        (0..self.neurons()).filter(|&i| self.role[i] == INNER && self.partner_of[i] < 0).collect()
    }

    pub fn can_send(&self, neuron: usize) -> bool {
        self.role[neuron] != CONTROL
    }

    pub fn name(&self, neuron: usize) -> String {
        if self.role[neuron] == SENSE {
            self.input.name(neuron)
        } else if self.partner_of[neuron] >= 0 {
            format!("partner of {}", self.input.name(self.partner_of[neuron] as usize))
        } else {
            self.label[neuron].clone()
        }
    }

    /// The next free name for an inner neuron: P1, P2 for pushers and H1, H2 for holders.
    pub fn next_label(&self, holder: bool) -> String {
        let letter = if holder { 'H' } else { 'P' };
        let mut number = 1;
        loop {
            let label = format!("{letter}{number}");
            if !self.label.contains(&label) {
                return label;
            }
            number += 1;
        }
    }

    pub fn random(&mut self) -> f64 {
        self.random_state ^= self.random_state >> 12;
        self.random_state ^= self.random_state << 25;
        self.random_state ^= self.random_state >> 27;
        (self.random_state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 * (1.0 / 9007199254740992.0)
    }

    pub fn random_below(&mut self, count: usize) -> usize {
        ((self.random() * count as f64) as usize).min(count.saturating_sub(1))
    }

    /// A random number from the bell curve: mostly near 0, seldom past 2 either way.
    pub fn bell(&mut self) -> f32 {
        let a = self.random().max(1e-12);
        let b = self.random();
        ((-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()) as f32
    }

    /// How strong a single connection is in this brain, next to one in a brain where a neuron
    /// hears a dozen others. Where every neuron hears every other, a neuron has thousands of
    /// connections and each one has to be that much weaker, or everything fires flat out from the
    /// first step. What a new connection starts at, what a sprout starts at and what counts as too
    /// weak to keep are all scaled by this.
    pub fn strength_scale(&self) -> f32 {
        if self.settings.max_incoming >= 1.0 {
            return 1.0;
        }
        let senders = (0..self.neurons()).filter(|&i| self.can_send(i)).count().max(1);
        (12.0 / senders as f32).min(1.0)
    }

    pub fn random_strength(&mut self) -> f32 {
        let (low, high) = (self.settings.start_strength_min, self.settings.start_strength_max);
        (low + self.random() as f32 * (high - low)) * self.strength_scale()
    }

    pub fn random_delay(&mut self) -> u8 {
        let longest = (self.settings.max_delay_ms as usize).clamp(1, SLOTS - 1);
        1 + self.random_below(longest) as u8
    }

    /// Picks a sender for this receiver that isn't connected to it yet. `linked[i]` says whether
    /// neuron `i` already sends to it.
    pub fn pick_sender(&mut self, receiver: usize, linked: &[bool], prefer_active: bool) -> Option<usize> {
        /// Keeps a neuron that has been silent from never being picked as a sender.
        const SENDER_BASE_WEIGHT: f32 = 0.05;
        let neurons = self.neurons();
        let mut candidates = Vec::new();
        let mut total = 0.0f32;
        for from in 0..neurons {
            if from == receiver || !self.can_send(from) || linked[from] {
                continue;
            }
            let weight = if prefer_active { self.rate[from] + SENDER_BASE_WEIGHT } else { 1.0 };
            candidates.push((from, weight));
            total += weight;
        }
        if candidates.is_empty() {
            return None;
        }
        let mut at = self.random() as f32 * total;
        for (from, weight) in &candidates {
            at -= weight;
            if at <= 0.0 {
                return Some(*from);
            }
        }
        candidates.last().map(|(from, _)| *from)
    }

    /// Adds a neuron at rest with no connections, and returns its number.
    pub fn add_neuron(&mut self, role: u8, holder: bool, learns: bool, label: String) -> usize {
        let neuron = self.neurons();
        self.role.push(role);
        self.sign.push(if holder { -1.0 } else { 1.0 });
        self.learns.push(learns);
        self.partner_of.push(-1);
        self.control_of.push(-1);
        self.label.push(label);
        self.made.push(self.ticks);
        self.last_fired.push(self.ticks);
        for _ in 0..CONTROL_COUNT {
            let mix = if role == INNER && learns { (self.random() * 2.0 - 1.0) as f32 } else { 0.0 };
            self.feedback.push(mix);
        }
        self.voltage.push(self.settings.rest);
        self.charge.push(0.0);
        self.fatigue.push(0.0);
        self.drive.push(0.0);
        self.pause.push(0);
        self.pending.extend(std::iter::repeat(0.0).take(SLOTS));
        self.spikes.push(0);
        self.close_sum.push(0.0);
        self.last_spikes.push(0.0);
        self.last_close.push(0.0);
        self.signal.push(0.0);
        self.signal_mean.push(0.0);
        self.signal_size.push(0.0);
        self.rate.push(0.0);
        self.off_by.push(0.0);
        self.is_awake.push(false);
        self.stepped.push(0);
        self.pending_until.push(0);
        self.quiet_ticks.push(u16::MAX);
        self.asleep_since.push(self.clock_ms);
        self.note_mass.push(0.0);
        self.credit.clear(); // the brain has grown: these notes start afresh
        self.out_first.push(*self.out_first.last().unwrap());
        neuron
    }

    /// Takes these neurons out of the brain, with every connection to or from them.
    pub fn remove_neurons(&mut self, gone: &[usize]) {
        if gone.is_empty() {
            return;
        }
        let neurons = self.neurons();
        let mut new_number = vec![u32::MAX; neurons];
        let mut next = 0u32;
        for i in 0..neurons {
            if !gone.contains(&i) {
                new_number[i] = next;
                next += 1;
            }
        }
        let kept: Vec<Conn> = self
            .conns()
            .into_iter()
            .filter(|c| new_number[c.from as usize] != u32::MAX && new_number[c.to as usize] != u32::MAX)
            .map(|c| Conn { from: new_number[c.from as usize], to: new_number[c.to as usize], ..c })
            .collect();
        macro_rules! keep {
            ($($field:ident),*) => { $( {
                let mut index = 0;
                self.$field.retain(|_| { let stays = new_number[index] != u32::MAX; index += 1; stays });
            } )* };
        }
        keep!(role, sign, learns, partner_of, control_of, label, made, last_fired, voltage, charge, fatigue, drive,
              pause, spikes, close_sum, last_spikes, last_close, signal, signal_mean, signal_size, rate, off_by,
              is_awake, stepped, pending_until, quiet_ticks, asleep_since, note_mass);
        let mut index = 0;
        self.feedback.retain(|_| {
            let stays = new_number[index / CONTROL_COUNT] != u32::MAX;
            index += 1;
            stays
        });
        let mut index = 0;
        self.pending.retain(|_| {
            let stays = new_number[index / SLOTS] != u32::MAX;
            index += 1;
            stays
        });
        for partner in self.partner_of.iter_mut() {
            if *partner >= 0 {
                *partner = new_number[*partner as usize] as i32;
            }
        }
        for k in 0..CONTROL_COUNT {
            self.control_neurons[k] = new_number[self.control_neurons[k]] as usize;
        }
        self.credit.clear();
        self.out_first = vec![0; self.neurons() + 1];
        self.set_conns(kept);
        self.awake = (0..self.neurons() as u32).filter(|&i| self.is_awake[i as usize]).collect();
    }

    /// Makes sure this neuron is stepped from now on, until it has nothing to do again. While it
    /// slept nothing reached it, so its voltage was only leaking back to rest and its tiredness
    /// only fading. Both are brought up to date here in one go.
    pub fn wake(&mut self, neuron: usize) {
        if self.is_awake[neuron] {
            return;
        }
        let slept = self.clock_ms.saturating_sub(self.asleep_since[neuron]) as f32;
        if slept > 0.0 {
            let s = &self.settings;
            self.fatigue[neuron] *= (1.0 - 1.0 / s.fatigue_fade_ms).powf(slept);
            self.voltage[neuron] = s.rest + (self.voltage[neuron] - s.rest) * (1.0 - 1.0 / s.leak_ms).powf(slept);
        }
        self.is_awake[neuron] = true;
        self.awake.push(neuron as u32);
    }

    /// Puts neuron `to` in exactly the state neuron `from` is in, down to the pushes still on
    /// their way to it and whether it is awake.
    pub fn copy_state(&mut self, from: usize, to: usize) {
        self.voltage[to] = self.voltage[from];
        self.charge[to] = self.charge[from];
        self.fatigue[to] = self.fatigue[from];
        self.pause[to] = self.pause[from];
        self.rate[to] = self.rate[from];
        self.last_fired[to] = self.last_fired[from];
        self.spikes[to] = self.spikes[from];
        self.close_sum[to] = self.close_sum[from];
        self.stepped[to] = self.stepped[from];
        self.pending_until[to] = self.pending_until[from];
        self.asleep_since[to] = self.asleep_since[from];
        for slot in 0..SLOTS {
            self.pending[to * SLOTS + slot] = self.pending[from * SLOTS + slot];
        }
        if self.is_awake[from] && !self.is_awake[to] {
            self.is_awake[to] = true;
            self.awake.push(to as u32);
        }
    }

    /// Every connection, as a list that can be edited and handed back to `set_conns`.
    pub fn conns(&self) -> Vec<Conn> {
        let mut all = Vec::with_capacity(self.connections());
        for from in 0..self.neurons() {
            for c in self.out_first[from] as usize..self.out_first[from + 1] as usize {
                all.push(Conn {
                    from: from as u32,
                    to: self.to[c],
                    strength: self.strength[c],
                    delay: self.delay[c],
                    born: self.conn_born[c],
                    tag: self.tag[c],
                    slow_tag: self.slow_tag[c],
                });
            }
        }
        all
    }

    pub fn set_conns(&mut self, mut all: Vec<Conn>) {
        let neurons = self.neurons();
        // Grouped by sender, and in a fixed order within a sender, so that the same brain always
        // adds up the same pushes in the same order.
        all.sort_by(|a, b| (a.from, a.to).cmp(&(b.from, b.to)));
        self.out_first = vec![0; neurons + 1];
        for c in &all {
            self.out_first[c.from as usize + 1] += 1;
        }
        for i in 0..neurons {
            self.out_first[i + 1] += self.out_first[i];
        }
        self.to = all.iter().map(|c| c.to).collect();
        self.strength = all.iter().map(|c| c.strength).collect();
        self.delay = all.iter().map(|c| c.delay.clamp(1, (SLOTS - 1) as u8)).collect();
        self.conn_born = all.iter().map(|c| c.born).collect();
        self.tag = all.iter().map(|c| c.tag).collect();
        self.slow_tag = all.iter().map(|c| c.slow_tag).collect();
        let senders = (0..neurons).filter(|&i| self.can_send(i)).count();
        let possible: usize =
            (0..neurons).filter(|&i| self.learns[i]).map(|i| senders - self.can_send(i) as usize).sum();
        let learned = all.iter().filter(|c| self.learns[c.to as usize]).count();
        self.fully_linked = learned >= possible;
        self.run_cuts = cut_into_runs(&self.out_first);
        // A connection may have been given a note by hand, so every sender's notes are looked at again.
        self.quiet_ticks.iter_mut().for_each(|quiet| *quiet = 0);
    }

    /// Puts every neuron back at rest and forgets what was on its way. Strengths are untouched.
    pub fn settle(&mut self) {
        let rest = self.settings.rest;
        self.voltage.iter_mut().for_each(|v| *v = rest);
        for list in [&mut self.charge, &mut self.fatigue, &mut self.drive, &mut self.close_sum, &mut self.pending,
                     &mut self.last_spikes, &mut self.last_close, &mut self.tag, &mut self.slow_tag] {
            list.iter_mut().for_each(|v| *v = 0.0);
        }
        self.pause.iter_mut().for_each(|p| *p = 0);
        self.spikes.iter_mut().for_each(|s| *s = 0);
        self.stepped.iter_mut().for_each(|s| *s = 0);
        self.pending_until.iter_mut().for_each(|p| *p = 0);
        self.quiet_ticks.iter_mut().for_each(|q| *q = u16::MAX);
        let now = self.clock_ms;
        self.asleep_since.iter_mut().for_each(|a| *a = now);
        self.is_awake.iter_mut().for_each(|a| *a = false);
        self.awake.clear();
        self.stretch_ms = 0;
        self.last_total = 0.0;
        self.recent.clear();
        self.recent_sum = [0; CONTROL_COUNT];
    }

    /// Holds these values on the input neurons until they are replaced.
    ///
    /// A reading too small ever to fire its neuron is held as nothing at all. With the push it
    /// gives, the voltage settles below the firing point and stays there, so the rest of the brain
    /// never hears of it either way, and its neuron can be left asleep.
    pub fn set_inputs(&mut self, values: &[f32]) {
        let s = &self.settings;
        let drive = s.sense_drive;
        let least = (s.threshold - s.rest) / (s.leak_ms * drive);
        for neuron in 0..self.sense_count.min(values.len()) {
            let push = if values[neuron] > least { drive * values[neuron] } else { 0.0 };
            self.drive[neuron] = push;
            if push > 0.0 {
                self.wake(neuron);
            }
        }
    }

    /// One millisecond of every neuron that has something to do: take in the spikes arriving now,
    /// let the voltage leak and charge, and fire if it reaches the firing point.
    pub fn step_ms(&mut self) {
        let s = &self.settings;
        let (rest, threshold, reset) = (s.rest, s.threshold, s.reset);
        let (leak, fade, fatigue_fade, per_spike) = (s.leak_ms, s.input_fade_ms, s.fatigue_fade_ms, s.fatigue_per_spike);
        let (width, pause_ms) = (s.closeness_width, s.pause_ms as u8);
        let now = self.clock_ms;
        let slot = (now % SLOTS as u64) as usize;
        self.fired.clear();
        let mut index = 0;
        while index < self.awake.len() {
            let i = self.awake[index] as usize;
            let arriving = &mut self.pending[i * SLOTS + slot];
            let mut charge = self.charge[i];
            charge -= charge / fade;
            charge += *arriving;
            *arriving = 0.0;

            let mut fatigue = self.fatigue[i];
            fatigue -= fatigue / fatigue_fade;
            let mut voltage = self.voltage[i];
            let mut closeness = 0.0;
            let mut fired = false;
            if self.pause[i] > 0 {
                self.pause[i] -= 1;
                voltage = reset;
            } else {
                voltage += (rest - voltage) / leak + charge / fade + self.drive[i];
                let gap = (voltage - (threshold + fatigue)).abs();
                closeness = (1.0 - gap / width).max(0.0);
                fired = voltage >= threshold + fatigue;
            }
            if fired {
                voltage = reset;
                fatigue += per_spike;
                self.pause[i] = pause_ms;
                self.spikes[i] += 1;
                self.fired.push(i as u32);
            }
            self.close_sum[i] += closeness;
            self.stepped[i] += 1;
            // With no push on it and nothing on its way, a neuron can sleep. One that learns has
            // to be back at rest first, because how close it stays to firing is what its
            // connections' notes are made of. An input or a partner is only ever a sender, so it
            // sleeps at once and is brought up to date when it wakes.
            let idle = !fired && self.pause[i] == 0 && self.drive[i] == 0.0 && self.pending_until[i] <= now && charge.abs() < 1e-3;
            let at_rest = (voltage - rest).abs() < 1e-3 && fatigue < 1e-3;
            if idle && (at_rest || !self.learns[i]) {
                self.charge[i] = 0.0;
                self.voltage[i] = if at_rest { rest } else { voltage };
                self.fatigue[i] = if at_rest { 0.0 } else { fatigue };
                self.asleep_since[i] = now + 1;
                self.is_awake[i] = false;
                self.awake.swap_remove(index);
                continue;
            }
            self.charge[i] = charge;
            self.voltage[i] = voltage;
            self.fatigue[i] = fatigue;
            index += 1;
        }
        // A spike goes out on every connection its neuron has, and lands `delay` ms from now.
        // In the order of the neurons' numbers, so the same brain always adds up the same pushes
        // in the same order whichever neurons happen to be awake.
        self.fired.sort_unstable();
        self.clock_ms += 1;
        self.stretch_ms += 1;
        let fired = std::mem::take(&mut self.fired);
        // The output layer: each control's spikes over the last tick's worth of milliseconds.
        let window = (self.settings.tick_ms.max(1.0) as usize).min(1000);
        if self.recent.len() != window {
            self.recent = vec![[0; CONTROL_COUNT]; window];
            self.recent_sum = [0; CONTROL_COUNT];
        }
        let place = (now % window as u64) as usize;
        let mut counts = [0u16; CONTROL_COUNT];
        for &neuron in &fired {
            let control = self.control_of[neuron as usize];
            if control >= 0 {
                counts[control as usize] += 1;
            }
        }
        for k in 0..CONTROL_COUNT {
            self.recent_sum[k] = self.recent_sum[k] + counts[k] as u32 - self.recent[place][k] as u32;
        }
        self.recent[place] = counts;
        for &from in &fired {
            let from = from as usize;
            let sign = self.sign[from];
            for c in self.out_first[from] as usize..self.out_first[from + 1] as usize {
                let to = self.to[c] as usize;
                let delay = self.delay[c] as usize;
                self.pending[to * SLOTS + (slot + delay) % SLOTS] += sign * self.strength[c];
                let lands = now + delay as u64;
                if lands > self.pending_until[to] {
                    self.pending_until[to] = lands;
                }
                if !self.is_awake[to] {
                    self.wake(to);
                }
            }
        }
        self.fired = fired;
    }

    pub fn run_ms(&mut self, milliseconds: u32) {
        for _ in 0..milliseconds {
            self.step_ms();
        }
    }

    /// How much each control did in the stretch being run, 0 to 1: for a key, its spikes out of
    /// the number that counts as fully on; for a turn, the share of the fastest turn they stand
    /// for. A stretch longer or shorter than a game tick is scaled to one.
    pub fn activity(&self) -> [f32; CONTROL_COUNT] {
        let scale = self.stretch_scale();
        let mut amounts = [0.0f32; CONTROL_COUNT];
        for k in 0..CONTROL_COUNT {
            let spikes = self.spikes[self.control_neurons[k]] as f32 * scale;
            amounts[k] = (spikes / self.full_at(k)).min(1.0);
            if is_turn(CONTROLS[k]) && self.settings.turn_power != 1.0 {
                amounts[k] = amounts[k].powf(self.settings.turn_power);
            }
        }
        amounts
    }

    fn stretch_scale(&self) -> f32 {
        if self.stretch_ms == 0 { 0.0 } else { self.settings.tick_ms / self.stretch_ms as f32 }
    }

    /// What the output layer carries right now, as keys and turns: each control neuron's spikes
    /// over the last game tick's worth of milliseconds, by fixed rules. A key is held from a set
    /// number of spikes, a turn is its spikes' share of the fastest turn, and of the hotbar's slots
    /// the one with the most spikes is held, if those would hold a key. It can be read
    /// at any moment. This is the only way from the brain to the game, and it decides nothing.
    pub fn decide(&self) -> Decision {
        let mut amounts = [0.0f32; CONTROL_COUNT];
        for k in 0..CONTROL_COUNT {
            amounts[k] = (self.recent_sum[k] as f32 / self.full_at(k)).min(1.0);
            if is_turn(CONTROLS[k]) && self.settings.turn_power != 1.0 {
                amounts[k] = amounts[k].powf(self.settings.turn_power);
            }
        }
        let mut decision = Decision::default();
        let fastest = self.settings.max_turn_degrees;
        for (k, name) in CONTROLS.iter().enumerate() {
            if let Some(bit) = key_bit(name) {
                if self.recent_sum[k] as f32 >= self.settings.held_at_spikes {
                    decision.keys |= 1 << bit;
                }
            } else if *name == TURN_LEFT {
                decision.turn_yaw -= amount_to_turn(amounts[k], fastest);
            } else if *name == TURN_RIGHT {
                decision.turn_yaw += amount_to_turn(amounts[k], fastest);
            } else if *name == LOOK_UP {
                decision.turn_pitch -= amount_to_turn(amounts[k], fastest);
            } else if *name == LOOK_DOWN {
                decision.turn_pitch += amount_to_turn(amounts[k], fastest);
            }
        }
        // Of the hotbar's slots the one that fires most is held, if it fires enough to hold a key.
        let mut most = 0;
        for k in FIRST_SLOT..CONTROL_COUNT {
            if self.recent_sum[k] as f32 >= self.settings.held_at_spikes && self.recent_sum[k] > most {
                most = self.recent_sum[k];
                decision.slot = (k - FIRST_SLOT + 1) as u8;
            }
        }
        decision
    }

    /// How many quiet ticks it takes a connection's fast note to fade to nothing.
    fn tag_horizon(&self) -> u16 {
        (self.settings.tag_fade_ticks.max(1.0) * 16.0).min(60000.0) as u16
    }

    fn slow_tag_horizon(&self) -> u16 {
        (self.settings.slow_tag_fade_ticks.max(1.0) * 8.0).min(60000.0) as u16
    }

    /// Ends the stretch being run. Every connection updates the notes it keeps about itself, and
    /// the counts are kept for learning. Returns what each control did in it.
    pub fn close_stretch(&mut self) -> [f32; CONTROL_COUNT] {
        let amounts = self.activity();
        let scale = self.stretch_scale();
        let milliseconds = self.stretch_ms.max(1) as f32;
        let neurons = self.neurons();
        // A neuron that slept through part of the stretch was at rest for that part.
        let s = &self.settings;
        let close_at_rest = (1.0 - (s.rest - s.threshold).abs() / s.closeness_width).max(0.0);
        let rate_window = s.rate_window_ticks;
        let mut total = 0.0f32;
        for i in 0..neurons {
            let slept = (self.stretch_ms.saturating_sub(self.stepped[i])) as f32;
            self.last_spikes[i] = self.spikes[i] as f32 * scale;
            self.last_close[i] = (self.close_sum[i] + close_at_rest * slept) / milliseconds;
            if self.spikes[i] > 0 {
                self.last_fired[i] = self.ticks;
                self.quiet_ticks[i] = 0;
            } else {
                self.quiet_ticks[i] = self.quiet_ticks[i].saturating_add(1);
            }
            total += self.last_spikes[i];
            self.rate[i] += (self.last_spikes[i] - self.rate[i]) / rate_window;
            self.spikes[i] = 0;
            self.close_sum[i] = 0.0;
            self.stepped[i] = 0;
        }
        self.last_total = total;
        self.stretch_ms = 0;
        self.ticks += 1;

        // The fast note: how much this connection was delivering while its receiver was close to
        // firing. A holder's is negative. The slow note: how much both ends were firing together.
        // A sender that has been quiet long enough for its notes to have faded to nothing is
        // passed over.
        let tag_fade = self.settings.tag_fade_ticks.max(1.0);
        let slow_fade = self.settings.slow_tag_fade_ticks.max(1.0);
        let keep_slow = self.settings.pleasure > 0.0;
        let fully_on = self.settings.fully_on_spikes;
        let fast_horizon = self.tag_horizon();
        let slow_horizon = self.slow_tag_horizon();
        // Each run of connections is done apart from the others, so the runs can go to different
        // cores. What a run adds to its receivers' totals is kept by the run and added up afterwards
        // in the runs' own order.
        let learners: Vec<usize> = (0..neurons).filter(|&i| self.learns[i]).collect();
        let mut slot_of = vec![u32::MAX; neurons];
        for (slot, &i) in learners.iter().enumerate() {
            slot_of[i] = slot as u32;
        }
        {
            let cuts = &self.run_cuts;
            let (sign, last_spikes, last_close) = (&self.sign, &self.last_spikes, &self.last_close);
            let (quiet_ticks, out_first, to) = (&self.quiet_ticks, &self.out_first, &self.to);
            let mut tags_left: &mut [f32] = &mut self.tag;
            let mut slows_left: &mut [f32] = &mut self.slow_tag;
            let mut runs = Vec::with_capacity(cuts.len() - 1);
            for k in 0..cuts.len() - 1 {
                let length = (out_first[cuts[k + 1]] - out_first[cuts[k]]) as usize;
                let (tags, rest) = std::mem::take(&mut tags_left).split_at_mut(length);
                tags_left = rest;
                let (slows, rest) = std::mem::take(&mut slows_left).split_at_mut(length);
                slows_left = rest;
                runs.push(Mutex::new((tags, slows, vec![0.0f32; learners.len()])));
            }
            parallel::run(runs.len(), |k| {
                let mut run = runs[k].lock().unwrap();
                let (tags, slows, mass) = &mut *run;
                let base = out_first[cuts[k]] as usize;
                for from in cuts[k]..cuts[k + 1] {
                    let quiet = quiet_ticks[from];
                    let fast = quiet <= fast_horizon;
                    let slow = keep_slow && quiet <= slow_horizon;
                    if !fast && !slow {
                        continue;
                    }
                    let sent = sign[from] * NOTE_PER_SPIKE * last_spikes[from];
                    let share = sign[from] * (last_spikes[from] / fully_on).min(1.0);
                    for c in out_first[from] as usize..out_first[from + 1] as usize {
                        let receiver = to[c] as usize;
                        let at = c - base;
                        if fast {
                            tags[at] = if quiet == fast_horizon {
                                0.0
                            } else {
                                tags[at] + (sent * last_close[receiver] - tags[at]) / tag_fade
                            };
                            let slot = slot_of[receiver];
                            if slot != u32::MAX {
                                mass[slot as usize] += tags[at].abs();
                            }
                        }
                        if slow {
                            slows[at] = if quiet == slow_horizon {
                                0.0
                            } else {
                                let together = share * (last_spikes[receiver] / fully_on).min(1.0);
                                slows[at] + (together - slows[at]) / slow_fade
                            };
                        }
                    }
                }
            });
            self.note_mass.iter_mut().for_each(|mass| *mass = 0.0);
            for run in runs {
                let (_, _, mass) = run.into_inner().unwrap();
                for (slot, &i) in learners.iter().enumerate() {
                    self.note_mass[i] += mass[slot];
                }
            }
        }
        amounts
    }

    /// How much more a turn control's error counts than a key's. A turn control's first spike
    /// stands for a small share of the fastest turn, where a key's first spike is a third of
    /// fully on. Left alone, turns would learn three times slower than keys.
    fn turn_weight(&self) -> f32 {
        if self.settings.turn_weight > 0.0 {
            self.settings.turn_weight
        } else {
            self.settings.turn_spikes.powf(self.settings.turn_power - 1.0)
        }
    }

    /// The spikes in a tick at which control `k` counts as fully on.
    fn full_at(&self, k: usize) -> f32 {
        if is_turn(CONTROLS[k]) { self.settings.turn_spikes } else { self.settings.fully_on_spikes }
    }

    /// What copying asks of a neuron that is not a control, worked back from the neurons it sends
    /// to: if those should have fired more and this one pushes them, it should have fired more too.
    fn asked_of(&self, neuron: usize) -> f32 {
        let mut pull = 0.0f32;
        let mut weight = 0.0f32;
        for c in self.out_first[neuron] as usize..self.out_first[neuron + 1] as usize {
            let to = self.to[c] as usize;
            if !self.learns[to] {
                continue;
            }
            let counts = self.strength[c] * self.last_close[to];
            pull += counts * self.signal[to];
            weight += counts;
        }
        self.sign[neuron] * pull / (weight + 1.0)
    }

    /// Learning by copying. `target` is how hard the player or the teacher used each control in
    /// the stretch that just closed, and `did` is what the brain's controls did in it. Every
    /// connection into a neuron then moves by rate x what was asked of that neuron x the
    /// connection's note.
    pub fn learn_by_copying(&mut self, target: &[f32; CONTROL_COUNT], did: &[f32; CONTROL_COUNT]) {
        let rate = self.settings.copying;
        let neurons = self.neurons();
        let mut error = [0.0f32; CONTROL_COUNT];
        for k in 0..CONTROL_COUNT {
            error[k] = target[k] - did[k];
            let neuron = self.control_neurons[k];
            self.off_by[neuron] += (error[k].abs() - self.off_by[neuron]) / OFF_BY_WINDOW_TICKS;
            let weight = if is_turn(CONTROLS[k]) { self.turn_weight() } else { 1.0 };
            self.signal[neuron] = error[k] * weight;
        }

        // What is asked of the inner neurons. The inner neurons they send to still carry what was
        // asked of them last tick.
        let backward = self.settings.inner_signal < 0.5;
        let inner: Vec<usize> = (self.sense_count..neurons).filter(|&i| self.role[i] == INNER && self.learns[i]).collect();
        let mut asked = Vec::with_capacity(inner.len());
        for &i in &inner {
            asked.push(if backward {
                self.asked_of(i)
            } else {
                let mix = &self.feedback[i * CONTROL_COUNT..(i + 1) * CONTROL_COUNT];
                (0..CONTROL_COUNT).map(|k| mix[k] * self.signal[self.control_neurons[k]]).sum()
            });
        }
        for (&i, &value) in inner.iter().zip(&asked) {
            self.signal[i] = value;
            self.signal_mean[i] += (value - self.signal_mean[i]) / PULL_WINDOW_TICKS;
            self.signal_size[i] += (value.abs() - self.signal_size[i]) / PULL_WINDOW_TICKS;
        }

        if rate > 0.0 {
            let max = self.settings.max_strength;
            let horizon = self.tag_horizon();
            // What a neuron is asked for is shared out among its connections that were active.
            let share_above = self.settings.share_above.max(1e-6);
            let step: Vec<f32> = (0..neurons)
                .map(|to| if self.learns[to] { rate * self.signal[to] / (self.note_mass[to] / share_above).max(1.0) } else { 0.0 })
                .collect();
            {
                let cuts = &self.run_cuts;
                let (quiet_ticks, out_first, to, tag) = (&self.quiet_ticks, &self.out_first, &self.to, &self.tag);
                let mut left: &mut [f32] = &mut self.strength;
                let mut runs = Vec::with_capacity(cuts.len() - 1);
                for k in 0..cuts.len() - 1 {
                    let length = (out_first[cuts[k + 1]] - out_first[cuts[k]]) as usize;
                    let (mine, rest) = std::mem::take(&mut left).split_at_mut(length);
                    left = rest;
                    runs.push(Mutex::new(mine));
                }
                let step = &step;
                parallel::run(runs.len(), |k| {
                    let mut strengths = runs[k].lock().unwrap();
                    let base = out_first[cuts[k]] as usize;
                    for from in cuts[k]..cuts[k + 1] {
                        if quiet_ticks[from] >= horizon {
                            continue; // its connections' notes have faded to nothing
                        }
                        for c in out_first[from] as usize..out_first[from + 1] as usize {
                            let receiver = to[c] as usize;
                            if step[receiver] != 0.0 {
                                let strength = &mut strengths[c - base];
                                *strength = (*strength + step[receiver] * tag[c]).max(0.0).min(max);
                            }
                        }
                    }
                });
            }
            // A block type's code moves by what was asked of the inputs it drove, counting what
            // was asked of their partners too, since a partner fires whenever its input does.
            if self.settings.code_rate > 0.0 {
                let code_rate = self.settings.code_rate * rate / 0.5;
                let partners = self.has_partners();
                let inputs = self.sense_count;
                let mut input = std::mem::replace(&mut self.input, Input::new(1, 1, 1, 0));
                input.learn_codes(
                    &|index| self.asked_of(index) + if partners { self.asked_of(inputs + index) } else { 0.0 },
                    code_rate,
                );
                self.input = input;
            }
        }

        // For choosing new connections, each control's error counts relative to how much the
        // control is in use. Otherwise the turns, small and rare when a person plays, never earn
        // enough credit for a connection from the neuron that should drive them. A brain in which
        // everything is already joined to everything has no new connection to choose.
        if Settings::on(self.settings.sprouting) && !self.fully_linked {
            if self.credit.len() != CONTROL_COUNT * neurons {
                self.credit = vec![0.0; CONTROL_COUNT * neurons];
            }
            let window = self.settings.credit_window_ticks;
            for k in 0..CONTROL_COUNT {
                let relative = error[k] / self.score.either[k].max(LEAST_IN_USE) as f32;
                let credit = &mut self.credit[k * neurons..(k + 1) * neurons];
                for from in 0..neurons {
                    if self.role[from] != CONTROL {
                        let helped = relative * self.sign[from] * self.last_spikes[from];
                        credit[from] += (helped - credit[from]) / window;
                    }
                }
            }
        }
        self.score.add(target, did);
        self.learning_ticks += 1;
    }

    /// Learning from the brain's own activity. A pushing connection grows when both its ends were
    /// active in the same tick and fades otherwise. A holding connection grows while its receiver
    /// is busier than the target and shrinks while it is quieter, which keeps activity in check.
    /// It follows a fixed rule, with no idea whether what it strengthens is good.
    pub fn learn_from_own_activity(&mut self) {
        let rate = self.settings.own_activity;
        if rate <= 0.0 {
            return;
        }
        let (fade, target, max, fully_on) =
            (self.settings.own_fade, self.settings.own_target, self.settings.max_strength, self.settings.fully_on_spikes);
        // In a brain where a neuron hears thousands of others, each change is that much smaller.
        let rate = rate * self.strength_scale();
        for from in 0..self.neurons() {
            let sender = (self.last_spikes[from] / fully_on).min(1.0);
            let pushes = self.sign[from] > 0.0;
            for c in self.out_first[from] as usize..self.out_first[from + 1] as usize {
                let to = self.to[c] as usize;
                if !self.learns[to] {
                    continue;
                }
                let receiver = (self.last_spikes[to] / fully_on).min(1.0);
                let change = if pushes {
                    sender * receiver - fade * self.strength[c] / max * (1.0 - sender * receiver)
                } else {
                    sender * (receiver - target)
                };
                self.strength[c] = (self.strength[c] + rate * change).max(0.0).min(max);
            }
        }
    }

    /// Small random changes to a share of the learned connections. Alone this is slow forgetting.
    /// It is what makes one copy of a brain differ from another in an Evolution Round.
    pub fn nudge_at_random(&mut self) {
        let rate = self.settings.randomness;
        let count = self.connections();
        if rate <= 0.0 || count == 0 {
            return;
        }
        let nudges = ((count as f32 * self.settings.random_share).round() as usize).max(1);
        let max = self.settings.max_strength;
        // In a brain where a neuron hears thousands of others, each nudge is that much smaller.
        let rate = rate * self.strength_scale();
        for _ in 0..nudges {
            let c = self.random_below(count);
            let change = rate * self.bell();
            if self.learns[self.to[c] as usize] {
                self.strength[c] = (self.strength[c] + change).max(0.0).min(max);
            }
        }
    }

    /// Learning from the pleasure system, which is outside the brain. After pleasure, connections
    /// whose two ends were firing together in the last few seconds get stronger if they push and
    /// weaker if they hold. After pain, the reverse.
    pub fn learn_from_pleasure(&mut self, felt: f32) {
        let rate = self.settings.pleasure;
        if rate <= 0.0 || felt == 0.0 {
            return;
        }
        let max = self.settings.max_strength;
        for c in 0..self.to.len() {
            if self.learns[self.to[c] as usize] && self.slow_tag[c] != 0.0 {
                self.strength[c] = (self.strength[c] + rate * felt * self.slow_tag[c]).max(0.0).min(max);
            }
        }
    }

    /// How much a neuron is being pulled two ways by copying: asked to fire more and then less.
    pub fn pulled_two_ways(&self, neuron: usize) -> f32 {
        self.signal_size[neuron] - self.signal_mean[neuron].abs()
    }

    /// Spikes fired by all neurons in the last stretch, as spikes per tick.
    pub fn spikes_last_tick(&self) -> f32 {
        self.last_total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small(start: Start) -> Brain {
        Brain::new(Input::new(2, 1, 1, 1), 6, true, start, 1, Settings::default())
    }

    #[test]
    fn a_new_brain_has_the_neurons_it_was_asked_for() {
        let brain = small(Start::Full);
        let inputs = brain.sense_count;
        assert_eq!(brain.input.count_before_items(), 2 * 3 * 2 + 1 + 1 + 7);
        assert_eq!(brain.neurons(), inputs + inputs + 6 + 26);
        assert_eq!(brain.free_inner().len(), 6);
        let holders = brain.free_inner().iter().filter(|&&i| brain.sign[i] < 0.0).count();
        assert_eq!(holders, 2);
        assert_eq!(brain.name(0), "ray row 0 column 0, block in reach, code part 1");
        assert_eq!(brain.name(brain.input.count_before_items() - 1), "Hurt");
        assert_eq!(brain.name(inputs - 1), "menu slot 10 right 12 down of the pointer, how many");
        assert_eq!(brain.name(inputs), "partner of ray row 0 column 0, block in reach, code part 1");
        assert_eq!(brain.name(brain.control_neurons[0]), "Forward");
    }

    #[test]
    fn a_fully_connected_start_joins_every_sender_to_every_receiver() {
        let brain = small(Start::Full);
        // Every input, every partner and the 6 inner neurons send to 32 receivers (6 inner and 26
        // controls), less the 6 an inner neuron would have to itself, plus one fixed wire an input.
        let inputs = brain.sense_count;
        assert_eq!(brain.connections(), (2 * inputs + 6) * 32 - 6 + inputs);
        let all = brain.conns();
        assert!(all.iter().all(|c| brain.role[c.to as usize] != SENSE), "nothing feeds an input");
        assert!(all.iter().all(|c| brain.role[c.from as usize] != CONTROL), "a control feeds nothing");
    }

    #[test]
    fn a_sparse_start_gives_three_connections_to_each_neuron_that_learns() {
        let brain = small(Start::Sparse);
        assert_eq!(brain.connections(), 32 * 3 + brain.sense_count);
    }

    /// The numbers worked through by hand in the walk-through: a push of 6 every millisecond
    /// takes a rested neuron from -70 to -64.0, -58.3 and -52.9, where it fires, and it fires 7
    /// times in its first 50 ms, at 3, 9, 16, 23, 30, 38 and 46.
    #[test]
    fn an_input_reading_one_fires_as_it_did_in_the_first_brain() {
        let mut brain = small(Start::Sparse);
        brain.set_conns(Vec::new());
        let mut values = vec![0.0f32; brain.sense_count];
        values[5] = 1.0;
        brain.set_inputs(&values);
        let mut fired_at = Vec::new();
        for ms in 1..=50 {
            let before = brain.spikes[5];
            brain.step_ms();
            if ms == 1 {
                assert!((brain.voltage[5] + 64.0).abs() < 1e-4);
            }
            if ms == 2 {
                assert!((brain.voltage[5] + 58.3).abs() < 1e-4);
            }
            if brain.spikes[5] > before {
                fired_at.push(ms);
            }
        }
        assert_eq!(fired_at, vec![3, 9, 16, 23, 30, 38, 46]);
    }

    #[test]
    fn a_spike_arrives_after_its_delay_and_a_holder_pulls_down() {
        let mut brain = small(Start::Sparse);
        let forward = brain.control_neurons[0] as u32;
        let jump = brain.control_neurons[1] as u32;
        let partner = (brain.sense_count + 5) as u32;
        // Input 5 pushes Forward after 7 ms. Its partner, a holder, holds Jump back after 3 ms.
        brain.set_conns(vec![
            Conn { from: 5, to: partner, strength: 60.0, delay: 1, born: 0, tag: 0.0, slow_tag: 0.0 },
            Conn { from: 5, to: forward, strength: 48.4, delay: 7, born: 0, tag: 0.0, slow_tag: 0.0 },
            Conn { from: partner, to: jump, strength: 20.0, delay: 3, born: 0, tag: 0.0, slow_tag: 0.0 },
        ]);
        let mut values = vec![0.0f32; brain.sense_count];
        values[5] = 1.0;
        brain.set_inputs(&values);
        brain.run_ms(9); // the input fired at 3, so nothing has reached Forward yet
        assert_eq!(brain.charge[forward as usize], 0.0);
        brain.step_ms(); // the 10th millisecond: 3 + 7
        assert!((brain.charge[forward as usize] - 48.4).abs() < 1e-4);
        brain.step_ms();
        brain.step_ms(); // one push of 48.4 fires a rested neuron on its second millisecond
        assert_eq!(brain.spikes[forward as usize], 1);
        assert!(brain.voltage[jump as usize] < -70.0, "the holder pulled Jump below rest");
    }

    #[test]
    fn spikes_become_keys_degrees_and_a_slot_by_fixed_rules() {
        let mut brain = small(Start::Sparse);
        brain.run_ms(50);
        brain.recent_sum = [0; CONTROL_COUNT];
        brain.recent_sum[..7].copy_from_slice(&[3, 1, 0, 0, 1, 0, 2]);
        let decision = brain.decide();
        assert_eq!(decision.keys, 1, "Forward held with 3 spikes, Jump not with 1");
        assert_eq!(decision.slot, 0, "no slot asked for, so the one in hand stays");
        brain.recent_sum[CONTROLS.iter().position(|name| *name == "Pick block").unwrap()] = 2;
        brain.recent_sum[FIRST_SLOT] = 1;
        assert_eq!((brain.decide().keys, brain.decide().slot), (1 | 1 << 12, 0), "one spike holds no slot");
        brain.recent_sum[FIRST_SLOT + 2] = 2;
        brain.recent_sum[FIRST_SLOT + 5] = 4;
        brain.recent_sum[FIRST_SLOT + 8] = 4;
        assert_eq!(brain.decide().slot, 6, "the slot with the most spikes, and of two alike the first");
        assert!((decision.turn_yaw - 10.0 / 9.0).abs() < 1e-4);
        assert!((decision.turn_pitch - 40.0 / 9.0).abs() < 1e-4);
    }

    #[test]
    fn copying_strengthens_an_active_pusher_and_weakens_an_active_holder() {
        let mut brain = small(Start::Sparse);
        let jump = brain.control_neurons[1] as u32;
        let partner = (brain.sense_count + 7) as u32;
        brain.set_conns(vec![
            Conn { from: 7, to: partner, strength: 60.0, delay: 1, born: 0, tag: 0.0, slow_tag: 0.0 },
            Conn { from: 7, to: jump, strength: 5.0, delay: 2, born: 0, tag: 0.0, slow_tag: 0.0 },
            Conn { from: partner, to: jump, strength: 5.0, delay: 2, born: 0, tag: 0.0, slow_tag: 0.0 },
            Conn { from: 3, to: jump, strength: 5.0, delay: 2, born: 0, tag: 0.0, slow_tag: 0.0 },
        ]);
        let mut values = vec![0.0f32; brain.sense_count];
        values[7] = 1.0;
        brain.set_inputs(&values);
        brain.run_ms(50);
        let did = brain.close_stretch();
        let mut target = [0.0f32; CONTROL_COUNT];
        target[1] = 1.0; // the teacher jumped
        brain.learn_by_copying(&target, &did);
        let all = brain.conns();
        let strength = |from: u32| all.iter().find(|c| c.from == from && c.to == jump).unwrap().strength;
        assert!(strength(7) > 5.0, "the active pusher grew");
        assert!(strength(partner) < 5.0, "the active holder shrank");
        assert_eq!(strength(3), 5.0, "a silent sender is not touched");
    }

    #[test]
    fn removing_a_neuron_keeps_everything_else_joined_up() {
        let mut brain = small(Start::Full);
        let before = brain.connections();
        let gone = brain.free_inner()[0];
        let touching = brain.conns().iter().filter(|c| c.from as usize == gone || c.to as usize == gone).count();
        brain.remove_neurons(&[gone]);
        assert_eq!(brain.neurons(), 2 * brain.sense_count + 6 + 26 - 1);
        assert_eq!(brain.connections(), before - touching);
        assert_eq!(brain.name(brain.control_neurons[6]), "Look down");
        assert_eq!(brain.partner_of[brain.sense_count], 0);
        brain.run_ms(50); // and it still runs
    }

    #[test]
    fn the_match_score_is_overlap_over_either() {
        let mut score = Score::default();
        for _ in 0..5000 {
            let (mut you, mut brain) = ([0.0; CONTROL_COUNT], [0.0; CONTROL_COUNT]);
            (you[0], brain[0]) = (1.0, 0.5);
            (you[FIRST_SLOT], brain[FIRST_SLOT]) = (1.0, 1.0);
            score.add(&you, &brain);
        }
        assert!((score.matched() - 0.5).abs() < 0.01, "the slot in hand doesn't count toward the whole");
        assert!((score.matched_control(FIRST_SLOT) - 1.0).abs() < 0.01);
        assert_eq!(score.matched_control(1), -1.0);
    }
}
