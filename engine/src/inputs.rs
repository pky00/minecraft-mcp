//! The input layer: what a record becomes before it reaches a neuron. Each input is one number
//! from 0 to 1, held on one input neuron until the next record replaces it.
//!
//! A brain is fed the rays themselves, and nothing in them is pointed out as a log.
//!
//! - **What a ray hit.** Every block type has a small code, a few numbers that this brain learns
//!   for itself. A block type met for the first time gets a random code.
//! - **How far away.** Distance is given the way sensory neurons give a number: by several inputs
//!   that each answer to a range. There are three: within the player's reach, near, and far. A
//!   ray's inputs are the code of the block it hit, once for each range, scaled by how much the
//!   distance falls in that range.
//! - **Mobs and items.** One in front of the block gets the same treatment, with a code of its own.
//! - **The body.** A handful of inputs for where the player is looking and what state it is in.
//! - **What it holds.** The hotbar, which of its slots is in hand, what is in that hand and in the
//!   other. Every item type has a learned code as a block type has, and each item comes with how
//!   many there are and how worn it is.
//! - **An open menu.** The slots around the pointer, as a grid with the slot the pointer is on in the
//!   middle, the way the rays have the crosshair in the middle. An empty slot is a thing to see too,
//!   with a code of its own. While a menu is open the rays are dark: it is what the player looks at.
//!
//! All of this is what a player sees on the screen. What is in the rest of the inventory is not
//! shown until the inventory is opened.

use crate::record::*;

/// Distance is given in three overlapping bands: within reach, near, and far.
pub const BANDS: usize = 3;
const BAND_NAMES: [&str; BANDS] = ["in reach", "near", "far"];

/// What a brain is told about the body.
pub const BODY_SENSES: [&str; 7] =
    ["Always on", "Looking up", "Looking down", "Off the ground", "Blocked ahead", "In water", "Hurt"];
/// Looking this far up or down reads as fully up or down.
const FULL_PITCH_DEGREES: f32 = 60.0;
const FULL_HEALTH: f32 = 20.0;

/// The row of a ray that hit nothing.
const NO_ROW: u32 = u32::MAX;

/// The grid of menu slots around the pointer: far enough each way to reach across the widest common
/// menu from any corner of it.
pub const MENU_COLUMNS: usize = 21;
pub const MENU_ROWS: usize = 25;
/// From one slot of a menu to the next, in menu pixels, and from a slot's corner to its middle.
const SLOT_PITCH: f32 = 18.0;
const HALF_A_SLOT: i32 = 8;
const HOTBAR: usize = 9;
/// What an item says besides its code: how many, and how worn.
const ITEM_EXTRAS: usize = 2;
const FULL_STACK: f32 = 64.0;
/// What an empty slot goes by among the items.
const EMPTY_SLOT: &str = "empty slot";

#[derive(Clone, Debug)]
pub struct Input {
    /// The grid of rays this brain was built for.
    pub width: usize,
    pub height: usize,
    /// How many numbers a block type's code has.
    pub code_size: usize,
    /// Every block type this brain has met, by the game's name for it, and its code.
    pub block_names: Vec<String>,
    pub block_codes: Vec<f32>,
    /// Every kind of mob or item this brain has met, and its code, which is one number.
    pub entity_names: Vec<String>,
    pub entity_codes: Vec<f32>,
    /// Every item type this brain has had in front of it, and its code, as long as a block type's.
    pub item_names: Vec<String>,
    pub item_codes: Vec<f32>,
    /// Makes the codes of block and item types met for the first time.
    pub code_random: u64,

    // For the world being played: the game's block number to the row above.
    block_rows: Vec<u32>,
    entity_rows: Vec<u32>,
    // What the last record put on the inputs, kept so that the codes can be learned from it.
    ray_row: Vec<u32>,
    ray_bands: Vec<[f32; BANDS]>,
    ray_entity_row: Vec<u32>,
    ray_entity_bands: Vec<[f32; BANDS]>,
    crosshair_row: u32,
    crosshair_entity_row: u32,
    /// The game's item number to the row above, or `NO_ROW` for one not met yet.
    item_rows: Vec<u32>,
    /// Every place an item was shown in the last record: the first input of its code, and its row.
    items_shown: Vec<(usize, u32)>,
}

/// A count as a share of a full stack. The cube root, so that a single item is already felt.
fn count_share(count: u8) -> f32 {
    (count as f32 / FULL_STACK).min(1.0).cbrt()
}

/// Where the hotbar's nine slots are among a menu's. Every menu keeps them in a row of their own,
/// the last such row it has, but not at the same numbers.
fn hotbar_start(menu: &Menu) -> Option<usize> {
    let slots = &menu.slots[..(menu.slot_count as usize).min(menu.slots.len())];
    (0..(slots.len() + 1).saturating_sub(HOTBAR)).rev().find(|&at| {
        let row = &slots[at..at + HOTBAR];
        row.windows(2).all(|pair| pair[1].y == pair[0].y && pair[1].x == pair[0].x + SLOT_PITCH as i16)
    })
}

/// The slot of the other hand, which only the inventory's own menu has.
fn other_hand(menu: &Menu) -> Option<&MenuSlot> {
    if menu.slot_count != 46 {
        return None; // a crafting table has 46 too, but not at this place
    }
    menu.slots.get(45).filter(|slot| (slot.x, slot.y) == (77, 62))
}

/// How much of each band a distance falls in. The three always add up to 1.
fn bands(distance: f32, reach: f32) -> [f32; BANDS] {
    let in_reach = (reach + 0.5 - distance).max(0.0).min(1.0);
    let far = ((distance - 2.0 * reach) / (2.0 * reach)).max(0.0).min(1.0);
    [in_reach, (1.0 - in_reach) * (1.0 - far), (1.0 - in_reach) * far]
}

impl Input {
    /// An input layer for a view of `width` by `height` rays, with `code_size` numbers to a block
    /// type's code.
    pub fn new(width: usize, height: usize, code_size: usize, seed: u64) -> Input {
        Input {
            width,
            height,
            code_size: code_size.max(1),
            block_names: Vec::new(),
            block_codes: Vec::new(),
            entity_names: Vec::new(),
            entity_codes: Vec::new(),
            item_names: Vec::new(),
            item_codes: Vec::new(),
            code_random: 0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0xD134_2543_DE82_EF95).wrapping_add(7),
            block_rows: Vec::new(),
            entity_rows: Vec::new(),
            ray_row: Vec::new(),
            ray_bands: Vec::new(),
            ray_entity_row: Vec::new(),
            ray_entity_bands: Vec::new(),
            crosshair_row: NO_ROW,
            crosshair_entity_row: NO_ROW,
            item_rows: Vec::new(),
            items_shown: Vec::new(),
        }
    }

    fn cells(&self) -> usize {
        self.width * self.height
    }

    /// How many input neurons this input layer has.
    pub fn count(&self) -> usize {
        self.menu_start() + MENU_COLUMNS * MENU_ROWS * self.menu_cell()
    }

    /// How many it had before it was shown items and menus. They come after all the others, so
    /// these kept their numbers.
    pub fn count_before_items(&self) -> usize {
        self.body_start() + BODY_SENSES.len()
    }

    // Where each group of ray inputs starts.
    fn entity_start(&self) -> usize {
        self.cells() * BANDS * self.code_size
    }
    fn crosshair_start(&self) -> usize {
        self.entity_start() + self.cells() * BANDS
    }
    fn body_start(&self) -> usize {
        self.crosshair_start() + self.code_size + 1
    }

    // An item is its code, how many and how worn. In a menu's grid it goes without the wear.
    fn item(&self) -> usize {
        self.code_size + ITEM_EXTRAS
    }
    fn menu_cell(&self) -> usize {
        self.code_size + 1
    }
    fn hotbar_inputs(&self) -> usize {
        self.count_before_items()
    }
    fn slot_in_hand_start(&self) -> usize {
        self.hotbar_inputs() + HOTBAR * self.item()
    }
    fn hand_start(&self) -> usize {
        self.slot_in_hand_start() + HOTBAR
    }
    fn other_hand_start(&self) -> usize {
        self.hand_start() + self.item()
    }
    fn menu_open(&self) -> usize {
        self.other_hand_start() + self.item()
    }
    fn on_pointer_start(&self) -> usize {
        self.menu_open() + 1
    }
    fn menu_start(&self) -> usize {
        self.on_pointer_start() + self.menu_cell()
    }

    /// What one of an item's inputs stands for.
    fn item_part(&self, at: usize) -> String {
        if at < self.code_size {
            format!("item code part {}", at + 1)
        } else if at == self.code_size {
            "how many".to_string()
        } else {
            "how worn".to_string()
        }
    }

    fn item_input_name(&self, index: usize) -> String {
        if index < self.slot_in_hand_start() {
            let at = index - self.hotbar_inputs();
            format!("hotbar slot {}, {}", at / self.item() + 1, self.item_part(at % self.item()))
        } else if index < self.hand_start() {
            format!("slot {} in hand", index - self.slot_in_hand_start() + 1)
        } else if index < self.other_hand_start() {
            format!("in hand, {}", self.item_part(index - self.hand_start()))
        } else if index < self.menu_open() {
            format!("in the other hand, {}", self.item_part(index - self.other_hand_start()))
        } else if index == self.menu_open() {
            "Menu open".to_string()
        } else if index < self.menu_start() {
            format!("on the pointer, {}", self.item_part(index - self.on_pointer_start()))
        } else {
            let at = index - self.menu_start();
            let cell = at / self.menu_cell();
            let right = (cell % MENU_COLUMNS) as i32 - (MENU_COLUMNS / 2) as i32;
            let down = (cell / MENU_COLUMNS) as i32 - (MENU_ROWS / 2) as i32;
            let place = match (right, down) {
                (0, 0) => "under the pointer".to_string(),
                _ => {
                    let mut words = Vec::new();
                    if right != 0 {
                        words.push(format!("{} {}", right.abs(), if right > 0 { "right" } else { "left" }));
                    }
                    if down != 0 {
                        words.push(format!("{} {}", down.abs(), if down > 0 { "down" } else { "up" }));
                    }
                    format!("{} of the pointer", words.join(" "))
                }
            };
            format!("menu slot {place}, {}", self.item_part(at % self.menu_cell()))
        }
    }

    /// What input number `index` stands for, in words.
    pub fn name(&self, index: usize) -> String {
        let per_ray = BANDS * self.code_size;
        if index < self.entity_start() {
            let ray = index / per_ray;
            let band = index % per_ray / self.code_size;
            let part = index % self.code_size;
            format!("ray row {} column {}, block {}, code part {}", ray / self.width, ray % self.width, BAND_NAMES[band], part + 1)
        } else if index < self.crosshair_start() {
            let at = index - self.entity_start();
            let ray = at / BANDS;
            format!("ray row {} column {}, mob or item {}", ray / self.width, ray % self.width, BAND_NAMES[at % BANDS])
        } else if index < self.body_start() {
            let at = index - self.crosshair_start();
            if at < self.code_size {
                format!("block at the crosshair, code part {}", at + 1)
            } else {
                "mob or item at the crosshair".to_string()
            }
        } else if index < self.count_before_items() {
            BODY_SENSES[index - self.body_start()].to_string()
        } else {
            self.item_input_name(index)
        }
    }

    fn random(&mut self) -> f32 {
        self.code_random ^= self.code_random >> 12;
        self.code_random ^= self.code_random << 25;
        self.code_random ^= self.code_random >> 27;
        ((self.code_random.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 * (1.0 / 9007199254740992.0)) as f32
    }

    fn block_row(&mut self, name: &str) -> u32 {
        if let Some(row) = self.block_names.iter().position(|known| known == name) {
            return row as u32;
        }
        // A block type met for the first time gets a random code, so that it already differs from
        // the others, and learning moves it from there.
        self.block_names.push(name.to_string());
        for _ in 0..self.code_size {
            let value = self.random();
            self.block_codes.push(value);
        }
        (self.block_names.len() - 1) as u32
    }

    fn entity_row(&mut self, name: &str) -> u32 {
        if let Some(row) = self.entity_names.iter().position(|known| known == name) {
            return row as u32;
        }
        self.entity_names.push(name.to_string());
        let value = self.random();
        self.entity_codes.push(value);
        (self.entity_names.len() - 1) as u32
    }

    /// The row of an item, by its number in a record: 0 is an empty slot, and the rest are the game's
    /// own numbers plus one. One met for the first time gets a random code.
    fn item_row(&mut self, view: &View, number: u16) -> u32 {
        let at = number as usize;
        if self.item_rows.len() <= at {
            self.item_rows.resize(at + 1, NO_ROW);
        }
        if self.item_rows[at] == NO_ROW {
            let name = if at == 0 { EMPTY_SLOT } else { view.item_names.get(at - 1).map_or("?", |name| name.as_str()) };
            let known = self.item_names.iter().position(|known| known == name);
            let row = known.unwrap_or_else(|| {
                self.item_names.push(name.to_string());
                for _ in 0..self.code_size {
                    let value = self.random();
                    self.item_codes.push(value);
                }
                self.item_names.len() - 1
            });
            self.item_rows[at] = row as u32;
        }
        self.item_rows[at]
    }

    /// Puts an item's code on the inputs from `start`, and how many there are after it.
    fn show_item(&mut self, view: &View, number: u16, count: u8, start: usize, out: &mut [f32]) {
        let k = self.code_size;
        let row = self.item_row(view, number);
        for part in 0..k {
            out[start + part] = self.item_codes[row as usize * k + part];
        }
        out[start + k] = if number == 0 { 0.0 } else { count_share(count) };
        self.items_shown.push((start, row));
    }

    /// The hotbar, the hands and the open menu, if the record says anything about them.
    fn encode_items(&mut self, view: &View, tick: &Tick, out: &mut [f32]) {
        self.items_shown.clear();
        let menu = &tick.menu;
        let held = tick.fixed.hotbar as usize;
        if held < HOTBAR {
            out[self.slot_in_hand_start() + held] = 1.0;
        }
        if menu.slots.is_empty() {
            return;
        }
        let worn = |slot: &MenuSlot| slot.worn as f32 / 255.0;
        if let Some(start) = hotbar_start(menu) {
            for index in 0..HOTBAR {
                let slot = menu.slots[start + index];
                let at = self.hotbar_inputs() + index * self.item();
                self.show_item(view, slot.item, slot.count, at, out);
                out[at + self.code_size + 1] = worn(&slot);
                if index == held {
                    let at = self.hand_start();
                    self.show_item(view, slot.item, slot.count, at, out);
                    out[at + self.code_size + 1] = worn(&slot);
                }
            }
        }
        if let Some(slot) = other_hand(menu).copied() {
            let at = self.other_hand_start();
            self.show_item(view, slot.item, slot.count, at, out);
            out[at + self.code_size + 1] = worn(&slot);
        }
        if menu.screen != A_MENU {
            return;
        }
        out[self.menu_open()] = 1.0;
        if menu.carried != 0 {
            self.show_item(view, menu.carried, menu.carried_count, self.on_pointer_start(), out);
        }
        // Each cell of the grid shows the slot nearest its middle, if one is in it at all.
        let mut cells: Vec<Option<(f32, MenuSlot)>> = vec![None; MENU_COLUMNS * MENU_ROWS];
        for slot in menu.slots.iter().take(menu.slot_count as usize) {
            let right = (slot.x as i32 + HALF_A_SLOT - menu.pointer_x as i32) as f32 / SLOT_PITCH;
            let down = (slot.y as i32 + HALF_A_SLOT - menu.pointer_y as i32) as f32 / SLOT_PITCH;
            let column = right.round() as i32 + (MENU_COLUMNS / 2) as i32;
            let row = down.round() as i32 + (MENU_ROWS / 2) as i32;
            if column < 0 || row < 0 || column >= MENU_COLUMNS as i32 || row >= MENU_ROWS as i32 {
                continue;
            }
            let off = (right - right.round()).abs() + (down - down.round()).abs();
            let cell = &mut cells[row as usize * MENU_COLUMNS + column as usize];
            if cell.map_or(true, |(other, _)| off < other) {
                *cell = Some((off, *slot));
            }
        }
        for (index, cell) in cells.iter().enumerate() {
            if let Some((_, slot)) = cell {
                self.show_item(view, slot.item, slot.count, self.menu_start() + index * self.menu_cell(), out);
            }
        }
    }

    /// A world has started: its header says which number stands for which block. Codes go by the
    /// block's name, so what was learned in one world carries to another that numbers them
    /// differently.
    pub fn new_world(&mut self, view: &View) -> Result<(), String> {
        if view.width as usize != self.width || view.height as usize != self.height {
            return Err(format!(
                "this brain was built for a view of {} by {} rays, and this world sends {} by {}",
                self.width, self.height, view.width, view.height
            ));
        }
        self.block_rows.clear();
        for number in 0..view.block_names.len() {
            // Air is what a ray that hit nothing reports. It is not a block that can be seen.
            let row = if view.is(number as u16, IS_AIR) { NO_ROW } else { self.block_row(&view.block_names[number].clone()) };
            self.block_rows.push(row);
        }
        self.entity_rows.clear();
        for number in 0..view.entity_names.len() {
            let row = self.entity_row(&view.entity_names[number].clone());
            self.entity_rows.push(row);
        }
        self.item_rows.clear();
        self.items_shown.clear();
        Ok(())
    }

    /// Turns one record into the numbers held on the input neurons.
    pub fn encode(&mut self, view: &View, tick: &Tick, out: &mut Vec<f32>) {
        out.clear();
        let cells = self.cells();
        let k = self.code_size;
        out.resize(self.count(), 0.0);
        self.ray_row.clear();
        self.ray_bands.clear();
        self.ray_entity_row.clear();
        self.ray_entity_bands.clear();
        let entity_start = self.entity_start();
        // A menu covers the view, and the player looks at it and not past it.
        let in_a_menu = tick.menu.screen == A_MENU;
        let nothing = Cell { distance: NOTHING, ..Cell::default() };
        for index in 0..cells {
            let cell = if in_a_menu { nothing } else { tick.cells.get(index).copied().unwrap_or(nothing) };
            let mut row = NO_ROW;
            let mut band = [0.0f32; BANDS];
            if cell.distance != NOTHING {
                row = self.block_rows.get(cell.block as usize).copied().unwrap_or(NO_ROW);
                band = bands(cell.distance as f32 / DISTANCE_STEPS_PER_BLOCK, view.reach);
            }
            if row != NO_ROW {
                for j in 0..BANDS {
                    for part in 0..k {
                        out[(index * BANDS + j) * k + part] = self.block_codes[row as usize * k + part] * band[j];
                    }
                }
            }
            self.ray_row.push(row);
            self.ray_bands.push(band);

            let mut entity_row = NO_ROW;
            let mut entity_band = [0.0f32; BANDS];
            if cell.entity != 0 && cell.entity_distance != NOTHING {
                entity_row = self.entity_rows.get(cell.entity as usize - 1).copied().unwrap_or(NO_ROW);
                entity_band = bands(cell.entity_distance as f32 / DISTANCE_STEPS_PER_BLOCK, view.reach);
            }
            if entity_row != NO_ROW {
                for j in 0..BANDS {
                    out[entity_start + index * BANDS + j] = self.entity_codes[entity_row as usize] * entity_band[j];
                }
            }
            self.ray_entity_row.push(entity_row);
            self.ray_entity_bands.push(entity_band);
        }

        // What the game itself says the crosshair is on, which is only ever something within reach.
        let crosshair = self.crosshair_start();
        self.crosshair_row = NO_ROW;
        self.crosshair_entity_row = NO_ROW;
        if in_a_menu {
            // The crosshair is behind it.
        } else if tick.fixed.crosshair_kind == CROSSHAIR_BLOCK {
            self.crosshair_row = self.block_rows.get(tick.fixed.crosshair_number as usize).copied().unwrap_or(NO_ROW);
            if self.crosshair_row != NO_ROW {
                for part in 0..k {
                    out[crosshair + part] = self.block_codes[self.crosshair_row as usize * k + part];
                }
            }
        } else if tick.fixed.crosshair_kind == CROSSHAIR_ENTITY {
            self.crosshair_entity_row = self.entity_rows.get(tick.fixed.crosshair_number as usize).copied().unwrap_or(NO_ROW);
            if self.crosshair_entity_row != NO_ROW {
                out[crosshair + k] = self.entity_codes[self.crosshair_entity_row as usize];
            }
        }

        let body = self.body_start();
        let fixed = &tick.fixed;
        out[body] = 1.0;
        out[body + 1] = (-fixed.pitch / FULL_PITCH_DEGREES).max(0.0).min(1.0);
        out[body + 2] = (fixed.pitch / FULL_PITCH_DEGREES).max(0.0).min(1.0);
        out[body + 3] = if fixed.flags & ON_GROUND != 0 { 0.0 } else { 1.0 };
        out[body + 4] = if fixed.flags & BLOCKED != 0 { 1.0 } else { 0.0 };
        out[body + 5] = if fixed.flags & IN_WATER != 0 { 1.0 } else { 0.0 };
        out[body + 6] = (1.0 - fixed.health / FULL_HEALTH).max(0.0).min(1.0);
        self.encode_items(view, tick, out);
    }

    /// Moves the codes of the blocks and items in the last record. `wanted(i)` says how much more (or, if
    /// negative, less) input neuron `i` should have fired, as worked out by copying. A block
    /// type's code moves by the average of that over every ray that showed it.
    pub fn learn_codes(&mut self, wanted: &dyn Fn(usize) -> f32, rate: f32) {
        if rate <= 0.0 || self.ray_row.len() != self.cells() {
            return;
        }
        let k = self.code_size;
        let mut sum = vec![0.0f32; self.block_codes.len()];
        let mut weight = vec![0.0f32; self.block_names.len()];
        let mut entity_sum = vec![0.0f32; self.entity_codes.len()];
        let mut entity_weight = vec![0.0f32; self.entity_codes.len()];
        let entity_start = self.entity_start();
        for index in 0..self.cells() {
            let row = self.ray_row[index];
            if row != NO_ROW {
                for j in 0..BANDS {
                    let band = self.ray_bands[index][j];
                    if band <= 0.0 {
                        continue;
                    }
                    weight[row as usize] += band;
                    for part in 0..k {
                        sum[row as usize * k + part] += band * wanted((index * BANDS + j) * k + part);
                    }
                }
            }
            let entity_row = self.ray_entity_row[index];
            if entity_row != NO_ROW {
                for j in 0..BANDS {
                    let band = self.ray_entity_bands[index][j];
                    if band <= 0.0 {
                        continue;
                    }
                    entity_weight[entity_row as usize] += band;
                    entity_sum[entity_row as usize] += band * wanted(entity_start + index * BANDS + j);
                }
            }
        }
        let crosshair = self.crosshair_start();
        if self.crosshair_row != NO_ROW {
            weight[self.crosshair_row as usize] += 1.0;
            for part in 0..k {
                sum[self.crosshair_row as usize * k + part] += wanted(crosshair + part);
            }
        }
        if self.crosshair_entity_row != NO_ROW {
            entity_weight[self.crosshair_entity_row as usize] += 1.0;
            entity_sum[self.crosshair_entity_row as usize] += wanted(crosshair + k);
        }
        for row in 0..self.block_names.len() {
            if weight[row] > 0.0 {
                for part in 0..k {
                    let code = &mut self.block_codes[row * k + part];
                    *code = (*code + rate * sum[row * k + part] / weight[row]).max(0.0).min(1.0);
                }
            }
        }
        for row in 0..self.entity_codes.len() {
            if entity_weight[row] > 0.0 {
                let code = &mut self.entity_codes[row];
                *code = (*code + rate * entity_sum[row] / entity_weight[row]).max(0.0).min(1.0);
            }
        }
        // An item type's code moves by the average over every place that showed it.
        let mut item_sum = vec![0.0f32; self.item_codes.len()];
        let mut item_weight = vec![0.0f32; self.item_names.len()];
        for &(start, row) in &self.items_shown {
            item_weight[row as usize] += 1.0;
            for part in 0..k {
                item_sum[row as usize * k + part] += wanted(start + part);
            }
        }
        for row in 0..self.item_names.len() {
            if item_weight[row] > 0.0 {
                for part in 0..k {
                    let code = &mut self.item_codes[row * k + part];
                    *code = (*code + rate * item_sum[row * k + part] / item_weight[row]).max(0.0).min(1.0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::practice::Practice;

    #[test]
    fn the_bands_always_add_up_to_one() {
        for step in 0..480 {
            let distance = step as f32 / 10.0;
            let band = bands(distance, 4.5);
            assert!((band[0] + band[1] + band[2] - 1.0).abs() < 1e-5, "{distance}");
        }
        assert_eq!(bands(3.0, 4.5), [1.0, 0.0, 0.0]);
        assert_eq!(bands(6.0, 4.5), [0.0, 1.0, 0.0]);
        assert_eq!(bands(30.0, 4.5), [0.0, 0.0, 1.0]);
    }

    #[test]
    fn rays_become_the_code_of_what_they_hit_and_nothing_is_called_a_log() {
        let world = Practice::new(3);
        let view = world.view();
        let mut input = Input::new(32, 18, 3, 1);
        input.new_world(&view).unwrap();
        // Air is never given a code: grass, log and leaves are.
        assert_eq!(input.block_names, vec!["grass_block", "oak_log", "oak_leaves"]);
        let mut values = Vec::new();
        input.encode(&view, &world.observe(YOU), &mut values);
        assert_eq!(values.len(), input.count());
        assert_eq!(input.count_before_items(), 576 * 3 * 4 + 3 + 1 + 7);
        // Nine slots of five, which of them is in hand, two hands of five, a menu open, four for
        // what is on the pointer, and four for each cell of the menu's grid.
        assert_eq!(values.len(), input.count_before_items() + 45 + 9 + 10 + 1 + 4 + 21 * 25 * 4);
        assert!(values[input.count_before_items()..].iter().all(|value| *value == 0.0), "the practice world has no items");
        assert!(values.iter().all(|value| (0.0..=1.0).contains(value)));
        assert_eq!(values[input.body_start()], 1.0, "Always on");
        // Darkness puts nothing on the ray inputs.
        input.encode(&view, &dark_tick(&view), &mut values);
        assert!(values[..input.body_start()].iter().all(|value| *value == 0.0));
    }

    /// The inventory's own menu, as the recorder sends it: 46 slots where the game puts them.
    fn inventory() -> Menu {
        let mut slots = vec![MenuSlot::default(); 96];
        slots[0] = MenuSlot { x: 154, y: 28, ..MenuSlot::default() };
        for i in 0..4 {
            slots[1 + i] = MenuSlot { x: 98 + (i as i16 % 2) * 18, y: 18 + (i as i16 / 2) * 18, ..MenuSlot::default() };
            slots[5 + i] = MenuSlot { x: 8, y: 8 + i as i16 * 18, ..MenuSlot::default() };
        }
        for i in 0..27 {
            slots[9 + i] = MenuSlot { x: 8 + (i as i16 % 9) * 18, y: 84 + (i as i16 / 9) * 18, ..MenuSlot::default() };
        }
        for i in 0..9 {
            slots[36 + i] = MenuSlot { x: 8 + i as i16 * 18, y: 142, ..MenuSlot::default() };
        }
        slots[45] = MenuSlot { x: 77, y: 62, ..MenuSlot::default() };
        Menu { slot_count: 46, width: 176, height: 166, slots, ..Menu::default() }
    }

    fn view_with_items() -> View {
        let mut view = Practice::new(3).view();
        view.item_names = vec!["air".into(), "oak_log".into(), "stone_axe".into(), "stick".into()];
        view.menu_slots = 96;
        view
    }

    #[test]
    fn the_hotbar_and_the_hands_are_shown_and_the_rest_of_the_inventory_only_when_it_is_open() {
        let view = view_with_items();
        let mut input = Input::new(32, 18, 3, 1);
        input.new_world(&view).unwrap();
        let mut tick = Practice::new(3).observe(YOU);
        tick.menu = inventory();
        tick.fixed.hotbar = 2;
        tick.menu.slots[38] = MenuSlot { item: 3, count: 1, worn: 128, ..tick.menu.slots[38] }; // a worn axe in slot 3
        tick.menu.slots[45] = MenuSlot { item: 4, count: 64, ..tick.menu.slots[45] }; // sticks in the other hand
        tick.menu.slots[9] = MenuSlot { item: 2, count: 8, ..tick.menu.slots[9] }; // logs put away
        let mut values = Vec::new();
        input.encode(&view, &tick, &mut values);

        let named = |input: &Input, values: &[f32], name: &str| -> f32 {
            values[(0..input.count()).find(|&i| input.name(i) == name).unwrap_or_else(|| panic!("no input called {name}"))]
        };
        let row = |input: &Input, name: &str| input.item_names.iter().position(|known| known == name);
        let axe = row(&input, "stone_axe").unwrap();
        for part in 0..3 {
            let code = input.item_codes[axe * 3 + part];
            assert_eq!(named(&input, &values, &format!("hotbar slot 3, item code part {}", part + 1)), code);
            assert_eq!(named(&input, &values, &format!("in hand, item code part {}", part + 1)), code);
        }
        assert_eq!(named(&input, &values, "slot 3 in hand"), 1.0);
        assert_eq!(named(&input, &values, "slot 4 in hand"), 0.0);
        assert!((named(&input, &values, "in hand, how worn") - 0.502).abs() < 0.001);
        assert_eq!(named(&input, &values, "in hand, how many"), 0.25, "one item is a quarter, and not one in 64");
        assert_eq!(named(&input, &values, "in the other hand, how many"), 1.0);
        assert!(row(&input, "empty slot").is_some(), "an empty slot is a thing to see");
        assert!(row(&input, "oak_log").is_none(), "the logs are put away, and the inventory is shut");
        assert_eq!(named(&input, &values, "Menu open"), 0.0);
        assert!(values[..input.body_start()].iter().any(|value| *value > 0.0), "the world is in view");

        // Opened, with the pointer on the slot the logs are in.
        tick.menu.screen = A_MENU;
        (tick.menu.pointer_x, tick.menu.pointer_y) = (16, 92);
        input.encode(&view, &tick, &mut values);
        let logs = row(&input, "oak_log").unwrap();
        assert_eq!(named(&input, &values, "menu slot under the pointer, item code part 1"), input.item_codes[logs * 3]);
        assert_eq!(named(&input, &values, "menu slot under the pointer, how many"), 0.5, "8 logs");
        assert_eq!(named(&input, &values, "menu slot 2 right 3 down of the pointer, item code part 1"), input.item_codes[axe * 3]);
        assert_eq!(named(&input, &values, "Menu open"), 1.0);
        assert_eq!(named(&input, &values, "hotbar slot 3, item code part 1"), input.item_codes[axe * 3]);
        assert!(values[..input.body_start()].iter().all(|value| *value == 0.0), "the menu covers the world");
        assert!(values.iter().all(|value| (0.0..=1.0).contains(value)));
        assert_eq!(values.len(), input.count());
    }

    #[test]
    fn the_hotbar_is_found_in_every_menu_wherever_the_game_keeps_it() {
        let inventory = inventory();
        assert_eq!(hotbar_start(&inventory), Some(36), "before the other hand");
        assert!(other_hand(&inventory).is_some());
        // A crafting table has 46 slots as well: 10 of its own, then the inventory and the hotbar.
        let mut table = inventory.clone();
        let hotbar: Vec<MenuSlot> = table.slots[36..45].to_vec();
        let pockets: Vec<MenuSlot> = table.slots[9..36].to_vec();
        table.slots[10..37].copy_from_slice(&pockets);
        table.slots[37..46].copy_from_slice(&hotbar);
        assert_eq!(hotbar_start(&table), Some(37));
        assert!(other_hand(&table).is_none());
        assert_eq!(hotbar_start(&Menu::default()), None);
    }

    #[test]
    fn an_items_code_is_learned_wherever_it_is_shown() {
        let view = view_with_items();
        let mut input = Input::new(32, 18, 3, 1);
        input.new_world(&view).unwrap();
        let mut tick = dark_tick(&view);
        tick.menu = inventory();
        tick.fixed.hotbar = 0;
        tick.menu.slots[36].item = 3;
        let mut values = Vec::new();
        input.encode(&view, &tick, &mut values);
        let axe = input.item_names.iter().position(|name| name == "stone_axe").unwrap();
        let before = input.item_codes.clone();
        let (slot, hand) = (input.hotbar_inputs(), input.hand_start());
        // Wanted more in the slot and the hand, by its second part only.
        input.learn_codes(&|i| if i == slot + 1 || i == hand + 1 { -1.0 } else { 0.0 }, 0.1);
        for (index, (now, was)) in input.item_codes.iter().zip(&before).enumerate() {
            let expected = if index == axe * 3 + 1 { (was - 0.1).max(0.0) } else { *was };
            assert!((now - expected).abs() < 1e-6, "code number {index}");
        }
    }

    #[test]
    fn a_code_moves_the_way_its_inputs_were_wanted() {
        let world = Practice::new(3);
        let view = world.view();
        let mut input = Input::new(32, 18, 2, 1);
        input.new_world(&view).unwrap();
        let mut values = Vec::new();
        input.encode(&view, &world.observe(YOU), &mut values);
        let before = input.block_codes.clone();
        // Every input should have fired more: every code of a block in view goes up.
        input.learn_codes(&|_| 1.0, 0.1);
        let grass = 0;
        assert!(input.block_codes[grass * 2] > before[grass * 2] || before[grass * 2] == 1.0);
        assert!(input.block_codes.iter().zip(&before).all(|(now, was)| now >= was));
    }

    #[test]
    fn the_same_block_keeps_its_code_in_a_world_that_numbers_it_differently() {
        let mut input = Input::new(32, 18, 3, 1);
        let mut view = Practice::new(1).view();
        input.new_world(&view).unwrap();
        let log_row = input.block_names.iter().position(|name| name == "oak_log").unwrap();
        let code = input.block_codes[log_row * 3..log_row * 3 + 3].to_vec();
        view.block_names = vec!["air".into(), "stone".into(), "oak_leaves".into(), "oak_log".into()];
        view.block_flags = vec![IS_AIR, 0, IS_LEAVES, IS_LOG];
        input.new_world(&view).unwrap();
        assert_eq!(input.block_rows[3], log_row as u32);
        assert_eq!(&input.block_codes[log_row * 3..log_row * 3 + 3], &code[..]);
        assert!(input.block_names.contains(&"stone".to_string()));
    }
}
