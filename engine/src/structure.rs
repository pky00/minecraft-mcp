//! Upkeep: the slow clock that changes the wiring. Each part is a switch.
//!
//! | Word      | What it does          |
//! |-----------|-----------------------|
//! | Balancing | turns a neuron's inputs up or down so it neither falls silent nor fires flat out |
//! | Pruning   | removes a connection  |
//! | Sprouting | adds a connection     |
//! | Growing   | adds neurons: by splitting, by pairing, or one at a time |
//! | Dropping  | removes a neuron      |

use crate::brain::{Brain, Conn, CONTROL, CONTROL_COUNT, INNER};
use crate::settings::Settings;

/// What one round of rewiring did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rewired {
    pub turned_up: usize,
    pub turned_down: usize,
    pub pruned: usize,
    pub sprouted: usize,
}

/// For a control: the neuron not yet connected to it that would have helped it most, if that is
/// enough to be worth a connection.
fn most_credited_sender(brain: &Brain, receiver: usize, linked: &[bool]) -> Option<usize> {
    let neurons = brain.neurons();
    let control = brain.control_of[receiver];
    if control < 0 || brain.credit.len() != CONTROL_COUNT * neurons {
        return None;
    }
    let mut best = None;
    let mut most = brain.settings.credit_worth;
    for from in 0..neurons {
        // Credit per spike: how far off the control is, on average, at the moments this neuron
        // fires. Plain credit goes to whichever neuron fires most, since a neuron that is always
        // active is active whenever the control is off. One that fires seldom, but just when the
        // control is needed, is the one worth a connection.
        let credit = brain.credit[control as usize * neurons + from] / brain.rate[from].max(brain.settings.quiet_rate);
        if credit > most && brain.can_send(from) && !linked[from] && from != receiver {
            most = credit;
            best = Some(from);
        }
    }
    best
}

/// Balancing, pruning and sprouting, each if it is switched on. `matched[k]` is how well control
/// `k` has been following the player, or -1 if that is not known.
pub fn rewire(brain: &mut Brain, matched: &[f64; CONTROL_COUNT]) -> Rewired {
    let mut s = brain.settings.clone();
    let neurons = brain.neurons();
    let scale = brain.strength_scale();
    s.prune_below *= scale;
    s.sprout_strength *= scale;
    let mut did = Rewired::default();
    let mut all = brain.conns();

    // Balancing. A neuron that never fires can't learn, and one that never stops says nothing.
    if Settings::on(s.balancing) {
        let mut scale = vec![1.0f32; neurons];
        for i in 0..neurons {
            if brain.role[i] != INNER || !brain.learns[i] {
                continue;
            }
            if brain.rate[i] < s.quiet_rate {
                scale[i] = 1.0 + s.balance_step;
                did.turned_up += 1;
            } else if brain.rate[i] > s.busy_rate {
                scale[i] = 1.0 - s.balance_step;
                did.turned_down += 1;
            }
        }
        for c in all.iter_mut() {
            if scale[c.to as usize] != 1.0 && brain.sign[c.from as usize] > 0.0 {
                c.strength = (c.strength * scale[c.to as usize]).min(s.max_strength);
            }
        }
    }

    // Pruning: a connection that is past its trial and still weak goes.
    if Settings::on(s.pruning) {
        let before = all.len();
        all.retain(|c| {
            let on_trial = brain.plastic_ticks - c.born <= s.trial_ticks as i64;
            let fixed_wiring = !brain.learns[c.to as usize];
            on_trial || fixed_wiring || c.strength >= s.prune_below
        });
        did.pruned = before - all.len();
    }

    // Sprouting: a control that keeps being wrong, or an inner neuron that stays silent, tries a
    // new sender. Senders that have been active are the likelier pick.
    if Settings::on(s.sprouting) {
        let receivers: Vec<usize> = (0..neurons).filter(|&i| brain.learns[i]).collect();
        let mut senders_of: Vec<Vec<u32>> = vec![Vec::new(); neurons];
        for c in &all {
            if brain.learns[c.to as usize] {
                senders_of[c.to as usize].push(c.from);
            }
        }
        let possible = (0..neurons).filter(|&i| brain.can_send(i)).count();
        for to in receivers {
            let incoming = senders_of[to].len();
            let room = possible - if brain.can_send(to) { 1 } else { 0 };
            if incoming >= room || (s.max_incoming >= 1.0 && incoming >= s.max_incoming as usize) {
                continue;
            }
            let mut linked = vec![false; neurons];
            for &from in &senders_of[to] {
                linked[from as usize] = true;
            }
            // A control first takes the neuron that would have helped it most. Failing that, like
            // an inner neuron, it tries one at random now and then, favouring the active ones.
            let mut from = most_credited_sender(brain, to, &linked);
            if from.is_none() {
                let mut wants = brain.rate[to] < s.quiet_rate;
                if brain.role[to] == CONTROL {
                    // A control wants a new sender while it matches the player poorly. Its average
                    // error alone would pass over a control that is seldom used but wrong
                    // whenever it is, which is what turning looks like when a person does it.
                    let known = matched[brain.control_of[to] as usize];
                    wants = if known >= 0.0 { known < s.good_enough_match as f64 } else { brain.off_by[to] > 0.05 };
                }
                if !wants || brain.random() >= s.sprout_chance as f64 {
                    continue;
                }
                from = brain.pick_sender(to, &linked, true);
            }
            let Some(from) = from else { continue };
            let delay = brain.random_delay();
            all.push(Conn {
                from: from as u32,
                to: to as u32,
                strength: s.sprout_strength,
                delay,
                born: brain.plastic_ticks,
                tag: 0.0,
                slow_tag: 0.0,
            });
            did.sprouted += 1;
        }
    }
    brain.set_conns(all);
    did
}

/// Whether new neurons are joined to everything, as in a brain that started fully connected, or
/// to a few neurons at random, as in one that started sparse. A limit on incoming connections is
/// the sign of a sparse brain.
fn joins_everything(brain: &Brain) -> bool {
    brain.settings.max_incoming < 1.0
}

/// Connections into a new neuron: from every neuron that may send, or from three at random.
fn new_incoming(brain: &mut Brain, neuron: usize) -> Vec<(u32, f32, u8)> {
    let neurons = brain.neurons();
    let mut incoming = Vec::new();
    if joins_everything(brain) {
        for from in 0..neurons {
            if from != neuron && brain.can_send(from) {
                incoming.push((from as u32, brain.random_strength(), brain.random_delay()));
            }
        }
    } else {
        let mut linked = vec![false; neurons];
        for _ in 0..3 {
            let Some(from) = brain.pick_sender(neuron, &linked, false) else { break };
            linked[from] = true;
            incoming.push((from as u32, brain.random_strength(), brain.random_delay()));
        }
    }
    incoming
}

/// The neurons a new neuron sends to: every neuron that learns, or two at random with room.
fn new_outgoing(brain: &mut Brain, neuron: usize, all: &[Conn]) -> Vec<(u32, u8)> {
    let neurons = brain.neurons();
    let mut receivers: Vec<usize> = (0..neurons).filter(|&to| to != neuron && brain.learns[to]).collect();
    if !joins_everything(brain) {
        let mut incoming = vec![0usize; neurons];
        for c in all {
            incoming[c.to as usize] += 1;
        }
        receivers.retain(|&to| incoming[to] < brain.settings.max_incoming as usize);
        let mut picked = Vec::new();
        for _ in 0..2 {
            if receivers.is_empty() {
                break;
            }
            picked.push(receivers.remove(brain.random_below(receivers.len())));
        }
        receivers = picked;
    }
    receivers.into_iter().map(|to| (to as u32, brain.random_delay())).collect()
}

/// Growing one neuron at a time: a pusher or a holder by chance. Its outgoing connections start
/// weak and on trial, so a new neuron can't upset what works. Returns the new neurons' names.
pub fn grow_single(brain: &mut Brain, count: usize) -> Vec<String> {
    let mut names = Vec::new();
    for _ in 0..count {
        let holder = brain.random() < brain.settings.holder_share as f64;
        let label = brain.next_label(holder);
        let neuron = brain.add_neuron(INNER, holder, true, label.clone());
        let mut all = brain.conns();
        let born = brain.plastic_ticks;
        for (from, strength, delay) in new_incoming(brain, neuron) {
            all.push(Conn { from, to: neuron as u32, strength, delay, born, tag: 0.0, slow_tag: 0.0 });
        }
        let weak = brain.settings.sprout_strength * brain.strength_scale();
        for (to, delay) in new_outgoing(brain, neuron, &all) {
            all.push(Conn { from: neuron as u32, to, strength: weak, delay, born, tag: 0.0, slow_tag: 0.0 });
        }
        brain.set_conns(all);
        names.push(label);
    }
    names
}

/// Growing by pairing: a pusher and a holder made together with the same connections in and the
/// same connections out. They hear the same things, so they fire together, and their push and
/// hold arrive together and cancel. Adding the pair changes nothing at first. Learning then grows
/// one side or the other at each neuron they send to.
pub fn grow_pair(brain: &mut Brain) -> (String, String) {
    let pusher_label = brain.next_label(false);
    let pusher = brain.add_neuron(INNER, false, true, pusher_label.clone());
    let holder_label = brain.next_label(true);
    let holder = brain.add_neuron(INNER, true, true, holder_label.clone());
    let mut all = brain.conns();
    let born = brain.plastic_ticks;
    // Neither hears the other, or they would stop firing together.
    let incoming: Vec<_> = new_incoming(brain, pusher).into_iter().filter(|(from, _, _)| *from as usize != holder).collect();
    let outgoing: Vec<_> = new_outgoing(brain, pusher, &all).into_iter().filter(|(to, _)| *to as usize != holder).collect();
    let weak = brain.settings.sprout_strength * brain.strength_scale();
    for twin in [pusher, holder] {
        for &(from, strength, delay) in &incoming {
            all.push(Conn { from, to: twin as u32, strength, delay, born, tag: 0.0, slow_tag: 0.0 });
        }
        for &(to, delay) in &outgoing {
            all.push(Conn { from: twin as u32, to, strength: weak, delay, born, tag: 0.0, slow_tag: 0.0 });
        }
    }
    brain.set_conns(all);
    (pusher_label, holder_label)
}

/// Growing by splitting: one inner neuron becomes two. The copy takes every incoming connection
/// at full strength and the original's voltage and tiredness, so both fire exactly as the one
/// did. Every outgoing strength is halved on both, and two spikes of half strength arriving
/// together equal one of full strength, so the neurons they send to notice no difference. The
/// copy's incoming strengths are then nudged a little at random, because two identical neurons
/// would get identical nudges from learning and stay twins for ever.
///
/// The neuron that splits is the one being pulled two ways the most: asked by copying to fire
/// more and then less. With nothing to go on, it is the busiest. Returns the two names, or None if
/// there is no inner neuron to split.
pub fn grow_split(brain: &mut Brain) -> Option<(String, String)> {
    let candidates = brain.free_inner();
    let mut original = *candidates.first()?;
    let mut best = (f32::MIN, f32::MIN);
    for &i in &candidates {
        let key = (brain.pulled_two_ways(i), brain.rate[i]);
        if key > best {
            best = key;
            original = i;
        }
    }
    let holder = brain.sign[original] < 0.0;
    let label = brain.next_label(holder);
    let copy = brain.add_neuron(INNER, holder, true, label.clone());
    // The copy starts in the same state, down to the pushes still on their way to it.
    brain.copy_state(original, copy);
    let jitter = brain.settings.split_jitter;
    let max = brain.settings.max_strength;
    let now = brain.plastic_ticks;
    let mut all = brain.conns();
    let mut added = Vec::new();
    for c in all.iter_mut() {
        if c.to as usize == original {
            let nudged = (c.strength * (1.0 + jitter * brain.bell())).max(0.0).min(max);
            added.push(Conn { to: copy as u32, strength: nudged, ..*c });
        }
        if c.from as usize == original {
            // Half each, and a fresh trial: a halved connection may now be weak enough to prune,
            // and it should get the chance to grow back first.
            c.strength /= 2.0;
            c.born = now;
            added.push(Conn { from: copy as u32, ..*c });
        }
    }
    all.extend(added);
    brain.set_conns(all);
    Some((brain.label[original].clone(), label))
}

/// Dropping: an inner neuron goes when nobody listens to it any more, or when it has not fired
/// for a long time. Returns the names of the neurons dropped.
pub fn drop_idle(brain: &mut Brain) -> Vec<String> {
    let silent_for = brain.settings.drop_silent_ticks as i64;
    let trial = brain.settings.trial_ticks as i64;
    let mut gone = Vec::new();
    for i in brain.free_inner() {
        let age = brain.ticks - brain.made[i];
        let listeners = (brain.out_first[i + 1] - brain.out_first[i]) as usize;
        let nobody_listens = listeners == 0 && age > trial;
        let never_speaks = age >= silent_for && brain.ticks - brain.last_fired[i] >= silent_for;
        if nobody_listens || never_speaks {
            gone.push(i);
        }
    }
    let names: Vec<String> = gone.iter().map(|&i| brain.label[i].clone()).collect();
    brain.remove_neurons(&gone);
    names
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Start;
    use crate::inputs::Input;

    fn brain(start: Start) -> Brain {
        let mut settings = Settings::default();
        if start == Start::Sparse {
            settings.max_incoming = 12.0;
        }
        Brain::new(Input::new(2, 1, 1, 1), 6, true, start, 3, settings)
    }

    /// Runs the brain on a steady input and returns every control's spikes in each of the ticks.
    fn answers(brain: &mut Brain, ticks: usize) -> Vec<[u32; CONTROL_COUNT]> {
        let mut values = vec![0.0f32; brain.sense_count];
        values[1] = 0.6;
        values[5] = 1.0;
        values[10] = 0.4;
        brain.set_inputs(&values);
        let mut out = Vec::new();
        for _ in 0..ticks {
            brain.run_ms(50);
            let mut spikes = [0u32; CONTROL_COUNT];
            for k in 0..CONTROL_COUNT {
                spikes[k] = brain.spikes[brain.control_neurons[k]];
            }
            out.push(spikes);
            brain.close_stretch();
        }
        out
    }

    #[test]
    fn pruning_removes_only_weak_connections_past_their_trial() {
        let mut brain = brain(Start::Full);
        let mut all = brain.conns();
        let learned: Vec<usize> = (0..all.len()).filter(|&c| brain.learns[all[c].to as usize]).collect();
        // What is too weak to keep goes by how many others a neuron hears.
        let weak = brain.settings.prune_below * brain.strength_scale() * 0.5;
        assert!(all[learned[2]].strength > 2.0 * weak, "the rest are strong enough");
        all[learned[0]].strength = weak; // weak and old: goes
        all[learned[1]].strength = weak; // weak but new: stays
        all[learned[1]].born = 1000;
        all[0].strength = weak; // a fixed wire: stays whatever its strength
        brain.set_conns(all);
        brain.plastic_ticks = 1000;
        brain.settings.sprouting = 0.0;
        let before = brain.connections();
        let did = rewire(&mut brain, &[-1.0; CONTROL_COUNT]);
        assert_eq!(did.pruned, 1);
        assert_eq!(brain.connections(), before - 1);
    }

    #[test]
    fn with_pruning_switched_off_nothing_is_removed() {
        let mut brain = brain(Start::Full);
        let mut all = brain.conns();
        for c in all.iter_mut() {
            c.strength = 0.01;
        }
        brain.set_conns(all);
        brain.plastic_ticks = 5000;
        brain.settings.pruning = 0.0;
        let before = brain.connections();
        assert_eq!(rewire(&mut brain, &[-1.0; CONTROL_COUNT]).pruned, 0);
        assert_eq!(brain.connections(), before);
    }

    #[test]
    fn a_split_changes_nothing_the_brain_does_until_the_twins_drift() {
        let mut one = brain(Start::Full);
        let mut two = one.clone();
        two.settings.split_jitter = 0.0;
        answers(&mut one, 3);
        answers(&mut two, 3);
        let (original, copy) = grow_split(&mut two).unwrap();
        assert_ne!(original, copy);
        assert_eq!(two.neurons(), one.neurons() + 1);
        // With no nudge to the copy, the two brains answer the same from here on.
        assert_eq!(answers(&mut one, 6), answers(&mut two, 6));
        // The outgoing strengths were halved, so the pair together push as the one did.
        let i = two.label.iter().position(|l| *l == original).unwrap();
        let j = two.label.iter().position(|l| *l == copy).unwrap();
        let out = |n: usize| -> f32 { (two.out_first[n]..two.out_first[n + 1]).map(|c| two.strength[c as usize]).sum() };
        assert!((out(i) - out(j)).abs() < 1e-3);
    }

    #[test]
    fn a_split_with_its_nudge_gives_twins_that_are_not_identical() {
        let mut brain = brain(Start::Full);
        let (original, copy) = grow_split(&mut brain).unwrap();
        let i = brain.label.iter().position(|l| *l == original).unwrap() as u32;
        let j = brain.label.iter().position(|l| *l == copy).unwrap() as u32;
        let all = brain.conns();
        let into = |n: u32| -> Vec<f32> { all.iter().filter(|c| c.to == n).map(|c| c.strength).collect() };
        assert_eq!(into(i).len(), into(j).len());
        assert_ne!(into(i), into(j));
    }

    #[test]
    fn a_pair_changes_nothing_the_brain_does_at_first() {
        let mut one = brain(Start::Full);
        let mut two = one.clone();
        answers(&mut one, 3);
        answers(&mut two, 3);
        let (pusher, holder) = grow_pair(&mut two);
        assert_eq!((pusher.as_str(), holder.as_str()), ("P5", "H3"));
        assert_eq!(two.neurons(), one.neurons() + 2);
        assert_eq!(answers(&mut one, 6), answers(&mut two, 6));
    }

    #[test]
    fn growing_singly_adds_neurons_joined_as_the_brain_is() {
        let mut full = brain(Start::Full);
        let (before, neurons, senders) = (full.connections(), full.neurons(), 2 * full.sense_count + 6);
        let names = grow_single(&mut full, 2);
        assert_eq!(names.len(), 2);
        assert_eq!(full.neurons(), neurons + 2);
        // Each new neuron hears every sender and is heard by every neuron that learns.
        assert!(full.connections() > before + 2 * (senders + 13));

        let mut sparse = brain(Start::Sparse);
        let before = sparse.connections();
        grow_single(&mut sparse, 1);
        assert_eq!(sparse.connections(), before + 3 + 2);
    }

    #[test]
    fn a_neuron_nobody_listens_to_is_dropped_and_a_silent_one_too() {
        let mut brain = brain(Start::Full);
        let free = brain.free_inner();
        let (deaf_to, silent) = (free[0], free[1]);
        let mut all = brain.conns();
        all.retain(|c| c.from as usize != deaf_to);
        brain.set_conns(all);
        brain.ticks = 20000;
        for i in 0..brain.neurons() {
            brain.last_fired[i] = 19990;
        }
        brain.last_fired[silent] = 100;
        let names = drop_idle(&mut brain);
        assert_eq!(names, vec!["P1".to_string(), "P2".to_string()]);
        assert_eq!(brain.free_inner().len(), 4);
        brain.run_ms(50);
    }
}
