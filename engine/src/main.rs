//! The engine: a program that runs brains.
//!
//! A brain is a file. The engine makes one, teaches it, lets it play, changes how it learns while
//! it runs, and saves what it has become as a new brain that remembers where it came from.

mod brain;
mod controls;
mod er;
mod examine;
mod file;
mod inputs;
mod link;
mod look;
mod parallel;
mod pleasure;
mod practice;
mod record;
mod replay;
mod session;
mod settings;
mod structure;

use std::path::{Path, PathBuf};
use std::time::Instant;

use brain::{Brain, Start, CONTROL, CONTROL_COUNT, INNER, SENSE};
use controls::CONTROLS;
use inputs::Input;
use practice::Practice;
use session::{coach, darkness, play, teach, Outcome, Session};
use settings::Settings;

const TICKS_PER_MINUTE: f64 = 1200.0;

const HELP: &str = "\
engine: runs a brain of spiking neurons that learns to play Minecraft

  engine new --out FILE          Make a new brain, fed the rays.
      --inner N                  Free inner neurons to start with (default 6)
      --code-size N              Numbers in a block type's learned code (default 3)
      --start full|sparse        Fully connected (default), or three random connections each
      --no-partners              Don't give every input a holder that fires with it
      --seed N                   Which random brain (default 1)

  engine practice --state FILE   Teach and test a brain in the practice world. No game needed.
      --script \"...\"             What to do, in order (see below)
      --seed N                   Which practice world lessons are in (default 1)
      --worlds N                 How many worlds each `play` covers (default 1)
      --knocks S                 In lessons, knock the teacher's view about every S seconds (default 15)
      --recording FILE           A recording of someone playing, for the `replay` and `redo` steps
      --out FILE                Where to save the brain afterwards (default: beside --state)
      --no-save                  Don't save it
      --timing                   After each step, say where the computer's time went
      --threads N                Cores to share a lesson's work among (default: up to 8)

  engine watch --state FILE      Run the brain with the game, on its own clock. It watches you play.
  engine play --state FILE       The same, and the brain plays. Touch the keyboard or mouse to take over.
      --port N                   Where the recorder listens (default 25598)
      --no-record                Don't save what the game sends under brain/recordings
      --out FILE, --no-save      As for practice
      While it runs, type a line and press Enter:
        NAME=VALUE               change any setting
        play, watch              let the brain drive, or only watch
        grow split|pair|single   grow now, that way
        drop                     drop idle neurons now
        save                     save the brain as it is now, and carry on
        quit                     save and stop

  engine er --state FILE         Evolution Rounds: copy the brain, let every copy play, keep the best.
      --copies N                 How many copies a round (default 100)
      --worlds N                 Practice worlds each copy plays in (default 3)
      --minutes M                How long it plays in each (default 5)
      --rounds N                 How many rounds, each starting from the last winner (default 1)
      --criterion logs|pleasure  What makes a copy the best (default logs)
      --threads N                How many copies run at once (default: every core)
      --seed N                   Which worlds (default 1)
      Copies differ only through randomness, so switch some on: --set randomness=0.2

  engine examine FILE            A close look at a brain while it plays alone. Changes and saves nothing.
      --worlds N, --minutes M    How many worlds and how long in each (default 8 and 3)
      --seed N                   Which worlds (default 1)
      --without-inner            Cut the inner neurons off first, to see what they add or spoil
      --teacher-drives           The teacher plays and the brain only answers, as in a lesson
      --knocks S                 With --teacher-drives: knock the view about every S seconds (default 3)

  engine info FILE               What a saved brain is and where it came from.
      --connections N            Also list its N strongest connections
  engine index [FOLDER]          The family tree of the brains saved in a folder.
  engine settings                Every setting, what it means and its default.

  Any command that takes a brain also takes --set NAME=VALUE, as often as needed.

The script for `practice` is a list of steps separated by semicolons:
  teach MINUTES     The teacher plays and the brain watches.
  coach MINUTES     The brain plays and the teacher corrects it: for every view the teacher says
                    what it would have done there, and the brain learns from the difference.
  play MINUTES      The brain plays alone, in worlds it has not had lessons in.
  dark MINUTES      No world. The input layer holds darkness.
  replay PASSES     The recording is played to the brain that many times, and it learns by copying
                    what was done in it. Ends with a one-line check.
  redo [N]          The check in full: the brain is shown the recording's views in order with
                    nothing changing in it, and each answer is compared with what was done next.
                    With a number, also lists that many of the ticks that differ.
  set               Only changes settings.
  grow split|pair|single     Grow now, that way.
  drop              Drop idle neurons now.
Any step may end with settings to change before it runs, as NAME=VALUE. For example:
  \"play 5; teach 60; play 5; set copying=0 own_activity=0.02; play 10; play 10 randomness=0.1 own_activity=0\"
";

struct Options {
    words: Vec<String>,
}

impl Options {
    fn new(words: Vec<String>) -> Options {
        Options { words }
    }

    /// Takes `--name VALUE` out of the words, if it is there.
    fn value(&mut self, name: &str) -> Option<String> {
        let at = self.words.iter().position(|word| word == name)?;
        if at + 1 >= self.words.len() {
            fail(&format!("{name} needs a value after it"));
        }
        let value = self.words.remove(at + 1);
        self.words.remove(at);
        Some(value)
    }

    fn number<T: std::str::FromStr>(&mut self, name: &str, default: T) -> T {
        match self.value(name) {
            Some(text) => text.parse().unwrap_or_else(|_| fail(&format!("{name} needs a number, not '{text}'"))),
            None => default,
        }
    }

    fn flag(&mut self, name: &str) -> bool {
        match self.words.iter().position(|word| word == name) {
            Some(at) => {
                self.words.remove(at);
                true
            }
            None => false,
        }
    }

    /// Every `--set NAME=VALUE`.
    fn changes(&mut self) -> Vec<String> {
        let mut changes = Vec::new();
        while let Some(change) = self.value("--set") {
            changes.push(change);
        }
        changes
    }

    /// The next word that is not an option.
    fn word(&mut self) -> Option<String> {
        if self.words.is_empty() || self.words[0].starts_with("--") {
            return None;
        }
        Some(self.words.remove(0))
    }

    fn done(&self) {
        if let Some(word) = self.words.first() {
            fail(&format!("'{word}' is not something this command understands. `engine help` lists what is"));
        }
    }
}

fn fail(why: &str) -> ! {
    eprintln!("{why}");
    std::process::exit(1);
}

fn apply_changes(settings: &mut Settings, changes: &[String]) {
    for change in changes {
        if let Err(why) = settings.apply(change) {
            fail(&why);
        }
    }
}

fn percent(share: f64) -> String {
    if share < 0.0 { "-".to_string() } else { format!("{:.0}%", share * 100.0) }
}

/// How well each control follows the player or the teacher, for the ones either side has used.
fn match_by_control(brain: &Brain) -> Vec<String> {
    (0..CONTROL_COUNT)
        .filter(|&k| brain.score.matched_control(k) >= 0.0)
        .map(|k| format!("{} {}", CONTROLS[k], percent(brain.score.matched_control(k))))
        .collect()
}

fn describe(brain: &Brain) -> String {
    let neurons = brain.neurons();
    let partners = (0..neurons).filter(|&i| brain.partner_of[i] >= 0).count();
    let free = brain.free_inner();
    let holders = free.iter().filter(|&&i| brain.sign[i] < 0.0).count();
    format!(
        "{} neurons ({} inputs, {} partners, {} inner of which {} hold, {} controls) and {} connections",
        neurons,
        brain.sense_count,
        partners,
        free.len(),
        holders,
        CONTROL_COUNT,
        brain.connections()
    )
}

fn new_brain(mut options: Options) {
    let out = PathBuf::from(options.value("--out").unwrap_or_else(|| fail("`engine new` needs --out FILE")));
    let inner: usize = options.number("--inner", 6);
    let code_size: usize = options.number("--code-size", 3);
    let seed: u64 = options.number("--seed", 1);
    let start = match options.value("--start").as_deref() {
        None | Some("full") => Start::Full,
        Some("sparse") => Start::Sparse,
        Some(other) => fail(&format!("--start is 'full' or 'sparse', not '{other}'")),
    };
    let partners = !options.flag("--no-partners");
    let mut settings = Settings::default();
    // A brain that starts sparse keeps a limit on what one neuron may receive, as the first one had.
    if start == Start::Sparse {
        settings.max_incoming = 12.0;
    }
    apply_changes(&mut settings, &options.changes());
    options.done();
    // The view every recorder sends: 32 by 18 rays.
    let mut brain = Brain::new(Input::new(32, 18, code_size, seed), inner, partners, start, seed, settings);
    brain.lineage.history.push(format!(
        "made from nothing: seed {seed}, {} start, code size {code_size}",
        if start == Start::Full { "fully connected" } else { "sparse" }
    ));
    if let Err(why) = file::save(&mut brain, &out) {
        fail(&why);
    }
    println!("A new brain, {}: {}.", brain.lineage.id, describe(&brain));
    println!("Saved to {}", out.display());
}

fn load(path: &Path) -> Brain {
    file::load(path).unwrap_or_else(|why| fail(&why))
}

fn info(mut options: Options) {
    let path = PathBuf::from(options.word().unwrap_or_else(|| fail("`engine info` needs a brain file")));
    let listed: usize = options.number("--connections", 0);
    options.done();
    let brain = load(&path);
    println!("Brain {}, from {}", brain.lineage.id, path.display());
    println!("  parent: {}", if brain.lineage.parent.is_empty() { "none, it was made from nothing" } else { &brain.lineage.parent });
    println!("  {}", describe(&brain));
    println!(
        "  lived {} ticks ({:.1} minutes), {} of them copying",
        brain.ticks,
        brain.ticks as f64 / TICKS_PER_MINUTE,
        brain.learning_ticks
    );
    println!(
        "  input: {} by {} rays, the hotbar and hands, and menus; a code of {} numbers for each of {} block types and {} items met so far, and one for each of {} kinds of mob",
        brain.input.width,
        brain.input.height,
        brain.input.code_size,
        brain.input.block_names.len(),
        brain.input.item_names.len(),
        brain.input.entity_names.len()
    );
    for (row, name) in brain.input.block_names.iter().enumerate().take(12) {
        let k = brain.input.code_size;
        let code: Vec<String> = brain.input.block_codes[row * k..(row + 1) * k].iter().map(|v| format!("{v:.2}")).collect();
        println!("    {name}: {}", code.join(" "));
    }
    let changed = brain.settings.changed();
    println!("  settings changed from the defaults: {}", if changed.is_empty() { "none".to_string() } else { changed.join(", ") });
    if listed > 0 {
        let mut all = brain.conns();
        all.retain(|c| brain.learns[c.to as usize]);
        all.sort_by(|a, b| b.strength.partial_cmp(&a.strength).unwrap());
        println!("  the {} strongest learned connections:", listed.min(all.len()));
        for c in all.iter().take(listed) {
            let from = c.from as usize;
            println!(
                "    {:6.1}  {} {}  ->  {}   ({} ms)",
                c.strength,
                if brain.sign[from] < 0.0 { "holds" } else { "pushes" },
                brain.name(from),
                brain.name(c.to as usize),
                c.delay
            );
        }
        let by_role = |role: u8| all.iter().filter(|c| brain.role[c.to as usize] == role).count();
        println!("  learned connections into controls: {}, into inner neurons: {}", by_role(CONTROL), by_role(INNER));
        let _ = SENSE;
    }
}

fn index(mut options: Options) {
    let folder = PathBuf::from(options.word().unwrap_or_else(|| "brain/state".to_string()));
    options.done();
    match file::read_index(&folder) {
        Ok(entries) => print!("{}", file::family_tree(&entries)),
        Err(why) => fail(&why),
    }
}

fn list_settings() {
    let defaults = Settings::default();
    for name in Settings::NAMES {
        println!("{name} = {}\n    {}", defaults.get(name).unwrap(), Settings::describe(name));
    }
}

fn line(what: &str, outcome: &Outcome, extra: &str, seconds: f64) {
    let speed = if seconds > 0.0 { outcome.ticks as f64 / 20.0 / seconds } else { 0.0 };
    println!(
        "{what}: {extra}walking {}, attacking {}, turning {}, jumping {:.1}%, {:.0} spikes a tick  [{:.1} s, {:.0}x real time]",
        percent(outcome.walking),
        percent(outcome.attacking),
        percent(outcome.turning),
        outcome.jumping * 100.0,
        outcome.spikes_per_tick,
        seconds,
        speed
    );
}

fn practice_command(mut options: Options) {
    let state = PathBuf::from(options.value("--state").unwrap_or_else(|| fail("`engine practice` needs --state FILE")));
    let seed: u64 = options.number("--seed", 1);
    let worlds: u64 = options.number("--worlds", 1);
    let knock_seconds: f64 = options.number("--knocks", 15.0);
    let script = options.value("--script").unwrap_or_else(|| "play 5; teach 60; play 5".to_string());
    let recording_path = options.value("--recording").map(PathBuf::from);
    let out = options.value("--out").map(PathBuf::from);
    let no_save = options.flag("--no-save");
    let timing = options.flag("--timing");
    let threads: usize = options.number("--threads", std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(8));
    let changes = options.changes();
    options.done();
    parallel::start(threads);

    let mut brain = load(&state);
    apply_changes(&mut brain.settings, &changes);
    println!("Brain {}: {}.", brain.lineage.id, describe(&brain));
    if !changes.is_empty() {
        brain.lineage.history.push(format!("set {}", changes.join(" ")));
    }
    let recording = recording_path.as_ref().map(|path| {
        let recording = replay::Recording::read(path).unwrap_or_else(|why| fail(&why));
        println!(
            "Recording {}: {} records ({:.1} minutes) in {} world{}.",
            path.display(),
            recording.ticks(),
            recording.ticks() as f64 / TICKS_PER_MINUTE,
            recording.worlds.len(),
            if recording.worlds.len() == 1 { "" } else { "s" }
        );
        recording
    });
    let recording_name =
        recording_path.as_ref().and_then(|path| path.file_name()).map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let mut session = Session::new(brain);
    let mut lesson_world = Practice::new(seed);
    lesson_world.knock_view_every((knock_seconds * 20.0).round() as i32);
    let view = lesson_world.view();
    if let Err(why) = session.new_world(&view) {
        fail(&why);
    }

    for step in script.split(';').map(str::trim).filter(|step| !step.is_empty()) {
        let mut words: Vec<&str> = step.split_whitespace().collect();
        // Settings to change before this step runs.
        let mut set = Vec::new();
        while words.last().map_or(false, |word| word.contains('=')) {
            set.insert(0, words.pop().unwrap().to_string());
        }
        apply_changes(&mut session.brain.settings, &set);
        if !set.is_empty() {
            println!("set {}", set.join(" "));
            session.brain.lineage.history.push(format!("set {}", set.join(" ")));
        }
        let minutes = |words: &[&str]| -> f64 {
            words.get(1).and_then(|text| text.parse().ok()).unwrap_or_else(|| fail(&format!("'{step}' needs a number of minutes")))
        };
        let started = Instant::now();
        match words.first().copied() {
            Some("teach") => {
                let ticks = (minutes(&words) * TICKS_PER_MINUTE) as i64;
                if let Err(why) = session.new_world(&view) {
                    fail(&why);
                }
                let outcome = teach(&mut session, &mut lesson_world, ticks);
                let matched = session.brain.score.matched();
                line(
                    &format!("teach {} min", minutes(&words)),
                    &outcome,
                    &format!("the teacher chopped {} logs, the brain's match is {}, ", outcome.logs, percent(matched)),
                    started.elapsed().as_secs_f64(),
                );
                let per_control: Vec<String> =
                    match_by_control(&session.brain);
                println!("    match by control: {}", per_control.join(", "));
                session.brain.lineage.history.push(format!(
                    "watched the teacher for {} minutes in practice world {seed} (match {})",
                    minutes(&words),
                    percent(matched)
                ));
            }
            Some("coach") => {
                let ticks = (minutes(&words) * TICKS_PER_MINUTE) as i64;
                if let Err(why) = session.new_world(&view) {
                    fail(&why);
                }
                let outcome = coach(&mut session, &mut lesson_world, ticks);
                let matched = session.brain.score.matched();
                line(
                    &format!("coach {} min", minutes(&words)),
                    &outcome,
                    &format!("the brain played and chopped {} logs, its match with what the teacher would have done is {}, ", outcome.logs, percent(matched)),
                    started.elapsed().as_secs_f64(),
                );
                let per_control: Vec<String> =
                    match_by_control(&session.brain);
                println!("    match by control: {}", per_control.join(", "));
                session.brain.lineage.history.push(format!(
                    "played for {} minutes in practice world {seed} with the teacher correcting it: {} logs (match {})",
                    minutes(&words),
                    outcome.logs,
                    percent(matched)
                ));
            }
            Some("play") => {
                let ticks = (minutes(&words) * TICKS_PER_MINUTE) as i64;
                let mut total = Outcome::default();
                let mut teacher_logs = 0;
                let mut spikes = 0.0;
                for world_seed in seed + 1000..seed + 1000 + worlds {
                    let mut world = Practice::new(world_seed);
                    session.brain.settle();
                    if let Err(why) = session.new_world(&view) {
                        fail(&why);
                    }
                    let outcome = play(&mut session, &mut world, ticks);
                    total.ticks += outcome.ticks;
                    total.logs += outcome.logs;
                    total.felt += outcome.felt;
                    total.walking += outcome.walking * outcome.ticks as f64;
                    total.jumping += outcome.jumping * outcome.ticks as f64;
                    total.attacking += outcome.attacking * outcome.ticks as f64;
                    total.turning += outcome.turning * outcome.ticks as f64;
                    spikes += outcome.spikes_per_tick * outcome.ticks as f64;
                    teacher_logs += practice::teacher_alone(world_seed, ticks);
                }
                let all = total.ticks.max(1) as f64;
                total.walking /= all;
                total.jumping /= all;
                total.attacking /= all;
                total.turning /= all;
                total.spikes_per_tick = spikes / all;
                line(
                    &format!("play {} min in {} world{}", minutes(&words), worlds, if worlds == 1 { "" } else { "s" }),
                    &total,
                    &format!("the brain chopped {} logs (the teacher chops {}), pleasure {:.1}, ", total.logs, teacher_logs, total.felt),
                    started.elapsed().as_secs_f64(),
                );
                session.brain.lineage.history.push(format!(
                    "played alone for {} minutes in {} practice world{} from {}: {} logs (the teacher chops {})",
                    minutes(&words),
                    worlds,
                    if worlds == 1 { "" } else { "s" },
                    seed + 1000,
                    total.logs,
                    teacher_logs
                ));
            }
            Some("dark") => {
                let ticks = (minutes(&words) * TICKS_PER_MINUTE) as i64;
                let outcome = darkness(&mut session, &view, ticks);
                line(&format!("dark {} min", minutes(&words)), &outcome, "", started.elapsed().as_secs_f64());
                session.brain.lineage.history.push(format!("ran in darkness for {} minutes", minutes(&words)));
            }
            Some("replay") => {
                let recording = recording.as_ref().unwrap_or_else(|| fail("`replay` needs --recording FILE"));
                let passes: i64 = words
                    .get(1)
                    .and_then(|text| text.parse().ok())
                    .filter(|&passes| passes >= 1)
                    .unwrap_or_else(|| fail(&format!("'{step}' needs a number of times to play the recording")));
                let mut total = replay::Pass::default();
                for _ in 0..passes {
                    let pass = replay::replay(&mut session, recording).unwrap_or_else(|why| fail(&why));
                    total.ticks += pass.ticks;
                    total.copied += pass.copied;
                    total.spikes += pass.spikes;
                }
                let seconds = started.elapsed().as_secs_f64();
                let matched = session.brain.score.matched();
                println!(
                    "replay {passes} time{}: {} ticks, {} of them copied, the brain's match is {}, {:.0} spikes a tick  [{:.1} s, {:.0}x real time]",
                    if passes == 1 { "" } else { "s" },
                    total.ticks,
                    total.copied,
                    percent(matched),
                    total.spikes / total.ticks.max(1) as f64,
                    seconds,
                    if seconds > 0.0 { total.ticks as f64 / 20.0 / seconds } else { 0.0 }
                );
                let per_control: Vec<String> =
                    match_by_control(&session.brain);
                println!("    match by control: {}", per_control.join(", "));
                let check = replay::redo(&session.brain, recording).unwrap_or_else(|why| fail(&why));
                println!("    check: {}", check.brief());
                session.brain.lineage.history.push(format!(
                    "was played the recording {recording_name} {passes} time{} (match {}); then {}",
                    if passes == 1 { "" } else { "s" },
                    percent(matched),
                    check.brief()
                ));
            }
            Some("redo") => {
                let recording = recording.as_ref().unwrap_or_else(|| fail("`redo` needs --recording FILE"));
                let check = replay::redo(&session.brain, recording).unwrap_or_else(|why| fail(&why));
                let listed: usize = words.get(1).and_then(|text| text.parse().ok()).unwrap_or(0);
                print!("{}", check.report(listed));
            }
            Some("grow") => {
                let what = match words.get(1).copied() {
                    Some("split") => match structure::grow_split(&mut session.brain) {
                        Some((original, copy)) => format!("{original} split in two: {original} and {copy}"),
                        None => "there was no inner neuron to split".to_string(),
                    },
                    Some("pair") => {
                        let (pusher, holder) = structure::grow_pair(&mut session.brain);
                        format!("grew the pair {pusher} and {holder}")
                    }
                    Some("single") => format!("grew {}", structure::grow_single(&mut session.brain, 1).join(" and ")),
                    _ => fail(&format!("'{step}': grow is followed by split, pair or single")),
                };
                println!("{what}: now {}", describe(&session.brain));
                session.brain.lineage.history.push(what);
            }
            Some("drop") => {
                let names = structure::drop_idle(&mut session.brain);
                let what = if names.is_empty() { "no neuron was idle enough to drop".to_string() } else { format!("dropped {}", names.join(" and ")) };
                println!("{what}: now {}", describe(&session.brain));
                session.brain.lineage.history.push(what);
            }
            Some("set") => {}
            _ => fail(&format!("'{step}' is not a step. A step is teach, coach, play, dark, replay, redo, set, grow or drop")),
        }
        for news in session.news.drain(..) {
            println!("    {news}");
        }
        if timing {
            let t = session.timing;
            let whole = started.elapsed().as_secs_f64().max(1e-9);
            let share = |seconds: f64| format!("{:.0}%", seconds / whole * 100.0);
            println!(
                "    time: stepping the neurons {}, the notes {}, copying {}, other learning {}, upkeep {}, the input layer {}, the practice world {}",
                share(t.stepping), share(t.notes), share(t.copying), share(t.other_learning), share(t.upkeep), share(t.input), share(t.world)
            );
            session.timing = session::Timing::default();
        }
    }

    println!("Now: {}.", describe(&session.brain));
    if !no_save {
        let path = out.unwrap_or_else(|| file::next_to(&state));
        let was = session.brain.lineage.id.clone();
        if let Err(why) = file::save(&mut session.brain, &path) {
            fail(&why);
        }
        println!("Saved as brain {} (its parent is {was}) to {}", session.brain.lineage.id, path.display());
    }
}

fn live_command(mut options: Options, playing: bool) {
    let state = PathBuf::from(options.value("--state").unwrap_or_else(|| fail("this needs --state FILE")));
    let port: u16 = options.number("--port", link::DEFAULT_PORT);
    let no_record = options.flag("--no-record");
    let out = options.value("--out").map(PathBuf::from);
    let no_save = options.flag("--no-save");
    let changes = options.changes();
    options.done();

    let mut brain = load(&state);
    apply_changes(&mut brain.settings, &changes);
    println!("Brain {}: {}.", brain.lineage.id, describe(&brain));
    let record_to = if no_record {
        None
    } else {
        let folder = PathBuf::from("brain/recordings");
        let _ = std::fs::create_dir_all(&folder);
        let when = file::stamp(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0));
        Some(folder.join(format!("{}_live.mcrec", when.replace(' ', "_").replace(':', "-"))))
    };
    let (keyboard, commands) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::stdin().lines() {
            let Ok(line) = line else { break };
            if line.trim().is_empty() {
                continue;
            }
            match link::parse_command(&line) {
                Some(command) => {
                    if keyboard.send(command).is_err() {
                        break;
                    }
                }
                None => println!("'{}' is not a command. Type NAME=VALUE, play, watch, grow split|pair|single, drop, save or quit.", line.trim()),
            }
        }
    });
    println!("Type a line and press Enter: NAME=VALUE, play, watch, grow split|pair|single, drop, save, quit.");
    let live_options = link::LiveOptions { port, playing, record_to: record_to.clone(), once: false, for_seconds: None, quiet: false };
    let mut session = Session::new(brain);
    let began = session.brain.ticks;
    let saved_from = state.clone();
    let result = link::live(&mut session, &live_options, &commands, &mut |session| {
        let path = file::next_to(&saved_from);
        session.brain.lineage.history.push("ran with the game, saved while running".to_string());
        match file::save(&mut session.brain, &path) {
            Ok(()) => println!("Saved as brain {} to {}", session.brain.lineage.id, path.display()),
            Err(why) => println!("{why}"),
        }
    });
    let report = result.unwrap_or_else(|why| fail(&why));
    println!(
        "Ran {:.1} s of brain time: {} records from the game in {} world(s), {} ticks of darkness, the output layer sent {} times.",
        report.brain_ms as f64 / 1000.0,
        report.records,
        report.worlds,
        report.dark_ticks,
        report.controls_sent
    );
    session.brain.lineage.history.push(format!(
        "ran with the game for {} ticks ({} records, {} ticks of darkness), copying in {} of them{}",
        session.brain.ticks - began,
        report.records,
        report.dark_ticks,
        session.brain.learning_ticks,
        record_to.map(|path| format!("; recorded to {}", path.display())).unwrap_or_default()
    ));
    if !no_save {
        let path = out.unwrap_or_else(|| file::next_to(&state));
        if let Err(why) = file::save(&mut session.brain, &path) {
            fail(&why);
        }
        println!("Saved as brain {} to {}", session.brain.lineage.id, path.display());
    }
}

fn examine_command(mut options: Options) {
    let state = PathBuf::from(options.word().unwrap_or_else(|| fail("`engine examine` needs a brain file")));
    let seed: u64 = options.number("--seed", 1);
    let worlds: u64 = options.number("--worlds", 8);
    let minutes: f64 = options.number("--minutes", 3.0);
    let without_inner = options.flag("--without-inner");
    let teacher_drives = options.flag("--teacher-drives");
    let knock_seconds: f64 = options.number("--knocks", 3.0);
    options.done();
    let brain = load(&state);
    println!("Brain {}: {}.", brain.lineage.id, describe(&brain));
    let seeds: Vec<u64> = (seed + 1000..seed + 1000 + worlds).collect();
    let driver = if teacher_drives {
        examine::Driver::Teacher { knock_every_ticks: (knock_seconds * 20.0).round() as i32 }
    } else {
        examine::Driver::Brain
    };
    print!("{}", examine::examine(brain, &seeds, (minutes * TICKS_PER_MINUTE) as i64, without_inner, driver));
}

fn er_command(mut options: Options) {
    let state = PathBuf::from(options.value("--state").unwrap_or_else(|| fail("`engine er` needs --state FILE")));
    let copies: usize = options.number("--copies", 100);
    let worlds: u64 = options.number("--worlds", 3);
    let minutes: f64 = options.number("--minutes", 5.0);
    let rounds: u64 = options.number("--rounds", 1);
    let seed: u64 = options.number("--seed", 1);
    let threads: usize = options.number("--threads", std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4));
    let criterion = match options.value("--criterion").as_deref() {
        None | Some("logs") => er::Criterion::Logs,
        Some("pleasure") => er::Criterion::Pleasure,
        Some(other) => fail(&format!("--criterion is 'logs' or 'pleasure', not '{other}'")),
    };
    let out = options.value("--out").map(PathBuf::from);
    let no_save = options.flag("--no-save");
    let changes = options.changes();
    options.done();

    let mut parent = load(&state);
    apply_changes(&mut parent.settings, &changes);
    println!("Brain {}: {}.", parent.lineage.id, describe(&parent));
    if !changes.is_empty() {
        parent.lineage.history.push(format!("set {}", changes.join(" ")));
    }
    let s = &parent.settings;
    if s.randomness <= 0.0 {
        println!("Randomness is off, so every copy will be the same brain. Switch some on with --set randomness=0.2");
    }
    let ticks = (minutes * TICKS_PER_MINUTE) as i64;
    for round in 1..=rounds {
        // New worlds every round, so a brain is kept for playing well and not for knowing a world.
        let first = seed + 2000 + (round - 1) * worlds;
        let seeds: Vec<u64> = (first..first + worlds).collect();
        let started = Instant::now();
        let result = er::evolution_round(&parent, copies, &seeds, ticks, criterion, threads, round);
        let by = |score: &er::Score| score.by(criterion);
        let mean = result.scores.iter().map(by).sum::<f64>() / result.scores.len() as f64;
        let best = result.scores[result.winner_copy];
        let better = result.scores.iter().filter(|score| by(score) > by(&result.scores[0])).count();
        let what = format!(
            "Evolution Round {round}: {copies} copies, {worlds} worlds from {first}, {minutes} minutes each. The parent scored {:.1}, the copies averaged {:.1}, {} did better than the parent, and the best, copy {}, scored {:.1} ({} logs)",
            by(&result.scores[0]),
            mean,
            better,
            result.winner_copy,
            by(&best),
            best.logs
        );
        println!("{what}  [{:.0} s]", started.elapsed().as_secs_f64());
        parent = result.winner;
        parent.lineage.history.push(what);
    }
    if !no_save {
        let path = out.unwrap_or_else(|| file::next_to(&state));
        let was = parent.lineage.id.clone();
        if let Err(why) = file::save(&mut parent, &path) {
            fail(&why);
        }
        println!("Saved as brain {} (its parent is {was}) to {}", parent.lineage.id, path.display());
    }
}

fn main() {
    let mut words: Vec<String> = std::env::args().skip(1).collect();
    if words.is_empty() {
        print!("{HELP}");
        return;
    }
    let command = words.remove(0);
    let options = Options::new(words);
    match command.as_str() {
        "new" => new_brain(options),
        "practice" => practice_command(options),
        "watch" => live_command(options, false),
        "play" => live_command(options, true),
        "er" => er_command(options),
        "examine" => examine_command(options),
        "info" => info(options),
        "index" => index(options),
        "settings" => list_settings(),
        "help" | "--help" | "-h" => print!("{HELP}"),
        other => fail(&format!("'{other}' is not a command. `engine help` lists them")),
    }
}
