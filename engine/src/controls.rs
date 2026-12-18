//! Every control a brain has, and what a player's keys and mouse are as numbers a brain can be
//! compared with.
//!
//! The controls are a player's hands on the keyboard and mouse, not actions made for one task:
//!
//! | Controls | What they do |
//! |---|---|
//! | Forward, Back, Left, Right, Jump, Sneak, Sprint, Attack, Use | held for as long as they fire |
//! | Drop, Inventory, Swap hands, Pick block | one press each time they start to fire |
//! | Turn left, Turn right, Look up, Look down | the mouse's movement |
//! | Slot 1 to Slot 9 | which hotbar slot to hold |
//!
//! In a menu the same hands do other things, as they do for a player: the mouse moves the pointer,
//! Attack and Use are its left and right button, Sneak is shift, and Inventory closes the menu.

use crate::record::{Tick, A_MENU, KEY_NAMES};

/// The fastest the teacher turns, in degrees a tick. A brain's own fastest turn is a setting.
pub const MAX_TURN_DEGREES: f32 = 10.0;

pub const TURN_LEFT: &str = "Turn left";
pub const TURN_RIGHT: &str = "Turn right";
pub const LOOK_UP: &str = "Look up";
pub const LOOK_DOWN: &str = "Look down";

pub const CONTROL_COUNT: usize = 26;
/// The first seven are the ones a brain had before it was given the rest, in their old order.
pub const CONTROLS: [&str; CONTROL_COUNT] = [
    "Forward", "Jump", "Attack", TURN_LEFT, TURN_RIGHT, LOOK_UP, LOOK_DOWN,
    "Back", "Left", "Right", "Sneak", "Sprint", "Use",
    "Drop", "Inventory", "Swap hands", "Pick block",
    "Slot 1", "Slot 2", "Slot 3", "Slot 4", "Slot 5", "Slot 6", "Slot 7", "Slot 8", "Slot 9",
];
/// How many of them a brain file from before had.
pub const FIRST_CONTROLS: usize = 7;
/// From here on the controls are the hotbar's slots.
pub const FIRST_SLOT: usize = 17;
pub const SLOT_COUNT: usize = 9;

/// What the brain, the player or the teacher wants done in one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Decision {
    pub keys: u16,
    pub turn_yaw: f32,
    pub turn_pitch: f32,
    /// The hotbar slot to hold, 1 to 9, or 0 for whichever is held already.
    pub slot: u8,
}

pub fn key_bit(name: &str) -> Option<u32> {
    KEY_NAMES.iter().position(|key| *key == name).map(|bit| bit as u32)
}

pub fn is_turn(control: &str) -> bool {
    control == TURN_LEFT || control == TURN_RIGHT || control == LOOK_UP || control == LOOK_DOWN
}

/// A turn in degrees as its share of the fastest turn. Learning compares shares, so it is degrees
/// that are matched and averages stay true: a player who turns 3 degrees on one tick in ten is
/// matched by a brain that turns 0.3 a tick.
pub fn turn_to_amount(degrees: f32, fastest: f32) -> f32 {
    (degrees.abs() / fastest).min(1.0)
}

pub fn amount_to_turn(amount: f32, fastest: f32) -> f32 {
    fastest * amount
}

/// What the player did in the tick that led to this record.
///
/// The hotbar slot in the player's hand counts as held the whole time it is there, not only at the
/// moment it is chosen. In a menu the slot is the hotbar key pressed there, if any.
pub fn players_decision(tick: &Tick) -> Decision {
    let fixed = &tick.fixed;
    let slot = if tick.menu.screen == A_MENU {
        tick.menu.hotbar_key
    } else if (fixed.hotbar as usize) < SLOT_COUNT {
        fixed.hotbar + 1
    } else {
        0
    };
    Decision { keys: fixed.keys, turn_yaw: fixed.turn_yaw, turn_pitch: fixed.turn_pitch, slot }
}

/// How hard the player used each control in one record, 0 to 1, in the order of `CONTROLS`.
pub fn what_was_done(tick: &Tick, fastest: f32) -> [f32; CONTROL_COUNT] {
    as_amounts(&players_decision(tick), fastest)
}

/// Keys, turns and the slot as how hard each control is used, 0 to 1, in the order of `CONTROLS`. A
/// key is 1 or 0. A turn is its share of `fastest`, the fastest turn, on the control for the way it
/// goes.
pub fn as_amounts(decision: &Decision, fastest: f32) -> [f32; CONTROL_COUNT] {
    let mut did = [0.0f32; CONTROL_COUNT];
    for (k, name) in CONTROLS.iter().enumerate().take(FIRST_SLOT) {
        did[k] = if let Some(bit) = key_bit(name) {
            if decision.keys >> bit & 1 != 0 { 1.0 } else { 0.0 }
        } else if *name == TURN_LEFT {
            if decision.turn_yaw < 0.0 { turn_to_amount(decision.turn_yaw, fastest) } else { 0.0 }
        } else if *name == TURN_RIGHT {
            if decision.turn_yaw > 0.0 { turn_to_amount(decision.turn_yaw, fastest) } else { 0.0 }
        } else if *name == LOOK_UP {
            if decision.turn_pitch < 0.0 { turn_to_amount(decision.turn_pitch, fastest) } else { 0.0 }
        } else if decision.turn_pitch > 0.0 {
            turn_to_amount(decision.turn_pitch, fastest)
        } else {
            0.0
        };
    }
    if decision.slot >= 1 && decision.slot as usize <= SLOT_COUNT {
        did[FIRST_SLOT + decision.slot as usize - 1] = 1.0;
    }
    did
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::KEY_COUNT;

    #[test]
    fn the_players_controls_are_read_as_shares() {
        let mut tick = Tick::default();
        tick.fixed.keys = 1 | 1 << 7;
        tick.fixed.turn_yaw = -5.0;
        tick.fixed.turn_pitch = 20.0;
        tick.fixed.hotbar = 3;
        let did = what_was_done(&tick, 10.0);
        assert_eq!(did[..FIRST_CONTROLS], [1.0, 0.0, 1.0, 0.5, 0.0, 0.0, 1.0]);
        assert_eq!(did[FIRST_CONTROLS..FIRST_SLOT], [0.0; FIRST_SLOT - FIRST_CONTROLS]);
        assert_eq!(did[FIRST_SLOT..], [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0], "the fourth slot is in hand");
        assert_eq!(what_was_done(&tick, 40.0)[..FIRST_CONTROLS], [1.0, 0.0, 1.0, 0.125, 0.0, 0.0, 0.5]);
    }

    #[test]
    fn every_key_a_record_holds_has_exactly_one_control() {
        for (bit, name) in KEY_NAMES.iter().enumerate() {
            let controls: Vec<usize> = (0..CONTROL_COUNT).filter(|&k| CONTROLS[k] == *name).collect();
            assert_eq!(controls.len(), 1, "{name}");
            let did = as_amounts(&Decision { keys: 1 << bit, ..Decision::default() }, 10.0);
            assert_eq!(did.iter().sum::<f32>(), 1.0);
            assert_eq!(did[controls[0]], 1.0, "{name}");
        }
        let turns = CONTROLS.iter().filter(|name| is_turn(name)).count();
        assert_eq!(KEY_COUNT + turns + SLOT_COUNT, CONTROL_COUNT, "every control is a key, a turn or a slot");
        assert_eq!(CONTROLS[FIRST_SLOT], "Slot 1");
    }

    #[test]
    fn in_a_menu_the_slot_is_the_key_pressed_there_and_not_the_one_in_hand() {
        let mut tick = Tick::default();
        tick.fixed.hotbar = 3;
        tick.menu.screen = A_MENU;
        assert_eq!(players_decision(&tick).slot, 0);
        tick.menu.hotbar_key = 7;
        assert_eq!(players_decision(&tick).slot, 7);
    }
}
