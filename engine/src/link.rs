//! A brain running with the game, on its own clock.
//!
//! The brain does not wait for the game. It steps a thousand times a second for as long as the
//! engine runs, whether or not a world is open. The game is only where its input layer gets its
//! values from and where its output layer is read:
//!
//! - when a record arrives, it closes one stretch of brain time and its view is put on the input
//!   layer, where it is held until the next one;
//! - with no world open, or when records stop coming, the input layer holds darkness;
//! - the output layer always carries a value, each control's spikes over the last tick's worth of
//!   milliseconds, and it is sent to the game every few milliseconds, not once a tick.
//!
//! Commands can be given while it runs: any setting can be changed, and the brain can be told to
//! play, to only watch, to grow, to drop, to save or to stop.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::controls::Decision;
use crate::record::*;
use crate::session::Session;
use crate::structure;

pub const DEFAULT_PORT: u16 = 25598;
/// The output layer is sent to the game this often, in milliseconds of brain time.
const SEND_EVERY_MS: u64 = 10;
/// With no record for this long, the input layer goes dark.
const DARK_AFTER: Duration = Duration::from_millis(250);
/// How long to wait before trying the game again.
const RETRY: Duration = Duration::from_secs(2);
/// The brain never runs more than this far behind real time to catch up; past it, time is let go.
const MOST_CATCHING_UP_MS: u64 = 100;
const STATUS_EVERY_RECORDS: u64 = 40;

/// Something the person at the keyboard asked for while the brain runs.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// "name=value"
    Set(String),
    Play,
    Watch,
    Grow(String),
    Drop,
    Save,
    Quit,
}

/// Reads one line as a command. None if it isn't one.
pub fn parse_command(line: &str) -> Option<Command> {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        ["play"] | ["p"] => Some(Command::Play),
        ["watch"] | ["w"] => Some(Command::Watch),
        ["save"] | ["s"] => Some(Command::Save),
        ["quit"] | ["q"] | ["stop"] => Some(Command::Quit),
        ["drop"] => Some(Command::Drop),
        ["grow", way @ ("split" | "pair" | "single")] => Some(Command::Grow(way.to_string())),
        ["set", change] if change.contains('=') => Some(Command::Set(change.to_string())),
        [change] if change.contains('=') => Some(Command::Set(change.to_string())),
        _ => None,
    }
}

pub struct LiveOptions {
    pub port: u16,
    /// Start with the brain driving. Otherwise it only watches until told to play.
    pub playing: bool,
    /// Where to save everything the game sends, if anywhere.
    pub record_to: Option<PathBuf>,
    /// Stop when the game goes away, and not wait for it to come back.
    pub once: bool,
    /// Stop after this long.
    pub for_seconds: Option<f64>,
    pub quiet: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LiveReport {
    pub records: u64,
    pub controls_sent: u64,
    pub worlds: u64,
    pub dark_ticks: u64,
    pub brain_ms: u64,
}

enum Arrived {
    Connected(TcpStream),
    Header(View, Vec<u8>),
    Tick(Tick, Vec<u8>),
    Gone(Option<String>),
}

/// The connection to the game as a source of bytes that gives up when asked to stop.
struct Socket {
    stream: TcpStream,
    stop: Arc<AtomicBool>,
}

impl ByteSource for Socket {
    fn read_all(&mut self, into: &mut [u8]) -> bool {
        let mut at = 0;
        while at < into.len() {
            if self.stop.load(Ordering::Relaxed) {
                return false;
            }
            match self.stream.read(&mut into[at..]) {
                Ok(0) => return false,
                Ok(got) => at += got,
                // Nothing yet. The bytes read so far are kept, so a slow record isn't lost.
                Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
                Err(_) => return false,
            }
        }
        true
    }
}

/// Waits before trying the game again, in short naps so that stopping is quick.
fn nap(stop: &AtomicBool) {
    let until = Instant::now() + RETRY;
    while Instant::now() < until && !stop.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Keeps a connection to the game going on a thread of its own, and passes on what arrives.
fn keep_connected(port: u16, stop: Arc<AtomicBool>, once: bool, out: Sender<Arrived>) {
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    while !stop.load(Ordering::Relaxed) {
        let connected = TcpStream::connect_timeout(&address, Duration::from_millis(500)).and_then(|mut stream| {
            stream.set_nodelay(true)?;
            stream.set_read_timeout(Some(Duration::from_millis(200)))?;
            stream.write_all(HELLO)?;
            Ok(stream)
        });
        let stream = match connected {
            Ok(stream) => stream,
            Err(_) => {
                if once {
                    let _ = out.send(Arrived::Gone(Some(format!("nothing is listening on port {port}"))));
                    return;
                }
                nap(&stop);
                continue;
            }
        };
        let Ok(writer) = stream.try_clone() else { continue };
        if out.send(Arrived::Connected(writer)).is_err() {
            return;
        }
        let mut source = Socket { stream, stop: stop.clone() };
        let mut view = View::default();
        let mut tick = Tick::default();
        let mut raw = Vec::new();
        let why = loop {
            match read_message(&mut source, &mut view, &mut tick, &mut raw) {
                Message::Header => {
                    if out.send(Arrived::Header(view.clone(), raw.clone())).is_err() {
                        return;
                    }
                }
                Message::Tick => {
                    if out.send(Arrived::Tick(tick.clone(), raw.clone())).is_err() {
                        return;
                    }
                }
                Message::End => break None,
                Message::Bad(why) => break Some(why),
            }
        };
        if out.send(Arrived::Gone(why)).is_err() || once {
            return;
        }
        nap(&stop);
    }
}

fn in_words(decision: &Decision) -> String {
    let mut parts = Vec::new();
    for (bit, name) in KEY_NAMES.iter().enumerate() {
        if decision.keys >> bit & 1 != 0 {
            parts.push(name.to_lowercase());
        }
    }
    if decision.turn_yaw.abs() > 0.05 {
        parts.push(format!("turn {:.1} {}", decision.turn_yaw.abs(), if decision.turn_yaw > 0.0 { "right" } else { "left" }));
    }
    if decision.turn_pitch.abs() > 0.05 {
        parts.push(format!("look {:.1} {}", decision.turn_pitch.abs(), if decision.turn_pitch > 0.0 { "down" } else { "up" }));
    }
    if decision.slot > 0 {
        parts.push(format!("slot {}", decision.slot));
    }
    if parts.is_empty() { "nothing".to_string() } else { parts.join(", ") }
}

fn who(source: u8) -> &'static str {
    match source {
        YOU => "you have",
        THE_BRAIN => "the brain has",
        ANOTHER_PROGRAM => "another program has",
        _ => "nobody has",
    }
}

/// Runs the brain on its own clock until it is told to stop. `commands` is what the person at the
/// keyboard asks for meanwhile, and `save` is called when they ask for the brain to be saved.
pub fn live(
    session: &mut Session,
    options: &LiveOptions,
    commands: &Receiver<Command>,
    save: &mut dyn FnMut(&mut Session),
) -> Result<LiveReport, String> {
    let stop = Arc::new(AtomicBool::new(false));
    let (send, arrived) = channel();
    let link = {
        let stop = stop.clone();
        let (port, once) = (options.port, options.once);
        std::thread::spawn(move || keep_connected(port, stop, once, send))
    };
    let say = |text: String| {
        if !options.quiet {
            println!("{text}");
        }
    };

    // Before any world, darkness is an empty view of the size this brain was built for.
    let mut view = View {
        width: session.brain.input.width as i32,
        height: session.brain.input.height as i32,
        fov_degrees: 70.0,
        aspect: 16.0 / 9.0,
        max_distance: 48.0,
        reach: 4.5,
        ..View::default()
    };
    session.go_dark(&view);

    let mut report = LiveReport::default();
    let mut playing = options.playing;
    let mut writer: Option<TcpStream> = None;
    let mut world_open = false;
    let mut last_record = Instant::now();
    let mut last_tick_number = 0u32;
    let mut recording: Option<std::io::BufWriter<std::fs::File>> = None;
    let mut waiting_said = false;
    let mut result = Ok(());
    let tick_ms = session.brain.settings.tick_ms.max(1.0) as u64;

    let started = Instant::now();
    let mut done_ms = 0u64;
    let mut since_send = 0u64;
    let mut dark_ms = 0u64;
    'running: loop {
        // ---- what the person asked for
        loop {
            match commands.try_recv() {
                Ok(Command::Set(change)) => match session.brain.settings.apply(&change) {
                    Ok(()) => {
                        say(format!("set {change}"));
                        session.brain.lineage.history.push(format!("set {change} while running"));
                    }
                    Err(why) => say(why),
                },
                Ok(Command::Play) => {
                    playing = true;
                    say("Now playing. Touch the keyboard or mouse in the game to take over.".to_string());
                }
                Ok(Command::Watch) => {
                    playing = false;
                    say("Now only watching.".to_string());
                }
                Ok(Command::Grow(way)) => {
                    let what = match way.as_str() {
                        "split" => match structure::grow_split(&mut session.brain) {
                            Some((original, copy)) => format!("{original} split in two: {original} and {copy}"),
                            None => "there was no inner neuron to split".to_string(),
                        },
                        "pair" => {
                            let (pusher, holder) = structure::grow_pair(&mut session.brain);
                            format!("grew the pair {pusher} and {holder}")
                        }
                        _ => format!("grew {}", structure::grow_single(&mut session.brain, 1).join(" and ")),
                    };
                    say(format!("{what}; now {} neurons", session.brain.neurons()));
                    session.brain.lineage.history.push(what);
                }
                Ok(Command::Drop) => {
                    let names = structure::drop_idle(&mut session.brain);
                    say(if names.is_empty() { "No neuron was idle enough to drop.".to_string() } else { format!("Dropped {}.", names.join(" and ")) });
                }
                Ok(Command::Save) => save(session),
                Ok(Command::Quit) => break 'running,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => break,
            }
        }
        if options.for_seconds.map_or(false, |limit| started.elapsed().as_secs_f64() >= limit) {
            break;
        }

        // ---- what arrived from the game
        loop {
            match arrived.try_recv() {
                Ok(Arrived::Connected(stream)) => {
                    writer = Some(stream);
                    waiting_said = false;
                    say(format!("Connected to the game. {}", if playing { "Playing." } else { "Watching. Type play to let the brain play." }));
                }
                Ok(Arrived::Header(new_view, raw)) => {
                    say(format!(
                        "A world started: the view is {} by {} rays, {} kinds of block.",
                        new_view.width,
                        new_view.height,
                        new_view.block_names.len()
                    ));
                    if let Err(why) = session.new_world(&new_view) {
                        result = Err(why);
                        break 'running;
                    }
                    view = new_view;
                    world_open = true;
                    report.worlds += 1;
                    if let Some(path) = &options.record_to {
                        if recording.is_none() {
                            match std::fs::File::create(path) {
                                Ok(file) => {
                                    recording = Some(std::io::BufWriter::new(file));
                                    say(format!("Recording to {}", path.display()));
                                }
                                Err(e) => say(format!("Couldn't record to {}: {e}", path.display())),
                            }
                        }
                    }
                    if let Some(file) = recording.as_mut() {
                        let _ = file.write_all(&raw);
                    }
                }
                Ok(Arrived::Tick(tick, raw)) => {
                    if !world_open {
                        continue;
                    }
                    if let Some(file) = recording.as_mut() {
                        let _ = file.write_all(&raw);
                    }
                    // The record closes the stretch the brain has just run, and opens the next.
                    if session.dark {
                        session.finish_dark();
                    } else {
                        session.finish_stretch();
                    }
                    let may_copy = session.lessons.worth_copying(&tick);
                    session.take_record(&view, &tick, may_copy, None);
                    last_record = Instant::now();
                    last_tick_number = tick.fixed.tick;
                    report.records += 1;
                    for news in session.news.drain(..) {
                        say(news);
                    }
                    if report.records % STATUS_EVERY_RECORDS == 0 {
                        say(format!(
                            "record {} | {} the controls | {} | match {} | the brain wants: {} | {} neurons, {} connections",
                            report.records,
                            who(tick.fixed.source),
                            if may_copy && session.plastic() { "copying" } else { "not copying" },
                            {
                                let matched = session.brain.score.matched();
                                if matched < 0.0 { "-".to_string() } else { format!("{:.0}%", matched * 100.0) }
                            },
                            in_words(&session.brain.decide()),
                            session.brain.neurons(),
                            session.brain.connections()
                        ));
                    }
                }
                Ok(Arrived::Gone(why)) => {
                    writer = None;
                    world_open = false;
                    if let Some(why) = why {
                        say(format!("The link to the game stopped: {why}."));
                    } else {
                        say("The game went away.".to_string());
                    }
                    session.go_dark(&view);
                    if options.once {
                        break 'running;
                    }
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => break 'running,
            }
        }
        if writer.is_none() && !waiting_said && !options.once {
            say(format!("Waiting for the game on port {}. Start Minecraft with the recorder and open a world. The brain is running in darkness.", options.port));
            waiting_said = true;
        }
        // Records have stopped coming: the input layer goes dark.
        if !session.dark && last_record.elapsed() > DARK_AFTER {
            session.finish_stretch();
            session.go_dark(&view);
            dark_ms = 0;
        }

        // ---- the brain's own clock
        let due_ms = started.elapsed().as_millis() as u64;
        if due_ms > done_ms + MOST_CATCHING_UP_MS {
            done_ms = due_ms - MOST_CATCHING_UP_MS;
        }
        if due_ms <= done_ms {
            std::thread::sleep(Duration::from_micros(300));
            continue;
        }
        while done_ms < due_ms {
            session.brain.step_ms();
            done_ms += 1;
            report.brain_ms += 1;
            since_send += 1;
            if session.dark {
                // In darkness nothing closes a stretch, so the brain's own clock does, once a tick.
                dark_ms += 1;
                if dark_ms >= tick_ms {
                    dark_ms = 0;
                    session.finish_dark();
                    report.dark_ticks += 1;
                }
            }
            if since_send >= SEND_EVERY_MS {
                since_send = 0;
                if let (Some(stream), true) = (writer.as_mut(), world_open) {
                    let decision = session.brain.decide();
                    let control = Control {
                        tick: last_tick_number,
                        mode: playing as u8,
                        slot: decision.slot,
                        keys: decision.keys,
                        turn_yaw: decision.turn_yaw,
                        turn_pitch: decision.turn_pitch,
                    };
                    if stream.write_all(&pack_control(&control)).is_ok() {
                        report.controls_sent += 1;
                    }
                }
            }
        }
    }

    stop.store(true, Ordering::Relaxed);
    drop(arrived);
    let _ = link.join();
    if let Some(mut file) = recording {
        let _ = file.flush();
    }
    result.map(|()| report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::{Brain, Start};
    use crate::inputs::Input;
    use crate::practice::{teacher, Practice};
    use crate::settings::Settings;
    use std::net::TcpListener;

    #[test]
    fn commands_are_read_from_plain_lines() {
        assert_eq!(parse_command("play"), Some(Command::Play));
        assert_eq!(parse_command("set randomness=0.1"), Some(Command::Set("randomness=0.1".into())));
        assert_eq!(parse_command("copying=0"), Some(Command::Set("copying=0".into())));
        assert_eq!(parse_command("grow split"), Some(Command::Grow("split".into())));
        assert_eq!(parse_command("grow sideways"), None);
        assert_eq!(parse_command("q"), Some(Command::Quit));
        assert_eq!(parse_command("hello there"), None);
    }

    /// A stand-in for the recorder: it speaks the recorder's side of the link with a practice
    /// world behind it, in real time, and then goes away. The brain runs on its own clock against
    /// it, watches a person play, copies them, and keeps its output layer sent.
    #[test]
    fn the_brain_runs_on_its_own_clock_against_a_stand_in_for_the_game() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let game = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut hello = [0u8; 8];
            socket.read_exact(&mut hello).unwrap();
            assert_eq!(&hello, HELLO);
            let mut world = Practice::new(3);
            let view = world.view();
            socket.write_all(&pack_header(&view)).unwrap();
            socket.set_read_timeout(Some(Duration::from_millis(1))).unwrap();
            let mut controls = 0;
            let mut partial = Vec::new();
            for _ in 0..30 {
                let tick = world.observe(YOU);
                socket.write_all(&pack_tick(&tick)).unwrap();
                world.act(&teacher(&view, &tick));
                let until = Instant::now() + Duration::from_millis(50);
                while Instant::now() < until {
                    let mut buffer = [0u8; 256];
                    if let Ok(got) = socket.read(&mut buffer) {
                        partial.extend_from_slice(&buffer[..got]);
                        while partial.len() >= CONTROL_BYTES {
                            assert_eq!(&partial[..4], b"CTRL");
                            assert_eq!(partial[8], 0, "the brain was only watching");
                            partial.drain(..CONTROL_BYTES);
                            controls += 1;
                        }
                    }
                }
            }
            controls
        });

        let brain = Brain::new(Input::new(32, 18, 2, 1), 2, true, Start::Sparse, 1, Settings::default());
        let mut session = Session::new(brain);
        let (_keyboard, commands) = channel();
        let options = LiveOptions { port, playing: false, record_to: None, once: true, for_seconds: Some(20.0), quiet: true };
        let report = live(&mut session, &options, &commands, &mut |_| {}).unwrap();
        let controls = game.join().unwrap();

        assert_eq!(report.worlds, 1);
        assert_eq!(report.records, 30);
        assert!(controls >= 30, "the output layer was sent {controls} times in a second and a half");
        assert!(report.brain_ms >= 1000, "the brain ran {} ms of its own time", report.brain_ms);
        assert!(session.brain.learning_ticks >= 20, "it copied {} ticks", session.brain.learning_ticks);
    }

    #[test]
    fn with_no_game_the_brain_still_runs_in_darkness() {
        // A port nothing is listening on.
        let port = {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        let brain = Brain::new(Input::new(32, 18, 2, 1), 2, true, Start::Sparse, 1, Settings::default());
        let mut session = Session::new(brain);
        let (_keyboard, commands) = channel();
        let options = LiveOptions { port, playing: false, record_to: None, once: false, for_seconds: Some(0.6), quiet: true };
        let report = live(&mut session, &options, &commands, &mut |_| {}).unwrap();
        assert_eq!(report.records, 0);
        assert!(report.brain_ms >= 400, "{}", report.brain_ms);
        assert!(report.dark_ticks >= 8, "{}", report.dark_ticks);
        assert!(session.dark);
    }
}
