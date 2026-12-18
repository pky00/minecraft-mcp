//! Evolution Rounds.
//!
//! Plasticity changes one brain while it lives. An Evolution Round chooses between brains from
//! outside. It takes one brain, makes many copies, lets each copy live the same stretch of play in
//! the same practice worlds with whatever plasticity is switched on, scores them, and keeps the
//! best. Nobody has to work out which action earned a log: a copy whose changes made it aim or
//! walk better ends with more logs, and that is all that is counted.
//!
//! The copies differ only through randomness, so with no randomness switched on every copy is the
//! same brain. Copy 0 is the yardstick: the parent as it is, with all plasticity off. It wins every
//! tie, so a round never keeps a change that did not help.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use crate::brain::Brain;
use crate::practice::Practice;
use crate::session::{play, Session};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Criterion {
    /// The most logs chopped.
    Logs,
    /// The most pleasure felt, as the pleasure system counts it.
    Pleasure,
}

/// How one copy did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Score {
    pub logs: i32,
    pub felt: f64,
}

impl Score {
    pub fn by(&self, criterion: Criterion) -> f64 {
        match criterion {
            Criterion::Logs => self.logs as f64,
            Criterion::Pleasure => self.felt,
        }
    }
}

pub struct Round {
    /// The brain that is kept, as it was when its play ended.
    pub winner: Brain,
    /// Which copy it was. 0 is the unchanged parent.
    pub winner_copy: usize,
    pub scores: Vec<Score>,
}

/// One copy's life: the same worlds and the same length of play for every copy.
fn live_a_round(brain: Brain, worlds: &[u64], ticks: i64) -> (Score, Brain) {
    let mut score = Score::default();
    let mut session = Session::new(brain);
    for &seed in worlds {
        let mut world = Practice::new(seed);
        session.brain.settle();
        if session.new_world(&world.view()).is_err() {
            break;
        }
        let outcome = play(&mut session, &mut world, ticks);
        score.logs += outcome.logs;
        score.felt += outcome.felt;
    }
    (score, session.brain)
}

/// Runs one round. `round` only makes this round's copies differ from another round's.
pub fn evolution_round(parent: &Brain, copies: usize, worlds: &[u64], ticks: i64, criterion: Criterion, threads: usize, round: u64) -> Round {
    let copies = copies.max(1);
    let next = AtomicUsize::new(0);
    let scores = Mutex::new(vec![Score::default(); copies]);
    // Each thread keeps only the best copy it has run, so a thousand brains are never held at once.
    let bests: Mutex<Vec<(usize, Score, Brain)>> = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..threads.clamp(1, copies) {
            scope.spawn(|| {
                let mut best: Option<(usize, Score, Brain)> = None;
                loop {
                    let copy = next.fetch_add(1, Ordering::Relaxed);
                    if copy >= copies {
                        break;
                    }
                    let mut brain = parent.clone();
                    if copy == 0 {
                        brain.settings.plasticity = 0.0;
                    } else {
                        // Its own run of random numbers, so its random changes are its own.
                        brain.random_state ^= (round.wrapping_mul(0x9E37_79B9_7F4A_7C15))
                            ^ (copy as u64).wrapping_mul(0xD134_2543_DE82_EF95);
                        brain.random();
                    }
                    let (score, mut after) = live_a_round(brain, worlds, ticks);
                    if copy == 0 {
                        after.settings.plasticity = parent.settings.plasticity;
                    }
                    scores.lock().unwrap()[copy] = score;
                    let better = match &best {
                        None => true,
                        Some((_, held, _)) => score.by(criterion) > held.by(criterion),
                    };
                    if better {
                        best = Some((copy, score, after));
                    }
                }
                if let Some(best) = best {
                    bests.lock().unwrap().push(best);
                }
            });
        }
    });
    let scores = scores.into_inner().unwrap();
    let mut bests = bests.into_inner().unwrap();
    // The best score wins, and of equal scores the lowest copy, so the unchanged parent wins a tie.
    bests.sort_by(|a, b| b.1.by(criterion).partial_cmp(&a.1.by(criterion)).unwrap().then(a.0.cmp(&b.0)));
    let top = scores.iter().map(|score| score.by(criterion)).fold(f64::MIN, f64::max);
    let winner_copy = scores.iter().position(|score| score.by(criterion) >= top).unwrap_or(0);
    let (_, _, winner) = bests.into_iter().find(|(copy, _, _)| *copy == winner_copy).expect("the winner was kept by its thread");
    Round { winner, winner_copy, scores }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Start;
    use crate::inputs::Input;
    use crate::settings::Settings;

    fn parent(randomness: f32) -> Brain {
        let mut settings = Settings::default();
        settings.randomness = randomness;
        settings.random_share = 0.2;
        settings.max_incoming = 12.0;
        Brain::new(Input::new(32, 18, 1, 4), 2, false, Start::Sparse, 4, settings)
    }

    #[test]
    fn with_no_randomness_every_copy_is_the_same_brain_and_the_parent_is_kept() {
        let round = evolution_round(&parent(0.0), 6, &[11], 80, Criterion::Logs, 3, 1);
        assert_eq!(round.winner_copy, 0);
        assert!(round.scores.iter().all(|score| *score == round.scores[0]));
    }

    #[test]
    fn with_randomness_the_copies_come_out_different_brains() {
        let before = parent(5.0);
        let round = evolution_round(&before, 5, &[11], 80, Criterion::Pleasure, 2, 1);
        assert_eq!(round.scores.len(), 5);
        // Copy 0 is the unchanged parent: run again alone, it scores the same.
        let mut yardstick = before.clone();
        yardstick.settings.plasticity = 0.0;
        assert_eq!(live_a_round(yardstick, &[11], 80).0, round.scores[0]);
        // A copy with randomness on ends with different strengths from its parent.
        let mut copy = before.clone();
        copy.random_state ^= 1;
        let (_, after) = live_a_round(copy, &[11], 80);
        assert_ne!(after.strength, before.strength);
    }

    #[test]
    fn the_same_round_gives_the_same_result_however_many_threads_run_it() {
        let brain = parent(5.0);
        let one = evolution_round(&brain, 6, &[11, 12], 60, Criterion::Pleasure, 1, 7);
        let four = evolution_round(&brain, 6, &[11, 12], 60, Criterion::Pleasure, 4, 7);
        assert_eq!(one.scores, four.scores);
        assert_eq!(one.winner_copy, four.winner_copy);
        assert_eq!(one.winner.strength, four.winner.strength);
    }
}
