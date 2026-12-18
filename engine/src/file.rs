//! Saving and loading brains, and the brain index.
//!
//! A brain that has run is not the brain that was loaded, so it is saved as a new file with a new
//! name of its own, and the file says which brain it came from and what it ran on in between.
//! Every save also adds a line to `index.tsv` in the same folder. Reading that file from top to
//! bottom gives every brain's family tree.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::brain::{Brain, Conn, Score, CONTROL, CONTROL_COUNT, INNER};
use crate::controls::{CONTROLS, FIRST_CONTROLS};
use crate::inputs::{MENU_COLUMNS, MENU_ROWS};
use crate::inputs::Input;
use crate::settings::Settings;

const MAGIC: &[u8; 8] = b"MCBRAIN2";
/// 1: every brain has the same seven controls. 2: the file lists the controls its brain has. 3: the
/// brain is shown items and menus, and the file holds the items' codes.
const VERSION: u32 = 3;
pub const INDEX_NAME: &str = "index.tsv";
const INDEX_HEADING: &str = "id\tparent\tfile\tsaved\tneurons\tconnections\tticks lived\tticks copying\twhat it ran on";

#[derive(Default)]
struct Out(Vec<u8>);

impl Out {
    fn u8(&mut self, v: u8) {
        self.0.push(v);
    }
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn i64(&mut self, v: i64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn u64(&mut self, v: u64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f32(&mut self, v: f32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn f64(&mut self, v: f64) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn text(&mut self, v: &str) {
        self.u32(v.len() as u32);
        self.0.extend_from_slice(v.as_bytes());
    }
}

struct In<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> In<'a> {
    fn take(&mut self, bytes: usize) -> Result<&'a [u8], String> {
        if self.at + bytes > self.data.len() {
            return Err("the file is cut short".to_string());
        }
        let slice = &self.data[self.at..self.at + bytes];
        self.at += bytes;
        Ok(slice)
    }
    fn u8(&mut self) -> Result<u8, String> {
        Ok(self.take(1)?[0])
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn i32(&mut self) -> Result<i32, String> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn i64(&mut self) -> Result<i64, String> {
        Ok(i64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn u64(&mut self) -> Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn f32(&mut self) -> Result<f32, String> {
        Ok(f32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn f64(&mut self) -> Result<f64, String> {
        Ok(f64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }
    fn text(&mut self) -> Result<String, String> {
        let length = self.u32()? as usize;
        if length > 1 << 24 {
            return Err("the file is damaged: a piece of text is far too long".to_string());
        }
        Ok(String::from_utf8_lossy(self.take(length)?).into_owned())
    }
    /// A count that the rest of the file is at least long enough to hold, at `each` bytes apiece.
    fn count(&mut self, each: usize) -> Result<usize, String> {
        let count = self.u32()? as usize;
        if count.saturating_mul(each.max(1)) > self.data.len() - self.at {
            return Err("the file is damaged: it promises more than it holds".to_string());
        }
        Ok(count)
    }
}

fn pack(brain: &Brain) -> Vec<u8> {
    pack_as(brain, VERSION, CONTROL_COUNT)
}

/// Packs a brain that has the first `controls` of the controls, in this version of the format. The
/// versions before 3 had no inputs for items, so those are left out along with what they feed.
fn pack_as(brain: &Brain, version: u32, controls: usize) -> Vec<u8> {
    let mut out = Out::default();
    out.0.extend_from_slice(MAGIC);
    out.u32(version);
    if version >= 2 {
        out.u32(controls as u32);
        for name in &CONTROLS[..controls] {
            out.text(name);
        }
    }
    out.text(&brain.lineage.id);
    out.text(&brain.lineage.parent);
    out.u32(brain.lineage.history.len() as u32);
    for line in &brain.lineage.history {
        out.text(line);
    }
    let settings: Vec<String> =
        Settings::NAMES.iter().map(|name| format!("{}={}", name, brain.settings.get(name).unwrap())).collect();
    out.text(&settings.join("\n"));

    let input = &brain.input;
    out.u32(input.width as u32);
    out.u32(input.height as u32);
    out.u32(input.code_size as u32);
    out.u64(input.code_random);
    out.u32(input.block_names.len() as u32);
    for name in &input.block_names {
        out.text(name);
    }
    for code in &input.block_codes {
        out.f32(*code);
    }
    out.u32(input.entity_names.len() as u32);
    for name in &input.entity_names {
        out.text(name);
    }
    for code in &input.entity_codes {
        out.f32(*code);
    }
    if version >= 3 {
        out.u32(MENU_COLUMNS as u32);
        out.u32(MENU_ROWS as u32);
        out.u32(input.item_names.len() as u32);
        for name in &input.item_names {
            out.text(name);
        }
        for code in &input.item_codes {
            out.f32(*code);
        }
    }

    out.i64(brain.ticks);
    out.i64(brain.learning_ticks);
    out.i64(brain.plastic_ticks);
    out.u64(brain.random_state);

    // The input neurons and their partners are implied by the input layer. The rest are listed.
    let neurons = brain.neurons();
    let partners = brain.has_partners();
    let listed_from = brain.sense_count * if partners { 2 } else { 1 };
    let inputs = if version >= 3 { brain.sense_count } else { brain.input.count_before_items() };
    let left_out = |i: usize| i < listed_from && i % brain.sense_count >= inputs;
    let number: Vec<u32> = (0..neurons).scan(0, |next, i| { let mine = *next; *next += !left_out(i) as u32; Some(mine) }).collect();
    out.u32((neurons - (0..neurons).filter(|&i| left_out(i)).count()) as u32);
    out.u8(partners as u8);
    out.u32((neurons - listed_from) as u32);
    for i in listed_from..neurons {
        out.u8(brain.role[i]);
        out.u8((brain.sign[i] < 0.0) as u8);
        out.u8(brain.learns[i] as u8);
        out.i32(brain.control_of[i]);
        out.text(&brain.label[i]);
        out.i64(brain.made[i]);
        out.i64(brain.last_fired[i]);
        for k in 0..controls {
            out.f32(brain.feedback[i * CONTROL_COUNT + k]);
        }
    }
    for i in (0..neurons).filter(|&i| !left_out(i)) {
        out.f32(brain.rate[i]);
    }

    let mut conns = brain.conns();
    conns.retain(|c| !left_out(c.from as usize) && !left_out(c.to as usize));
    out.u32(conns.len() as u32);
    for c in &conns {
        out.u32(number[c.from as usize]);
        out.u32(number[c.to as usize]);
        out.f32(c.strength);
        out.u8(c.delay);
        out.i64(c.born);
    }
    for k in 0..controls {
        out.f64(brain.score.overlap[k]);
    }
    for k in 0..controls {
        out.f64(brain.score.either[k]);
    }
    out.i64(brain.score.ticks);
    out.0
}

fn unpack(data: &[u8]) -> Result<Brain, String> {
    let mut read = In { data, at: 0 };
    if read.take(8)? != MAGIC {
        return Err("this is not a brain file made by this engine".to_string());
    }
    let version = read.u32()?;
    if version == 0 || version > VERSION {
        return Err(format!("this brain file is version {version}, and this engine reads up to version {VERSION}"));
    }
    // Which control each of the file's own is. A brain from before the rest were added has seven.
    let mut controls = Vec::new();
    if version == 1 {
        controls.extend(0..FIRST_CONTROLS);
    } else {
        for _ in 0..read.count(4)? {
            let name = read.text()?;
            match CONTROLS.iter().position(|known| *known == name) {
                Some(k) if !controls.contains(&k) => controls.push(k),
                _ => return Err(format!("the file is damaged, or from a newer engine: it has a control called '{name}'")),
            }
        }
    }
    let id = read.text()?;
    let parent = read.text()?;
    let mut history = Vec::new();
    for _ in 0..read.count(4)? {
        history.push(read.text()?);
    }
    let mut settings = Settings::default();
    for line in read.text()?.lines() {
        // A setting this engine no longer has is skipped, and one the file lacks keeps its default.
        let _ = settings.apply(line);
    }

    let width = read.u32()? as usize;
    let height = read.u32()? as usize;
    let code_size = read.u32()? as usize;
    if width == 0 || height == 0 || width > 1024 || height > 1024 || code_size == 0 || code_size > 64 {
        return Err("the file is damaged: its view has an impossible shape".to_string());
    }
    let mut input = Input::new(width, height, code_size, 0);
    input.code_random = read.u64()?;
    for _ in 0..read.count(4)? {
        input.block_names.push(read.text()?);
    }
    for _ in 0..input.block_names.len() * code_size {
        input.block_codes.push(read.f32()?);
    }
    for _ in 0..read.count(4)? {
        input.entity_names.push(read.text()?);
    }
    for _ in 0..input.entity_names.len() {
        input.entity_codes.push(read.f32()?);
    }
    if version >= 3 {
        if (read.u32()? as usize, read.u32()? as usize) != (MENU_COLUMNS, MENU_ROWS) {
            return Err("this brain was built for another size of menu grid than this engine's".to_string());
        }
        for _ in 0..read.count(4)? {
            input.item_names.push(read.text()?);
        }
        for _ in 0..input.item_names.len() * code_size {
            input.item_codes.push(read.f32()?);
        }
    }

    let ticks = read.i64()?;
    let learning_ticks = read.i64()?;
    let plastic_ticks = read.i64()?;
    let random_state = read.u64()?;

    let neurons = read.u32()? as usize;
    let partners = read.u8()? != 0;
    let inputs = if version >= 3 { input.count() } else { input.count_before_items() };
    let mut brain = Brain::bare(input, partners, 0, settings);
    let listed = read.count(40)?;
    let layers = if partners { 2 } else { 1 };
    if inputs * layers + listed != neurons {
        return Err("the file is damaged: its neurons don't add up".to_string());
    }
    // The inputs for items come after the others, and so do their partners. In a brain from before
    // it had them, everything after its own inputs moves up to make room. The order stays the same.
    let all_inputs = brain.sense_count;
    let place = |i: usize| -> usize {
        if i < inputs {
            i
        } else if i < inputs * layers {
            all_inputs + i - inputs
        } else {
            all_inputs * layers + i - inputs * layers
        }
    };
    let mut controls_found = 0;
    for _ in 0..listed {
        let role = read.u8()?;
        let holder = read.u8()? != 0;
        let learns = read.u8()? != 0;
        let control_of = read.i32()?;
        let label = read.text()?;
        if role != INNER && role != CONTROL {
            return Err("the file is damaged: a neuron has an unknown role".to_string());
        }
        let neuron = brain.add_neuron(role, holder, learns, label);
        brain.made[neuron] = read.i64()?;
        brain.last_fired[neuron] = read.i64()?;
        for &k in &controls {
            brain.feedback[neuron * CONTROL_COUNT + k] = read.f32()?;
        }
        if role == CONTROL {
            if control_of < 0 || control_of as usize >= controls.len() {
                return Err("the file is damaged: a control neuron has no control".to_string());
            }
            let k = controls[control_of as usize];
            brain.control_of[neuron] = k as i32;
            brain.control_neurons[k] = neuron;
            controls_found += 1;
        }
    }
    if controls_found != controls.len() {
        return Err("the file is damaged: it doesn't have one neuron for each control".to_string());
    }
    for i in 0..neurons {
        brain.rate[place(i)] = read.f32()?;
    }
    // A control the brain was saved without gets its neuron now, after all the others and with no
    // connections. Nothing reaches it, so it stays silent and the brain plays as it did, until
    // lessons that use it give it connections.
    for k in (0..CONTROL_COUNT).filter(|k| !controls.contains(k)) {
        let neuron = brain.add_neuron(CONTROL, false, true, CONTROLS[k].to_string());
        brain.control_of[neuron] = k as i32;
        brain.control_neurons[k] = neuron;
        brain.made[neuron] = ticks;
        brain.last_fired[neuron] = ticks;
    }

    let fixed = brain.conns();
    let count = read.count(21)?;
    // The wires from the new inputs to their partners. They have no others, so until lessons give
    // them some, what is on them reaches nothing.
    let mut all: Vec<Conn> = fixed.iter().copied().filter(|c| c.from as usize >= inputs).collect();
    all.reserve(count);
    for _ in 0..count {
        let mut c = Conn {
            from: read.u32()?,
            to: read.u32()?,
            strength: read.f32()?,
            delay: read.u8()?,
            born: read.i64()?,
            tag: 0.0,
            slow_tag: 0.0,
        };
        if c.from as usize >= neurons || c.to as usize >= neurons || !c.strength.is_finite() {
            return Err("the file is damaged: a connection points at a neuron that isn't there".to_string());
        }
        (c.from, c.to) = (place(c.from as usize) as u32, place(c.to as usize) as u32);
        all.push(c);
    }
    if all.len() < fixed.len() {
        return Err("the file is damaged: the fixed wires are missing".to_string());
    }
    brain.set_conns(all);
    let mut score = Score::default();
    for &k in &controls {
        score.overlap[k] = read.f64()?;
    }
    for &k in &controls {
        score.either[k] = read.f64()?;
    }
    score.ticks = read.i64()?;
    brain.score = score;

    brain.ticks = ticks;
    brain.learning_ticks = learning_ticks;
    brain.plastic_ticks = plastic_ticks;
    brain.random_state = random_state;
    brain.lineage.id = id;
    brain.lineage.parent = parent;
    brain.lineage.history = history;
    Ok(brain)
}

/// The date and time as text, in UTC, without any outside library.
pub fn stamp(seconds: u64) -> String {
    let days = (seconds / 86400) as i64;
    let rest = seconds % 86400;
    // Days since 1970 to a calendar date.
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let day_of_era = z.rem_euclid(146097);
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36524 - day_of_era / 146096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_part + 2) / 5 + 1;
    let month = if month_part < 10 { month_part + 3 } else { month_part - 9 };
    let year = year_of_era + era * 400 + if month <= 2 { 1 } else { 0 };
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}", rest / 3600, rest % 3600 / 60, rest % 60)
}

fn now_seconds() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// A short name no other saved brain has: eight letters and digits worked out from what the brain
/// is and the moment it was saved.
fn new_id(brain: &Brain) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    mix(brain.lineage.id.as_bytes());
    mix(&brain.ticks.to_le_bytes());
    mix(&brain.random_state.to_le_bytes());
    for strength in &brain.strength {
        mix(&strength.to_le_bytes());
    }
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    mix(&nanos.to_le_bytes());
    format!("{:08x}", (hash ^ hash >> 32) as u32)
}

/// Saves the brain as a new brain: it gets a name of its own, the brain it was becomes its
/// parent, and what it has run on since is written with it and into the index. After this the
/// brain in memory carries the new name and an empty history.
pub fn save(brain: &mut Brain, path: &Path) -> Result<(), String> {
    let was = brain.lineage.id.clone();
    if !was.is_empty() {
        brain.lineage.parent = was;
    }
    brain.lineage.id = new_id(brain);
    let bytes = pack(brain);
    if let Some(folder) = path.parent() {
        if !folder.as_os_str().is_empty() {
            fs::create_dir_all(folder).map_err(|e| format!("couldn't make the folder {}: {e}", folder.display()))?;
        }
    }
    // Written beside the file and then moved over it, so a save that is cut off leaves no half file.
    let partial = path.with_extension("partial");
    fs::write(&partial, &bytes).map_err(|e| format!("couldn't write {}: {e}", partial.display()))?;
    fs::rename(&partial, path).map_err(|e| format!("couldn't put the brain at {}: {e}", path.display()))?;

    let index = path.parent().unwrap_or(Path::new("")).join(INDEX_NAME);
    let fresh = !index.exists();
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&index)
        .map_err(|e| format!("couldn't open the index {}: {e}", index.display()))?;
    let clean = |text: &str| text.replace(['\t', '\n', '\r'], " ");
    let mut line = String::new();
    if fresh {
        line.push_str(INDEX_HEADING);
        line.push('\n');
    }
    line.push_str(&format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
        brain.lineage.id,
        if brain.lineage.parent.is_empty() { "-" } else { &brain.lineage.parent },
        clean(&path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()),
        stamp(now_seconds()),
        brain.neurons(),
        brain.connections(),
        brain.ticks,
        brain.learning_ticks,
        clean(&brain.lineage.history.join("; ")),
    ));
    file.write_all(line.as_bytes()).map_err(|e| format!("couldn't write the index: {e}"))?;
    brain.lineage.history.clear();
    Ok(())
}

/// Loads a brain. It arrives at rest, with an empty history of its own to add to.
pub fn load(path: &Path) -> Result<Brain, String> {
    let data = fs::read(path).map_err(|e| format!("couldn't read {}: {e}", path.display()))?;
    let mut brain = unpack(&data).map_err(|why| format!("{}: {why}", path.display()))?;
    brain.lineage.history.clear();
    brain.settle();
    Ok(brain)
}

/// Where a brain that was loaded from `from` is saved when no place is named: beside it, under a
/// name that says when.
pub fn next_to(from: &Path) -> PathBuf {
    let stem = from.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "brain".to_string());
    let when = stamp(now_seconds()).replace(' ', "_").replace(':', "-");
    from.with_file_name(format!("{stem}__{when}.brain"))
}

/// One line of the index.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub id: String,
    pub parent: String,
    pub file: String,
    pub saved: String,
    pub neurons: String,
    pub connections: String,
    pub ticks: String,
    pub what: String,
}

pub fn read_index(folder: &Path) -> Result<Vec<Entry>, String> {
    let path = folder.join(INDEX_NAME);
    let text = fs::read_to_string(&path).map_err(|e| format!("couldn't read {}: {e}", path.display()))?;
    let mut entries = Vec::new();
    for line in text.lines().skip(1) {
        let parts: Vec<&str> = line.split('\t').collect();
        if parts.len() < 9 {
            continue;
        }
        entries.push(Entry {
            id: parts[0].to_string(),
            parent: if parts[1] == "-" { String::new() } else { parts[1].to_string() },
            file: parts[2].to_string(),
            saved: parts[3].to_string(),
            neurons: parts[4].to_string(),
            connections: parts[5].to_string(),
            ticks: parts[6].to_string(),
            what: parts[8].to_string(),
        });
    }
    Ok(entries)
}

/// The index as a family tree: each brain under the brain it came from.
pub fn family_tree(entries: &[Entry]) -> String {
    fn under(entries: &[Entry], parent: &str, depth: usize, out: &mut String) {
        for entry in entries.iter().filter(|e| e.parent == parent) {
            out.push_str(&format!(
                "{}{}  {}  ({} neurons, {} connections, {} ticks lived)\n",
                "    ".repeat(depth),
                entry.id,
                entry.file,
                entry.neurons,
                entry.connections,
                entry.ticks
            ));
            if !entry.what.is_empty() {
                out.push_str(&format!("{}  ran on: {}\n", "    ".repeat(depth), entry.what));
            }
            under(entries, &entry.id, depth + 1, out);
        }
    }
    let mut out = String::new();
    // A brain whose parent isn't in this folder's index starts a tree of its own.
    let known: Vec<&str> = entries.iter().map(|e| e.id.as_str()).collect();
    let mut roots: Vec<String> = vec![String::new()];
    for entry in entries {
        if !entry.parent.is_empty() && !known.contains(&entry.parent.as_str()) && !roots.contains(&entry.parent) {
            roots.push(entry.parent.clone());
        }
    }
    for root in roots {
        under(entries, &root, 0, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Start;

    fn scratch(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("engine-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn a_brain_comes_back_from_its_file_as_it_went_in() {
        let folder = scratch("roundtrip");
        let mut settings = Settings::default();
        settings.randomness = 0.25;
        let mut brain = Brain::new(Input::new(4, 2, 2, 9), 5, true, Start::Full, 9, settings);
        brain.input.new_world(&crate::practice::Practice::new(1).view()).unwrap_err(); // a 32 by 18 world doesn't fit a 4 by 2 brain
        brain.ticks = 1234;
        brain.learning_ticks = 1000;
        brain.lineage.history.push("made for a test".to_string());
        let path = folder.join("one.brain");
        save(&mut brain, &path).unwrap();
        let back = load(&path).unwrap();
        assert_eq!(back.conns(), brain.conns());
        assert_eq!(back.settings, brain.settings);
        assert_eq!((back.neurons(), back.ticks, back.learning_ticks), (brain.neurons(), 1234, 1000));
        assert_eq!(back.label, brain.label);
        assert_eq!(back.sign, brain.sign);
        assert_eq!(back.control_neurons, brain.control_neurons);
        assert_eq!(back.feedback, brain.feedback);
        assert_eq!(back.lineage.id, brain.lineage.id);
        let _ = fs::remove_dir_all(&folder);
    }

    /// A brain saved when there were seven controls and no inputs for items opens with the rest
    /// added, and plays on exactly as it would have without them.
    #[test]
    fn a_brain_from_before_gets_the_new_controls_and_inputs_and_plays_as_it_did() {
        let mut before = Brain::new(Input::new(8, 4, 2, 3), 5, true, Start::Full, 3, Settings::default());
        let mut strong = before.conns(); // strong enough to act untaught
        strong.iter_mut().filter(|c| before.learns[c.to as usize] && c.from % 3 == 0).for_each(|c| c.strength = 4.0);
        before.set_conns(strong);
        let later: Vec<usize> = (FIRST_CONTROLS..CONTROL_COUNT).map(|k| before.control_neurons[k]).collect();
        before.remove_neurons(&later);
        before.ticks = 500;
        let (old_inputs, inputs) = (before.input.count_before_items(), before.sense_count);
        let bytes = pack_as(&before, 1, FIRST_CONTROLS);
        let mut back = unpack(&bytes).unwrap();
        assert_eq!(back.neurons(), before.neurons() + CONTROL_COUNT - FIRST_CONTROLS);
        let new_input = |i: u32| (i as usize) < 2 * inputs && i as usize % inputs >= old_inputs;
        let kept: Vec<Conn> = before.conns().into_iter().filter(|c| !new_input(c.from)).collect();
        assert!(kept.len() < before.conns().len() - 1000, "the old file knows nothing of the new inputs");
        let (wires, own): (Vec<Conn>, Vec<Conn>) = back.conns().into_iter().partition(|c| new_input(c.from));
        assert_eq!(own, kept, "its own connections are all there, between the same neurons");
        assert_eq!(wires.len(), inputs - old_inputs, "and each new input has its partner's wire and no more");
        for k in 0..CONTROL_COUNT {
            let neuron = back.control_neurons[k];
            assert_eq!((back.role[neuron], back.control_of[neuron]), (CONTROL, k as i32));
            assert_eq!(back.label[neuron], CONTROLS[k]);
        }

        // The same strong inputs, one after another, to both.
        let mut fired = 0;
        for step in 0..40 {
            let mut values: Vec<f32> = (0..inputs).map(|i| ((i * 7 + step * 13) % 10) as f32 / 9.0).collect();
            back.set_inputs(&values);
            values[old_inputs..].fill(0.0); // the brain from before has nothing to put these on
            before.set_inputs(&values);
            before.run_ms(50);
            back.run_ms(50);
            for k in 0..FIRST_CONTROLS {
                let (a, b) = (before.spikes[before.control_neurons[k]], back.spikes[back.control_neurons[k]]);
                assert_eq!(a, b, "{} at step {step}", CONTROLS[k]);
                fired += a;
            }
            for k in FIRST_CONTROLS..CONTROL_COUNT {
                assert_eq!(back.spikes[back.control_neurons[k]], 0);
            }
        }
        assert!(fired > 0, "the brain did something to compare");

        // And saved now, it comes back with all of them.
        let again = unpack(&pack(&back)).unwrap();
        assert_eq!(again.conns(), back.conns());
        assert_eq!((again.neurons(), again.control_neurons), (back.neurons(), back.control_neurons));
    }

    #[test]
    fn every_save_is_a_new_brain_whose_parent_is_the_one_before() {
        let folder = scratch("lineage");
        let mut brain = Brain::new(Input::new(2, 1, 1, 1), 2, true, Start::Sparse, 1, Settings::default());
        brain.lineage.history.push("made from nothing".to_string());
        save(&mut brain, &folder.join("a.brain")).unwrap();
        let first = brain.lineage.id.clone();
        let mut loaded = load(&folder.join("a.brain")).unwrap();
        loaded.ticks += 100;
        loaded.lineage.history.push("watched the teacher for 5 minutes".to_string());
        save(&mut loaded, &folder.join("b.brain")).unwrap();
        assert_ne!(loaded.lineage.id, first);
        assert_eq!(loaded.lineage.parent, first);

        let entries = read_index(&folder).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].parent, first);
        assert_eq!(entries[1].what, "watched the teacher for 5 minutes");
        let tree = family_tree(&entries);
        let lines: Vec<&str> = tree.lines().collect();
        assert!(lines[0].starts_with(&first));
        assert!(lines[2].starts_with(&format!("    {}", loaded.lineage.id)), "{tree}");
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_damaged_file_is_refused_with_a_reason() {
        let folder = scratch("damaged");
        let mut brain = Brain::new(Input::new(2, 1, 1, 1), 2, true, Start::Sparse, 1, Settings::default());
        let path = folder.join("a.brain");
        save(&mut brain, &path).unwrap();
        let bytes = fs::read(&path).unwrap();
        fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();
        let why = load(&path).unwrap_err();
        assert!(why.contains("cut short") || why.contains("damaged"), "{why}");
        fs::write(&path, b"not a brain at all").unwrap();
        assert!(load(&path).is_err());
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_date_stamp_is_a_real_calendar_date() {
        assert_eq!(stamp(0), "1970-01-01 00:00:00");
        assert_eq!(stamp(1_795_910_400), "2026-11-29 00:00:00");
        assert_eq!(stamp(951_782_400 + 3661), "2000-02-29 01:01:01");
    }
}
