//! What the teacher sees: where the log to go for is.
//!
//! This is hand-written code, and no brain is ever fed any of it. A brain is fed the rays. Two
//! things outside the brain use it:
//! - the practice world's teacher, a scripted player that has to find a log to walk to;
//! - the pleasure system, to tell whether a log came nearer.

use crate::record::*;

/// A log counts as within reach only when it is this far inside the player's reach. At the very
/// edge of reach the part of a log that can be reached is thinner than the gap between two rows
/// of rays. It comes and goes as the view turns, and an aim that follows it never settles. Half a
/// block inside, the whole near face can be reached.
///
/// A log overhead is the exception. Walking can bring it no nearer than it is high, so such a log
/// counts as within reach once it is in the player's reach and within this of as near as walking
/// gets.
const WELL_INSIDE_REACH: f32 = 0.5;
/// Log cells this much deeper than the nearest one still count as part of the same log or trunk.
const SAME_TRUNK_DEPTH: f32 = 0.75;
const EYE_ABOVE_FEET: f32 = 1.62;
const PI: f32 = 3.14159265358979;

/// The nearest log or trunk in view and where it sits, worked out once per tick. A log too high to
/// reach from the ground the player is on is left out of all of it, as if it were not there.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seen {
    pub log_visible: bool,
    /// Where its middle is across the view: -1 the left edge, 1 the right edge, 0 on target.
    pub side: f32,
    /// -1 the bottom edge, 1 the top edge, 0 on target.
    pub height: f32,
    /// Blocks, to its nearest point.
    pub distance: f32,
    /// The crosshair is on a log within reach.
    pub at_crosshair: bool,
    /// Some log is well within reach.
    pub in_reach: bool,
    /// Where the log to go for is: of the logs within reach, the one nearest the crosshair; with
    /// none in reach, the nearest log. With the crosshair on a log it is that log.
    pub aim_side: f32,
    pub aim_height: f32,
}

/// Works out what is seen of logs in one record.
pub fn look(view: &View, tick: &Tick) -> Seen {
    let mut seen = Seen::default();
    seen.at_crosshair =
        tick.fixed.crosshair_kind == CROSSHAIR_BLOCK && view.is(tick.fixed.crosshair_number, IS_LOG);

    let width = view.width;
    let height = view.height;
    let half_height = (view.fov_degrees / 2.0 * PI / 180.0).tan();
    let half_width = half_height * view.aspect;
    let sin_pitch = (tick.fixed.pitch * PI / 180.0).sin();
    let cos_pitch = (tick.fixed.pitch * PI / 180.0).cos();
    let eye_y = tick.fixed.y + EYE_ABOVE_FEET;
    // How far above the eyes the point is that a cell's ray hit this far away. Pitch grows looking
    // down, as in the game.
    let height_above_eyes = |index: i32, distance: f32| -> f32 {
        let u = (((index % width) as f32 + 0.5) / width as f32 * 2.0 - 1.0) * half_width;
        let v = (1.0 - ((index / width) as f32 + 0.5) / height as f32 * 2.0) * half_height;
        distance * (-sin_pitch + v * cos_pitch) / (1.0 + u * u + v * v).sqrt()
    };
    // The distance to the log in a cell, or -1 if the cell shows no log to go for. A mob in front
    // hides it. A log whose underside is further above the eyes than the player can reach is not
    // one to go for: no walking on this ground brings any of it within reach. It is judged by the
    // whole block, found from where the ray hit and which face, so that a log is all there or all
    // gone and never a strip along its lower edge. The eyes are taken to be at standing height.
    let log_distance = |index: i32| -> f32 {
        let cell = &tick.cells[index as usize];
        if cell.distance == NOTHING || cell.entity != 0 || !view.is(cell.block, IS_LOG) {
            return -1.0;
        }
        let distance = cell.distance as f32 / DISTANCE_STEPS_PER_BLOCK;
        let hit_y = eye_y + height_above_eyes(index, distance);
        let underside = if cell.face == FACE_DOWN {
            hit_y.round()
        } else if cell.face == FACE_UP {
            hit_y.round() - 1.0
        } else {
            hit_y.floor()
        };
        if underside - eye_y > view.reach {
            -1.0
        } else {
            distance
        }
    };
    let cells = width * height;
    let mut nearest_cell = -1i32;
    let mut nearest = 1e30f32;
    // Of the log cells well within reach, the one whose ray is nearest the middle of the view.
    let mut aim_cell = -1i32;
    let mut aim_off_middle = 1e30f32;
    for index in 0..cells {
        let distance = log_distance(index);
        if distance < 0.0 {
            continue;
        }
        if distance < nearest {
            nearest = distance;
            nearest_cell = index;
        }
        let as_near_as_walking_gets = height_above_eyes(index, distance).max(0.0);
        let within_reach =
            (view.reach - WELL_INSIDE_REACH).max(view.reach.min(as_near_as_walking_gets + WELL_INSIDE_REACH));
        if distance <= within_reach {
            let u = (((index % width) as f32 + 0.5) / width as f32 * 2.0 - 1.0) * half_width;
            let v = (1.0 - ((index / width) as f32 + 0.5) / height as f32 * 2.0) * half_height;
            let off_middle = u * u + v * v;
            if off_middle < aim_off_middle {
                aim_off_middle = off_middle;
                aim_cell = index;
            }
        }
    }
    if nearest_cell < 0 {
        return seen;
    }

    // Spread out from the nearest log cell over the log cells touching it at about the same
    // depth. Together they are the part of that log or trunk in view, and its middle is where to
    // aim. Aiming at one cell would make the aim hop from cell to cell.
    let mut taken = vec![false; cells as usize];
    let mut open = vec![nearest_cell];
    taken[nearest_cell as usize] = true;
    let mut side_sum = 0.0f64;
    let mut height_sum = 0.0f64;
    let mut count = 0i32;
    while let Some(index) = open.pop() {
        let row = index / width;
        let column = index % width;
        side_sum += (column as f64 + 0.5) / width as f64 * 2.0 - 1.0;
        height_sum += 1.0 - (row as f64 + 0.5) / height as f64 * 2.0;
        count += 1;
        let next_to = [
            if column > 0 { index - 1 } else { -1 },
            if column < width - 1 { index + 1 } else { -1 },
            if row > 0 { index - width } else { -1 },
            if row < height - 1 { index + width } else { -1 },
        ];
        for other in next_to {
            if other < 0 || taken[other as usize] {
                continue;
            }
            let distance = log_distance(other);
            if distance >= 0.0 && distance <= nearest + SAME_TRUNK_DEPTH {
                taken[other as usize] = true;
                open.push(other);
            }
        }
    }
    seen.log_visible = true;
    seen.distance = nearest;
    // Within half a cell of the middle counts as on target, so the aim settles instead of hunting.
    let side = (side_sum / count as f64) as f32;
    let height_value = (height_sum / count as f64) as f32;
    seen.side = if side.abs() < 1.0 / width as f32 { 0.0 } else { side };
    seen.height = if height_value.abs() < 1.0 / height as f32 { 0.0 } else { height_value };

    seen.in_reach = aim_cell >= 0;
    if seen.at_crosshair {
        // The crosshair is on a log, and the aim stays with that log until it is gone: it points
        // at the first of the cells round the middle of the view that shows a log the player can
        // reach, which is half a cell away at most. Pointing at any other log now would pull the
        // view off the one being chopped. If none of those cells shows a log, the log under the
        // crosshair is a strip too thin for the rays, seen through leaves say, and the aim reads
        // nothing: one degree would be enough to lose it.
        seen.aim_side = 0.0;
        seen.aim_height = 0.0;
        for index in 0..cells {
            let across = ((index % width) as f32 + 0.5) - width as f32 / 2.0;
            let down = ((index / width) as f32 + 0.5) - height as f32 / 2.0;
            let distance = log_distance(index);
            if across.abs() < 1.0 && down.abs() < 1.0 && distance >= 0.0 && distance <= view.reach {
                seen.aim_side = ((index % width) as f32 + 0.5) / width as f32 * 2.0 - 1.0;
                seen.aim_height = 1.0 - ((index / width) as f32 + 0.5) / height as f32 * 2.0;
                break;
            }
        }
    } else if seen.in_reach {
        // No dead zone here: the aim is done when the crosshair is on the log, not before.
        seen.aim_side = ((aim_cell % width) as f32 + 0.5) / width as f32 * 2.0 - 1.0;
        seen.aim_height = 1.0 - ((aim_cell / width) as f32 + 0.5) / height as f32 * 2.0;
    } else {
        seen.aim_side = seen.side;
        seen.aim_height = seen.height;
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view() -> View {
        View {
            width: 32,
            height: 18,
            record_bytes: (TICK_FIXED_BYTES + 576 * CELL_BYTES) as i32,
            fov_degrees: 70.0,
            aspect: 16.0 / 9.0,
            max_distance: 48.0,
            reach: 4.5,
            block_flags: vec![IS_AIR, 0, IS_LOG, IS_LEAVES],
            block_names: vec!["air".into(), "grass_block".into(), "oak_log".into(), "oak_leaves".into()],
            entity_names: vec![],
            ..View::default()
        }
    }

    #[test]
    fn an_empty_view_shows_no_log() {
        let view = view();
        assert!(!look(&view, &dark_tick(&view)).log_visible);
    }

    #[test]
    fn a_far_log_on_the_right_is_seen_on_the_right_and_out_of_reach() {
        let view = view();
        let mut tick = dark_tick(&view);
        // Row 9, just under the middle, column 24: three quarters of the way across.
        tick.cells[9 * 32 + 24] = Cell { block: 2, distance: 10 * 256, face: 3, entity: 0, entity_distance: NOTHING };
        let seen = look(&view, &tick);
        assert!(seen.log_visible && !seen.in_reach && !seen.at_crosshair);
        assert!(seen.aim_side > 0.5 && seen.aim_side < 0.6, "{}", seen.aim_side);
        assert!((seen.distance - 10.0).abs() < 1e-5);
    }

    #[test]
    fn a_mob_in_front_hides_the_log_behind_it() {
        let view = view();
        let mut tick = dark_tick(&view);
        tick.cells[9 * 32 + 24] = Cell { block: 2, distance: 10 * 256, face: 3, entity: 5, entity_distance: 600 };
        assert!(!look(&view, &tick).log_visible);
    }
}
