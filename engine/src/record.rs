//! The records the game sends, byte for byte as `recorder/src/recorder/Recorder.java` and
//! `RayView.java` write them. Everything is little-endian.
//!
//! A stream is a header, then one record per game tick. A recording file is the same bytes, saved.

use std::io::Read;

pub const TICK_MAGIC: u32 = 0x4B43_4954; // "TICK"
pub const CONTROL_MAGIC: u32 = 0x4C52_5443; // "CTRL"
pub const HELLO: &[u8] = b"MCBRAIN1";
/// The first format: the ray view, the body and the controls.
pub const HEADER_MAGIC: &[u8; 8] = b"MCBRHDR1";
/// The format since 2026-12-16, which also holds the menu or the inventory, and the names of items.
pub const HEADER_MAGIC_2: &[u8; 8] = b"MCBRHDR2";

/// The distance written when a ray hit nothing.
pub const NOTHING: u16 = 0xFFFF;
pub const DISTANCE_STEPS_PER_BLOCK: f32 = 256.0;

pub const TICK_FIXED_BYTES: usize = 68;
pub const CELL_BYTES: usize = 8;
pub const HEADER_FIXED_BYTES: usize = 40;
pub const HEADER_2_FIXED_BYTES: usize = 44;
pub const MENU_FIXED_BYTES: usize = 16;
pub const MENU_SLOT_BYTES: usize = 8;
pub const CONTROL_BYTES: usize = 20;

// Who had the controls during a tick.
pub const NOBODY: u8 = 0;
pub const YOU: u8 = 1;
pub const ANOTHER_PROGRAM: u8 = 2;
pub const THE_BRAIN: u8 = 3;

// Flags of a tick.
pub const ON_GROUND: u8 = 1;
pub const IN_WATER: u8 = 2;
pub const BLOCKED: u8 = 4;
pub const SCREEN_OPEN: u8 = 8;
pub const WINDOW_FOCUSED: u8 = 16;

// Flags of a block type, from the header.
pub const IS_LOG: u8 = 1;
pub const IS_LEAVES: u8 = 2;
pub const IS_AIR: u8 = 4;
pub const IS_FLUID: u8 = 8;

pub const CROSSHAIR_NOTHING: u8 = 0;
pub const CROSSHAIR_BLOCK: u8 = 1;
pub const CROSSHAIR_ENTITY: u8 = 2;

/// The face of a block a ray hit, numbered as the game does. 2 to 5 are the four sides.
pub const FACE_DOWN: u8 = 0;
pub const FACE_UP: u8 = 1;
pub const NO_FACE: u8 = 6;

pub const KEY_COUNT: usize = 13;
pub const KEY_NAMES: [&str; KEY_COUNT] =
    ["Forward", "Back", "Left", "Right", "Jump", "Sneak", "Sprint", "Attack", "Use", "Drop", "Inventory", "Swap hands", "Pick block"];
pub const FORWARD_BIT: u32 = 0;
pub const JUMP_BIT: u32 = 4;
pub const ATTACK_BIT: u32 = 7;

/// No real header comes near this. It stops a damaged length from asking for gigabytes.
const MAX_HEADER_BYTES: u32 = 16 << 20;
/// Far more rays across or down than any view will have.
const MAX_GRID_SIDE: i32 = 1024;

/// No hotbar at all, as in the practice world.
pub const NO_HOTBAR: u8 = 255;

/// What `Menu::screen` can be.
pub const NO_SCREEN: u8 = 0;
pub const A_MENU: u8 = 1;

/// One item slot of a menu.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MenuSlot {
    /// Item number plus one, or 0 for an empty slot.
    pub item: u16,
    pub count: u8,
    /// 0 new, 255 about to break.
    pub worn: u8,
    /// Its place in the menu, in the game's own menu pixels.
    pub x: i16,
    pub y: i16,
}

/// The menu that is open, or with none open the player's inventory. Empty in the first format.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Menu {
    /// 0 no screen, 1 a menu of slots, 2 any other screen.
    pub screen: u8,
    /// The hotbar key pressed in the menu, 1 to 9, or 0.
    pub hotbar_key: u8,
    /// The item on the pointer.
    pub carried: u16,
    pub carried_count: u8,
    pub pointer_x: i16,
    pub pointer_y: i16,
    pub width: i16,
    pub height: i16,
    /// How many of the slots the menu has. The rest are empty.
    pub slot_count: u16,
    pub slots: Vec<MenuSlot>,
}

/// One ray of the view. Distances are in 256ths of a block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cell {
    pub block: u16,
    pub distance: u16,
    pub face: u8,
    /// Entity type number plus one, or 0 for none.
    pub entity: u8,
    pub entity_distance: u16,
}

/// The part of a record that is the same size whatever the view: the player's body and controls.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TickFixed {
    pub magic: u32,
    pub tick: u32,
    pub source: u8,
    pub flags: u8,
    pub hotbar: u8,
    pub crosshair_kind: u8,
    pub crosshair_number: u16,
    /// Bits in the order of `KEY_NAMES`.
    pub keys: u16,
    pub crosshair_distance: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub speed_x: f32,
    pub speed_y: f32,
    pub speed_z: f32,
    pub health: f32,
    pub food: f32,
    /// Degrees the view turned this tick; right is positive. In a menu, where the view stands
    /// still, how far the pointer moved, at 4 menu pixels a degree.
    pub turn_yaw: f32,
    /// Down is positive.
    pub turn_pitch: f32,
}

/// A header, unpacked: the shape of the view and the game's tables.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub width: i32,
    pub height: i32,
    pub record_bytes: i32,
    /// Top to bottom.
    pub fov_degrees: f32,
    pub aspect: f32,
    pub max_distance: f32,
    /// How far the player can reach a block.
    pub reach: f32,
    pub block_flags: Vec<u8>,
    pub block_names: Vec<String>,
    pub entity_names: Vec<String>,
    /// Empty in the first format.
    pub item_names: Vec<String>,
    /// The item slots each record has room for, or 0 in the first format.
    pub menu_slots: usize,
}

impl View {
    pub fn is(&self, block: u16, flag: u8) -> bool {
        (block as usize) < self.block_flags.len() && (self.block_flags[block as usize] & flag) != 0
    }

    pub fn cells(&self) -> usize {
        (self.width.max(0) as usize) * (self.height.max(0) as usize)
    }

    /// The size of one record of this view.
    fn expected_record_bytes(&self) -> u64 {
        let menu = if self.menu_slots > 0 { MENU_FIXED_BYTES + self.menu_slots * MENU_SLOT_BYTES } else { 0 };
        TICK_FIXED_BYTES as u64 + self.width as u64 * self.height as u64 * CELL_BYTES as u64 + menu as u64
    }
}

/// One record, unpacked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tick {
    pub fixed: TickFixed,
    pub cells: Vec<Cell>,
    pub menu: Menu,
}

/// What the brain sends back for a record.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Control {
    /// The record this answers.
    pub tick: u32,
    /// 0 watch, 1 play.
    pub mode: u8,
    /// The hotbar slot to hold, 1 to 9, or 0 to leave it.
    pub slot: u8,
    pub keys: u16,
    pub turn_yaw: f32,
    pub turn_pitch: f32,
}

/// Anything bytes can be read from in order: a file, or the connection to the game.
pub trait ByteSource {
    /// Fills the whole of `into`, or returns false if the bytes ran out or reading was stopped.
    fn read_all(&mut self, into: &mut [u8]) -> bool;
}

/// A file or any other plain reader.
pub struct Plain<R: Read>(pub R);

impl<R: Read> ByteSource for Plain<R> {
    fn read_all(&mut self, into: &mut [u8]) -> bool {
        self.0.read_exact(into).is_ok()
    }
}

pub enum Message {
    Header,
    Tick,
    End,
    /// What was wrong with the stream.
    Bad(String),
}

fn u16_at(raw: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([raw[at], raw[at + 1]])
}

fn i16_at(raw: &[u8], at: usize) -> i16 {
    i16::from_le_bytes([raw[at], raw[at + 1]])
}

fn u32_at(raw: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([raw[at], raw[at + 1], raw[at + 2], raw[at + 3]])
}

fn f32_at(raw: &[u8], at: usize) -> f32 {
    f32::from_le_bytes([raw[at], raw[at + 1], raw[at + 2], raw[at + 3]])
}

pub fn unpack_fixed(raw: &[u8]) -> TickFixed {
    TickFixed {
        magic: u32_at(raw, 0),
        tick: u32_at(raw, 4),
        source: raw[8],
        flags: raw[9],
        hotbar: raw[10],
        crosshair_kind: raw[11],
        crosshair_number: u16_at(raw, 12),
        keys: u16_at(raw, 14),
        crosshair_distance: f32_at(raw, 16),
        x: f32_at(raw, 20),
        y: f32_at(raw, 24),
        z: f32_at(raw, 28),
        yaw: f32_at(raw, 32),
        pitch: f32_at(raw, 36),
        speed_x: f32_at(raw, 40),
        speed_y: f32_at(raw, 44),
        speed_z: f32_at(raw, 48),
        health: f32_at(raw, 52),
        food: f32_at(raw, 56),
        turn_yaw: f32_at(raw, 60),
        turn_pitch: f32_at(raw, 64),
    }
}

fn pack_fixed(fixed: &TickFixed, raw: &mut Vec<u8>) {
    raw.extend_from_slice(&fixed.magic.to_le_bytes());
    raw.extend_from_slice(&fixed.tick.to_le_bytes());
    raw.extend_from_slice(&[fixed.source, fixed.flags, fixed.hotbar, fixed.crosshair_kind]);
    raw.extend_from_slice(&fixed.crosshair_number.to_le_bytes());
    raw.extend_from_slice(&fixed.keys.to_le_bytes());
    for value in [
        fixed.crosshair_distance,
        fixed.x,
        fixed.y,
        fixed.z,
        fixed.yaw,
        fixed.pitch,
        fixed.speed_x,
        fixed.speed_y,
        fixed.speed_z,
        fixed.health,
        fixed.food,
        fixed.turn_yaw,
        fixed.turn_pitch,
    ] {
        raw.extend_from_slice(&value.to_le_bytes());
    }
}

fn unpack_menu(raw: &[u8], slots: usize) -> Menu {
    Menu {
        screen: raw[0],
        hotbar_key: raw[1],
        carried: u16_at(raw, 2),
        carried_count: raw[4],
        pointer_x: i16_at(raw, 6),
        pointer_y: i16_at(raw, 8),
        width: i16_at(raw, 10),
        height: i16_at(raw, 12),
        slot_count: u16_at(raw, 14),
        slots: (0..slots)
            .map(|index| {
                let at = MENU_FIXED_BYTES + index * MENU_SLOT_BYTES;
                MenuSlot { item: u16_at(raw, at), count: raw[at + 2], worn: raw[at + 3], x: i16_at(raw, at + 4), y: i16_at(raw, at + 6) }
            })
            .collect(),
    }
}

fn pack_menu(menu: &Menu, raw: &mut Vec<u8>) {
    raw.extend_from_slice(&[menu.screen, menu.hotbar_key]);
    raw.extend_from_slice(&menu.carried.to_le_bytes());
    raw.extend_from_slice(&[menu.carried_count, 0]);
    for value in [menu.pointer_x, menu.pointer_y, menu.width, menu.height] {
        raw.extend_from_slice(&value.to_le_bytes());
    }
    raw.extend_from_slice(&menu.slot_count.to_le_bytes());
    for slot in &menu.slots {
        raw.extend_from_slice(&slot.item.to_le_bytes());
        raw.extend_from_slice(&[slot.count, slot.worn]);
        raw.extend_from_slice(&slot.x.to_le_bytes());
        raw.extend_from_slice(&slot.y.to_le_bytes());
    }
}

/// Reads `count` names, each one length byte then the name. None if they run past the end.
fn read_names(raw: &[u8], at: &mut usize, count: usize) -> Option<Vec<String>> {
    let mut names = Vec::with_capacity(count);
    for _ in 0..count {
        if *at >= raw.len() {
            return None;
        }
        let length = raw[*at] as usize;
        *at += 1;
        if *at + length > raw.len() {
            return None;
        }
        names.push(String::from_utf8_lossy(&raw[*at..*at + length]).into_owned());
        *at += length;
    }
    Some(names)
}

fn write_names(raw: &mut Vec<u8>, names: &[String]) {
    for name in names {
        let bytes = name.as_bytes();
        let length = bytes.len().min(255);
        raw.push(length as u8);
        raw.extend_from_slice(&bytes[..length]);
    }
}

/// Reads the next message. A header fills `view`, a record fills `tick`. `raw` gets the message's
/// bytes exactly as they arrived, so a recording is just these written one after another.
pub fn read_message(source: &mut dyn ByteSource, view: &mut View, tick: &mut Tick, raw: &mut Vec<u8>) -> Message {
    let mut magic = [0u8; 4];
    if !source.read_all(&mut magic) {
        return Message::End;
    }
    if u32::from_le_bytes(magic) == TICK_MAGIC {
        if view.record_bytes < TICK_FIXED_BYTES as i32 {
            return Message::Bad("a record arrived before any header".into());
        }
        raw.clear();
        raw.resize(view.record_bytes as usize, 0);
        raw[..4].copy_from_slice(&magic);
        if !source.read_all(&mut raw[4..]) {
            return Message::End;
        }
        tick.fixed = unpack_fixed(raw);
        let cells = view.cells();
        tick.cells.clear();
        tick.cells.reserve(cells);
        for index in 0..cells {
            let at = TICK_FIXED_BYTES + index * CELL_BYTES;
            tick.cells.push(Cell {
                block: u16_at(raw, at),
                distance: u16_at(raw, at + 2),
                face: raw[at + 4],
                entity: raw[at + 5],
                entity_distance: u16_at(raw, at + 6),
            });
        }
        tick.menu = if view.menu_slots > 0 {
            unpack_menu(&raw[TICK_FIXED_BYTES + cells * CELL_BYTES..], view.menu_slots)
        } else {
            Menu::default()
        };
        return Message::Tick;
    }
    if magic != HEADER_MAGIC[..4] {
        return Message::Bad("the stream is out of step: this is neither a header nor a record".into());
    }
    let mut fixed = [0u8; HEADER_FIXED_BYTES];
    fixed[..4].copy_from_slice(&magic);
    if !source.read_all(&mut fixed[4..]) {
        return Message::End;
    }
    let header_bytes = u32_at(&fixed, 8);
    let record_bytes = u32_at(&fixed, 12);
    let block_count = u16_at(&fixed, 36) as usize;
    let entity_count = u16_at(&fixed, 38) as usize;
    let second = fixed[..8] == HEADER_MAGIC_2[..];
    let fixed_bytes = if second { HEADER_2_FIXED_BYTES } else { HEADER_FIXED_BYTES };
    if (!second && fixed[..8] != HEADER_MAGIC[..])
        || (header_bytes as usize) < fixed_bytes + block_count
        || header_bytes > MAX_HEADER_BYTES
    {
        return Message::Bad("the header doesn't add up".into());
    }
    raw.clear();
    raw.resize(header_bytes as usize, 0);
    raw[..HEADER_FIXED_BYTES].copy_from_slice(&fixed);
    if !source.read_all(&mut raw[HEADER_FIXED_BYTES..]) {
        return Message::End;
    }
    let mut read = View {
        width: u16_at(&fixed, 16) as i32,
        height: u16_at(&fixed, 18) as i32,
        record_bytes: record_bytes as i32,
        fov_degrees: f32_at(&fixed, 20),
        aspect: f32_at(&fixed, 24),
        max_distance: f32_at(&fixed, 28),
        reach: f32_at(&fixed, 32),
        ..View::default()
    };
    let item_count = if second { u16_at(raw, 40) as usize } else { 0 };
    read.menu_slots = if second { u16_at(raw, 42) as usize } else { 0 };
    let mut at = fixed_bytes;
    read.block_flags = raw[at..at + block_count].to_vec();
    at += block_count;
    let names = read_names(raw, &mut at, block_count).and_then(|blocks| {
        let entities = read_names(raw, &mut at, entity_count)?;
        let items = read_names(raw, &mut at, item_count)?;
        Some((blocks, entities, items))
    });
    match names {
        Some((blocks, entities, items)) => {
            read.block_names = blocks;
            read.entity_names = entities;
            read.item_names = items;
        }
        None => return Message::Bad("the header's name tables are cut short".into()),
    }
    // Worked out in 64 bits and with the grid capped, so a damaged header can't wrap the sum
    // round to a small number and have the cells read from past the end of a record.
    if read.width <= 0
        || read.height <= 0
        || read.width > MAX_GRID_SIDE
        || read.height > MAX_GRID_SIDE
        || record_bytes as u64 != read.expected_record_bytes()
    {
        return Message::Bad("the header describes records this program doesn't know how to read".into());
    }
    *view = read;
    Message::Header
}

pub fn pack_header(view: &View) -> Vec<u8> {
    let second = view.menu_slots > 0;
    let mut raw = vec![0u8; if second { HEADER_2_FIXED_BYTES } else { HEADER_FIXED_BYTES }];
    raw.extend_from_slice(&view.block_flags);
    write_names(&mut raw, &view.block_names);
    write_names(&mut raw, &view.entity_names);
    write_names(&mut raw, &view.item_names);
    let header_bytes = raw.len() as u32;
    let record_bytes = view.expected_record_bytes() as u32;
    raw[..8].copy_from_slice(if second { HEADER_MAGIC_2 } else { HEADER_MAGIC });
    if second {
        raw[40..42].copy_from_slice(&(view.item_names.len() as u16).to_le_bytes());
        raw[42..44].copy_from_slice(&(view.menu_slots as u16).to_le_bytes());
    }
    raw[8..12].copy_from_slice(&header_bytes.to_le_bytes());
    raw[12..16].copy_from_slice(&record_bytes.to_le_bytes());
    raw[16..18].copy_from_slice(&(view.width as u16).to_le_bytes());
    raw[18..20].copy_from_slice(&(view.height as u16).to_le_bytes());
    raw[20..24].copy_from_slice(&view.fov_degrees.to_le_bytes());
    raw[24..28].copy_from_slice(&view.aspect.to_le_bytes());
    raw[28..32].copy_from_slice(&view.max_distance.to_le_bytes());
    raw[32..36].copy_from_slice(&view.reach.to_le_bytes());
    raw[36..38].copy_from_slice(&(view.block_flags.len() as u16).to_le_bytes());
    raw[38..40].copy_from_slice(&(view.entity_names.len() as u16).to_le_bytes());
    raw
}

pub fn pack_tick(tick: &Tick) -> Vec<u8> {
    let mut raw = Vec::with_capacity(TICK_FIXED_BYTES + tick.cells.len() * CELL_BYTES);
    pack_fixed(&tick.fixed, &mut raw);
    for cell in &tick.cells {
        raw.extend_from_slice(&cell.block.to_le_bytes());
        raw.extend_from_slice(&cell.distance.to_le_bytes());
        raw.push(cell.face);
        raw.push(cell.entity);
        raw.extend_from_slice(&cell.entity_distance.to_le_bytes());
    }
    if !tick.menu.slots.is_empty() {
        pack_menu(&tick.menu, &mut raw);
    }
    raw
}

pub fn pack_control(control: &Control) -> [u8; CONTROL_BYTES] {
    let mut raw = [0u8; CONTROL_BYTES];
    raw[0..4].copy_from_slice(&CONTROL_MAGIC.to_le_bytes());
    raw[4..8].copy_from_slice(&control.tick.to_le_bytes());
    raw[8] = control.mode;
    raw[9] = control.slot;
    raw[10..12].copy_from_slice(&control.keys.to_le_bytes());
    raw[12..16].copy_from_slice(&control.turn_yaw.to_le_bytes());
    raw[16..20].copy_from_slice(&control.turn_pitch.to_le_bytes());
    raw
}

/// A record in which nothing is seen and nothing is pressed: what the input layer holds before a
/// world is loaded, and whenever no record has arrived. This is darkness.
pub fn dark_tick(view: &View) -> Tick {
    let mut tick = Tick::default();
    tick.fixed.magic = TICK_MAGIC;
    tick.fixed.source = NOBODY;
    tick.fixed.flags = ON_GROUND;
    tick.fixed.health = 20.0;
    tick.fixed.food = 20.0;
    tick.cells = vec![Cell { block: 0, distance: NOTHING, face: NO_FACE, entity: 0, entity_distance: NOTHING }; view.cells()];
    tick
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_view() -> View {
        View {
            width: 4,
            height: 3,
            record_bytes: (TICK_FIXED_BYTES + 12 * CELL_BYTES) as i32,
            fov_degrees: 70.0,
            aspect: 16.0 / 9.0,
            max_distance: 48.0,
            reach: 4.5,
            block_flags: vec![IS_AIR, 0, IS_LOG, IS_LEAVES],
            block_names: vec!["air".into(), "grass_block".into(), "oak_log".into(), "oak_leaves".into()],
            entity_names: vec!["item".into(), "chicken".into()],
            ..View::default()
        }
    }

    #[test]
    fn a_record_with_a_menu_survives_packing_and_reading() {
        let mut view = sample_view();
        view.item_names = vec!["air".into(), "oak_log".into(), "stone_axe".into()];
        view.menu_slots = 5;
        view.record_bytes += (MENU_FIXED_BYTES + 5 * MENU_SLOT_BYTES) as i32;
        let mut tick = dark_tick(&view);
        tick.fixed.keys = 1 << 10 | 1 << 7;
        tick.fixed.hotbar = 8;
        tick.menu = Menu {
            screen: A_MENU,
            hotbar_key: 4,
            carried: 2,
            carried_count: 64,
            pointer_x: -12,
            pointer_y: 83,
            width: 176,
            height: 166,
            slot_count: 3,
            slots: vec![MenuSlot::default(); 5],
        };
        tick.menu.slots[2] = MenuSlot { item: 3, count: 1, worn: 200, x: 8, y: 142 };

        // Two worlds in one stream: one with menus, and one in the first format, which has none.
        let mut bytes = pack_header(&view);
        bytes.extend(pack_tick(&tick));
        let first = sample_view();
        bytes.extend(pack_header(&first));
        bytes.extend(pack_tick(&dark_tick(&first)));
        let mut source = Plain(std::io::Cursor::new(bytes));
        let (mut v, mut t, mut raw) = (View::default(), Tick::default(), Vec::new());
        assert!(matches!(read_message(&mut source, &mut v, &mut t, &mut raw), Message::Header));
        assert_eq!(v, view);
        assert!(matches!(read_message(&mut source, &mut v, &mut t, &mut raw), Message::Tick));
        assert_eq!(t, tick);
        assert_eq!(raw.len(), view.record_bytes as usize);
        assert!(matches!(read_message(&mut source, &mut v, &mut t, &mut raw), Message::Header));
        assert_eq!(v, first);
        assert!(matches!(read_message(&mut source, &mut v, &mut t, &mut raw), Message::Tick));
        assert_eq!(t.menu, Menu::default());
        assert!(matches!(read_message(&mut source, &mut v, &mut t, &mut raw), Message::End));
    }

    #[test]
    fn a_header_and_a_record_survive_packing_and_reading() {
        let view = sample_view();
        let mut tick = dark_tick(&view);
        tick.fixed.tick = 2510;
        tick.fixed.source = THE_BRAIN;
        tick.fixed.keys = 1;
        tick.fixed.yaw = 6.07;
        tick.fixed.pitch = -24.67;
        tick.fixed.turn_yaw = 1.11;
        tick.cells[5] = Cell { block: 2, distance: 3186, face: 3, entity: 1, entity_distance: 800 };

        let mut bytes = pack_header(&view);
        assert_eq!(bytes.len() as u32, u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]));
        bytes.extend(pack_tick(&tick));
        let mut source = Plain(std::io::Cursor::new(bytes));
        let mut read_view = View::default();
        let mut read_tick = Tick::default();
        let mut raw = Vec::new();
        assert!(matches!(read_message(&mut source, &mut read_view, &mut read_tick, &mut raw), Message::Header));
        assert_eq!(read_view, view);
        assert!(matches!(read_message(&mut source, &mut read_view, &mut read_tick, &mut raw), Message::Tick));
        assert_eq!(read_tick, tick);
        assert_eq!(raw.len(), view.record_bytes as usize);
        assert!(matches!(read_message(&mut source, &mut read_view, &mut read_tick, &mut raw), Message::End));
    }

    #[test]
    fn a_record_before_a_header_is_refused() {
        let view = sample_view();
        let bytes = pack_tick(&dark_tick(&view));
        let mut source = Plain(std::io::Cursor::new(bytes));
        let (mut v, mut t, mut raw) = (View::default(), Tick::default(), Vec::new());
        assert!(matches!(read_message(&mut source, &mut v, &mut t, &mut raw), Message::Bad(_)));
    }

    #[test]
    fn a_control_message_is_twenty_bytes_in_the_recorders_layout() {
        let raw = pack_control(&Control { tick: 7, mode: 1, slot: 6, keys: 0x1081, turn_yaw: 1.5, turn_pitch: -2.0 });
        assert_eq!(&raw[0..4], b"CTRL");
        assert_eq!(u32_at(&raw, 4), 7);
        assert_eq!((raw[8], raw[9]), (1, 6));
        assert_eq!(u16_at(&raw, 10), 0x1081);
        assert_eq!(f32_at(&raw, 12), 1.5);
        assert_eq!(f32_at(&raw, 16), -2.0);
    }
}
