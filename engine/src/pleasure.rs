//! The pleasure system. It sits outside the brain: ordinary code that watches each record and
//! gives one number a tick, from pain (below 0) to pleasure (above 0). It is not neurons, so what
//! a brain is made to want can be read here and changed.
//!
//! What sets it off, and by how much, is in the settings that start with `pleasure_`:
//! - a log breaking is pleasure;
//! - losing health is pain;
//! - a log coming nearer than it has been is a little pleasure, counted as net progress only, so
//!   walking towards a tree and away again earns nothing the second time;
//! - the crosshair landing on a log is a little pleasure, once for each log.
//!
//! In the practice world a breaking log is known for certain. In the game the records don't say
//! that a block broke, so it is worked out: the crosshair stayed on a log for several ticks with
//! attack held and the player still, and then the log was no longer there. Standing still is
//! asked for so that flicking the view off a log can't pass for breaking it. A reward that can be
//! had that cheaply gets farmed.

use crate::look::look;
use crate::practice::Happened;
use crate::record::*;
use crate::settings::Settings;

/// Ticks with no log in view after which the nearest-so-far is forgotten.
const FORGET_AFTER_TICKS: i32 = 40;
/// The player counts as not having moved or turned between two records within these.
const STILL_BLOCKS: f32 = 0.1;
const STILL_DEGREES: f32 = 0.5;
/// A log has to have been worked on for this many ticks before its vanishing counts as a break.
const LEAST_MINING_TICKS: i32 = 4;

#[derive(Clone, Debug, Default)]
pub struct Pleasure {
    last: Option<TickFixed>,
    was_on_log: bool,
    /// Ticks in a row the crosshair has been on the same log with attack held and the player still.
    mining_ticks: i32,
    /// The nearest a log has been on this approach.
    nearest_so_far: Option<f32>,
    rewarded_this_log: bool,
    unseen_ticks: i32,
    /// Everything felt so far, added up.
    pub total: f64,
    /// Logs known or worked out to have broken.
    pub logs: i32,
    /// Health points lost.
    pub hurt: f32,
}

impl Pleasure {
    /// The next record doesn't follow on from the last one, as after a new world.
    pub fn start_over(&mut self) {
        *self = Pleasure { total: self.total, logs: self.logs, hurt: self.hurt, ..Pleasure::default() };
    }

    /// What this record feels like, given the one before it.
    pub fn feel(&mut self, view: &View, tick: &Tick, happened: Option<Happened>, s: &Settings) -> f32 {
        let seen = look(view, tick);
        let fixed = &tick.fixed;
        let mut felt = 0.0f32;

        let broke = match happened {
            Some(known) => known.log_chopped,
            None => self.worked_out_a_break(fixed, seen.at_crosshair),
        };
        if broke {
            felt += s.pleasure_log;
            self.logs += 1;
            self.nearest_so_far = None;
            self.rewarded_this_log = false;
        }

        if let Some(last) = &self.last {
            let lost = last.health - fixed.health;
            if lost > 0.0 {
                felt -= s.pleasure_pain * lost;
                self.hurt += lost;
            }
        }

        if seen.log_visible {
            self.unseen_ticks = 0;
            match self.nearest_so_far {
                Some(nearest) if seen.distance < nearest => {
                    felt += s.pleasure_nearer * (nearest - seen.distance);
                    self.nearest_so_far = Some(seen.distance);
                }
                None => self.nearest_so_far = Some(seen.distance),
                _ => {}
            }
        } else {
            self.unseen_ticks += 1;
            if self.unseen_ticks >= FORGET_AFTER_TICKS {
                self.nearest_so_far = None;
            }
        }

        if seen.at_crosshair && !self.was_on_log && !self.rewarded_this_log {
            felt += s.pleasure_on_target;
            self.rewarded_this_log = true;
        }

        self.was_on_log = seen.at_crosshair;
        self.last = Some(*fixed);
        let felt = felt.max(-2.0).min(2.0);
        self.total += felt as f64;
        felt
    }

    /// In the game: the crosshair has stayed on a log with attack held and the player still, and
    /// now it is on nothing, or on something further away. The log broke.
    fn worked_out_a_break(&mut self, now: &TickFixed, on_log_now: bool) -> bool {
        let Some(last) = self.last else {
            self.mining_ticks = 0;
            return false;
        };
        let moved = ((now.x - last.x).powi(2) + (now.y - last.y).powi(2) + (now.z - last.z).powi(2)).sqrt();
        let turned = (now.yaw - last.yaw).abs().max((now.pitch - last.pitch).abs());
        let working = self.was_on_log
            && now.tick == last.tick.wrapping_add(1)
            && now.keys >> ATTACK_BIT & 1 != 0
            && moved <= STILL_BLOCKS
            && turned <= STILL_DEGREES;
        if !working {
            self.mining_ticks = 0;
            return false;
        }
        let same_log = on_log_now && (now.crosshair_distance - last.crosshair_distance).abs() < 0.25;
        if same_log {
            self.mining_ticks += 1;
            return false;
        }
        let broke = self.mining_ticks >= LEAST_MINING_TICKS;
        self.mining_ticks = 0;
        broke
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::Decision;
    use crate::practice::{teacher, Practice};

    #[test]
    fn a_breaking_log_is_pleasure_and_lost_health_is_pain() {
        let world = Practice::new(1);
        let view = world.view();
        let mut tick = world.observe(YOU);
        let settings = Settings::default();
        let mut pleasure = Pleasure::default();
        pleasure.feel(&view, &tick, Some(Happened::default()), &settings);
        let felt = pleasure.feel(&view, &tick, Some(Happened { log_chopped: true }), &settings);
        assert!(felt >= settings.pleasure_log);
        tick.fixed.health = 17.0;
        let felt = pleasure.feel(&view, &tick, Some(Happened::default()), &settings);
        assert!((felt + 1.5).abs() < 1e-5, "three points lost at half a point of pain each: {felt}");
        assert_eq!((pleasure.logs, pleasure.hurt), (1, 3.0));
    }

    #[test]
    fn standing_still_earns_nothing() {
        let world = Practice::new(1);
        let view = world.view();
        let tick = world.observe(YOU);
        let settings = Settings::default();
        let mut pleasure = Pleasure::default();
        pleasure.feel(&view, &tick, Some(Happened::default()), &settings);
        for _ in 0..100 {
            assert_eq!(pleasure.feel(&view, &tick, Some(Happened::default()), &settings), 0.0);
        }
    }

    /// The breaks worked out from the records alone should be the breaks that really happened.
    #[test]
    fn breaks_worked_out_from_the_records_match_the_real_ones() {
        let mut world = Practice::new(1001);
        let view = world.view();
        let settings = Settings::default();
        let mut guessing = Pleasure::default();
        for _ in 0..6000 {
            let tick = world.observe(YOU);
            guessing.feel(&view, &tick, None, &settings);
            let decision: Decision = teacher(&view, &tick);
            world.act(&decision);
        }
        let real = world.logs_chopped();
        assert!((guessing.logs - real).abs() <= real / 20 + 1, "worked out {} against {} real", guessing.logs, real);
    }
}
