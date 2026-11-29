#include "brain.h"

#include <algorithm>
#include <cmath>
#include <cstddef>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <sstream>
#include <unordered_set>

namespace {

const int INITIAL_INCOMING = 3;
const int INITIAL_OUTGOING = 2;
const float INITIAL_STRENGTH_MIN = 2.0f;
const float INITIAL_STRENGTH_MAX = 8.0f;
const int MAX_DELAY_MS = 10;
/** About one inner neuron in five is a holder. */
const double HOLDER_SHARE = 0.2;
/** Strong enough that a sense's partner fires on nearly every spike of its sense. */
const float PARTNER_STRENGTH = 60.0f;
/** Keeps a neuron that has been silent from never being picked as a sender. */
const float SENDER_BASE_WEIGHT = 0.05f;

const char FILE_MAGIC[8] = {'M', 'C', 'B', 'R', 'A', 'I', 'N', 'F'};
const uint32_t FILE_VERSION = 1;

long long link_key(int from, int to, int neurons) {
    return (long long)from * neurons + to;
}

bool can_send(const Brain& brain, int neuron) {
    return brain.role[neuron] != CONTROL;
}

/** Picks a sender for this receiver that isn't connected to it yet, or -1 if there is none. */
int pick_sender(Brain& brain, int receiver, const std::unordered_set<long long>& linked, bool prefer_active) {
    int neurons = brain.neurons();
    std::vector<int> candidates;
    std::vector<float> weights;
    float total = 0;
    for (int from = 0; from < neurons; from++) {
        if (from == receiver || !can_send(brain, from) || linked.count(link_key(from, receiver, neurons))) {
            continue;
        }
        float weight = prefer_active ? brain.rate[from] + SENDER_BASE_WEIGHT : 1.0f;
        candidates.push_back(from);
        weights.push_back(weight);
        total += weight;
    }
    if (candidates.empty()) {
        return -1;
    }
    float at = (float)brain.random() * total;
    for (size_t i = 0; i < candidates.size(); i++) {
        at -= weights[i];
        if (at <= 0) {
            return candidates[i];
        }
    }
    return candidates.back();
}

/**
 * For a control: the neuron not yet connected to it that has the most credit, if that is enough
 * to be worth a connection. Otherwise -1.
 */
int most_credited_sender(const Brain& brain, int receiver, const std::unordered_set<long long>& linked) {
    int neurons = brain.neurons();
    int control = brain.control_of[receiver];
    if (control < 0 || brain.credit.size() != brain.controls.size() * (size_t)neurons) {
        return -1;
    }
    int best = -1;
    float most = brain.settings.credit_worth;
    for (int from = 0; from < neurons; from++) {
        // Credit per spike: how far off the control is, on average, at the moments this neuron
        // fires. Plain credit goes to whichever neuron fires most, since a neuron that is always
        // active is active whenever the control is off. A sense that fires seldom, but just when
        // the control is needed, is the one worth a connection.
        float credit = brain.credit[(size_t)control * neurons + from] / std::max(brain.rate[from], brain.settings.quiet_rate);
        if (credit > most && can_send(brain, from) && !linked.count(link_key(from, receiver, neurons))) {
            most = credit;
            best = from;
        }
    }
    return best;
}

int random_delay(Brain& brain) {
    return 1 + brain.random_below(MAX_DELAY_MS);
}

float random_strength(Brain& brain) {
    return INITIAL_STRENGTH_MIN + (float)brain.random() * (INITIAL_STRENGTH_MAX - INITIAL_STRENGTH_MIN);
}

std::unordered_set<long long> links_of(const std::vector<Connection>& connections, int neurons) {
    std::unordered_set<long long> linked;
    for (const Connection& c : connections) {
        linked.insert(link_key(c.from, c.to, neurons));
    }
    return linked;
}

template <class T> void put(std::ostream& out, const T& value) {
    out.write((const char*)&value, sizeof(T));
}

template <class T> bool get(std::istream& in, T& value) {
    in.read((char*)&value, sizeof(T));
    return (bool)in;
}

void put_names(std::ostream& out, const std::vector<std::string>& names) {
    put(out, (uint32_t)names.size());
    for (const std::string& name : names) {
        put(out, (uint16_t)name.size());
        out.write(name.data(), name.size());
    }
}

bool get_names(std::istream& in, std::vector<std::string>& names) {
    uint32_t count = 0;
    if (!get(in, count) || count > 100000) {
        return false;
    }
    names.resize(count);
    for (std::string& name : names) {
        uint16_t length = 0;
        if (!get(in, length)) {
            return false;
        }
        name.resize(length);
        in.read(&name[0], length);
    }
    return (bool)in;
}

}  // namespace

int Brain::count(Role wanted) const {
    return (int)std::count(role.begin(), role.end(), (int)wanted);
}

Arrays Brain::arrays() {
    Arrays a;
    a.neurons = neurons();
    a.connections = connections();
    a.controls = (int)controls.size();
    a.voltage = voltage.data();
    a.input = input.data();
    a.fatigue = fatigue.data();
    a.pause = pause.data();
    a.closeness = closeness.data();
    a.sign = sign.data();
    a.drive = drive.data();
    a.fired_before = fired_before.data();
    a.fired_now = fired_now.data();
    a.spikes = spikes.data();
    a.control_of = control_of.data();
    a.learns = learns.data();
    a.feedback = feedback.data();
    a.first = first.data();
    a.sender = sender.data();
    a.strength = strength.data();
    a.delay = delay.data();
    a.trace = trace.data();
    a.tag = tag.data();
    return a;
}

double Brain::random() {
    random_state ^= random_state >> 12;
    random_state ^= random_state << 25;
    random_state ^= random_state >> 27;
    return ((random_state * 0x2545F4914F6CDD1Dull) >> 11) * (1.0 / 9007199254740992.0);
}

int Brain::random_below(int limit) {
    return std::min(limit - 1, (int)(random() * limit));
}

std::string Brain::name(int neuron) const {
    if (role[neuron] == CONTROL) {
        return controls[control_of[neuron]];
    }
    if (role[neuron] == SENSE) {
        for (size_t s = 0; s < sense_neurons.size(); s++) {
            if (sense_neurons[s] == neuron) {
                return senses[s];
            }
        }
    }
    if (partner_of[neuron] >= 0) {
        return "not " + senses[partner_of[neuron]];
    }
    int number = 1;
    for (int i = 0; i < neuron; i++) {
        if (role[i] == INNER && partner_of[i] < 0 && sign[i] == sign[neuron]) {
            number++;
        }
    }
    return (sign[neuron] > 0 ? "P" : "H") + std::to_string(number);
}

int add_neuron(Brain& brain, Role role, bool holder) {
    int neuron = brain.neurons();
    if (brain.first.empty()) {
        brain.first.push_back(0);
    }
    brain.role.push_back(role);
    brain.sign.push_back(holder ? -1.0f : 1.0f);
    brain.voltage.push_back(brain.settings.rest);
    brain.input.push_back(0);
    brain.fatigue.push_back(0);
    brain.closeness.push_back(0);
    brain.drive.push_back(0);
    brain.pause.push_back(0);
    brain.spikes.push_back(0);
    brain.control_of.push_back(-1);
    brain.learns.push_back(role == SENSE ? 0 : 1);
    brain.fired_before.push_back(0);
    brain.fired_now.push_back(0);
    brain.feedback.resize(brain.feedback.size() + brain.controls.size(), 0.0f);
    brain.rate.push_back(0);
    brain.off_by.push_back(0);
    brain.partner_of.push_back(-1);
    brain.first.push_back(brain.connections());
    return neuron;
}

std::vector<Connection> get_connections(const Brain& brain) {
    std::vector<Connection> all;
    all.reserve(brain.connections());
    for (int to = 0; to < brain.neurons(); to++) {
        for (int c = brain.first[to]; c < brain.first[to + 1]; c++) {
            Connection one;
            one.from = brain.sender[c];
            one.to = to;
            one.strength = brain.strength[c];
            one.delay = brain.delay[c];
            one.trace = brain.trace[c];
            one.tag = brain.tag[c];
            one.born = brain.born[c];
            all.push_back(one);
        }
    }
    return all;
}

void set_connections(Brain& brain, std::vector<Connection> all) {
    std::stable_sort(all.begin(), all.end(), [](const Connection& a, const Connection& b) { return a.to < b.to; });
    int neurons = brain.neurons();
    size_t count = all.size();
    brain.first.assign(neurons + 1, 0);
    for (const Connection& c : all) {
        brain.first[c.to + 1]++;
    }
    for (int i = 0; i < neurons; i++) {
        brain.first[i + 1] += brain.first[i];
    }
    brain.sender.resize(count);
    brain.strength.resize(count);
    brain.delay.resize(count);
    brain.trace.resize(count);
    brain.tag.resize(count);
    brain.born.resize(count);
    for (size_t c = 0; c < count; c++) {
        brain.sender[c] = all[c].from;
        brain.strength[c] = all[c].strength;
        brain.delay[c] = (unsigned char)all[c].delay;
        brain.trace[c] = all[c].trace;
        brain.tag[c] = all[c].tag;
        brain.born[c] = all[c].born;
    }
}

void settle(Brain& brain) {
    std::fill(brain.voltage.begin(), brain.voltage.end(), brain.settings.rest);
    std::fill(brain.input.begin(), brain.input.end(), 0.0f);
    std::fill(brain.fatigue.begin(), brain.fatigue.end(), 0.0f);
    std::fill(brain.closeness.begin(), brain.closeness.end(), 0.0f);
    std::fill(brain.drive.begin(), brain.drive.end(), 0.0f);
    std::fill(brain.pause.begin(), brain.pause.end(), 0);
    std::fill(brain.spikes.begin(), brain.spikes.end(), 0);
    std::fill(brain.fired_before.begin(), brain.fired_before.end(), 0u);
    std::fill(brain.fired_now.begin(), brain.fired_now.end(), 0u);
    std::fill(brain.trace.begin(), brain.trace.end(), 0.0f);
    std::fill(brain.tag.begin(), brain.tag.end(), 0.0f);
}

Brain make_brain(const std::vector<std::string>& senses, const std::vector<std::string>& controls,
                 int inner_neurons, uint64_t seed) {
    Brain brain;
    brain.senses = senses;
    brain.controls = controls;
    if (seed != 0) {
        brain.random_state ^= seed * 0xD1342543DE82EF95ull;
    }
    std::vector<Connection> all;
    std::unordered_set<long long> linked;
    for (size_t s = 0; s < senses.size(); s++) {
        brain.sense_neurons.push_back(add_neuron(brain, SENSE, false));
    }
    for (size_t s = 0; s < senses.size(); s++) {
        int partner = add_neuron(brain, INNER, true);
        brain.partner_of[partner] = (int)s;
        brain.learns[partner] = 0;
        Connection wire;
        wire.from = brain.sense_neurons[s];
        wire.to = partner;
        wire.strength = PARTNER_STRENGTH;
        wire.delay = 1;
        all.push_back(wire);
    }
    int holders = (int)std::ceil(inner_neurons * HOLDER_SHARE);
    for (int j = 0; j < inner_neurons; j++) {
        int neuron = add_neuron(brain, INNER, j >= inner_neurons - holders);
        for (size_t k = 0; k < controls.size(); k++) {
            brain.feedback[neuron * controls.size() + k] = (float)(brain.random() * 2 - 1);
        }
    }
    for (size_t k = 0; k < controls.size(); k++) {
        int neuron = add_neuron(brain, CONTROL, false);
        brain.control_of[neuron] = (int)k;
        brain.control_neurons.push_back(neuron);
    }

    linked = links_of(all, brain.neurons());
    for (int to = 0; to < brain.neurons(); to++) {
        if (!brain.learns[to]) {
            continue;
        }
        for (int n = 0; n < INITIAL_INCOMING; n++) {
            int from = pick_sender(brain, to, linked, false);
            if (from < 0) {
                break;
            }
            Connection one;
            one.from = from;
            one.to = to;
            one.strength = random_strength(brain);
            one.delay = random_delay(brain);
            all.push_back(one);
            linked.insert(link_key(from, to, brain.neurons()));
        }
    }
    set_connections(brain, all);
    return brain;
}

Brain presentation_brain() {
    Brain brain;
    brain.senses = {"Log to the left", "Log at crosshair", "Log to the right", "Log above", "Log below",
                    "Distance ahead", "Blocked ahead"};
    brain.controls = {"Forward", "Jump", "Attack", "Turn left", "Turn right", "Look up", "Look down"};
    for (size_t s = 0; s < brain.senses.size(); s++) {
        brain.sense_neurons.push_back(add_neuron(brain, SENSE, false));
    }
    for (int j = 0; j < 6; j++) {
        add_neuron(brain, INNER, j >= 4);  // P1 to P4, then H1 and H2
    }
    for (size_t k = 0; k < brain.controls.size(); k++) {
        int neuron = add_neuron(brain, CONTROL, false);
        brain.control_of[neuron] = (int)k;
        brain.control_neurons.push_back(neuron);
    }
    struct Wire {
        const char* from;
        const char* to;
        float strength;
        int delay;
    };
    const Wire wires[] = {
        {"Log to the left", "P1", 26, 2},  {"Log to the right", "P2", 26, 2}, {"Log at crosshair", "P3", 26, 2},
        {"Log at crosshair", "H1", 26, 3}, {"Distance ahead", "P4", 26, 2},   {"Log above", "Look up", 26, 4},
        {"Log below", "Look down", 26, 4}, {"Blocked ahead", "Jump", 26, 3},  {"P1", "Turn left", 26, 2},
        {"P2", "Turn right", 26, 2},       {"P3", "Attack", 26, 2},           {"P4", "Forward", 26, 2},
        {"H1", "P1", 12, 1},               {"H1", "P2", 12, 1},               {"P3", "H2", 26, 2},
        {"H2", "P4", 12, 1},               {"P3", "Turn right", 14, 5},       {"P1", "P4", 8, 3},
        {"P2", "P4", 8, 3},                {"P4", "P3", 5, 4},
    };
    auto find = [&brain](const char* name) {
        for (int i = 0; i < brain.neurons(); i++) {
            if (brain.name(i) == name) {
                return i;
            }
        }
        return -1;
    };
    std::vector<Connection> all;
    for (const Wire& wire : wires) {
        Connection one;
        one.from = find(wire.from);
        one.to = find(wire.to);
        one.strength = wire.strength;
        one.delay = wire.delay;
        all.push_back(one);
    }
    set_connections(brain, all);
    return brain;
}

Rewiring rewire(Brain& brain) {
    const Settings& s = brain.settings;
    int neurons = brain.neurons();
    Rewiring did;
    std::vector<Connection> all = get_connections(brain);

    // Self-balancing. A neuron that never fires can't learn, and one that never stops says nothing.
    std::vector<float> scale(neurons, 1.0f);
    for (int i = 0; i < neurons; i++) {
        if (brain.role[i] != INNER || !brain.learns[i]) {
            continue;
        }
        if (brain.rate[i] < s.quiet_rate) {
            scale[i] = 1 + s.balance_step;
            did.turned_up++;
        } else if (brain.rate[i] > s.busy_rate) {
            scale[i] = 1 - s.balance_step;
            did.turned_down++;
        }
    }
    for (Connection& c : all) {
        if (scale[c.to] != 1.0f && brain.sign[c.from] > 0) {
            c.strength = std::min(s.max_strength, c.strength * scale[c.to]);
        }
    }

    // Pruning: a connection that is past its trial and still weak goes.
    std::vector<Connection> kept;
    for (const Connection& c : all) {
        bool on_trial = brain.learning_ticks - c.born <= s.trial_ticks;
        bool fixed_wiring = !brain.learns[c.to];
        if (on_trial || fixed_wiring || c.strength >= s.prune_below) {
            kept.push_back(c);
        } else {
            did.pruned++;
        }
    }

    // Sprouting: a control that keeps being wrong, or an inner neuron that stays silent, tries a
    // new sender. Senders that have been active are the likelier pick.
    std::vector<int> incoming(neurons, 0);
    for (const Connection& c : kept) {
        incoming[c.to]++;
    }
    std::unordered_set<long long> linked = links_of(kept, neurons);
    for (int to = 0; to < neurons; to++) {
        if (!brain.learns[to] || incoming[to] >= s.max_incoming) {
            continue;
        }
        // A control first takes the neuron that would have helped it most. Failing that, like an
        // inner neuron, it tries one at random now and then, favouring the active ones.
        int from = most_credited_sender(brain, to, linked);
        if (from < 0) {
            bool wants = brain.rate[to] < s.quiet_rate;
            if (brain.role[to] == CONTROL) {
                // A control wants a new sender while it matches the player poorly. Its average
                // error alone would pass over a control that is seldom used but wrong whenever
                // it is, which is what turning looks like when a person does it.
                int control = brain.control_of[to];
                float match = control >= 0 && control < (int)brain.control_match.size() ? brain.control_match[control] : -1;
                wants = match >= 0 ? match < s.good_enough_match : brain.off_by[to] > s.needs_input_above;
            }
            if (!wants || brain.random() >= s.sprout_chance) {
                continue;
            }
            from = pick_sender(brain, to, linked, true);
        }
        if (from < 0) {
            continue;
        }
        Connection one;
        one.from = from;
        one.to = to;
        one.strength = s.sprout_strength;
        one.delay = random_delay(brain);
        one.born = brain.learning_ticks;
        kept.push_back(one);
        linked.insert(link_key(from, to, neurons));
        incoming[to]++;
        did.sprouted++;
    }
    set_connections(brain, kept);
    return did;
}

void note_credit(Brain& brain, const std::vector<float>& error) {
    size_t neurons = (size_t)brain.neurons();
    size_t controls = brain.controls.size();
    if (brain.credit.size() != controls * neurons) {
        brain.credit.assign(controls * neurons, 0.0f);  // the brain has grown: start the notes afresh
    }
    float window = brain.settings.credit_window_ticks;
    for (size_t k = 0; k < controls; k++) {
        float* credit = &brain.credit[k * neurons];
        for (size_t from = 0; from < neurons; from++) {
            if (brain.role[from] == CONTROL) {
                continue;
            }
            float helped = error[k] * brain.sign[from] * brain.spikes[from];
            credit[from] += (helped - credit[from]) / window;
        }
    }
}

void grow(Brain& brain, int inner_neurons) {
    std::vector<Connection> all = get_connections(brain);
    size_t controls = brain.controls.size();
    for (int n = 0; n < inner_neurons; n++) {
        int neuron = add_neuron(brain, INNER, brain.random() < HOLDER_SHARE);
        for (size_t k = 0; k < controls; k++) {
            brain.feedback[neuron * controls + k] = (float)(brain.random() * 2 - 1);
        }
        int neurons = brain.neurons();
        std::unordered_set<long long> linked = links_of(all, neurons);
        for (int i = 0; i < INITIAL_INCOMING; i++) {
            int from = pick_sender(brain, neuron, linked, false);
            if (from < 0) {
                break;
            }
            Connection one;
            one.from = from;
            one.to = neuron;
            one.strength = random_strength(brain);
            one.delay = random_delay(brain);
            one.born = brain.learning_ticks;
            all.push_back(one);
            linked.insert(link_key(from, neuron, neurons));
        }
        // New connections out start weak and on trial, so a new neuron can't upset what works.
        std::vector<int> incoming(neurons, 0);
        for (const Connection& c : all) {
            incoming[c.to]++;
        }
        for (int i = 0; i < INITIAL_OUTGOING; i++) {
            std::vector<int> receivers;
            for (int to = 0; to < neurons; to++) {
                if (to != neuron && brain.learns[to] && incoming[to] < brain.settings.max_incoming
                        && !linked.count(link_key(neuron, to, neurons))) {
                    receivers.push_back(to);
                }
            }
            if (receivers.empty()) {
                break;
            }
            Connection one;
            one.from = neuron;
            one.to = receivers[brain.random_below((int)receivers.size())];
            one.strength = brain.settings.sprout_strength;
            one.delay = random_delay(brain);
            one.born = brain.learning_ticks;
            all.push_back(one);
            linked.insert(link_key(neuron, one.to, neurons));
            incoming[one.to]++;
        }
    }
    set_connections(brain, all);
}

namespace {

struct NamedSetting {
    const char* name;
    float Settings::* decimal;
    int Settings::* whole;
};

/** The settings that can be changed from the command line, for trying things out. */
const NamedSetting NAMED_SETTINGS[] = {
    {"learning_rate", &Settings::learning_rate, nullptr},
    {"max_strength", &Settings::max_strength, nullptr},
    {"tag_fade_ms", &Settings::tag_fade_ms, nullptr},
    {"trace_fade_ms", &Settings::trace_fade_ms, nullptr},
    {"closeness_width", &Settings::closeness_width, nullptr},
    {"sense_drive", &Settings::sense_drive, nullptr},
    {"fatigue_per_spike", &Settings::fatigue_per_spike, nullptr},
    {"sprout_strength", &Settings::sprout_strength, nullptr},
    {"sprout_chance", &Settings::sprout_chance, nullptr},
    {"prune_below", &Settings::prune_below, nullptr},
    {"quiet_rate", &Settings::quiet_rate, nullptr},
    {"busy_rate", &Settings::busy_rate, nullptr},
    {"balance_step", &Settings::balance_step, nullptr},
    {"needs_input_above", &Settings::needs_input_above, nullptr},
    {"turn_power", &Settings::turn_power, nullptr},
    {"fully_on_spikes", nullptr, &Settings::fully_on_spikes},
    {"held_at_spikes", nullptr, &Settings::held_at_spikes},
    {"rewire_every_ticks", nullptr, &Settings::rewire_every_ticks},
    {"max_incoming", nullptr, &Settings::max_incoming},
    {"trial_ticks", nullptr, &Settings::trial_ticks},
    {"growth_patience_ticks", nullptr, &Settings::growth_patience_ticks},
    {"growth_step", nullptr, &Settings::growth_step},
    {"max_inner_neurons", nullptr, &Settings::max_inner_neurons},
};

}  // namespace

bool change_setting(Settings& settings, const std::string& name, double value) {
    for (const NamedSetting& one : NAMED_SETTINGS) {
        if (name == one.name) {
            if (one.decimal != nullptr) {
                settings.*one.decimal = (float)value;
            } else {
                settings.*one.whole = (int)std::lround(value);
            }
            return true;
        }
    }
    return false;
}

std::string setting_names() {
    std::string names;
    for (const NamedSetting& one : NAMED_SETTINGS) {
        names += std::string(names.empty() ? "" : ", ") + one.name;
    }
    return names;
}

bool save_brain(const Brain& brain, const std::string& path, std::string& error) {
    std::string temporary = path + ".tmp";
    {
        std::ofstream out(temporary, std::ios::binary);
        if (!out) {
            error = "can't write " + temporary;
            return false;
        }
        out.write(FILE_MAGIC, sizeof(FILE_MAGIC));
        put(out, FILE_VERSION);
        put(out, (uint32_t)sizeof(Settings));
        put(out, brain.settings);
        put(out, (int64_t)brain.learning_ticks);
        put(out, brain.random_state);
        put_names(out, brain.senses);
        put_names(out, brain.controls);
        put(out, (uint32_t)brain.neurons());
        for (int i = 0; i < brain.neurons(); i++) {
            put(out, (int32_t)brain.role[i]);
            put(out, brain.sign[i]);
            put(out, (int32_t)brain.control_of[i]);
            put(out, brain.rate[i]);
            put(out, brain.off_by[i]);
            put(out, (int32_t)brain.partner_of[i]);
        }
        out.write((const char*)brain.feedback.data(), brain.feedback.size() * sizeof(float));
        std::vector<Connection> all = get_connections(brain);
        put(out, (uint32_t)all.size());
        for (const Connection& c : all) {
            put(out, (int32_t)c.from);
            put(out, (int32_t)c.to);
            put(out, c.strength);
            put(out, (int32_t)c.delay);
            put(out, (int64_t)c.born);
        }
        if (!out) {
            error = "writing " + temporary + " failed";
            return false;
        }
    }
    // Swapped in whole, so a crash mid-save can't leave half a brain behind.
    std::remove(path.c_str());
    if (std::rename(temporary.c_str(), path.c_str()) != 0) {
        error = "can't move " + temporary + " into place";
        return false;
    }
    return true;
}

bool load_brain(Brain& brain, const std::string& path, std::string& error) {
    std::ifstream in(path, std::ios::binary);
    if (!in) {
        error = "can't open " + path;
        return false;
    }
    char magic[sizeof(FILE_MAGIC)];
    uint32_t version = 0;
    uint32_t settings_bytes = 0;
    in.read(magic, sizeof(magic));
    if (!in || std::memcmp(magic, FILE_MAGIC, sizeof(magic)) != 0 || !get(in, version) || version != FILE_VERSION) {
        error = path + " isn't a brain file this version can read";
        return false;
    }
    // A file from before turn_power existed has settings one field shorter. It can still be read.
    const uint32_t before_turn_power = (uint32_t)offsetof(Settings, turn_power);
    if (!get(in, settings_bytes) || (settings_bytes != sizeof(Settings) && settings_bytes != before_turn_power)) {
        error = path + " was saved with a different set of settings, so it can't be loaded";
        return false;
    }
    Brain loaded;
    int64_t learning_ticks = 0;
    uint32_t neurons = 0;
    uint32_t connections = 0;
    in.read((char*)&loaded.settings, settings_bytes);
    if (settings_bytes == before_turn_power) {
        loaded.settings.turn_power = 2.0f;  // how those brains' spikes became degrees, so they play as they did
    }
    if (!in || !get(in, learning_ticks) || !get(in, loaded.random_state)
            || !get_names(in, loaded.senses) || !get_names(in, loaded.controls) || !get(in, neurons)) {
        error = path + " is cut short";
        return false;
    }
    loaded.learning_ticks = learning_ticks;
    loaded.control_neurons.assign(loaded.controls.size(), -1);
    for (uint32_t i = 0; i < neurons; i++) {
        int32_t role = 0;
        int32_t control = -1;
        float sign = 1;
        float rate = 0;
        float off_by = 0;
        int32_t partner = -1;
        if (!get(in, role) || !get(in, sign) || !get(in, control) || !get(in, rate) || !get(in, off_by)
                || !get(in, partner) || role < SENSE || role > CONTROL || partner >= (int)loaded.senses.size()) {
            error = path + " is cut short";
            return false;
        }
        int neuron = add_neuron(loaded, (Role)role, sign < 0);
        loaded.rate[neuron] = rate;
        loaded.off_by[neuron] = off_by;
        if (partner >= 0) {
            loaded.partner_of[neuron] = partner;
            loaded.learns[neuron] = 0;
        }
        if (role == SENSE) {
            loaded.sense_neurons.push_back(neuron);
        } else if (role == CONTROL) {
            if (control < 0 || control >= (int)loaded.controls.size()) {
                error = path + " names a control that doesn't exist";
                return false;
            }
            loaded.control_of[neuron] = control;
            loaded.control_neurons[control] = neuron;
        }
    }
    in.read((char*)loaded.feedback.data(), loaded.feedback.size() * sizeof(float));
    if (!in || !get(in, connections) || loaded.sense_neurons.size() != loaded.senses.size()
            || std::count(loaded.control_neurons.begin(), loaded.control_neurons.end(), -1) > 0) {
        error = path + " is cut short or doesn't add up";
        return false;
    }
    std::vector<Connection> all(connections);
    for (Connection& c : all) {
        int32_t from = 0;
        int32_t to = 0;
        int32_t delay = 1;
        int64_t born = 0;
        if (!get(in, from) || !get(in, to) || !get(in, c.strength) || !get(in, delay) || !get(in, born)
                || from < 0 || to < 0 || from >= (int)neurons || to >= (int)neurons || delay < 1 || delay > 32) {
            error = path + " has a connection that doesn't add up";
            return false;
        }
        c.from = from;
        c.to = to;
        c.delay = delay;
        c.born = born;
    }
    set_connections(loaded, all);
    brain = std::move(loaded);
    return true;
}

std::string describe(const Brain& brain) {
    std::ostringstream out;
    out << brain.neurons() << " neurons: " << brain.count(SENSE) << " senses, " << brain.count(INNER)
        << " inner, " << brain.count(CONTROL) << " controls. " << brain.connections() << " connections. "
        << brain.learning_ticks << " ticks of learning.\n";
    char line[200];
    std::snprintf(line, sizeof(line), "A turn control's spikes count by the power %g, so one spike of %d is %.0f%% of the fastest turn.\n",
                  brain.settings.turn_power, brain.settings.fully_on_spikes,
                  100.0 * std::pow(1.0 / brain.settings.fully_on_spikes, brain.settings.turn_power));
    out << line;
    for (const Connection& c : get_connections(brain)) {
        std::snprintf(line, sizeof(line), "  %-18s -> %-12s strength %6.2f  delay %2d ms  %s\n",
                      brain.name(c.from).c_str(), brain.name(c.to).c_str(), c.strength, c.delay,
                      brain.sign[c.from] > 0 ? "pushes" : "holds back");
        out << line;
    }
    return out.str();
}

namespace {

/** Computes on the brain's own arrays, one neuron after another. */
struct CpuBackend : Backend {
    std::string name() const override { return "CPU"; }
    void upload(Brain&) override {}
    void download(Brain&) override {}

    void run_tick(Brain& brain, std::vector<std::vector<int>>* raster) override {
        int neurons = brain.neurons();
        if (raster) {
            raster->assign(neurons, {});
        }
        for (int ms = 0; ms < brain.settings.tick_ms; ms++) {
            Arrays a = brain.arrays();
            for (int i = 0; i < neurons; i++) {
                step_neuron(brain.settings, a, i, ms == 0);
            }
            // Everyone read last millisecond's spikes and wrote this one's. Now this one's become the past.
            std::swap(brain.fired_before, brain.fired_now);
            if (raster) {
                for (int i = 0; i < neurons; i++) {
                    if (brain.fired_before[i] & 1u) {
                        (*raster)[i].push_back(ms + 1);
                    }
                }
            }
        }
    }

    void learn(Brain& brain, const std::vector<float>& error) override {
        Arrays a = brain.arrays();
        for (int i = 0; i < a.neurons; i++) {
            learn_neuron(brain.settings, a, error.data(), i);
        }
    }
};

}  // namespace

Backend* make_cpu_backend() {
    return new CpuBackend();
}
