#pragma once
#include <cstdint>
#include <string>
#include <vector>
#include "arrays.h"

enum Role { SENSE = 0, INNER = 1, CONTROL = 2 };

/** One connection, as a single record. The brain itself keeps them as arrays grouped by receiver. */
struct Connection {
    int from = 0;
    int to = 0;
    float strength = 0;
    int delay = 1;
    float trace = 0;
    float tag = 0;
    long long born = 0;  // the learning tick it was made in
};

/**
 * The whole brain, in the computer's memory. Sense neurons are driven by what the player sees,
 * control neurons work the keys and the mouse, and inner neurons sit between them. Senses only
 * send and controls only receive.
 *
 * A neuron either pushes or holds back, never both, and every sense neuron pushes. So each sense
 * also gets a partner: an inner holder wired to fire whenever its sense does. Through the partner
 * a sense can hold a control back, as in "the crosshair is on the log, stop turning". The wire
 * from a sense to its partner is fixed. What the partner connects to is learned like anything else.
 */
struct Brain {
    Settings settings;
    std::vector<std::string> senses;    // names, in order
    std::vector<std::string> controls;
    std::vector<int> sense_neurons;     // which neuron each sense drives
    std::vector<int> control_neurons;   // which neuron works each control

    // ---- One per neuron ----
    std::vector<int> role;
    std::vector<float> sign;
    std::vector<float> voltage, input, fatigue, closeness, drive;
    std::vector<int> pause, spikes, control_of, learns;
    std::vector<unsigned> fired_before, fired_now;
    std::vector<float> feedback;        // neurons x controls
    std::vector<float> rate;            // average spikes a tick, over a couple of minutes
    std::vector<float> off_by;          // control neurons: how far off it has been lately, on average
    std::vector<int> partner_of;        // for a sense's partner, which sense; -1 for every other neuron
    /**
     * controls x neurons: for each control, how much each neuron could have helped lately. It
     * rises when a neuron fires just as the control should have been more active (for a pusher)
     * or less active (for a holder). New connections go to the neurons with the most credit.
     */
    std::vector<float> credit;
    /**
     * One per control: how well it has matched the player lately, 0 to 1, or -1 when not known.
     * Whoever is teaching fills it in just before rewiring. It is not saved with the brain.
     */
    std::vector<float> control_match;

    // ---- One per connection, grouped by receiver ----
    std::vector<int> first;             // neurons + 1 entries
    std::vector<int> sender;
    std::vector<float> strength, trace, tag;
    std::vector<unsigned char> delay;
    std::vector<long long> born;

    long long learning_ticks = 0;
    uint64_t random_state = 0x9E3779B97F4A7C15ull;

    int neurons() const { return (int)role.size(); }
    int connections() const { return (int)sender.size(); }
    int count(Role wanted) const;
    Arrays arrays();
    /** From 0 up to, not including, 1. */
    double random();
    int random_below(int limit);
    /** "Log at crosshair", "Attack", "not Log at crosshair" for a partner, or P3 and H1 for other inner neurons. */
    std::string name(int neuron) const;
};

/** A new brain: the senses and controls given, some inner neurons, and a few random connections each. */
Brain make_brain(const std::vector<std::string>& senses, const std::vector<std::string>& controls,
                 int inner_neurons, uint64_t seed);

/** The hand-wired 20-neuron brain from the presentation, used to check the neuron behaves as described. */
Brain presentation_brain();

int add_neuron(Brain& brain, Role role, bool holder);
std::vector<Connection> get_connections(const Brain& brain);
void set_connections(Brain& brain, std::vector<Connection> connections);
/** Puts every neuron back at rest, as after a long sleep. What it has learned stays. */
void settle(Brain& brain);

struct Rewiring {
    int pruned = 0;
    int sprouted = 0;
    int turned_up = 0;
    int turned_down = 0;
};

/**
 * The every-few-seconds upkeep: turn a too-quiet inner neuron's inputs up and a too-busy one's
 * down, remove connections that stayed weak, and sprout new ones where they are wanted.
 */
Rewiring rewire(Brain& brain);

/**
 * Notes, after a tick of learning, which neurons fired while each control was off, and in which
 * direction. error has one entry per control: what the player did minus what the brain did, taken
 * relative to how much that control is in use, so that a control used seldom and lightly, as
 * turning is by a person, earns credit on the same scale as a key held half the time.
 */
void note_credit(Brain& brain, const std::vector<float>& error);

/** Adds inner neurons, each with a few random connections in and out. */
void grow(Brain& brain, int inner_neurons);

/** Changes one setting by name, as in learning_rate=0.1. Returns false if there is no such setting. */
bool change_setting(Settings& settings, const std::string& name, double value);
std::string setting_names();

bool save_brain(const Brain& brain, const std::string& path, std::string& error);
bool load_brain(Brain& brain, const std::string& path, std::string& error);
std::string describe(const Brain& brain);

/**
 * Where the brain's steps are computed. The CPU one works on the brain's own arrays. The GPU one
 * keeps a copy on the graphics card, so the brain has to be uploaded before running and
 * downloaded before anything on the CPU reads or changes its connections.
 */
struct Backend {
    virtual ~Backend() = default;
    virtual std::string name() const = 0;
    virtual void upload(Brain& brain) = 0;
    virtual void download(Brain& brain) = 0;
    /**
     * Runs one game tick, 50 steps of 1 ms, with brain.drive as the senses. Afterwards
     * brain.spikes holds each neuron's spike count. If raster is given, it gets, for each neuron,
     * the milliseconds (from 1) at which it fired.
     */
    virtual void run_tick(Brain& brain, std::vector<std::vector<int>>* raster = nullptr) = 0;
    /** The learning step, with one error per control. */
    virtual void learn(Brain& brain, const std::vector<float>& error) = 0;
};

Backend* make_cpu_backend();
/** Null if the GPU can't be used, with the reason in why_not. */
Backend* make_gpu_backend(std::string& why_not);
