//! Every number the engine can be told. A setting is saved inside the brain file, and any of them
//! can be changed while a brain runs.
//!
//! All of them are plain numbers. A switch is 0 for off and 1 for on. A rate of 0 is off.

macro_rules! settings {
    ($( $(#[doc = $doc:literal])+ $name:ident = $default:expr; )*) => {
        #[derive(Clone, Debug, PartialEq)]
        pub struct Settings {
            $( $(#[doc = $doc])+ pub $name: f32, )*
        }

        impl Default for Settings {
            fn default() -> Self {
                Settings { $( $name: $default, )* }
            }
        }

        impl Settings {
            pub const NAMES: &'static [&'static str] = &[ $( stringify!($name), )* ];

            pub fn get(&self, name: &str) -> Option<f32> {
                match name {
                    $( stringify!($name) => Some(self.$name), )*
                    _ => None,
                }
            }

            /// Returns false if there is no setting of that name.
            pub fn set(&mut self, name: &str, value: f32) -> bool {
                match name {
                    $( stringify!($name) => { self.$name = value; true } )*
                    _ => false,
                }
            }

            pub fn describe(name: &str) -> String {
                match name {
                    $( stringify!($name) => [$($doc),+].join(" ").split_whitespace().collect::<Vec<_>>().join(" "), )*
                    _ => String::new(),
                }
            }
        }
    };
}

settings! {
    // ---- one neuron
    /// Where a neuron's voltage settles with no input.
    rest = -70.0;
    /// A neuron fires on reaching this, plus its fatigue.
    threshold = -55.0;
    /// Where a spike leaves the voltage.
    reset = -75.0;
    /// Each millisecond the voltage moves one part in this many back towards rest.
    leak_ms = 20.0;
    /// Each millisecond a neuron's input loses one part in this many.
    input_fade_ms = 5.0;
    /// What one spike adds to a neuron's own firing point.
    fatigue_per_spike = 2.0;
    /// Each millisecond fatigue loses one part in this many.
    fatigue_fade_ms = 200.0;
    /// Milliseconds a neuron stays silent after a spike.
    pause_ms = 2.0;
    /// A neuron counts as close to firing when its voltage is within this of its firing point.
    closeness_width = 30.0;
    /// The push per millisecond on an input neuron whose input reads 1.
    sense_drive = 6.0;
    /// No connection gets stronger than this.
    max_strength = 100.0;

    // ---- the answer
    /// Milliseconds of brain time in one game tick.
    tick_ms = 50.0;
    /// Spikes in a tick that count as a control fully on.
    fully_on_spikes = 3.0;
    /// Spikes in a tick from which a key is held.
    held_at_spikes = 2.0;
    /// A turn control's spikes count by this power, so its first spike is a small turn.
    turn_power = 2.0;
    /// Spikes in a tick that count as a turn control fully on, which is the fastest turn. More
    /// spikes here means finer steps between no turn and the fastest.
    turn_spikes = 3.0;
    /// The fastest the brain turns, in degrees a tick. The recorder allows no more than 30.
    max_turn_degrees = 10.0;

    // ---- the notes a connection keeps about itself
    /// Ticks over which a connection's note of having been active fades. Copying reads this note.
    tag_fade_ticks = 2.0;
    /// Ticks over which a connection's slow note fades. Pleasure reads this note. 60 is 3 seconds.
    slow_tag_fade_ticks = 60.0;

    // ---- plasticity: what changes the strengths
    /// Switch. Off, no strength changes and nothing grows, drops, sprouts or prunes.
    plasticity = 1.0;
    /// Switch. Off, nothing changes while the brain sees darkness, which is no record arriving.
    plastic_in_darkness = 0.0;
    /// Rate of learning by copying the player or the teacher.
    copying = 0.5;
    /// When the notes of all the connections into a neuron add up to more than this, a correction
    /// is shared out among them, so that thousands of active connections together correct the
    /// neuron by about as much as a handful would.
    share_above = 4.0;
    /// Rate of learning from the brain's own activity: neurons that fire together wire together.
    own_activity = 0.0;
    /// Rate of small random changes to strengths.
    randomness = 0.0;
    /// Rate of learning from the pleasure system.
    pleasure = 0.0;
    /// Own activity: how fast a pushing connection fades when its two ends are not active together.
    own_fade = 1.0;
    /// Own activity: a holding connection grows while its receiver is busier than this share of
    /// fully on, and shrinks while it is quieter.
    own_target = 0.33;
    /// Randomness: the share of learned connections that get a random nudge each tick.
    random_share = 0.01;
    /// Which signal an inner neuron learns by when copying. 0: worked back from the neurons it
    /// sends to. 1: a fixed random mix of the controls' errors, as the first brain had.
    inner_signal = 0.0;
    /// Rate at which the code of a block type is learned, for a brain fed the rays.
    code_rate = 0.05;
    /// How much more a turn control's error counts than a key's. 0 works it out from turn_power
    /// so that a turn learns as fast as a key.
    turn_weight = 0.0;

    // ---- upkeep: what changes the wiring
    /// Ticks of learning between two rounds of upkeep.
    upkeep_every_ticks = 60.0;
    /// Switch. Turns a neuron's inputs up when it hardly fires and down when it fires flat out.
    balancing = 1.0;
    /// An inner neuron firing less than this many spikes a tick is too quiet.
    quiet_rate = 0.05;
    /// An inner neuron firing more than this many spikes a tick is too busy.
    busy_rate = 3.0;
    /// The share by which balancing turns inputs up or down.
    balance_step = 0.05;
    /// Ticks over which a neuron's usual firing rate is averaged.
    rate_window_ticks = 2400.0;
    /// Switch. Removes connections that are still weak after their trial.
    pruning = 1.0;
    /// A connection weaker than this after its trial is pruned.
    prune_below = 1.5;
    /// Ticks a new connection is given before it can be pruned.
    trial_ticks = 600.0;
    /// Switch. Tries new connections.
    sprouting = 1.0;
    /// The strength a sprouted connection starts with.
    sprout_strength = 1.0;
    /// The chance that a neuron wanting a new connection gets one at an upkeep.
    sprout_chance = 0.5;
    /// The most connections one neuron may receive. 0 is no limit.
    max_incoming = 0.0;
    /// A control that matches the player at least this well wants no new connections.
    good_enough_match = 0.9;
    /// Ticks over which a possible sender's usefulness to a control is averaged.
    credit_window_ticks = 600.0;
    /// How useful a sender must have been to be given a connection outright.
    credit_worth = 0.01;

    // ---- growing and dropping neurons
    /// Switch. Grow by splitting: a neuron becomes two that together do what the one did.
    grow_split = 0.0;
    /// Switch. Grow by pairing: a pusher and a holder with the same connections are added together.
    grow_pair = 0.0;
    /// Switch. Grow one neuron at a time, a pusher or a holder by chance.
    grow_single = 1.0;
    /// Ticks without the match improving before a brain that is copying grows.
    growth_patience_ticks = 6000.0;
    /// When the brain is not copying: grow every this many ticks. 0 is never.
    grow_every_ticks = 0.0;
    /// Neurons added at a time when growing one at a time.
    growth_step = 2.0;
    /// The most inner neurons a brain may have, not counting the inputs' partners.
    max_inner_neurons = 64.0;
    /// The chance that a neuron grown singly is a holder.
    holder_share = 0.2;
    /// How far a split copy's incoming strengths are nudged at random, as a share, to tell the twins apart.
    split_jitter = 0.05;
    /// Switch. Drops inner neurons that nobody listens to or that never fire.
    dropping = 0.0;
    /// Ticks an inner neuron may stay silent before it is dropped.
    drop_silent_ticks = 12000.0;

    // ---- a new brain
    /// The weakest strength a new connection may start with.
    start_strength_min = 2.0;
    /// The strongest strength a new connection may start with.
    start_strength_max = 8.0;
    /// The longest delay a connection may be given, in milliseconds.
    max_delay_ms = 10.0;
    /// The strength of the fixed wire from an input to its partner.
    partner_strength = 60.0;

    // ---- the pleasure system, which is outside the brain
    /// Pleasure when a log breaks.
    pleasure_log = 1.0;
    /// Pain for each point of health lost.
    pleasure_pain = 0.5;
    /// Pleasure for each block the nearest log comes nearer, counted as net progress only.
    pleasure_nearer = 0.05;
    /// Pleasure when the crosshair lands on a log.
    pleasure_on_target = 0.1;
}

impl Settings {
    /// Applies "name=value". Says what was wrong if it can't.
    pub fn apply(&mut self, change: &str) -> Result<(), String> {
        let (name, value) = change
            .split_once('=')
            .ok_or_else(|| format!("'{change}' is not of the form name=value"))?;
        let name = name.trim();
        let value = value.trim();
        let number = match value {
            "on" | "yes" | "true" => 1.0,
            "off" | "no" | "false" => 0.0,
            other => other.parse::<f32>().map_err(|_| format!("'{value}' is not a number, 'on' or 'off'"))?,
        };
        if !number.is_finite() {
            return Err(format!("'{value}' is not a usable number"));
        }
        if self.set(name, number) {
            Ok(())
        } else {
            Err(format!("there is no setting called '{name}'. `engine settings` lists them"))
        }
    }

    /// The settings that differ from the defaults, as "name=value" pairs.
    pub fn changed(&self) -> Vec<String> {
        let defaults = Settings::default();
        Settings::NAMES
            .iter()
            .filter(|name| self.get(name) != defaults.get(name))
            .map(|name| format!("{}={}", name, self.get(name).unwrap()))
            .collect()
    }

    pub fn on(value: f32) -> bool {
        value > 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_setting_can_be_read_changed_and_described_by_name() {
        let mut settings = Settings::default();
        assert_eq!(settings.get("copying"), Some(0.5));
        settings.apply("copying = 0").unwrap();
        settings.apply("grow_split=on").unwrap();
        assert_eq!(settings.copying, 0.0);
        assert_eq!(settings.grow_split, 1.0);
        assert!(settings.apply("no_such_thing=1").is_err());
        assert!(settings.apply("copying=fast").is_err());
        assert!(Settings::describe("copying").contains("copying the player"));
        assert_eq!(settings.changed(), vec!["copying=0".to_string(), "grow_split=1".to_string()]);
    }

    #[test]
    fn every_setting_has_a_description() {
        for name in Settings::NAMES {
            assert!(!Settings::describe(name).is_empty(), "{name}");
        }
    }
}
