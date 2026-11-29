#pragma once
#include <string>
#include <vector>

#include "brain.h"
#include "record.h"

// The bridge between a tick record and the brain: what each sense neuron is told, what the player
// did as numbers the brain can be compared with, and what the brain's spikes mean as key presses.

/** The fastest the brain turns, and the turn that counts as a control fully on, in degrees a tick. */
const float MAX_TURN_DEGREES = 10.0f;

/** The senses and controls the first small brain starts with. */
std::vector<std::string> starting_senses();
std::vector<std::string> starting_controls();
bool known_sense(const std::string& name);
bool known_control(const std::string& name);

/**
 * The nearest log or trunk in view and where it sits, worked out once per tick. A log too high to
 * reach from the ground the player is on is left out of all of it, as if it were not there.
 */
struct Seen {
    bool log_visible = false;
    float side = 0;      // where its middle is across the view: -1 the left edge, 1 the right edge, 0 on target
    float height = 0;    // -1 the bottom edge, 1 the top edge, 0 on target
    float distance = 0;  // blocks, to its nearest point
    float nearest_side = 0;    // the same two for that nearest point alone
    float nearest_height = 0;
    bool at_crosshair = false;  // the crosshair is on a log within reach
    float ahead = -1;    // blocks, level with the ground, to the nearest thing in the body's way; -1 if nothing is

    // The log to go for, picked the way a person was measured to pick it: of the logs within
    // reach, the one nearest the crosshair. With none in reach, the nearest log, as above. Within
    // reach means half a block inside the player's reach here, so that walking stops a little
    // closer than the very edge, where a log can be reached only by a sliver of it. A log overhead
    // counts at the full reach once walking can't bring it half a block nearer.
    bool in_reach = false;      // some log is well within reach
    float aim_side = 0;         // where that log is, in the same measure as side and height. With
                                // the crosshair on a log it is that log, half a cell away at most.
    float aim_height = 0;
};

Seen look(const View& view, const Tick& tick);
/** A log nearer than this is close enough to chop without walking further. */
float walk_until(const View& view);

/** Each named sense as a number from 0 to 1. */
std::vector<float> read_senses(const View& view, const Tick& tick, const std::vector<std::string>& names);

/** How hard the player used each named control in this tick, 0 to 1. */
std::vector<float> what_you_did(const Tick& tick, const std::vector<std::string>& controls);
/**
 * The same, but with the turns taken as the player's average over this tick and the ones that
 * follow it. A person turns in short flicks: nothing for several ticks, then 12 degrees in two.
 * A brain that answers the same view the same way can't copy that. It can copy the average, a
 * steady degree or two a tick, which gets the view to the same place in the same time.
 */
std::vector<float> what_you_did(const Tick& tick, const std::vector<const TickFixed*>& following,
                                const std::vector<std::string>& controls);

/**
 * How much each control did in the tick just run, 0 to 1, in the same measure as what_you_did:
 * for a key, its spikes out of the number that counts as fully on; for a turn, the share of the
 * fastest turn those spikes stand for.
 */
std::vector<float> activity(const Brain& brain);

/**
 * How much weight each control's error gets in learning. A turn control's first spike stands for
 * a small share of the fastest turn (a ninth, with turn_power 2), where a key's first spike is a
 * third of fully on. Left alone, turns would learn three times slower than keys, too slowly for a
 * new connection to prove itself in time. The weight evens that out. It scales the error without
 * changing its sign, so what the control settles on, the player's average turn, stays the same.
 */
std::vector<float> learning_weights(const Brain& brain);

struct Decision {
    uint16_t keys = 0;
    float turn_yaw = 0;
    float turn_pitch = 0;
};

/** What the brain's spikes in the tick just run mean for the keys and the view. */
Decision decide(const Brain& brain);
/** A turn in degrees as its share of the fastest turn, and back. */
float turn_to_amount(float degrees);
float amount_to_turn(float amount);

/**
 * How closely the brain's controls follow the player's, over about the last minute of learning.
 * For each control it compares how much both did (the overlap) with how much either did. 100%
 * means the brain pressed exactly what the player pressed; 0% means it never agreed.
 */
struct Score {
    std::vector<double> overlap;
    std::vector<double> either;
    long long ticks = 0;

    void add(const std::vector<float>& you, const std::vector<float>& brain);
    /** Over all controls, or -1 if neither side has done anything yet. */
    double match() const;
    double match(int control) const;
};
