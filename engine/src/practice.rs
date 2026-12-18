//! A tiny stand-in for the game, for teaching and testing a brain without Minecraft: a field with
//! a few trees and low hills of one-block steps, a player who can walk, jump, turn and chop, and
//! the same ray view and records the real recorder produces. Some trees are taller than the player
//! can reach, so their top logs have to be left. When a tree loses its first log another tree
//! comes up somewhere else, so there are always whole trees to go to. It is far simpler than the
//! game. There are no mobs, tools or drops, and no step is taller than one block.
//!
//! Also here is the teacher, a scripted player that gives the lessons.

use crate::controls::{Decision, MAX_TURN_DEGREES};
use crate::look::look;
use crate::record::*;

const SIZE_X: i32 = 48;
const SIZE_Y: i32 = 16;
const SIZE_Z: i32 = 48;
const AIR: i32 = 0;
const GROUND: i32 = 1;
const LOG: i32 = 2;
const LEAVES: i32 = 3;

// The same view the real recorder sends.
const GRID_WIDTH: i32 = 32;
const GRID_HEIGHT: i32 = 18;
const FOV_DEGREES: f32 = 70.0;
const ASPECT: f32 = 16.0 / 9.0;
const MAX_DISTANCE: f32 = 48.0;
const REACH: f32 = 4.5;

const EYE_HEIGHT: f32 = 1.62;
const BODY_RADIUS: f32 = 0.3;
const BODY_HEIGHT: f32 = 1.8;
const WALK_PER_TICK: f32 = 0.216;
const MAX_TURN_PER_TICK: f32 = 30.0;
// Up and down as in the game: a jump starts at 0.42 blocks a tick, and every tick after it gravity
// takes 0.08 off and the air a fiftieth of what is left. That lifts the feet 1.25 blocks: enough
// for a step of one block and not for two.
const JUMP_SPEED: f32 = 0.42;
const GRAVITY: f32 = 0.08;
const AIR_DRAG: f32 = 0.98;

const HILLS: i32 = 6;
/// The tallest hill, in blocks; every level is one step up from the last.
const HILL_LEVELS: i32 = 2;
/// How many blocks wide each level is.
const TERRACE: i32 = 3;

/// Whole trees, with every log still on them.
const TREES: i32 = 8;
// A trunk has this many logs, picked evenly. A player on the ground at the foot of a tree reaches
// its seventh log and no higher, so a tree in three keeps a log or two out of reach, as trees in
// the game do.
const SHORTEST_TRUNK: i32 = 4;
const TALLEST_TRUNK: i32 = 9;
/// How many trees that have lost a log are kept. When there are more, the one started first goes.
const STARTED_TREES_KEPT: i32 = 4;
const TREE_SPACING: i32 = 5;
const EDGE_MARGIN: i32 = 4;
const CLEAR_AROUND_PLAYER: f32 = 4.0;
/// Faster than the game, where a log takes three seconds by hand, so a practice run covers more trees.
const LOG_TICKS: i32 = 30;
const LEAVES_TICKS: i32 = 6;

// The teacher's habits.
/// Degrees a tick, when no log is in view.
const SEARCH_TURN: f32 = 6.0;
/// How briskly it brings the view back to level while searching.
const LEVEL_GAIN: f32 = 0.3;
const LEVEL_MAX: f32 = 4.0;
/// The share of the remaining angle it turns each tick.
const AIM_GAIN: f32 = 0.35;

const PI: f32 = 3.14159265358979;

fn radians(degrees: f32) -> f32 {
    degrees * PI / 180.0
}

fn degrees(radians: f32) -> f32 {
    radians * 180.0 / PI
}

fn clamp(value: f32, limit: f32) -> f32 {
    limit.min((-limit).max(value))
}

#[derive(Clone, Copy, Default)]
struct Hit {
    block: i32,
    distance: f32,
    face: u8,
    x: i32,
    y: i32,
    z: i32,
    found: bool,
}

#[derive(Clone, Copy)]
struct Tree {
    x: i32,
    z: i32,
    /// The height of the ground it stands on.
    base: i32,
    /// How many logs its trunk had when it came up.
    height: i32,
    /// 0 while it has every log; after that, its place in the order trees were started in.
    started: i32,
}

/// Something that happened in the practice world during one tick, for whoever is keeping score.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Happened {
    pub log_chopped: bool,
}

#[derive(Clone)]
pub struct Practice {
    blocks: Vec<u8>,
    trees: Vec<Tree>,
    trees_started: i32,
    random_state: u64,
    x: f32,
    z: f32,
    /// The height of the feet.
    y: f32,
    /// Blocks a tick upwards; negative when falling.
    rising: f32,
    on_ground: bool,
    yaw: f32,
    pitch: f32,
    blocked: bool,
    tick: u32,
    knock_every_ticks: i32,
    knocks: i32,
    logs_chopped: i32,
    mining_x: i32,
    mining_y: i32,
    mining_z: i32,
    mining_ticks: i32,
    last_keys: u16,
    last_turn_yaw: f32,
    last_turn_pitch: f32,
}

impl Practice {
    pub fn new(seed: u64) -> Practice {
        let mut world = Practice {
            blocks: vec![AIR as u8; (SIZE_X * SIZE_Y * SIZE_Z) as usize],
            trees: Vec::new(),
            trees_started: 0,
            random_state: 0x9E37_79B9_7F4A_7C15u64 ^ (seed.wrapping_mul(0xD134_2543_DE82_EF95).wrapping_add(1)),
            x: 0.0,
            z: 0.0,
            y: 1.0,
            rising: 0.0,
            on_ground: true,
            yaw: 0.0,
            pitch: 0.0,
            blocked: false,
            tick: 0,
            knock_every_ticks: 0,
            knocks: 0,
            logs_chopped: 0,
            mining_x: -1,
            mining_y: -1,
            mining_z: -1,
            mining_ticks: 0,
            last_keys: 0,
            last_turn_yaw: 0.0,
            last_turn_pitch: 0.0,
        };
        for x in 0..SIZE_X {
            for z in 0..SIZE_Z {
                world.set_block(x, 0, z, GROUND);
            }
        }
        world.raise_hills();
        world.x = (SIZE_X / 2) as f32 + 0.5;
        world.z = (SIZE_Z / 2) as f32 + 0.5;
        world.y = (world.ground_top(world.x as i32, world.z as i32) + 1) as f32;
        world.yaw = (world.random() * 360.0) as f32;
        for _ in 0..TREES {
            world.plant_tree();
        }
        world
    }

    /// From now on the player's view is knocked to a random direction now and then, as if the
    /// mouse had been bumped: once in `every_ticks` ticks on average, and never when that is 0.
    /// Lessons use it so that the teacher shows the way back from places it would never get into
    /// by itself.
    pub fn knock_view_every(&mut self, every_ticks: i32) {
        self.knock_every_ticks = every_ticks;
    }

    pub fn logs_chopped(&self) -> i32 {
        self.logs_chopped
    }

    pub fn knocks(&self) -> i32 {
        self.knocks
    }

    fn raise_hills(&mut self) {
        // Low hills made of flat levels. From one block to the next the ground never rises or
        // drops by more than one, so every way up is a step that takes a jump, and none is too
        // tall for one.
        for _ in 0..HILLS {
            let centre_x = (self.random() * SIZE_X as f64) as i32;
            let centre_z = (self.random() * SIZE_Z as f64) as i32;
            let half_x = 1 + (self.random() * 4.0) as i32; // half the size of the top level
            let half_z = 1 + (self.random() * 4.0) as i32;
            let levels = 1 + (self.random() * HILL_LEVELS as f64) as i32;
            for x in 0..SIZE_X {
                for z in 0..SIZE_Z {
                    let outside = 0.max(((x - centre_x).abs() - half_x).max((z - centre_z).abs() - half_z));
                    let height = levels - (outside + TERRACE - 1) / TERRACE;
                    for y in 1..=height {
                        self.set_block(x, y, z, GROUND);
                    }
                }
            }
        }
    }

    /// The height of the highest ground block in this column.
    fn ground_top(&self, x: i32, z: i32) -> i32 {
        let mut y = 0;
        while self.block_at(x, y + 1, z) == GROUND {
            y += 1;
        }
        y
    }

    fn random(&mut self) -> f64 {
        self.random_state ^= self.random_state >> 12;
        self.random_state ^= self.random_state << 25;
        self.random_state ^= self.random_state >> 27;
        ((self.random_state.wrapping_mul(0x2545_F491_4F6C_DD1D)) >> 11) as f64 * (1.0 / 9007199254740992.0)
    }

    fn block_at(&self, x: i32, y: i32, z: i32) -> i32 {
        if x < 0 || y < 0 || z < 0 || x >= SIZE_X || y >= SIZE_Y || z >= SIZE_Z {
            return AIR;
        }
        self.blocks[((y * SIZE_Z + z) * SIZE_X + x) as usize] as i32
    }

    fn set_block(&mut self, x: i32, y: i32, z: i32, block: i32) {
        if x < 0 || y < 0 || z < 0 || x >= SIZE_X || y >= SIZE_Y || z >= SIZE_Z {
            return;
        }
        self.blocks[((y * SIZE_Z + z) * SIZE_X + x) as usize] = block as u8;
    }

    fn set_leaves(&mut self, tree: &Tree, block: i32) {
        // Leaves sit on top of the trunk only, so they never hide a log from the side.
        for dx in -2i32..=2 {
            for dz in -2i32..=2 {
                if dx.abs() + dz.abs() < 4 {
                    self.set_block(tree.x + dx, tree.base + tree.height + 1, tree.z + dz, block);
                }
                if dx.abs() <= 1 && dz.abs() <= 1 {
                    self.set_block(tree.x + dx, tree.base + tree.height + 2, tree.z + dz, block);
                }
            }
        }
    }

    /// Takes away what is left of a tree, logs and leaves.
    fn clear_tree(&mut self, tree: &Tree) {
        for y in 1..=tree.height {
            self.set_block(tree.x, tree.base + y, tree.z, AIR);
        }
        self.set_leaves(tree, AIR);
    }

    fn plant_tree(&mut self) {
        for _ in 0..2000 {
            let x = EDGE_MARGIN + (self.random() * (SIZE_X - 2 * EDGE_MARGIN) as f64) as i32;
            let z = EDGE_MARGIN + (self.random() * (SIZE_Z - 2 * EDGE_MARGIN) as f64) as i32;
            let mut room = (x as f32 + 0.5 - self.x).hypot(z as f32 + 0.5 - self.z) >= CLEAR_AROUND_PLAYER;
            for other in &self.trees {
                if (other.x - x).abs() < TREE_SPACING && (other.z - z).abs() < TREE_SPACING {
                    room = false;
                }
            }
            if !room {
                continue;
            }
            let base = self.ground_top(x, z);
            let height = SHORTEST_TRUNK + (self.random() * (TALLEST_TRUNK - SHORTEST_TRUNK + 1) as f64) as i32;
            let tree = Tree { x, z, base, height, started: 0 };
            for y in 1..=height {
                self.set_block(x, base + y, z, LOG);
            }
            self.set_leaves(&tree, LEAVES);
            self.trees.push(tree);
            return;
        }
    }

    /// Keeps the trees coming, after a log of the tree in this column has been chopped.
    fn after_chopping(&mut self, x: i32, z: i32) {
        let Some(chopped) = self.trees.iter().position(|tree| tree.x == x && tree.z == z) else {
            return;
        };
        let tree = self.trees[chopped];
        let first_log = tree.started == 0;
        let mut standing = false;
        for y in 1..=tree.height {
            standing = standing || self.block_at(x, tree.base + y, z) == LOG;
        }
        if standing {
            if first_log {
                self.trees_started += 1;
                self.trees[chopped].started = self.trees_started;
            }
        } else {
            // The last log is gone, and its leaves go with it.
            self.clear_tree(&tree);
            self.trees.remove(chopped);
        }
        if !first_log {
            return;
        }
        // A tree has lost its first log, so another comes up somewhere else: there are always
        // whole trees to go to, as in the game, whatever is left behind on this one. Logs out of
        // reach at the top of a tall tree are always left behind. What is left stays, up to a few
        // trees.
        self.plant_tree();
        loop {
            let mut started = 0;
            let mut oldest = self.trees.len();
            for (i, tree) in self.trees.iter().enumerate() {
                if tree.started == 0 {
                    continue;
                }
                started += 1;
                if oldest == self.trees.len() || tree.started < self.trees[oldest].started {
                    oldest = i;
                }
            }
            if started <= STARTED_TREES_KEPT {
                return;
            }
            let gone = self.trees[oldest];
            self.clear_tree(&gone);
            self.trees.remove(oldest);
        }
    }

    fn cast(&self, origin: [f32; 3], direction: [f32; 3], limit: f32) -> Hit {
        let mut hit = Hit { face: NO_FACE, ..Hit::default() };
        let mut cell = [0i32; 3];
        let mut step = [0i32; 3];
        let mut next = [0f32; 3]; // distance along the ray to the next block boundary on each axis
        let mut per_cell = [0f32; 3]; // distance along the ray between boundaries on each axis
        for axis in 0..3 {
            cell[axis] = origin[axis].floor() as i32;
            if direction[axis] > 0.0 {
                step[axis] = 1;
                next[axis] = ((cell[axis] + 1) as f32 - origin[axis]) / direction[axis];
                per_cell[axis] = 1.0 / direction[axis];
            } else if direction[axis] < 0.0 {
                step[axis] = -1;
                next[axis] = (cell[axis] as f32 - origin[axis]) / direction[axis];
                per_cell[axis] = -1.0 / direction[axis];
            } else {
                step[axis] = 0;
                next[axis] = 1e30;
                per_cell[axis] = 1e30;
            }
        }
        loop {
            let axis = if next[0] <= next[1] && next[0] <= next[2] {
                0
            } else if next[1] <= next[2] {
                1
            } else {
                2
            };
            let distance = next[axis];
            if distance > limit {
                return hit;
            }
            cell[axis] += step[axis];
            next[axis] += per_cell[axis];
            if cell[0] < 0 || cell[1] < 0 || cell[2] < 0 || cell[0] >= SIZE_X || cell[1] >= SIZE_Y || cell[2] >= SIZE_Z {
                return hit; // off the edge of the field: nothing there
            }
            let block = self.block_at(cell[0], cell[1], cell[2]);
            if block != AIR {
                hit.found = true;
                hit.block = block;
                hit.distance = distance;
                hit.x = cell[0];
                hit.y = cell[1];
                hit.z = cell[2];
                // The face that was entered, numbered as the game does: down, up, north, south, west, east.
                hit.face = if axis == 1 {
                    if step[1] > 0 { 0 } else { 1 }
                } else if axis == 2 {
                    if step[2] > 0 { 2 } else { 3 }
                } else if step[0] > 0 {
                    4
                } else {
                    5
                };
                return hit;
            }
        }
    }

    /// The view's own axes: forward, right and up.
    fn view_axes(&self) -> ([f32; 3], [f32; 3], [f32; 3]) {
        // As in the game: yaw 0 looks along +z and grows turning right, pitch grows looking down.
        let yaw = radians(self.yaw);
        let pitch = radians(self.pitch);
        let forward = [-yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos()];
        let right = [-yaw.cos(), 0.0, -yaw.sin()];
        let up = [
            right[1] * forward[2] - right[2] * forward[1],
            right[2] * forward[0] - right[0] * forward[2],
            right[0] * forward[1] - right[1] * forward[0],
        ];
        (forward, right, up)
    }

    pub fn view(&self) -> View {
        View {
            width: GRID_WIDTH,
            height: GRID_HEIGHT,
            record_bytes: (TICK_FIXED_BYTES + (GRID_WIDTH * GRID_HEIGHT) as usize * CELL_BYTES) as i32,
            fov_degrees: FOV_DEGREES,
            aspect: ASPECT,
            max_distance: MAX_DISTANCE,
            reach: REACH,
            block_flags: vec![IS_AIR, 0, IS_LOG, IS_LEAVES],
            block_names: vec!["air".into(), "grass_block".into(), "oak_log".into(), "oak_leaves".into()],
            entity_names: Vec::new(),
            ..View::default()
        }
    }

    /// What the player sees now, with the controls used in the last tick.
    pub fn observe(&self, who: u8) -> Tick {
        let (forward, right, up) = self.view_axes();
        let eye_y = self.y + EYE_HEIGHT;
        let eye = [self.x, eye_y, self.z];

        let mut tick = Tick::default();
        tick.fixed.magic = TICK_MAGIC;
        tick.fixed.tick = self.tick;
        tick.fixed.source = who;
        tick.fixed.flags =
            (if self.on_ground { ON_GROUND } else { 0 }) | WINDOW_FOCUSED | (if self.blocked { BLOCKED } else { 0 });
        tick.fixed.keys = self.last_keys;
        tick.fixed.hotbar = NO_HOTBAR;
        tick.fixed.x = self.x;
        tick.fixed.y = self.y;
        tick.fixed.z = self.z;
        tick.fixed.yaw = self.yaw;
        tick.fixed.pitch = self.pitch;
        tick.fixed.health = 20.0;
        tick.fixed.food = 20.0;
        tick.fixed.turn_yaw = self.last_turn_yaw;
        tick.fixed.turn_pitch = self.last_turn_pitch;

        let crosshair = self.cast(eye, forward, REACH);
        if crosshair.found {
            tick.fixed.crosshair_kind = CROSSHAIR_BLOCK;
            tick.fixed.crosshair_number = crosshair.block as u16;
            tick.fixed.crosshair_distance = crosshair.distance;
        }

        let half_height = radians(FOV_DEGREES / 2.0).tan();
        let half_width = half_height * ASPECT;
        tick.cells = Vec::with_capacity((GRID_WIDTH * GRID_HEIGHT) as usize);
        for row in 0..GRID_HEIGHT {
            let v = (1.0 - 2.0 * (row as f32 + 0.5) / GRID_HEIGHT as f32) * half_height;
            for column in 0..GRID_WIDTH {
                let u = (2.0 * (column as f32 + 0.5) / GRID_WIDTH as f32 - 1.0) * half_width;
                let mut direction = [0f32; 3];
                let mut length = 0f32;
                for axis in 0..3 {
                    direction[axis] = forward[axis] + u * right[axis] + v * up[axis];
                    length += direction[axis] * direction[axis];
                }
                let length = length.sqrt();
                let hit = self.cast(eye, [direction[0] / length, direction[1] / length, direction[2] / length], MAX_DISTANCE);
                tick.cells.push(Cell {
                    block: if hit.found { hit.block as u16 } else { AIR as u16 },
                    distance: if hit.found {
                        ((NOTHING - 1) as f32).min((hit.distance * DISTANCE_STEPS_PER_BLOCK).round()) as u16
                    } else {
                        NOTHING
                    },
                    face: if hit.found { hit.face } else { NO_FACE },
                    entity: 0,
                    entity_distance: NOTHING,
                });
            }
        }
        tick
    }

    /// Whether the player's body has room with its feet at this spot.
    fn fits(&self, x: f32, y: f32, z: f32) -> bool {
        if x < 1.0 + BODY_RADIUS
            || z < 1.0 + BODY_RADIUS
            || x > SIZE_X as f32 - 1.0 - BODY_RADIUS
            || z > SIZE_Z as f32 - 1.0 - BODY_RADIUS
        {
            return false;
        }
        let lowest = y.floor() as i32;
        let highest = (y + BODY_HEIGHT - 0.001).floor() as i32;
        for corner in 0..4 {
            let cx = (x + if corner & 1 != 0 { BODY_RADIUS } else { -BODY_RADIUS }).floor() as i32;
            let cz = (z + if corner & 2 != 0 { BODY_RADIUS } else { -BODY_RADIUS }).floor() as i32;
            for cy in lowest..=highest {
                if self.block_at(cx, cy, cz) != AIR {
                    return false;
                }
            }
        }
        true
    }

    /// One game tick with these controls.
    pub fn act(&mut self, decision: &Decision) -> Happened {
        let mut happened = Happened::default();
        self.yaw += clamp(decision.turn_yaw, MAX_TURN_PER_TICK);
        self.pitch = clamp(self.pitch + clamp(decision.turn_pitch, MAX_TURN_PER_TICK), 90.0);

        // Up and down first, then along the ground, as the game does it.
        if (decision.keys >> JUMP_BIT & 1) != 0 && self.on_ground {
            self.rising = JUMP_SPEED;
        } else {
            self.rising = (self.rising - GRAVITY) * AIR_DRAG;
        }
        let new_y = self.y + self.rising;
        if self.fits(self.x, new_y, self.z) {
            self.y = new_y;
            self.on_ground = false;
        } else {
            if self.rising < 0.0 {
                self.y = new_y.floor() + 1.0; // down onto the block its feet met
                self.on_ground = true;
            }
            self.rising = 0.0;
        }

        self.blocked = false;
        if decision.keys >> FORWARD_BIT & 1 != 0 {
            let new_x = self.x - radians(self.yaw).sin() * WALK_PER_TICK;
            let new_z = self.z + radians(self.yaw).cos() * WALK_PER_TICK;
            if self.fits(new_x, self.y, new_z) {
                self.x = new_x;
                self.z = new_z;
            } else {
                // Slide along whatever is in the way, as the game does.
                self.blocked = true;
                if self.fits(new_x, self.y, self.z) {
                    self.x = new_x;
                } else if self.fits(self.x, self.y, new_z) {
                    self.z = new_z;
                }
            }
        }

        let mut target = Hit::default();
        if decision.keys >> ATTACK_BIT & 1 != 0 {
            let (forward, _, _) = self.view_axes();
            target = self.cast([self.x, self.y + EYE_HEIGHT, self.z], forward, REACH);
        }
        if !target.found || (target.block != LOG && target.block != LEAVES) {
            self.mining_ticks = 0;
            self.mining_x = -1;
        } else {
            let same = target.x == self.mining_x && target.y == self.mining_y && target.z == self.mining_z;
            self.mining_ticks = if same { self.mining_ticks + 1 } else { 1 };
            self.mining_x = target.x;
            self.mining_y = target.y;
            self.mining_z = target.z;
            if self.mining_ticks >= (if target.block == LOG { LOG_TICKS } else { LEAVES_TICKS }) {
                self.set_block(target.x, target.y, target.z, AIR);
                if target.block == LOG {
                    self.logs_chopped += 1;
                    happened.log_chopped = true;
                    self.after_chopping(target.x, target.z);
                }
                self.mining_ticks = 0;
                self.mining_x = -1;
            }
        }

        self.last_keys = decision.keys;
        self.last_turn_yaw = decision.turn_yaw;
        self.last_turn_pitch = decision.turn_pitch;
        self.tick = self.tick.wrapping_add(1);
        // A knock comes after the player's own turn and is not recorded as one, so whoever is
        // watching sees the view jump and then what the player does about it.
        if self.knock_every_ticks > 0 && self.random() * (self.knock_every_ticks as f64) < 1.0 {
            self.yaw = (self.random() * 360.0) as f32;
            self.pitch = (self.random() * 180.0 - 90.0) as f32;
            self.knocks += 1;
        }
        happened
    }
}

/// What the teacher does about the logs it can see, wherever its feet are.
fn chop_or_approach(view: &View, tick: &Tick) -> Decision {
    let seen = look(view, tick);
    let mut decision = Decision::default();
    if seen.at_crosshair {
        decision.keys = 1 << ATTACK_BIT;
        return decision;
    }
    if !seen.log_visible {
        decision.turn_yaw = SEARCH_TURN;
        decision.turn_pitch = clamp(-tick.fixed.pitch * LEVEL_GAIN, LEVEL_MAX);
        return decision;
    }
    // It goes for the log the "Aim" senses point at, the way a person was measured to: with a log
    // well within reach it stands still and turns to the one nearest its crosshair; with none it
    // turns to the nearest log and walks.
    let half_height = radians(view.fov_degrees / 2.0).tan();
    let half_width = half_height * view.aspect;
    decision.turn_yaw = clamp(AIM_GAIN * degrees((seen.aim_side * half_width).atan()), MAX_TURN_DEGREES);
    decision.turn_pitch = clamp(-AIM_GAIN * degrees((seen.aim_height * half_height).atan()), MAX_TURN_DEGREES);
    if !seen.in_reach {
        decision.keys |= 1 << FORWARD_BIT;
        // Walking into something stops it, and then it jumps: that gets it up a step.
        if tick.fixed.flags & BLOCKED != 0 {
            decision.keys |= 1 << JUMP_BIT;
        }
    }
    decision
}

/// A scripted player for the practice world: turn toward the log to go for, walk up to it, jump
/// when something stops it, hold attack while the crosshair is on a log, and look around when no
/// log is in view. It only ever gives lessons. It is never called when a brain plays.
pub fn teacher(view: &View, tick: &Tick) -> Decision {
    let mut decision = chop_or_approach(view, tick);
    // Off the ground it keeps walking, whatever else it is doing. A log often comes into reach at
    // the top of a jump; if it stopped there to chop, it would drop back and jump again for ever.
    if tick.fixed.flags & ON_GROUND == 0 {
        decision.keys |= 1 << FORWARD_BIT;
    }
    decision
}

/// The teacher playing alone in a fresh world for this many ticks. Returns the logs it chopped.
pub fn teacher_alone(world_seed: u64, ticks: i64) -> i32 {
    let mut world = Practice::new(world_seed);
    let view = world.view();
    for _ in 0..ticks {
        let tick = world.observe(YOU);
        world.act(&teacher(&view, &tick));
    }
    world.logs_chopped()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the C++ program this was carried over from scored, with the same worlds and the same
    /// 6,000 ticks: `brain.exe practice --cpu --seed N --minutes 0 --play-minutes 5`, whose test
    /// world is N + 1000. Matching these to the log shows the world, the rays, the seeing code and
    /// the teacher all came across unchanged.
    #[test]
    fn the_teacher_scores_what_it_did_in_the_program_this_was_carried_over_from() {
        let before = [149, 147, 152, 148, 150, 153, 151, 146];
        for (index, expected) in before.iter().enumerate() {
            let seed = index as u64 + 1;
            assert_eq!(teacher_alone(seed + 1000, 6000), *expected, "seed {seed}");
        }
    }

    #[test]
    fn a_world_is_the_same_every_time_for_the_same_seed() {
        let a = Practice::new(7).observe(YOU);
        let b = Practice::new(7).observe(YOU);
        assert_eq!(a, b);
        assert_ne!(a, Practice::new(8).observe(YOU));
    }

    #[test]
    fn the_view_is_the_recorders_shape() {
        let world = Practice::new(1);
        let view = world.view();
        assert_eq!((view.width, view.height, view.record_bytes), (32, 18, 4676));
        assert_eq!(world.observe(YOU).cells.len(), 576);
    }
}
