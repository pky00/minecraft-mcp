//! A brain meeting a world, one record at a time.
//!
//! A record closes one stretch of brain time and opens the next. What the player did in a
//! stretch is the right answer for what the brain was shown during it, so when a record arrives:
//!
//! 1. the controls in it are compared with what the brain's controls did in the stretch that just
//!    closed, and the brain learns from the difference (copying);
//! 2. the pleasure system says what the record feels like, and the brain learns from that;
//! 3. the record's view is put on the input layer, where it is held until the next record.
//!
//! Then the brain runs. In the practice world it runs one game tick and the world waits. With the
//! game it runs on its own clock and the next record arrives when it arrives. With no record at
//! all the input layer holds darkness, an empty view, and the brain runs just the same.

use crate::brain::{Brain, CONTROL_COUNT};
use crate::controls::{as_amounts, what_was_done, Decision};
use crate::pleasure::Pleasure;
use crate::practice::{teacher, Happened, Practice};
use crate::record::*;
use crate::settings::Settings;
use crate::structure;
use std::time::Instant;

/// A player who presses nothing and turns less than this is standing still.
pub const STILL_DEGREES: f32 = 0.05;
/// After this many ticks of standing still the player is taken to be away, and is not copied.
const AWAY_AFTER_TICKS: i32 = 100;
/// The match has to rise by this much to count as improving.
const REAL_GAIN: f64 = 0.01;

/// Decides which records are worth copying: ones where a person had the controls, was actually
/// playing, and the record covers exactly one tick.
#[derive(Clone, Debug, Default)]
pub struct Lessons {
    /// Whether to copy another program that is driving the player, too.
    pub from_programs: bool,
    away_ticks: i32,
    have_last: bool,
    last_tick: u32,
    /// The last record was of a screen the brain isn't shown.
    last_had_a_screen: bool,
}

impl Lessons {
    /// The next record doesn't follow on from the last one seen.
    pub fn start_over(&mut self) {
        self.have_last = false;
        self.away_ticks = 0;
        self.last_had_a_screen = false;
    }

    pub fn worth_copying(&mut self, tick: &Tick) -> bool {
        let f = &tick.fixed;
        // When the game catches up after a stall it runs several ticks at once, and the recorder
        // sees only the last. That record's turn and keys cover more than one tick, so skip it.
        let follows_on = self.have_last && f.tick == self.last_tick.wrapping_add(1);
        self.have_last = true;
        self.last_tick = f.tick;
        // A brain is shown menus of item slots. Any other screen it isn't, and what a player does
        // in one, and the closing of it, would be answers to a view without the question in it.
        // The same goes for menus in recordings from before they were recorded.
        let unseen = f.flags & SCREEN_OPEN != 0 && tick.menu.screen != A_MENU;
        let not_shown = unseen || self.last_had_a_screen;
        self.last_had_a_screen = unseen;
        let still = f.keys == 0 && f.turn_yaw.abs() < STILL_DEGREES && f.turn_pitch.abs() < STILL_DEGREES;
        self.away_ticks = if f.source == YOU && still { self.away_ticks + 1 } else { 0 };
        let someone = f.source == YOU || (self.from_programs && f.source == ANOTHER_PROGRAM);
        someone && follows_on && !not_shown && self.away_ticks < AWAY_AFTER_TICKS
    }
}

/// Where a session's time went, in seconds.
#[derive(Clone, Copy, Debug, Default)]
pub struct Timing {
    /// Stepping the neurons, millisecond by millisecond.
    pub stepping: f64,
    /// Turning a record into the input layer's values.
    pub input: f64,
    /// Closing a stretch: every connection updating its notes.
    pub notes: f64,
    /// Learning by copying.
    pub copying: f64,
    /// The pleasure system, own activity and randomness.
    pub other_learning: f64,
    /// Upkeep: rewiring, growing, dropping.
    pub upkeep: f64,
    /// The practice world and the teacher.
    pub world: f64,
}

pub struct Session {
    pub timing: Timing,
    pub brain: Brain,
    pub pleasure: Pleasure,
    pub lessons: Lessons,
    /// Things worth telling whoever is watching: growing, dropping.
    pub news: Vec<String>,
    /// Whether the input layer is holding darkness.
    pub dark: bool,
    values: Vec<f32>,
    /// A stretch has run and closed that the next record's controls are the answer to.
    have_stretch: bool,
    last_did: [f32; CONTROL_COUNT],
    copied_since_upkeep: i64,
    plastic_since_upkeep: i64,
    best_match: f64,
    best_at: i64,
    last_growth: i64,
}

impl Session {
    pub fn new(brain: Brain) -> Session {
        let now = brain.plastic_ticks;
        Session {
            timing: Timing::default(),
            brain,
            pleasure: Pleasure::default(),
            lessons: Lessons::default(),
            news: Vec::new(),
            dark: true,
            values: Vec::new(),
            have_stretch: false,
            last_did: [0.0; CONTROL_COUNT],
            copied_since_upkeep: 0,
            plastic_since_upkeep: 0,
            best_match: -1.0,
            best_at: now,
            last_growth: now,
        }
    }

    /// A world has started, and its records don't follow on from anything before.
    pub fn new_world(&mut self, view: &View) -> Result<(), String> {
        self.brain.input.new_world(view)?;
        self.lessons.start_over();
        self.pleasure.start_over();
        self.have_stretch = false;
        Ok(())
    }

    /// Whether anything may change in the brain right now.
    pub fn plastic(&self) -> bool {
        let s = &self.brain.settings;
        Settings::on(s.plasticity) && (!self.dark || Settings::on(s.plastic_in_darkness))
    }

    /// A record has arrived. Learns from it what there is to learn about the stretch that just
    /// closed, and puts its view on the input layer. `may_copy` says whether the controls in it
    /// are someone's worth copying. `happened` is what is known for certain to have happened in
    /// the world, which only the practice world can say.
    pub fn take_record(&mut self, view: &View, tick: &Tick, may_copy: bool, happened: Option<Happened>) {
        let answer = if may_copy { Some(what_was_done(tick, self.brain.settings.max_turn_degrees)) } else { None };
        self.take_record_toward(view, tick, answer, happened);
    }

    /// The same, with the right answer for the stretch that just closed handed over, if anyone
    /// has one. In an ordinary lesson that is what the player pressed, which is in the record. In
    /// a coached lesson the brain was the one pressing, and the answer is what the teacher says it
    /// would have done.
    pub fn take_record_toward(
        &mut self,
        view: &View,
        tick: &Tick,
        answer: Option<[f32; CONTROL_COUNT]>,
        happened: Option<Happened>,
    ) {
        self.dark = false;
        let plastic = self.plastic();
        let started = Instant::now();
        if let (true, true, Some(target)) = (plastic, self.have_stretch && self.brain.settings.copying > 0.0, answer) {
            let did = self.last_did;
            self.brain.learn_by_copying(&target, &did);
            self.copied_since_upkeep += 1;
        }
        let copied = Instant::now();
        let felt = self.pleasure.feel(view, tick, happened, &self.brain.settings);
        // Pleasure teaches the brain only about what the brain itself did.
        if plastic && tick.fixed.source == THE_BRAIN {
            self.brain.learn_from_pleasure(felt);
        }
        let felt_at = Instant::now();
        let mut values = std::mem::take(&mut self.values);
        self.brain.input.encode(view, tick, &mut values);
        self.brain.set_inputs(&values);
        self.values = values;
        self.timing.copying += (copied - started).as_secs_f64();
        self.timing.other_learning += (felt_at - copied).as_secs_f64();
        self.timing.input += felt_at.elapsed().as_secs_f64();
    }

    /// Ends the stretch the brain has just run: reads off what its controls want, lets each
    /// connection update its notes, and applies the plasticity that needs no record.
    pub fn finish_stretch(&mut self) -> Decision {
        let started = Instant::now();
        let decision = self.brain.decide();
        self.last_did = self.brain.close_stretch();
        self.have_stretch = true;
        self.timing.notes += started.elapsed().as_secs_f64();
        if self.plastic() {
            let started = Instant::now();
            self.brain.learn_from_own_activity();
            self.brain.nudge_at_random();
            self.timing.other_learning += started.elapsed().as_secs_f64();
            let s = &self.brain.settings;
            let at_work = self.copied_since_upkeep > 0 || s.own_activity > 0.0 || s.randomness > 0.0 || s.pleasure > 0.0;
            if at_work {
                self.brain.plastic_ticks += 1;
                self.plastic_since_upkeep += 1;
                if self.plastic_since_upkeep >= self.brain.settings.upkeep_every_ticks.max(1.0) as i64 {
                    let started = Instant::now();
                    self.upkeep();
                    self.timing.upkeep += started.elapsed().as_secs_f64();
                }
            }
        }
        decision
    }

    /// One game tick in simulated time: take the record, run a tick's worth of brain time, and
    /// return what the brain wants done about it.
    pub fn step(&mut self, view: &View, tick: &Tick, may_copy: bool, happened: Option<Happened>) -> Decision {
        let answer = if may_copy { Some(what_was_done(tick, self.brain.settings.max_turn_degrees)) } else { None };
        self.step_toward(view, tick, answer, happened)
    }

    /// One game tick in simulated time, with the right answer for the stretch before it handed
    /// over (see `take_record_toward`).
    pub fn step_toward(
        &mut self,
        view: &View,
        tick: &Tick,
        answer: Option<[f32; CONTROL_COUNT]>,
        happened: Option<Happened>,
    ) -> Decision {
        self.take_record_toward(view, tick, answer, happened);
        let milliseconds = self.brain.settings.tick_ms.max(1.0) as u32;
        let started = Instant::now();
        self.brain.run_ms(milliseconds);
        self.timing.stepping += started.elapsed().as_secs_f64();
        self.finish_stretch()
    }

    /// No record is arriving: the input layer holds darkness, an empty view, from now on.
    pub fn go_dark(&mut self, view: &View) {
        self.dark = true;
        self.have_stretch = false;
        let mut values = std::mem::take(&mut self.values);
        self.brain.input.encode(view, &dark_tick(view), &mut values);
        self.brain.set_inputs(&values);
        self.values = values;
    }

    /// One game tick of darkness: no record, an empty view on the input layer, and the brain
    /// running all the same.
    pub fn dark_step(&mut self, view: &View) -> Decision {
        self.go_dark(view);
        let milliseconds = self.brain.settings.tick_ms.max(1.0) as u32;
        self.brain.run_ms(milliseconds);
        self.finish_dark()
    }

    /// Ends a stretch run in darkness. Nobody's controls are the answer to darkness, so the next
    /// record is not compared with it.
    pub fn finish_dark(&mut self) -> Decision {
        let decision = self.finish_stretch();
        self.have_stretch = false;
        decision
    }

    /// The slow clock: rewiring, growing and dropping, each if it is switched on.
    fn upkeep(&mut self) {
        let copied = self.copied_since_upkeep > 0;
        self.plastic_since_upkeep = 0;
        self.copied_since_upkeep = 0;
        let mut matched = [-1.0f64; CONTROL_COUNT];
        if copied {
            for k in 0..CONTROL_COUNT {
                matched[k] = self.brain.score.matched_control(k);
            }
        }
        structure::rewire(&mut self.brain, &matched);

        let s = self.brain.settings.clone();
        let now = self.brain.plastic_ticks;
        let mut ways = Vec::new();
        if Settings::on(s.grow_split) {
            ways.push("split");
        }
        if Settings::on(s.grow_pair) {
            ways.push("pair");
        }
        if Settings::on(s.grow_single) {
            ways.push("single");
        }
        if !ways.is_empty() && (self.brain.free_inner().len() as f32) < s.max_inner_neurons {
            // A brain that is copying grows when its match with the player has stopped improving
            // while still short of good. One that is not copying has no match to go by, and grows
            // on a timer if it is given one.
            let overall = self.brain.score.matched();
            let due = if copied {
                if overall > self.best_match + REAL_GAIN {
                    self.best_match = overall;
                    self.best_at = now;
                    false
                } else {
                    now - self.best_at >= s.growth_patience_ticks as i64
                        && overall >= 0.0
                        && overall < s.good_enough_match as f64
                }
            } else {
                s.grow_every_ticks >= 1.0 && now - self.last_growth >= s.grow_every_ticks as i64
            };
            if due {
                let way = ways[self.brain.random_below(ways.len())];
                let what = match way {
                    "split" => match structure::grow_split(&mut self.brain) {
                        Some((original, copy)) => format!("{original} split in two: {original} and {copy}"),
                        None => "there was no inner neuron to split".to_string(),
                    },
                    "pair" => {
                        let (pusher, holder) = structure::grow_pair(&mut self.brain);
                        format!("grew the pair {pusher} and {holder}")
                    }
                    _ => {
                        let names = structure::grow_single(&mut self.brain, s.growth_step.max(1.0) as usize);
                        format!("grew {}", names.join(" and "))
                    }
                };
                self.news.push(format!("{what}; now {} neurons", self.brain.neurons()));
                self.best_at = now;
                self.best_match = overall;
                self.last_growth = now;
            }
        }
        if Settings::on(s.dropping) {
            let names = structure::drop_idle(&mut self.brain);
            if !names.is_empty() {
                self.news.push(format!("dropped {}; now {} neurons", names.join(" and "), self.brain.neurons()));
            }
        }
    }
}

/// What a stretch of time in the practice world came to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Outcome {
    pub ticks: i64,
    pub logs: i32,
    /// Everything the pleasure system felt, added up.
    pub felt: f64,
    /// Spikes fired by the whole brain, per tick on average.
    pub spikes_per_tick: f64,
    /// The share of ticks in which each key was held or the view turned.
    pub walking: f64,
    pub jumping: f64,
    pub attacking: f64,
    pub turning: f64,
}

fn tally(outcome: &mut Outcome, decision: &Decision) {
    outcome.walking += (decision.keys >> FORWARD_BIT & 1) as f64;
    outcome.jumping += (decision.keys >> JUMP_BIT & 1) as f64;
    outcome.attacking += (decision.keys >> ATTACK_BIT & 1) as f64;
    outcome.turning += (decision.turn_yaw.abs() > STILL_DEGREES || decision.turn_pitch.abs() > STILL_DEGREES) as i32 as f64;
}

fn settle_shares(outcome: &mut Outcome, spikes: f64) {
    let ticks = outcome.ticks.max(1) as f64;
    outcome.spikes_per_tick = spikes / ticks;
    outcome.walking /= ticks;
    outcome.jumping /= ticks;
    outcome.attacking /= ticks;
    outcome.turning /= ticks;
}

/// A lesson: the teacher plays in this world and the brain watches. The brain controls nothing.
/// It answers each view for itself, and learns from the difference to what the teacher did.
pub fn teach(session: &mut Session, world: &mut Practice, ticks: i64) -> Outcome {
    let view = world.view();
    let (logs_before, felt_before) = (world.logs_chopped(), session.pleasure.total);
    let mut outcome = Outcome { ticks, ..Outcome::default() };
    let mut happened = Happened::default();
    let mut spikes = 0.0f64;
    for _ in 0..ticks {
        // Exactly what the real recorder sends: the view now, with the controls used in the tick
        // that led to it.
        let started = Instant::now();
        let tick = world.observe(YOU);
        session.timing.world += started.elapsed().as_secs_f64();
        let may_copy = session.lessons.worth_copying(&tick);
        let wanted = session.step(&view, &tick, may_copy, Some(happened));
        tally(&mut outcome, &wanted);
        spikes += session.brain.spikes_last_tick() as f64;
        let started = Instant::now();
        happened = world.act(&teacher(&view, &tick));
        session.timing.world += started.elapsed().as_secs_f64();
    }
    outcome.logs = world.logs_chopped() - logs_before;
    outcome.felt = session.pleasure.total - felt_before;
    settle_shares(&mut outcome, spikes);
    outcome
}

/// A coached lesson: the brain plays in this world, and the teacher corrects it. For every view
/// the teacher says what it would have done in that very spot, and the brain learns from the
/// difference to what its own controls did. The teacher presses nothing here. It never touches
/// the world, so the brain is taught in the spots it gets itself into, which an ordinary lesson
/// never shows it.
pub fn coach(session: &mut Session, world: &mut Practice, ticks: i64) -> Outcome {
    let view = world.view();
    let (logs_before, felt_before) = (world.logs_chopped(), session.pleasure.total);
    let mut outcome = Outcome { ticks, ..Outcome::default() };
    let mut happened = Happened::default();
    let mut spikes = 0.0f64;
    // What the teacher would have done about the view before this one.
    let mut answer: Option<[f32; CONTROL_COUNT]> = None;
    for _ in 0..ticks {
        let started = Instant::now();
        let tick = world.observe(THE_BRAIN);
        session.timing.world += started.elapsed().as_secs_f64();
        let decision = session.step_toward(&view, &tick, answer, Some(happened));
        tally(&mut outcome, &decision);
        spikes += session.brain.spikes_last_tick() as f64;
        let started = Instant::now();
        answer = Some(as_amounts(&teacher(&view, &tick), session.brain.settings.max_turn_degrees));
        happened = world.act(&decision);
        session.timing.world += started.elapsed().as_secs_f64();
    }
    outcome.logs = world.logs_chopped() - logs_before;
    outcome.felt = session.pleasure.total - felt_before;
    settle_shares(&mut outcome, spikes);
    outcome
}

/// The brain plays alone in this world. Nothing here presses a key but its own control neurons.
pub fn play(session: &mut Session, world: &mut Practice, ticks: i64) -> Outcome {
    let view = world.view();
    let (logs_before, felt_before) = (world.logs_chopped(), session.pleasure.total);
    let mut outcome = Outcome { ticks, ..Outcome::default() };
    let mut happened = Happened::default();
    let mut spikes = 0.0f64;
    for _ in 0..ticks {
        let started = Instant::now();
        let tick = world.observe(THE_BRAIN);
        session.timing.world += started.elapsed().as_secs_f64();
        let decision = session.step(&view, &tick, false, Some(happened));
        tally(&mut outcome, &decision);
        spikes += session.brain.spikes_last_tick() as f64;
        let started = Instant::now();
        happened = world.act(&decision);
        session.timing.world += started.elapsed().as_secs_f64();
    }
    outcome.logs = world.logs_chopped() - logs_before;
    outcome.felt = session.pleasure.total - felt_before;
    settle_shares(&mut outcome, spikes);
    outcome
}

/// The brain runs with no world: the input layer holds darkness.
pub fn darkness(session: &mut Session, view: &View, ticks: i64) -> Outcome {
    let mut outcome = Outcome { ticks, ..Outcome::default() };
    let mut spikes = 0.0f64;
    for _ in 0..ticks {
        let decision = session.dark_step(view);
        tally(&mut outcome, &decision);
        spikes += session.brain.spikes_last_tick() as f64;
    }
    settle_shares(&mut outcome, spikes);
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Start;
    use crate::inputs::Input;

    fn session() -> Session {
        Session::new(Brain::new(Input::new(32, 18, 2, 1), 4, true, Start::Sparse, 1, Settings::default()))
    }

    #[test]
    fn only_a_person_playing_tick_after_tick_is_copied() {
        let mut lessons = Lessons::default();
        let mut tick = Tick::default();
        tick.fixed.source = YOU;
        tick.fixed.keys = 1;
        tick.fixed.tick = 10;
        assert!(!lessons.worth_copying(&tick), "the first record follows on from nothing");
        tick.fixed.tick = 11;
        assert!(lessons.worth_copying(&tick));
        tick.fixed.tick = 13;
        assert!(!lessons.worth_copying(&tick), "a record that skipped a tick covers more than one");
        tick.fixed.tick = 14;
        tick.fixed.source = THE_BRAIN;
        assert!(!lessons.worth_copying(&tick), "the brain is not copied from itself");
        tick.fixed.tick = 15;
        tick.fixed.source = YOU;
        tick.fixed.flags = SCREEN_OPEN;
        assert!(!lessons.worth_copying(&tick), "nor a player at a screen the brain isn't shown");
        tick.fixed.tick = 16;
        tick.fixed.flags = 0;
        assert!(!lessons.worth_copying(&tick), "nor the tick that closed it");
        tick.fixed.tick = 17;
        assert!(lessons.worth_copying(&tick));
        tick.fixed.tick = 18;
        tick.fixed.flags = SCREEN_OPEN;
        tick.menu.screen = A_MENU;
        assert!(lessons.worth_copying(&tick), "a menu it is shown is worth copying");
        tick.fixed.tick = 19;
        tick.fixed.flags = 0;
        tick.menu.screen = NO_SCREEN;
        assert!(lessons.worth_copying(&tick), "and so is closing it");
    }

    #[test]
    fn a_brain_with_plasticity_off_comes_out_of_a_lesson_unchanged() {
        let mut session = session();
        session.brain.settings.plasticity = 0.0;
        let before = session.brain.conns();
        let mut world = Practice::new(5);
        session.new_world(&world.view()).unwrap();
        teach(&mut session, &mut world, 200);
        assert_eq!(session.brain.conns().iter().map(|c| c.strength).collect::<Vec<_>>(),
                   before.iter().map(|c| c.strength).collect::<Vec<_>>());
        assert_eq!(session.brain.learning_ticks, 0);
    }

    #[test]
    fn a_lesson_changes_strengths_and_playing_alone_with_copying_only_does_not() {
        let mut session = session();
        let mut world = Practice::new(5);
        session.new_world(&world.view()).unwrap();
        let before: Vec<f32> = session.brain.conns().iter().map(|c| c.strength).collect();
        teach(&mut session, &mut world, 200);
        let taught: Vec<f32> = session.brain.conns().iter().map(|c| c.strength).collect();
        assert_ne!(before, taught);
        assert!(session.brain.learning_ticks > 150);
        // Alone there is nobody to copy, and no other source of plasticity is on.
        session.brain.settings.upkeep_every_ticks = 1e9;
        let mut world = Practice::new(6);
        session.new_world(&world.view()).unwrap();
        play(&mut session, &mut world, 200);
        assert_eq!(taught, session.brain.conns().iter().map(|c| c.strength).collect::<Vec<_>>());
    }

    /// The same lesson, once on one core and once shared among helpers, must leave exactly the
    /// same brain. (Other tests may have started the helpers already; then both runs use them,
    /// and this still checks that a lesson gives the same brain twice.)
    #[test]
    fn a_lesson_gives_the_same_brain_however_many_cores_share_the_work() {
        let lesson = || {
            let mut session = session();
            let mut world = Practice::new(5);
            world.knock_view_every(60);
            session.new_world(&world.view()).unwrap();
            teach(&mut session, &mut world, 300);
            session.brain.conns().iter().map(|c| c.strength).collect::<Vec<f32>>()
        };
        let alone = lesson();
        crate::parallel::start(4);
        let shared = lesson();
        assert_eq!(alone, shared);
    }

    #[test]
    fn a_coached_lesson_teaches_while_the_brain_drives() {
        let mut session = session();
        let mut world = Practice::new(5);
        session.new_world(&world.view()).unwrap();
        let before: Vec<f32> = session.brain.conns().iter().map(|c| c.strength).collect();
        coach(&mut session, &mut world, 200);
        assert_ne!(before, session.brain.conns().iter().map(|c| c.strength).collect::<Vec<_>>());
        assert_eq!(session.brain.learning_ticks, 199, "every tick but the first has an answer to learn from");
        // The brain had the controls, not the teacher: the world is not where the teacher would
        // have taken it.
        let mut taught = Practice::new(5);
        for _ in 0..200 {
            let tick = taught.observe(YOU);
            taught.act(&teacher(&taught.view(), &tick));
        }
        let (here, there) = (world.observe(YOU).fixed, taught.observe(YOU).fixed);
        assert_ne!((here.x, here.z, here.yaw), (there.x, there.z, there.yaw));
    }

    #[test]
    fn a_correction_moves_the_brain_toward_the_answer_it_was_given() {
        let full = || Session::new(Brain::new(Input::new(32, 18, 2, 1), 4, true, Start::Full, 1, Settings::default()));
        let mut session = full();
        let world = Practice::new(5);
        let view = world.view();
        session.new_world(&view).unwrap();
        let tick = world.observe(THE_BRAIN);
        let forward = session.brain.control_neurons[0] as u32;
        let into_forward = |session: &Session| -> f32 {
            session.brain.conns().iter().filter(|c| c.to == forward && session.brain.sign[c.from as usize] > 0.0).map(|c| c.strength).sum()
        };
        let before = into_forward(&session);
        // The brain does nothing, and is told again and again that it should have walked.
        let mut answer = [0.0; CONTROL_COUNT];
        answer[0] = 1.0;
        for _ in 0..40 {
            session.step_toward(&view, &tick, Some(answer), None);
        }
        assert!(into_forward(&session) > before, "the pushes into Forward grew");
        // Without plasticity the same corrections change nothing.
        let mut frozen = full();
        frozen.brain.settings.plasticity = 0.0;
        frozen.new_world(&view).unwrap();
        let before = into_forward(&frozen);
        for _ in 0..40 {
            frozen.step_toward(&view, &tick, Some(answer), None);
        }
        assert_eq!(into_forward(&frozen), before);
    }

    /// An axe lies in one slot of the inventory and sticks in some others, and the player brings the
    /// pointer to the axe and clicks it. Taught on chance layouts, the brain does it on new ones.
    /// Nothing tells it which of the two is the axe, or where in the menu anything is.
    #[test]
    fn a_brain_learns_to_bring_the_pointer_to_an_item_and_click_it() {
        let mut view = Practice::new(5).view();
        (view.width, view.height) = (2, 1);
        view.item_names = vec!["air".into(), "stone_axe".into(), "stick".into()];
        view.menu_slots = 46;
        let mut chance = 12345u64;
        let mut below = |count: u64| -> i64 {
            chance = chance.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((chance >> 33) % count) as i64
        };
        let mut number = 0;
        // A menu, and what the player does about it: turn, look and click.
        let mut layout = |below: &mut dyn FnMut(u64) -> i64| -> (Tick, f32, f32, bool) {
            let mut tick = dark_tick(&view);
            number += 1;
            tick.fixed.tick = number;
            tick.fixed.source = YOU;
            tick.fixed.flags = ON_GROUND | SCREEN_OPEN;
            tick.menu.screen = A_MENU;
            tick.menu.slot_count = 36;
            for i in 0..46i16 {
                let y = if i < 27 { 84 + i / 9 * 18 } else { 142 };
                let item = if i < 36 && below(5) == 0 { 3 } else { 0 };
                tick.menu.slots.push(MenuSlot { item, count: (item > 0) as u8, worn: 0, x: 8 + i % 9 * 18, y });
            }
            let axe = below(36) as usize;
            tick.menu.slots[axe] = MenuSlot { item: 2, count: 1, ..tick.menu.slots[axe] };
            // One time in three the pointer is already on the axe, and otherwise it is anywhere.
            let (x, y) = (tick.menu.slots[axe].x + 8, tick.menu.slots[axe].y + 8);
            let there = below(3) == 0;
            (tick.menu.pointer_x, tick.menu.pointer_y) =
                if there { (x + below(13) as i16 - 6, y + below(13) as i16 - 6) } else { (8 + below(160) as i16, 84 + below(74) as i16) };
            let (right, down) = ((x - tick.menu.pointer_x) as f32 / 4.0, (y - tick.menu.pointer_y) as f32 / 4.0);
            let on_it = right.abs() < 2.25 && down.abs() < 2.25;
            if on_it { (tick, 0.0, 0.0, true) } else { (tick, right.clamp(-10.0, 10.0), down.clamp(-10.0, 10.0), false) }
        };

        let mut settings = Settings::default();
        settings.grow_single = 0.0;
        let mut session = Session::new(Brain::new(Input::new(2, 1, 3, 1), 0, true, Start::Full, 1, settings));
        session.new_world(&view).unwrap();
        let mut answer = None;
        for lesson in 0..6000 {
            if lesson == 4000 {
                session.brain.settings.copying = 0.1;
            }
            let (tick, right, down, click) = layout(&mut below);
            session.step_toward(&view, &tick, answer, None);
            let keys = if click { 1 << ATTACK_BIT } else { 0 };
            answer = Some(as_amounts(&Decision { keys, turn_yaw: right, turn_pitch: down, slot: 0 }, 10.0));
        }

        session.brain.settings.plasticity = 0.0;
        let (mut far, mut toward, mut away) = (0, 0, 0);
        let (mut on_it, mut clicked, mut off_it, mut misclicked) = (0, 0, 0, 0);
        for _ in 0..1000 {
            let (tick, right, down, click) = layout(&mut below);
            let did = session.step_toward(&view, &tick, None, None);
            let clicks = did.keys >> ATTACK_BIT & 1 == 1;
            if click {
                (on_it, clicked) = (on_it + 1, clicked + clicks as i32);
            } else {
                (off_it, misclicked) = (off_it + 1, misclicked + clicks as i32);
            }
            for (wanted, turned) in [(right, did.turn_yaw), (down, did.turn_pitch)] {
                if wanted.abs() > 4.5 {
                    far += 1;
                    toward += (turned * wanted > 0.01) as i32;
                    away += (turned * wanted < -0.01) as i32;
                }
            }
        }
        println!("toward the axe {toward}, away {away}, of {far}; clicked on it {clicked} of {on_it}, beside it {misclicked} of {off_it}");
        assert!(toward * 10 > far * 7 && away * 10 < far, "toward the axe {toward}, away {away}, of {far}");
        assert!(clicked * 10 > on_it * 7 && misclicked * 10 < off_it * 2, "clicked on it {clicked} of {on_it}, beside it {misclicked} of {off_it}");
    }

    #[test]
    fn in_darkness_nothing_changes_unless_that_is_switched_on() {
        let mut session = session();
        let view = Practice::new(5).view();
        session.new_world(&view).unwrap();
        session.brain.settings.randomness = 1.0;
        session.brain.settings.upkeep_every_ticks = 1e9;
        let before: Vec<f32> = session.brain.conns().iter().map(|c| c.strength).collect();
        darkness(&mut session, &view, 50);
        assert_eq!(before, session.brain.conns().iter().map(|c| c.strength).collect::<Vec<_>>());
        session.brain.settings.plastic_in_darkness = 1.0;
        darkness(&mut session, &view, 50);
        assert_ne!(before, session.brain.conns().iter().map(|c| c.strength).collect::<Vec<_>>());
    }
}
