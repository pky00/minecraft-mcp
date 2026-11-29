// The brain program. See usage() below for the commands.

#include <winsock2.h>
#include <windows.h>

#include <conio.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <ctime>
#include <fstream>
#include <map>
#include <memory>
#include <stdexcept>
#include <string>
#include <thread>
#include <vector>

#include "brain.h"
#include "inspect.h"
#include "link.h"
#include "practice.h"
#include "record.h"
#include "senses.h"

namespace {

const int DEFAULT_PORT = 25598;
const int STARTING_INNER_NEURONS = 6;
const int TICKS_PER_MINUTE = 1200;
/** After this long with no key and no mouse movement, you count as away and the brain stops learning from you. */
const int AWAY_AFTER_TICKS = 100;
const float STILL_DEGREES = 0.05f;
const float OFF_BY_WINDOW_TICKS = 200;
const int STATUS_EVERY_TICKS = 40;
const int AUTOSAVE_EVERY_TICKS = 6000;
/** The match has to improve by this much to count as still learning. */
const double REAL_GAIN = 0.01;
/** A control counts as in use at least this much, so a barely used one doesn't swamp the credit notes. */
const double LEAST_IN_USE = 0.02;
const int RETRY_SECONDS = 2;

volatile bool stop_requested = false;

BOOL WINAPI on_console_event(DWORD) {
    stop_requested = true;
    return TRUE;
}

struct Options {
    std::string command;
    std::string file;
    std::string state;
    std::string dump;
    int port = DEFAULT_PORT;
    bool cpu = false;
    bool keep_recording = true;
    bool learn_from_programs = false;
    bool once = false;
    long long picture_at = -1;
    // Twenty minutes of watching holds as few as 16 jumps by the teacher, too few for a brain to
    // learn to jump at a step for certain. An hour is enough for most.
    double minutes = 60;
    double play_minutes = 5;
    double knock_seconds = 15;
    int trace = 0;
    uint64_t seed = 1;
    int passes = 1;
    int look_ahead = 10;
    std::vector<std::pair<std::string, double>> changes;  // settings to change, from --set
};

void usage() {
    std::printf(
        "brain <command> [options]\n"
        "\n"
        "  watch      Connect to the game, watch you play and learn from it.\n"
        "  play       The same, but the brain also plays. Touch the keyboard or mouse and it lets go.\n"
        "  record     Only save what the game sends to a recording. No brain.\n"
        "  replay F   Learn from a saved recording F, as fast as the computer allows.\n"
        "  practice   Test the brain in a small built-in world with a scripted teacher. No game needed.\n"
        "  selftest   Check the neuron against the presentation, the CPU against the GPU, and the file formats.\n"
        "  info       Print the saved brain: its neurons and every connection.\n"
        "  probe L    Ask the saved brain what it does for sense readings L, as in \"Log above=0.8,Looking up=0.2\".\n"
        "  inspect F  Show what a recording F holds, with a picture of the ray view at one tick (--tick N, default the last).\n"
        "\n"
        "  --state F          the brain file to load and save (default brain\\state\\brain.bin)\n"
        "  --port N           the recorder's port (default %d)\n"
        "  --cpu              don't use the GPU\n"
        "  --no-record        watch or play without saving a recording\n"
        "  --learn-from-programs  also learn while another program has the controls\n"
        "  --once             watch, play or record: stop when the game goes away instead of waiting for it\n"
        "  --passes N         replay: go through the recording this many times\n"
        "  --look-ahead N     replay: teach each turn as the player's average over the next N ticks (default 10,\n"
        "                     half a second; 1 teaches each tick's own turn)\n"
        "  --minutes N        practice: how long the brain watches the teacher (default 60)\n"
        "  --play-minutes N   practice: how long each solo test lasts (default 5)\n"
        "  --knocks N         practice: while the brain watches, the teacher's view is knocked to a random\n"
        "                     direction every N seconds on average, so it shows how to recover (default 15,\n"
        "                     0 for never)\n"
        "  --seed N           practice: which random world and brain\n"
        "  --dump F           practice: also save what the brain watched as a recording\n"
        "  --set NAME=VALUE   change one of the brain's settings, for trying things out\n"
        "\n"
        "While watching or playing: p switches between watch and play, s saves, q saves and quits.\n",
        DEFAULT_PORT);
}

bool parse(int argc, char** argv, Options& options) {
    for (int i = 1; i < argc; i++) {
        std::string word = argv[i];
        auto value = [&](std::string& into) {
            if (i + 1 >= argc) {
                std::printf("%s needs a value.\n", word.c_str());
                return false;
            }
            into = argv[++i];
            return true;
        };
        std::string text;
        if (word == "--cpu") {
            options.cpu = true;
        } else if (word == "--no-record") {
            options.keep_recording = false;
        } else if (word == "--learn-from-programs") {
            options.learn_from_programs = true;
        } else if (word == "--once") {
            options.once = true;
        } else if (word == "--tick") {
            if (!value(text)) return false;
            options.picture_at = std::atoll(text.c_str());
        } else if (word == "--state") {
            if (!value(options.state)) return false;
        } else if (word == "--dump") {
            if (!value(options.dump)) return false;
        } else if (word == "--set") {
            if (!value(text)) return false;
            size_t equals = text.find('=');
            Settings scratch;
            if (equals == std::string::npos || !change_setting(scratch, text.substr(0, equals), 0)) {
                std::printf("--set takes NAME=VALUE, where NAME is one of: %s.\n", setting_names().c_str());
                return false;
            }
            options.changes.push_back({text.substr(0, equals), std::atof(text.c_str() + equals + 1)});
        } else if (word == "--port") {
            if (!value(text)) return false;
            options.port = std::atoi(text.c_str());
        } else if (word == "--passes") {
            if (!value(text)) return false;
            options.passes = std::max(1, std::atoi(text.c_str()));
        } else if (word == "--look-ahead") {
            if (!value(text)) return false;
            options.look_ahead = std::max(1, std::atoi(text.c_str()));
        } else if (word == "--minutes") {
            if (!value(text)) return false;
            options.minutes = std::atof(text.c_str());
        } else if (word == "--play-minutes") {
            if (!value(text)) return false;
            options.play_minutes = std::atof(text.c_str());
        } else if (word == "--knocks") {
            if (!value(text)) return false;
            options.knock_seconds = std::max(0.0, std::atof(text.c_str()));
        } else if (word == "--trace") {
            if (!value(text)) return false;
            options.trace = std::max(0, std::atoi(text.c_str()));
        } else if (word == "--seed") {
            if (!value(text)) return false;
            options.seed = std::strtoull(text.c_str(), nullptr, 10);
        } else if (word.rfind("--", 0) == 0) {
            std::printf("Unknown option %s.\n", word.c_str());
            return false;
        } else if (options.command.empty()) {
            options.command = word;
        } else if (options.file.empty()) {
            options.file = word;
        } else {
            std::printf("Unexpected extra word: %s.\n", word.c_str());
            return false;
        }
    }
    return true;
}

/** The brain folder next to the build folder this program sits in, or the current folder if that isn't there. */
std::string brain_folder() {
    char path[MAX_PATH];
    DWORD length = GetModuleFileNameA(nullptr, path, MAX_PATH);
    std::string here(path, length);
    size_t slash = here.find_last_of("\\/");
    std::string folder = slash == std::string::npos ? "." : here.substr(0, slash);
    std::string candidate = folder + "\\..\\brain";
    DWORD attributes = GetFileAttributesA(candidate.c_str());
    if (attributes != INVALID_FILE_ATTRIBUTES && (attributes & FILE_ATTRIBUTE_DIRECTORY)) {
        // Tidied, so paths print as D:\...\brain rather than D:\...\build\..\brain.
        char tidy[MAX_PATH];
        DWORD tidy_length = GetFullPathNameA(candidate.c_str(), MAX_PATH, tidy, nullptr);
        return tidy_length > 0 && tidy_length < MAX_PATH ? std::string(tidy, tidy_length) : candidate;
    }
    return ".";
}

std::string state_path(const Options& options) {
    if (!options.state.empty()) {
        return options.state;
    }
    std::string folder = brain_folder() + "\\state";
    CreateDirectoryA(folder.c_str(), nullptr);
    return folder + "\\brain.bin";
}

std::string new_recording_path() {
    std::string folder = brain_folder() + "\\recordings";
    CreateDirectoryA(folder.c_str(), nullptr);
    std::time_t now = std::time(nullptr);
    std::tm local{};
    localtime_s(&local, &now);
    char name[64];
    std::strftime(name, sizeof(name), "%Y-%m-%d_%H-%M-%S.mcrec", &local);
    return folder + "\\" + name;
}

std::unique_ptr<Backend> choose_backend(const Options& options) {
    if (!options.cpu) {
        std::string why_not;
        Backend* gpu = make_gpu_backend(why_not);
        if (gpu != nullptr) {
            return std::unique_ptr<Backend>(gpu);
        }
        std::printf("The GPU can't be used: %s.\nRunning on the CPU instead.\n", why_not.c_str());
    }
    return std::unique_ptr<Backend>(make_cpu_backend());
}

/**
 * Decides which records are worth learning from: ones where the player had the controls, was
 * actually playing, and the record covers exactly one tick. Watching live and replaying a file
 * share this, so both learn from the same ticks.
 */
struct Lessons {
    bool from_programs = false;
    int away_ticks = 0;
    bool have_last = false;
    uint32_t last_tick = 0;

    /** The next record doesn't follow on from the last one seen. */
    void start_over() {
        have_last = false;
        away_ticks = 0;
    }

    bool worth_learning(const Tick& tick) {
        const TickFixed& f = tick.fixed;
        // When the game catches up after a stall it runs several ticks at once, and the recorder
        // sees only the last. That record's turn and keys cover more than one tick, so skip it.
        bool follows_on = have_last && f.tick == last_tick + 1;
        have_last = true;
        last_tick = f.tick;
        bool still = f.keys == 0 && std::fabs(f.turn_yaw) < STILL_DEGREES && std::fabs(f.turn_pitch) < STILL_DEGREES;
        away_ticks = f.source == YOU && still ? away_ticks + 1 : 0;
        bool someone_to_learn_from = f.source == YOU || (from_programs && f.source == ANOTHER_PROGRAM);
        return someone_to_learn_from && follows_on && !(f.flags & SCREEN_OPEN) && away_ticks < AWAY_AFTER_TICKS;
    }
};

/** One line for a tick: what the senses read, and what was done about it. you may be null. */
void print_trace(const Brain& brain, long long tick, const std::vector<float>& senses, const std::vector<float>* you,
                 const std::vector<float>& brain_did) {
    std::string line = "  tick " + std::to_string(tick) + " | sees:";
    char number[48];
    for (size_t i = 0; i < senses.size(); i++) {
        if (senses[i] > 0) {
            std::snprintf(number, sizeof(number), " %.2f,", senses[i]);
            line += " " + brain.senses[i] + number;
        }
    }
    line += " | did:";
    for (size_t k = 0; k < brain_did.size(); k++) {
        if (you != nullptr && ((*you)[k] > 0 || brain_did[k] > 0)) {
            std::snprintf(number, sizeof(number), " you %.2f brain %.2f,", (*you)[k], brain_did[k]);
            line += " " + brain.controls[k] + number;
        } else if (you == nullptr && brain_did[k] > 0) {
            std::snprintf(number, sizeof(number), " %.2f,", brain_did[k]);
            line += " " + brain.controls[k] + number;
        }
    }
    std::printf("%s\n", line.c_str());
}

/** A brain being run: the brain, where it is computed, and how well it has been matching the player. */
struct Session {
    Brain brain;
    std::unique_ptr<Backend> backend;
    Score score;
    double best_match = -1;
    long long best_at = 0;
    std::vector<std::string> news;
    bool tracing = false;
    /** What the brain saw and did in the last tick it ran, kept to compare with what the player then did. */
    std::vector<float> last_senses;
    std::vector<float> last_answer;
    long long steps = 0;
    /**
     * The player's ticks after the one being learned from, when they are known, which is only
     * when learning from a recording. The turns are then taught as the average over the stretch.
     */
    std::vector<const TickFixed*> following;

    /** Brings the brain's numbers back from where they are computed, before saving or printing it. */
    void bring_home() { backend->download(brain); }

    /** The next record doesn't follow on from the last one the brain ran, as after a new world. */
    void start_over() { last_answer.clear(); }

    /**
     * One game tick. The controls in a record are what happened since the record before it, so
     * they are the player's answer to the previous view. If learn is set they are compared with
     * the brain's own answer to that view, and the brain adjusts. Then the brain runs 50 ms on
     * this record's view, and what it wants to do about it is returned.
     */
    Decision step(const View& view, const Tick& tick, bool learn) {
        const Settings& s = brain.settings;
        if (learn && !last_answer.empty()) {
            learn_from(tick);
        }
        std::vector<float> senses = read_senses(view, tick, brain.senses);
        for (size_t i = 0; i < senses.size(); i++) {
            brain.drive[brain.sense_neurons[i]] = s.sense_drive * senses[i];
        }
        backend->run_tick(brain);
        for (int i = 0; i < brain.neurons(); i++) {
            brain.rate[i] += (brain.spikes[i] - brain.rate[i]) / s.rate_window_ticks;
        }
        last_senses = senses;
        last_answer = activity(brain);
        if (tracing && !learn) {
            print_trace(brain, steps, last_senses, nullptr, last_answer);
        }
        steps++;
        return decide(brain);
    }

    /** The learning step: the player's controls in this record against the brain's answer to the view before. */
    void learn_from(const Tick& tick) {
        const Settings& s = brain.settings;
        std::vector<float> you_did = what_you_did(tick, following, brain.controls);
        std::vector<float> error(you_did.size());
        for (size_t k = 0; k < error.size(); k++) {
            error[k] = you_did[k] - last_answer[k];
            float& off_by = brain.off_by[brain.control_neurons[k]];
            off_by += (std::fabs(error[k]) - off_by) / OFF_BY_WINDOW_TICKS;
        }
        // The tags and spike counts are still those of the tick the brain last ran.
        std::vector<float> weights = learning_weights(brain);
        std::vector<float> weighted(error.size());
        for (size_t k = 0; k < error.size(); k++) {
            weighted[k] = error[k] * weights[k];
        }
        backend->learn(brain, weighted);
        // For choosing new connections, each control's error counts relative to how much the
        // control is in use. Otherwise the turns, small and rare when a person plays, never earn
        // enough credit for a connection from the sense that should drive them.
        std::vector<float> relative(error.size());
        for (size_t k = 0; k < error.size(); k++) {
            double in_use = k < score.either.size() ? score.either[k] : 0;
            relative[k] = error[k] / (float)std::max(in_use, LEAST_IN_USE);
        }
        note_credit(brain, relative);
        score.add(you_did, last_answer);
        if (tracing) {
            print_trace(brain, steps - 1, last_senses, &you_did, last_answer);
        }
        brain.learning_ticks++;
        if (brain.learning_ticks % s.rewire_every_ticks == 0) {
            upkeep();
        }
    }

    /** Inner neurons that aren't a sense's fixed partner: the ones growing adds. */
    int free_inner_neurons() const {
        int count = 0;
        for (int i = 0; i < brain.neurons(); i++) {
            count += brain.role[i] == INNER && brain.partner_of[i] < 0 ? 1 : 0;
        }
        return count;
    }

    /** Rewires, and adds neurons if the match has stopped improving while still short of good. */
    void upkeep() {
        const Settings& s = brain.settings;
        backend->download(brain);
        brain.control_match.assign(brain.controls.size(), -1.0f);
        for (size_t k = 0; k < brain.controls.size(); k++) {
            brain.control_match[k] = (float)score.match((int)k);
        }
        rewire(brain);
        double match = score.match();
        if (match > best_match + REAL_GAIN) {
            best_match = match;
            best_at = brain.learning_ticks;
        } else if (brain.learning_ticks - best_at >= s.growth_patience_ticks && match >= 0 && match < s.good_enough_match
                && free_inner_neurons() < s.max_inner_neurons) {
            grow(brain, s.growth_step);
            best_at = brain.learning_ticks;
            best_match = match;
            news.push_back("Learning had stalled, so the brain grew to " + std::to_string(brain.neurons()) + " neurons.");
        }
        backend->upload(brain);
    }
};

bool names_are_known(const Brain& brain) {
    for (const std::string& name : brain.senses) {
        if (!known_sense(name)) {
            std::printf("This brain has a sense this program can't read: %s.\n", name.c_str());
            return false;
        }
    }
    for (const std::string& name : brain.controls) {
        if (!known_control(name)) {
            std::printf("This brain has a control this program can't work: %s.\n", name.c_str());
            return false;
        }
    }
    return true;
}

Brain new_brain(uint64_t seed) {
    return make_brain(starting_senses(), starting_controls(), STARTING_INNER_NEURONS, seed);
}

void apply_changes(const Options& options, Brain& brain) {
    for (const auto& change : options.changes) {
        change_setting(brain.settings, change.first, change.second);
        std::printf("Setting %s to %g.\n", change.first.c_str(), change.second);
    }
}

/** Loads the saved brain, or starts a new one if there is none yet. Returns false if the file is unusable. */
bool load_or_new(const Options& options, Brain& brain) {
    std::string path = state_path(options);
    if (GetFileAttributesA(path.c_str()) == INVALID_FILE_ATTRIBUTES) {
        brain = new_brain(options.seed);
        std::printf("No saved brain at %s, so this is a new one: %d neurons, %d connections.\n", path.c_str(),
                    brain.neurons(), brain.connections());
        apply_changes(options, brain);
        return true;
    }
    std::string error;
    if (!load_brain(brain, path, error)) {
        std::printf("Can't load the brain: %s.\n", error.c_str());
        return false;
    }
    std::printf("Loaded the brain from %s: %d neurons, %d connections, %lld ticks of learning.\n", path.c_str(),
                brain.neurons(), brain.connections(), brain.learning_ticks);
    apply_changes(options, brain);
    return names_are_known(brain);
}

void save(Session& session, const Options& options) {
    session.bring_home();
    std::string path = state_path(options);
    std::string error;
    if (save_brain(session.brain, path, error)) {
        std::printf("Saved the brain to %s.\n", path.c_str());
    } else {
        std::printf("Saving the brain failed: %s.\n", error.c_str());
    }
}

std::string percent(double share) {
    return share < 0 ? "-" : std::to_string((int)std::lround(share * 100)) + "%";
}

std::string in_words(const Decision& decision) {
    std::string text;
    for (int bit = 0; bit < KEY_COUNT; bit++) {
        if (decision.keys >> bit & 1) {
            text += std::string(text.empty() ? "" : " ") + KEY_NAMES[bit];
        }
    }
    char turn[64];
    if (std::fabs(decision.turn_yaw) > STILL_DEGREES || std::fabs(decision.turn_pitch) > STILL_DEGREES) {
        std::snprintf(turn, sizeof(turn), "%sturn %+.1f %+.1f", text.empty() ? "" : " ", decision.turn_yaw, decision.turn_pitch);
        text += turn;
    }
    return text.empty() ? "nothing" : text;
}

void print_news(Session& session) {
    for (const std::string& line : session.news) {
        std::printf("%s\n", line.c_str());
    }
    session.news.clear();
}

void print_matches(const Session& session) {
    for (size_t k = 0; k < session.brain.controls.size(); k++) {
        std::printf("    %-11s %s\n", session.brain.controls[k].c_str(), percent(session.score.match((int)k)).c_str());
    }
}

// ---------------------------------------------------------------- watch, play, record

const char* who(int source) {
    switch (source) {
        case YOU: return "you";
        case ANOTHER_PROGRAM: return "another program";
        case THE_BRAIN: return "the brain";
        default: return "nobody";
    }
}

int live(const Options& options, bool start_playing, bool record_only) {
    Session session;
    if (!record_only) {
        if (!load_or_new(options, session.brain)) {
            return 1;
        }
        session.backend = choose_backend(options);
        session.backend->upload(session.brain);
        std::printf("Running on the %s.\n", session.backend->name().c_str());
    }
    bool playing = start_playing;
    bool save_now = false;
    Link link;
    link.keep_waiting = [&]() {
        while (_kbhit()) {
            int key = _getch();
            if (key == 'q' || key == 'Q') {
                stop_requested = true;
            } else if ((key == 'p' || key == 'P') && !record_only) {
                playing = !playing;
                std::printf(playing ? "Now playing. Touch the keyboard or mouse in the game to take over.\n"
                                    : "Now only watching.\n");
            } else if ((key == 's' || key == 'S') && !record_only) {
                save_now = true;
            }
        }
        return !stop_requested;
    };

    std::ofstream recording;
    std::string recording_path;
    long long recorded_bytes = 0;
    long long ticks = 0;
    long long learned = 0;
    Lessons lessons;
    lessons.from_programs = options.learn_from_programs;
    bool said_waiting = false;

    while (!stop_requested) {
        std::string error;
        if (!link.open(options.port, error)) {
            if (!said_waiting) {
                std::printf("Waiting for the game on port %d. Start Minecraft with the recorder agent and open a world.\n",
                            options.port);
                said_waiting = true;
            }
            for (int i = 0; i < RETRY_SECONDS * 5 && link.keep_waiting(); i++) {
                std::this_thread::sleep_for(std::chrono::milliseconds(200));
            }
            continue;
        }
        said_waiting = false;
        std::printf("Connected to the game. %s\n",
                    record_only ? "Recording." : playing ? "Playing." : "Watching. Press p to let the brain play.");

        View view;
        Tick tick;
        std::vector<uint8_t> raw;
        std::string why;
        lessons.start_over();
        session.start_over();
        while (!stop_requested) {
            Message message = read_message(link, view, tick, raw, why);
            if (message == Message::END) {
                break;
            }
            if (message == Message::BAD) {
                std::printf("Stopped reading from the game: %s.\n", why.c_str());
                break;
            }
            // While records keep arriving, a read never has to wait, so the keys are looked at here too.
            link.keep_waiting();
            if (options.keep_recording || record_only) {
                if (!recording.is_open()) {
                    recording_path = new_recording_path();
                    recording.open(recording_path, std::ios::binary);
                    std::printf("Recording to %s\n", recording_path.c_str());
                }
                recording.write((const char*)raw.data(), raw.size());
                recorded_bytes += (long long)raw.size();
            }
            if (message == Message::HEADER) {
                std::printf("A world started: the view is %d by %d rays, %zu kinds of block.\n", view.width, view.height,
                            view.block_names.size());
                lessons.start_over();
                session.start_over();
                continue;
            }

            ticks++;
            Decision decision;
            bool learn = false;
            if (!record_only) {
                learn = lessons.worth_learning(tick);
                decision = session.step(view, tick, learn);
                learned += learn ? 1 : 0;
                print_news(session);
            }
            ControlMessage answer{};
            answer.magic = CONTROL_MAGIC;
            answer.tick = tick.fixed.tick;
            answer.mode = playing ? 1 : 0;
            answer.keys = decision.keys;
            answer.turn_yaw = decision.turn_yaw;
            answer.turn_pitch = decision.turn_pitch;
            if (!link.write(&answer, sizeof(answer))) {
                break;
            }

            if (ticks % STATUS_EVERY_TICKS == 0) {
                if (record_only) {
                    std::printf("tick %lld | %s has the controls | %.1f MB recorded\n", ticks, who(tick.fixed.source),
                                recorded_bytes / 1048576.0);
                } else {
                    std::printf("tick %lld | %s has the controls | %s | match %s | brain wants: %s | %d neurons, %d connections\n",
                                ticks, who(tick.fixed.source), learn ? "learning" : "not learning",
                                percent(session.score.match()).c_str(), in_words(decision).c_str(),
                                session.brain.neurons(), session.brain.connections());
                }
                std::fflush(stdout);
            }
            if (!record_only && (save_now || ticks % AUTOSAVE_EVERY_TICKS == 0)) {
                save(session, options);
                save_now = false;
            }
        }
        link.close();
        if (!stop_requested) {
            std::printf("The game went away.\n");
        }
        if (options.once) {
            break;
        }
    }

    if (!record_only) {
        std::printf("Watched %lld ticks and learned from %lld of them. Match by control:\n", ticks, learned);
        print_matches(session);
        save(session, options);
    }
    if (recording.is_open()) {
        recording.close();
        std::printf("The recording is %s (%.1f MB).\n", recording_path.c_str(), recorded_bytes / 1048576.0);
    }
    return 0;
}

// ---------------------------------------------------------------- replay

int replay(const Options& options) {
    if (options.file.empty()) {
        std::printf("Say which recording: brain replay <file>\n");
        return 1;
    }
    Session session;
    if (!load_or_new(options, session.brain)) {
        return 1;
    }
    session.backend = choose_backend(options);
    std::printf("Running on the %s.\n", session.backend->name().c_str());

    // The whole recording is read first. Learning a tick needs the ticks after it, for the turns.
    struct Read {
        bool header = false;
        View view;   // for a header
        Tick tick;   // for a record
    };
    std::vector<Read> messages;
    {
        FileSource file(options.file);
        if (!file.is_open()) {
            std::printf("Can't open %s.\n", options.file.c_str());
            return 1;
        }
        View view;
        Tick tick;
        std::vector<uint8_t> raw;
        std::string why;
        while (true) {
            Message message = read_message(file, view, tick, raw, why);
            if (message == Message::END) {
                break;
            }
            if (message == Message::BAD) {
                std::printf("Stopped reading %s: %s.\n", options.file.c_str(), why.c_str());
                return 1;
            }
            Read one;
            one.header = message == Message::HEADER;
            if (one.header) {
                one.view = view;
            } else {
                one.tick = tick;
            }
            messages.push_back(std::move(one));
        }
    }
    if (options.look_ahead > 1) {
        std::printf("Each turn is taught as the player's average over %d ticks, %.2g seconds.\n", options.look_ahead,
                    options.look_ahead / 20.0);
    }

    for (int pass = 1; pass <= options.passes && !stop_requested; pass++) {
        settle(session.brain);
        session.backend->upload(session.brain);
        session.start_over();
        Lessons lessons;
        lessons.from_programs = options.learn_from_programs;
        const View* view = nullptr;
        long long ticks = 0;
        long long learned = 0;
        for (size_t i = 0; i < messages.size() && !stop_requested; i++) {
            if (messages[i].header) {
                view = &messages[i].view;
                lessons.start_over();
                session.start_over();
                continue;
            }
            if (view == nullptr) {
                continue;
            }
            const Tick& tick = messages[i].tick;
            bool learn = lessons.worth_learning(tick);
            session.following.clear();
            if (learn) {
                // The ticks that follow on directly, with the same hands on the controls and no screen open.
                for (size_t j = i + 1; j < messages.size() && (int)session.following.size() + 1 < options.look_ahead; j++) {
                    const TickFixed& next = messages[j].tick.fixed;
                    const TickFixed& before = messages[j - 1].tick.fixed;
                    if (messages[j].header || next.tick != before.tick + 1 || next.source != tick.fixed.source
                            || (next.flags & SCREEN_OPEN)) {
                        break;
                    }
                    session.following.push_back(&next);
                }
            }
            session.step(*view, tick, learn);
            print_news(session);
            ticks++;
            learned += learn ? 1 : 0;
        }
        session.following.clear();
        std::printf("Pass %d: %lld ticks, learned from %lld, match %s.\n", pass, ticks, learned,
                    percent(session.score.match()).c_str());
        session.bring_home();
    }
    print_matches(session);
    save(session, options);
    return 0;
}

// ---------------------------------------------------------------- practice

/**
 * Lets the teacher or the brain play alone in a fresh copy of a practice world. Returns the logs
 * chopped, and says how much of the time each control was in use.
 */
int play_alone(Session* session, uint64_t world_seed, long long ticks, const char* label, int trace = 0) {
    Practice world(world_seed);
    View view = world.view();
    if (session != nullptr) {
        session->bring_home();
        settle(session->brain);
        session->backend->upload(session->brain);
        session->start_over();
        session->steps = 0;
    }
    long long forward = 0;
    long long jump = 0;
    long long attack = 0;
    long long turning = 0;
    long long blocked = 0;
    for (long long t = 0; t < ticks && !stop_requested; t++) {
        Tick tick = world.observe(session != nullptr ? THE_BRAIN : YOU);
        if (session != nullptr) {
            session->tracing = t < trace;
        }
        Decision decision = session != nullptr ? session->step(view, tick, false) : teacher(view, tick);
        forward += decision.keys & 1;
        jump += decision.keys >> 4 & 1;
        attack += decision.keys >> 7 & 1;
        blocked += (tick.fixed.flags & BLOCKED) != 0;
        turning += std::fabs(decision.turn_yaw) > STILL_DEGREES || std::fabs(decision.turn_pitch) > STILL_DEGREES;
        world.act(decision);
    }
    if (session != nullptr) {
        session->tracing = false;
    }
    double share = ticks > 0 ? 100.0 / ticks : 0;
    std::printf("%s chops %d logs in %g minutes (walking %.0f%% of the time, attacking %.0f%%, turning %.0f%%, "
                "jumping %.1f%%, stopped by something %.1f%%).\n",
                label, world.logs_chopped(), ticks / (double)TICKS_PER_MINUTE, forward * share, attack * share,
                turning * share, jump * share, blocked * share);
    return world.logs_chopped();
}

int practice(const Options& options) {
    Session session;
    if (!options.state.empty()) {
        if (!load_or_new(options, session.brain)) {
            return 1;
        }
    } else {
        session.brain = new_brain(options.seed);
        std::printf("A new brain: %d neurons, %d connections.\n", session.brain.neurons(), session.brain.connections());
        apply_changes(options, session.brain);
    }
    session.backend = choose_backend(options);
    session.backend->upload(session.brain);
    std::printf("Running on the %s.\n", session.backend->name().c_str());

    long long watch_ticks = (long long)(options.minutes * TICKS_PER_MINUTE);
    long long play_ticks = (long long)(options.play_minutes * TICKS_PER_MINUTE);
    uint64_t test_world = options.seed + 1000;

    int teacher_logs = play_alone(nullptr, test_world, play_ticks, "The teacher alone");
    int before = play_alone(&session, test_world, play_ticks, "The brain before watching");

    session.bring_home();
    settle(session.brain);
    session.backend->upload(session.brain);
    session.start_over();
    session.steps = 0;
    Lessons lessons;
    Practice world(options.seed);
    world.knock_view_every((int)std::lround(options.knock_seconds * TICKS_PER_MINUTE / 60));
    View view = world.view();
    std::ofstream dump;
    if (!options.dump.empty()) {
        dump.open(options.dump, std::ios::binary);
        std::vector<uint8_t> header = pack_header(view);
        dump.write((const char*)header.data(), header.size());
    }
    std::printf("Watching the teacher for %g minutes of game time...\n", options.minutes);
    auto started = std::chrono::steady_clock::now();
    for (long long t = 1; t <= watch_ticks && !stop_requested; t++) {
        // Exactly what the real recorder sends: the view now, with the controls used in the tick
        // that led to it. The brain is given nothing the game wouldn't give it.
        Tick tick = world.observe(YOU);
        if (dump.is_open()) {
            std::vector<uint8_t> raw = pack_tick(tick);
            dump.write((const char*)raw.data(), raw.size());
        }
        session.tracing = t > watch_ticks - options.trace;
        session.step(view, tick, lessons.worth_learning(tick));
        print_news(session);
        world.act(teacher(view, tick));
        if (t % (2 * TICKS_PER_MINUTE) == 0 || t == watch_ticks) {
            std::printf("  minute %3lld: match %s, %d neurons, %d connections\n", t / TICKS_PER_MINUTE,
                        percent(session.score.match()).c_str(), session.brain.neurons(), session.brain.connections());
            std::fflush(stdout);
        }
    }
    session.tracing = false;
    double seconds = std::chrono::duration<double>(std::chrono::steady_clock::now() - started).count();
    std::printf("That took %.1f seconds, %.0f times faster than real time.\n", seconds,
                seconds > 0 ? watch_ticks / 20.0 / seconds : 0.0);
    if (options.knock_seconds > 0) {
        std::printf("The teacher's view was knocked %d times and it chopped %d logs.\n", world.knocks(), world.logs_chopped());
    } else {
        std::printf("The teacher chopped %d logs.\n", world.logs_chopped());
    }

    std::printf("Match by control:\n");
    print_matches(session);
    int after = play_alone(&session, test_world, play_ticks, "The brain after watching", options.trace);
    std::printf("\nIn %g minutes alone, in a world it had not seen:\n", options.play_minutes);
    std::printf("  the teacher chops          %d logs\n", teacher_logs);
    std::printf("  the brain before watching  %d logs\n", before);
    std::printf("  the brain after watching   %d logs\n", after);
    if (!options.state.empty()) {
        save(session, options);
    }
    return 0;
}

// ---------------------------------------------------------------- selftest

/** Reads from bytes in memory, for testing the readers. */
struct MemorySource : ByteSource {
    std::vector<uint8_t> bytes;
    size_t at = 0;
    bool read(void* into, size_t count) override {
        if (at + count > bytes.size()) {
            return false;
        }
        std::memcpy(into, bytes.data() + at, count);
        at += count;
        return true;
    }
};

bool report(bool passed, const std::string& what) {
    std::printf("  %s  %s\n", passed ? "pass" : "FAIL", what.c_str());
    return passed;
}

/**
 * Runs the presentation's 20-neuron brain for the one tick shown on its slides and compares every
 * spike with the times the slides were drawn from.
 */
bool presentation_tick(Backend& backend) {
    const std::map<std::string, std::vector<int>> expected = {
        {"Log at crosshair", {3, 9, 16, 23, 30, 38, 46}},
        {"P3", {9, 18, 27, 38, 49}},
        {"H1", {10, 19, 28, 39, 50}},
        {"H2", {15, 26, 40}},
        {"Attack", {15, 26, 40}},
        {"Turn right", {25, 48}},
    };
    Brain brain = presentation_brain();
    for (int i = 0; i < brain.neurons(); i++) {
        if (brain.name(i) == "Log at crosshair") {
            brain.drive[i] = brain.settings.sense_drive * 1.0f;
        } else if (brain.name(i) == "Distance ahead") {
            brain.drive[i] = brain.settings.sense_drive * 0.1f;
        }
    }
    backend.upload(brain);
    std::vector<std::vector<int>> raster;
    backend.run_tick(brain, &raster);
    bool all = true;
    for (int i = 0; i < brain.neurons(); i++) {
        auto found = expected.find(brain.name(i));
        std::vector<int> want = found == expected.end() ? std::vector<int>() : found->second;
        if (raster[i] != want) {
            all = false;
            std::string got;
            for (int ms : raster[i]) {
                got += std::to_string(ms) + " ";
            }
            std::printf("        %s fired at: %s(not what the presentation shows)\n", brain.name(i).c_str(), got.c_str());
        }
    }
    return report(all, "the presentation's tick, spike for spike, on the " + backend.name());
}

/**
 * A few hundred neurons, forty ticks of random senses and learning signals, on both. Halfway
 * through, both brains are rewired and grown, so the GPU has to take a brain of a new size.
 * Every number must agree at the end.
 */
bool cpu_and_gpu_agree(Backend& cpu, Backend& gpu) {
    const int ticks = 40;
    std::vector<std::string> senses;
    for (int i = 0; i < 40; i++) {
        senses.push_back("test sense " + std::to_string(i));
    }
    Brain on_cpu = make_brain(senses, starting_controls(), 300, 7);
    for (float& strength : on_cpu.strength) {
        strength = std::min(on_cpu.settings.max_strength, strength * 4);
    }
    Brain on_gpu = on_cpu;
    cpu.upload(on_cpu);
    gpu.upload(on_gpu);
    // The test's own dice, so both brains' dice stay in step and they rewire the same way.
    uint64_t dice = 0x2545F4914F6CDD1Dull;
    auto roll = [&dice]() {
        dice ^= dice << 13;
        dice ^= dice >> 7;
        dice ^= dice << 17;
        return (float)((dice >> 11) * (1.0 / 9007199254740992.0));
    };
    long long spikes = 0;
    int neurons_before = on_cpu.neurons();
    int connections_before = on_cpu.connections();
    for (int tick = 0; tick < ticks; tick++) {
        for (int neuron : on_cpu.sense_neurons) {
            float drive = roll() * 8;
            on_cpu.drive[neuron] = drive;
            on_gpu.drive[neuron] = drive;
        }
        cpu.run_tick(on_cpu);
        gpu.run_tick(on_gpu);
        if (on_cpu.spikes != on_gpu.spikes) {
            return report(false, "CPU and GPU spike counts differ in tick " + std::to_string(tick));
        }
        for (int count : on_cpu.spikes) {
            spikes += count;
        }
        std::vector<float> error(on_cpu.controls.size());
        for (float& one : error) {
            one = roll() * 2 - 1;
        }
        for (Brain* brain : {&on_cpu, &on_gpu}) {
            for (int i = 0; i < brain->neurons(); i++) {
                brain->rate[i] += (brain->spikes[i] - brain->rate[i]) / 10;
            }
            for (size_t k = 0; k < error.size(); k++) {
                brain->off_by[brain->control_neurons[k]] = std::fabs(error[k]);
            }
            brain->learning_ticks++;
        }
        cpu.learn(on_cpu, error);
        gpu.learn(on_gpu, error);
        note_credit(on_cpu, error);
        note_credit(on_gpu, error);
        if (tick == ticks / 2) {
            gpu.download(on_gpu);
            for (Brain* brain : {&on_cpu, &on_gpu}) {
                brain->settings.trial_ticks = 5;  // so that weak connections are pruned here too
                rewire(*brain);
                grow(*brain, 3);
            }
            cpu.upload(on_cpu);
            gpu.upload(on_gpu);
        }
    }
    gpu.download(on_gpu);
    bool resized = on_cpu.neurons() == neurons_before + 3 && on_cpu.connections() != connections_before;
    bool same = on_cpu.sender == on_gpu.sender && on_cpu.strength == on_gpu.strength && on_cpu.tag == on_gpu.tag
            && on_cpu.trace == on_gpu.trace && on_cpu.voltage == on_gpu.voltage && on_cpu.fatigue == on_gpu.fatigue
            && on_cpu.fired_before == on_gpu.fired_before;
    if (!same && on_cpu.strength.size() == on_gpu.strength.size()) {
        float worst = 0;
        for (size_t c = 0; c < on_cpu.strength.size(); c++) {
            worst = std::max(worst, std::fabs(on_cpu.strength[c] - on_gpu.strength[c]));
        }
        std::printf("        the largest difference in a strength is %g\n", worst);
    }
    return report(same && resized && spikes > 0, "CPU and GPU agree exactly over " + std::to_string(ticks)
            + " ticks, through a rewiring and growing from " + std::to_string(neurons_before) + " to "
            + std::to_string(on_cpu.neurons()) + " neurons (" + std::to_string(spikes) + " spikes)");
}

/** This checks the C++ reader against the C++ writer. The Java writer is only checked against the real game. */
bool records_round_trip() {
    Practice world(3);
    View view = world.view();
    view.entity_names = {"pig", "zombie"};
    Tick tick = world.observe(YOU);
    MemorySource source;
    std::vector<uint8_t> header = pack_header(view);
    std::vector<uint8_t> record = pack_tick(tick);
    source.bytes = header;
    source.bytes.insert(source.bytes.end(), record.begin(), record.end());

    View read_view;
    Tick read_tick;
    std::vector<uint8_t> raw;
    std::string why;
    bool ok = read_message(source, read_view, read_tick, raw, why) == Message::HEADER && raw == header
            && read_view.width == view.width && read_view.height == view.height && read_view.reach == view.reach
            && read_view.fov_degrees == view.fov_degrees && read_view.aspect == view.aspect
            && read_view.max_distance == view.max_distance && read_view.record_bytes == view.record_bytes
            && read_view.block_names == view.block_names && read_view.block_flags == view.block_flags
            && read_view.entity_names == view.entity_names;
    ok = ok && read_message(source, read_view, read_tick, raw, why) == Message::TICK && raw == record
            && std::memcmp(&read_tick.fixed, &tick.fixed, sizeof(TickFixed)) == 0
            && read_tick.cells.size() == tick.cells.size()
            && std::memcmp(read_tick.cells.data(), tick.cells.data(), tick.cells.size() * sizeof(Cell)) == 0;
    ok = ok && read_message(source, read_view, read_tick, raw, why) == Message::END;
    return report(ok, "a header and a record survive being written and read back");
}

bool brain_file_round_trip() {
    Brain brain = new_brain(5);
    // Everything that is saved gets a value a fresh brain wouldn't have, so losing it would show.
    brain.learning_ticks = 1234;
    brain.settings.learning_rate = 0.123f;
    brain.settings.trial_ticks = 77;
    for (int i = 0; i < brain.neurons(); i++) {
        brain.rate[i] = 0.01f * (i + 1);
        brain.off_by[i] = 0.02f * (i + 1);
    }
    for (int c = 0; c < brain.connections(); c++) {
        brain.born[c] = 7 * (c + 1);
    }
    brain.random();
    std::string path = brain_folder() + "\\selftest-brain.tmp";
    std::string error;
    Brain loaded;
    bool ok = save_brain(brain, path, error) && load_brain(loaded, path, error);
    std::remove(path.c_str());
    ok = ok && loaded.senses == brain.senses && loaded.controls == brain.controls && loaded.role == brain.role
            && loaded.sign == brain.sign && loaded.feedback == brain.feedback && loaded.first == brain.first
            && loaded.sender == brain.sender && loaded.strength == brain.strength && loaded.delay == brain.delay
            && loaded.learning_ticks == brain.learning_ticks && loaded.control_neurons == brain.control_neurons
            && loaded.sense_neurons == brain.sense_neurons && loaded.control_of == brain.control_of
            && loaded.partner_of == brain.partner_of && loaded.learns == brain.learns
            && loaded.rate == brain.rate && loaded.off_by == brain.off_by && loaded.born == brain.born
            && loaded.random_state == brain.random_state
            && std::memcmp(&loaded.settings, &brain.settings, sizeof(Settings)) == 0;
    if (!ok && !error.empty()) {
        std::printf("        %s\n", error.c_str());
    }
    return report(ok, "a brain survives being saved and loaded");
}

int selftest(const Options& options) {
    bool all = true;
    std::unique_ptr<Backend> cpu(make_cpu_backend());
    all &= presentation_tick(*cpu);
    all &= records_round_trip();
    all &= brain_file_round_trip();

    bool gpu_checked = false;
    if (!options.cpu) {
        std::string why_not;
        std::unique_ptr<Backend> gpu(make_gpu_backend(why_not));
        if (gpu) {
            all &= presentation_tick(*gpu);
            all &= cpu_and_gpu_agree(*cpu, *gpu);
            gpu_checked = true;
        } else {
            std::printf("  NOT RUN  the GPU checks: %s.\n", why_not.c_str());
        }
    }
    if (!all) {
        std::printf("Some checks failed.\n");
        return 1;
    }
    if (!gpu_checked && !options.cpu) {
        std::printf("The CPU checks passed. The GPU checks could not run.\n");
        return 3;
    }
    std::printf(options.cpu ? "The CPU checks passed. The GPU checks were skipped, as asked.\n" : "All checks passed.\n");
    return 0;
}

int info(const Options& options) {
    Brain brain;
    std::string path = state_path(options);
    std::string error;
    if (!load_brain(brain, path, error)) {
        std::printf("Can't load the brain: %s.\n", error.c_str());
        return 1;
    }
    std::printf("%s", describe(brain).c_str());
    return 0;
}

/**
 * Asks the saved brain what it does for a given set of sense readings, held steady for a second.
 * The readings come as one argument: "Log above=0.8,Log to the right=0.3". Senses not named read 0.
 */
int probe(const Options& options) {
    Session session;
    if (!load_or_new(options, session.brain)) {
        return 1;
    }
    Brain& brain = session.brain;
    std::vector<float> readings(brain.senses.size(), 0.0f);
    std::string list = options.file;
    while (!list.empty()) {
        size_t comma = list.find(',');
        std::string one = list.substr(0, comma);
        list = comma == std::string::npos ? "" : list.substr(comma + 1);
        size_t equals = one.find('=');
        auto sense = std::find(brain.senses.begin(), brain.senses.end(), one.substr(0, equals));
        if (equals == std::string::npos || sense == brain.senses.end()) {
            std::printf("\"%s\" isn't one of this brain's senses followed by =value.\n", one.c_str());
            return 1;
        }
        readings[sense - brain.senses.begin()] = (float)std::atof(one.c_str() + equals + 1);
    }
    session.backend = choose_backend(options);
    settle(brain);
    for (size_t i = 0; i < readings.size(); i++) {
        brain.drive[brain.sense_neurons[i]] = brain.settings.sense_drive * readings[i];
    }
    session.backend->upload(brain);
    const int ticks = 20;
    std::vector<double> spikes(brain.neurons(), 0.0);
    for (int tick = 0; tick < ticks; tick++) {
        session.backend->run_tick(brain);
        for (int i = 0; i < brain.neurons(); i++) {
            spikes[i] += brain.spikes[i];
        }
    }
    std::printf("Spikes a tick, averaged over a second with those senses held steady:\n");
    for (int i = 0; i < brain.neurons(); i++) {
        if (spikes[i] > 0) {
            std::printf("  %-22s %.2f\n", brain.name(i).c_str(), spikes[i] / ticks);
        }
    }
    return 0;
}

}  // namespace

int main(int argc, char** argv) {
    Options options;
    if (!parse(argc, argv, options) || options.command.empty() || options.command == "help") {
        usage();
        return options.command == "help" ? 0 : 1;
    }
    SetConsoleCtrlHandler(on_console_event, TRUE);
    try {
        if (options.command == "watch") return live(options, false, false);
        if (options.command == "play") return live(options, true, false);
        if (options.command == "record") return live(options, false, true);
        if (options.command == "replay") return replay(options);
        if (options.command == "practice") return practice(options);
        if (options.command == "selftest") return selftest(options);
        if (options.command == "info") return info(options);
        if (options.command == "probe") return probe(options);
        if (options.command == "inspect") {
            if (options.file.empty()) {
                std::printf("Say which recording: brain inspect <file>\n");
                return 1;
            }
            return inspect_recording(options.file, options.picture_at);
        }
    } catch (const std::exception& problem) {
        std::printf("Stopped: %s\n", problem.what());
        return 1;
    }
    std::printf("Unknown command: %s\n\n", options.command.c_str());
    usage();
    return 1;
}
