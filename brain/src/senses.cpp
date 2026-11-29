#include "senses.h"

#include <algorithm>
#include <cmath>

namespace {

/** A sense that is there at all reads at least this, so its neuron always fires for it. */
const float PRESENT_AT_LEAST = 0.25f;
/** Stop walking this far inside the player's reach, so the log is comfortably in range. */
const float REACH_MARGIN = 1.0f;
/**
 * For the "Aim" senses and "No log in reach", a log counts as within reach only when it is this
 * far inside the player's reach. At the very edge of reach the part of a log that can be reached
 * is thinner than the gap between two rows of rays. It comes and goes as the view turns, and an
 * aim that follows it never settles. Half a block inside, the whole near face can be reached.
 *
 * A log overhead is the exception. Walking can bring it no nearer than it is high, so asking for
 * half a block more would be asking for something walking can't give. Such a log counts as within
 * reach once it is in the player's reach and within this of as near as walking gets.
 */
const float WELL_INSIDE_REACH = 0.5f;
/** Log cells this much deeper than the nearest one still count as part of the same log or trunk. */
const float SAME_TRUNK_DEPTH = 0.75f;
/** Looking this far up or down reads as fully up or down. */
const float FULL_PITCH_DEGREES = 60.0f;

// "Wall ahead": the part of the view the body would walk into. Blocks, with the player's size in the game.
const float EYE_ABOVE_FEET = 1.62f;
/** The body is 0.6 wide. A little more than half of that, so brushing past something counts. */
const float BODY_HALF_WIDTH = 0.4f;
/** The game steps up anything lower than this by itself, so it isn't in the way. */
const float STEP_HEIGHT = 0.62f;
const float BODY_HEIGHT = 1.8f;
/** Something this near ahead is a wall. Touching it, the eye is 0.3 away. */
const float WALL_NEAR = 0.8f;
/** About a minute of learning. */
const double SCORE_FADE = 1.0 / 1200;

const char* const TURN_LEFT = "Turn left";
const char* const TURN_RIGHT = "Turn right";
const char* const LOOK_UP = "Look up";
const char* const LOOK_DOWN = "Look down";

float present(float amount) {
    return PRESENT_AT_LEAST + (1 - PRESENT_AT_LEAST) * std::min(1.0f, std::max(0.0f, amount));
}

float clamp01(float value) {
    return std::min(1.0f, std::max(0.0f, value));
}

int key_bit(const std::string& name) {
    for (int i = 0; i < KEY_COUNT; i++) {
        if (name == KEY_NAMES[i]) {
            return i;
        }
    }
    return -1;
}

/** One sense's reading, or -1 if the name isn't a sense this program knows. */
float read_sense(const std::string& name, const View& view, const Tick& tick, const Seen& seen) {
    if (name == "Log to the left") {
        return seen.log_visible && seen.side < 0 ? present(-seen.side) : 0;
    }
    if (name == "Log to the right") {
        return seen.log_visible && seen.side > 0 ? present(seen.side) : 0;
    }
    if (name == "Log above") {
        return seen.log_visible && seen.height > 0 ? present(seen.height) : 0;
    }
    if (name == "Log below") {
        return seen.log_visible && seen.height < 0 ? present(-seen.height) : 0;
    }
    // The four "Aim" senses point at the log to go for (see Seen). The four "Log" senses above
    // always point at the nearest log, which is what the first brains were given.
    if (name == "Aim left") {
        return seen.log_visible && seen.aim_side < 0 ? present(-seen.aim_side) : 0;
    }
    if (name == "Aim right") {
        return seen.log_visible && seen.aim_side > 0 ? present(seen.aim_side) : 0;
    }
    if (name == "Aim up") {
        return seen.log_visible && seen.aim_height > 0 ? present(seen.aim_height) : 0;
    }
    if (name == "Aim down") {
        return seen.log_visible && seen.aim_height < 0 ? present(-seen.aim_height) : 0;
    }
    if (name == "No log in reach") {
        // All or nothing: there is a log in view, and none of them is well within reach yet.
        return seen.log_visible && !seen.in_reach && !seen.at_crosshair ? 1.0f : 0.0f;
    }
    if (name == "Log at crosshair") {
        return seen.at_crosshair ? 1.0f : 0.0f;
    }
    if (name == "Log out of reach") {
        // All or nothing: there is a log, and it is still too far away to chop.
        return seen.log_visible && !seen.at_crosshair && seen.distance > walk_until(view) ? 1.0f : 0.0f;
    }
    if (name == "Wall ahead") {
        // All or nothing, and read from the view alone. The game's own "walked into something"
        // flag (below) is only ever set while the forward key is down, so a brain that learns by
        // copying takes it to mean "keep walking" and can't leave a wall once it touches one.
        return seen.ahead >= 0 && seen.ahead <= WALL_NEAR ? 1.0f : 0.0f;
    }
    if (name == "Blocked ahead") {
        // The game's flag for having walked into something. On its own it taught the first brains
        // "blocked means keep walking". Next to "Wall ahead" and "No log in reach" it is the only
        // thing that tells a brain it has stopped against a step too low to see.
        return (tick.fixed.flags & BLOCKED) ? 1.0f : 0.0f;
    }
    if (name == "Off the ground") {
        // The game's flag for standing on something, turned round: on during a jump or a fall.
        // A brain needs it to keep walking through a jump, which is what carries it onto a step.
        return (tick.fixed.flags & ON_GROUND) ? 0.0f : 1.0f;
    }
    if (name == "No log in view") {
        return seen.log_visible ? 0.0f : 1.0f;
    }
    if (name == "Looking up") {
        return clamp01(-tick.fixed.pitch / FULL_PITCH_DEGREES);
    }
    if (name == "Looking down") {
        return clamp01(tick.fixed.pitch / FULL_PITCH_DEGREES);
    }
    return -1;
}

}  // namespace

std::vector<std::string> starting_senses() {
    return {"Aim left", "Aim right", "Aim up", "Aim down", "Log at crosshair", "No log in reach",
            "Wall ahead", "Blocked ahead", "Off the ground", "No log in view", "Looking up", "Looking down"};
}

std::vector<std::string> starting_controls() {
    return {"Forward", "Jump", "Attack", TURN_LEFT, TURN_RIGHT, LOOK_UP, LOOK_DOWN};
}

bool known_sense(const std::string& name) {
    return read_sense(name, View(), Tick(), Seen()) >= 0;
}

bool known_control(const std::string& name) {
    return key_bit(name) >= 0 || name == TURN_LEFT || name == TURN_RIGHT || name == LOOK_UP || name == LOOK_DOWN;
}

float walk_until(const View& view) {
    return view.reach - REACH_MARGIN;
}

namespace {

/**
 * How far ahead, level with the ground, the nearest thing in the body's way is: anything a ray
 * hit that lies within the body's width and between step height and the top of the head. Water
 * and lava aren't in the way. Returns -1 if nothing is, or if the view is turned so far up or
 * down that it doesn't show what is ahead.
 */
float distance_ahead(const View& view, const Tick& tick) {
    const float PI = 3.14159265358979f;
    float pitch = tick.fixed.pitch * PI / 180;
    float sin_pitch = std::sin(pitch);
    float cos_pitch = std::cos(pitch);
    float half_height = std::tan(view.fov_degrees / 2 * PI / 180);
    float half_width = half_height * view.aspect;
    float nearest = -1;
    for (int row = 0; row < view.height; row++) {
        // The ray's direction, split into its share upwards and its share straight ahead. Pitch
        // grows looking down, as in the game.
        float v = (1 - 2 * (row + 0.5f) / view.height) * half_height;
        float up = -sin_pitch + v * cos_pitch;
        float ahead = cos_pitch + v * sin_pitch;
        if (ahead <= 0) {
            continue;
        }
        for (int column = 0; column < view.width; column++) {
            const Cell& cell = tick.cells[(size_t)row * view.width + column];
            if (cell.distance == NOTHING || view.is(cell.block, IS_FLUID)) {
                continue;
            }
            float u = (2 * (column + 0.5f) / view.width - 1) * half_width;
            float length = std::sqrt(u * u + up * up + ahead * ahead);
            float distance = cell.distance / DISTANCE_STEPS_PER_BLOCK;
            float to_the_side = distance * u / length;
            float above_feet = EYE_ABOVE_FEET + distance * up / length;
            float forward = distance * ahead / length;
            if (std::fabs(to_the_side) <= BODY_HALF_WIDTH && above_feet >= STEP_HEIGHT && above_feet <= BODY_HEIGHT
                    && (nearest < 0 || forward < nearest)) {
                nearest = forward;
            }
        }
    }
    return nearest;
}

}  // namespace

Seen look(const View& view, const Tick& tick) {
    Seen seen;
    seen.at_crosshair = tick.fixed.crosshair_kind == CROSSHAIR_BLOCK && view.is(tick.fixed.crosshair_number, IS_LOG);
    seen.ahead = distance_ahead(view, tick);

    const float PI = 3.14159265358979f;
    float half_height = std::tan(view.fov_degrees / 2 * PI / 180);
    float half_width = half_height * view.aspect;
    float sin_pitch = std::sin(tick.fixed.pitch * PI / 180);
    float cos_pitch = std::cos(tick.fixed.pitch * PI / 180);
    float eye_y = tick.fixed.y + EYE_ABOVE_FEET;
    // How far above the eyes the point is that a cell's ray hit this far away. Pitch grows looking
    // down, as in the game.
    auto height_above_eyes = [&](int index, float distance) {
        float u = ((index % view.width + 0.5f) / view.width * 2 - 1) * half_width;
        float v = (1 - (index / view.width + 0.5f) / view.height * 2) * half_height;
        return distance * (-sin_pitch + v * cos_pitch) / std::sqrt(1 + u * u + v * v);
    };
    // The distance to the log in a cell, or -1 if the cell shows no log to go for. A mob in front
    // hides it. A log whose underside is further above the eyes than the player can reach is not
    // one to go for: no walking on this ground brings any of it within reach. It is judged by the
    // whole block, found from where the ray hit and which face, so that a log is all there or all
    // gone and never a strip along its lower edge. The eyes are taken to be at standing height.
    auto log_distance = [&](int index) {
        const Cell& cell = tick.cells[index];
        if (cell.distance == NOTHING || cell.entity != 0 || !view.is(cell.block, IS_LOG)) {
            return -1.0f;
        }
        float distance = cell.distance / DISTANCE_STEPS_PER_BLOCK;
        float hit_y = eye_y + height_above_eyes(index, distance);
        float underside = cell.face == FACE_DOWN ? std::round(hit_y)
                : cell.face == FACE_UP ? std::round(hit_y) - 1 : std::floor(hit_y);
        return underside - eye_y > view.reach ? -1.0f : distance;
    };
    int cells = view.width * view.height;
    int nearest_cell = -1;
    float nearest = 1e30f;
    // Of the log cells well within reach, the one whose ray is nearest the middle of the view.
    int aim_cell = -1;
    float aim_off_middle = 1e30f;
    for (int index = 0; index < cells; index++) {
        float distance = log_distance(index);
        if (distance < 0) {
            continue;
        }
        if (distance < nearest) {
            nearest = distance;
            nearest_cell = index;
        }
        float as_near_as_walking_gets = std::max(0.0f, height_above_eyes(index, distance));
        float within_reach = std::max(view.reach - WELL_INSIDE_REACH,
                                      std::min(view.reach, as_near_as_walking_gets + WELL_INSIDE_REACH));
        if (distance <= within_reach) {
            float u =((index % view.width + 0.5f) / view.width * 2 - 1) * half_width;
            float v = (1 - (index / view.width + 0.5f) / view.height * 2) * half_height;
            float off_middle = u * u + v * v;
            if (off_middle < aim_off_middle) {
                aim_off_middle = off_middle;
                aim_cell = index;
            }
        }
    }
    if (nearest_cell < 0) {
        return seen;
    }

    // Spread out from the nearest log cell over the log cells touching it at about the same
    // depth. Together they are the part of that log or trunk in view, and its middle is where to
    // aim. Aiming at one cell would make the aim hop from cell to cell.
    std::vector<char> taken(cells, 0);
    std::vector<int> open = {nearest_cell};
    taken[nearest_cell] = 1;
    double side_sum = 0;
    double height_sum = 0;
    int count = 0;
    while (!open.empty()) {
        int index = open.back();
        open.pop_back();
        int row = index / view.width;
        int column = index % view.width;
        side_sum += (column + 0.5) / view.width * 2 - 1;
        height_sum += 1 - (row + 0.5) / view.height * 2;
        count++;
        const int next_to[4] = {column > 0 ? index - 1 : -1, column < view.width - 1 ? index + 1 : -1,
                                row > 0 ? index - view.width : -1, row < view.height - 1 ? index + view.width : -1};
        for (int other : next_to) {
            if (other < 0 || taken[other]) {
                continue;
            }
            float distance = log_distance(other);
            if (distance >= 0 && distance <= nearest + SAME_TRUNK_DEPTH) {
                taken[other] = 1;
                open.push_back(other);
            }
        }
    }
    seen.log_visible = true;
    seen.distance = nearest;
    seen.nearest_side = (nearest_cell % view.width + 0.5f) / view.width * 2 - 1;
    seen.nearest_height = 1 - (nearest_cell / view.width + 0.5f) / view.height * 2;
    // Within half a cell of the middle counts as on target, so the aim settles instead of hunting.
    float side = (float)(side_sum / count);
    float height = (float)(height_sum / count);
    seen.side = std::fabs(side) < 1.0f / view.width ? 0 : side;
    seen.height = std::fabs(height) < 1.0f / view.height ? 0 : height;

    seen.in_reach = aim_cell >= 0;
    if (seen.at_crosshair) {
        // The crosshair is on a log, and the aim stays with that log until it is gone: it points
        // at the first of the cells round the middle of the view that shows a log the player can
        // reach, which is half a cell away at most. Pointing at any other log now would pull the
        // view off the one being chopped. If none of those cells shows a log, the log under the
        // crosshair is a strip too thin for the rays, seen through leaves say, and the aim reads
        // nothing: one degree would be enough to lose it.
        seen.aim_side = 0;
        seen.aim_height = 0;
        for (int index = 0; index < cells; index++) {
            float across = (index % view.width + 0.5f) - view.width / 2.0f;
            float down = (index / view.width + 0.5f) - view.height / 2.0f;
            float distance = log_distance(index);
            if (std::fabs(across) < 1 && std::fabs(down) < 1 && distance >= 0 && distance <= view.reach) {
                seen.aim_side = (index % view.width + 0.5f) / view.width * 2 - 1;
                seen.aim_height = 1 - (index / view.width + 0.5f) / view.height * 2;
                break;
            }
        }
    } else if (seen.in_reach) {
        // No dead zone here: the aim is done when the crosshair is on the log, not before.
        seen.aim_side = (aim_cell % view.width + 0.5f) / view.width * 2 - 1;
        seen.aim_height = 1 - (aim_cell / view.width + 0.5f) / view.height * 2;
    } else {
        seen.aim_side = seen.side;
        seen.aim_height = seen.height;
    }
    return seen;
}

std::vector<float> read_senses(const View& view, const Tick& tick, const std::vector<std::string>& names) {
    Seen seen = look(view, tick);
    std::vector<float> values(names.size());
    for (size_t i = 0; i < names.size(); i++) {
        values[i] = std::max(0.0f, read_sense(names[i], view, tick, seen));
    }
    return values;
}

// A turn, for the player and for the brain alike, is measured as its share of the fastest turn.
// Learning compares the two shares, so it is degrees that are matched and averages stay true: a
// player who turns 3 degrees on one tick in ten is matched by a brain that turns 0.3 a tick.
//
// The first brains were taught the square root of the share instead. That shrinks an average of
// occasional turns to almost nothing, and a person turns in short flicks.
float turn_to_amount(float degrees) {
    return std::min(1.0f, std::fabs(degrees) / MAX_TURN_DEGREES);
}

float amount_to_turn(float amount) {
    return MAX_TURN_DEGREES * amount;
}

static bool is_turn(const std::string& control) {
    return control == TURN_LEFT || control == TURN_RIGHT || control == LOOK_UP || control == LOOK_DOWN;
}

std::vector<float> what_you_did(const Tick& tick, const std::vector<std::string>& controls) {
    return what_you_did(tick, {}, controls);
}

std::vector<float> what_you_did(const Tick& tick, const std::vector<const TickFixed*>& following,
                                const std::vector<std::string>& controls) {
    // The whole turn over the stretch, shared out evenly. A flick of 30 degrees in one tick is
    // more than the brain can turn in a tick, but spread over ten it is 3 a tick, which it can.
    float turn_yaw = tick.fixed.turn_yaw;
    float turn_pitch = tick.fixed.turn_pitch;
    for (const TickFixed* next : following) {
        turn_yaw += next->turn_yaw;
        turn_pitch += next->turn_pitch;
    }
    turn_yaw /= (float)(following.size() + 1);
    turn_pitch /= (float)(following.size() + 1);

    std::vector<float> did(controls.size(), 0.0f);
    for (size_t k = 0; k < controls.size(); k++) {
        const std::string& name = controls[k];
        int bit = key_bit(name);
        if (bit >= 0) {
            did[k] = (tick.fixed.keys >> bit & 1) ? 1.0f : 0.0f;
        } else if (name == TURN_LEFT) {
            did[k] = turn_yaw < 0 ? turn_to_amount(turn_yaw) : 0;
        } else if (name == TURN_RIGHT) {
            did[k] = turn_yaw > 0 ? turn_to_amount(turn_yaw) : 0;
        } else if (name == LOOK_UP) {
            did[k] = turn_pitch < 0 ? turn_to_amount(turn_pitch) : 0;
        } else if (name == LOOK_DOWN) {
            did[k] = turn_pitch > 0 ? turn_to_amount(turn_pitch) : 0;
        }
    }
    return did;
}

std::vector<float> activity(const Brain& brain) {
    std::vector<float> amounts(brain.controls.size());
    for (size_t k = 0; k < amounts.size(); k++) {
        int spikes = brain.spikes[brain.control_neurons[k]];
        amounts[k] = std::min(1.0f, (float)spikes / brain.settings.fully_on_spikes);
        if (is_turn(brain.controls[k]) && brain.settings.turn_power != 1.0f) {
            // A turn control's spikes count by a power, so its first spike is a small turn and
            // aiming can be fine: with the power 2 and three spikes for fully on, one spike is a
            // ninth of the fastest turn.
            amounts[k] = std::pow(amounts[k], brain.settings.turn_power);
        }
    }
    return amounts;
}

std::vector<float> learning_weights(const Brain& brain) {
    std::vector<float> weights(brain.controls.size(), 1.0f);
    for (size_t k = 0; k < weights.size(); k++) {
        if (is_turn(brain.controls[k])) {
            weights[k] = std::pow((float)brain.settings.fully_on_spikes, brain.settings.turn_power - 1.0f);
        }
    }
    return weights;
}

Decision decide(const Brain& brain) {
    Decision decision;
    std::vector<float> amounts = activity(brain);
    for (size_t k = 0; k < brain.controls.size(); k++) {
        const std::string& name = brain.controls[k];
        int bit = key_bit(name);
        if (bit >= 0) {
            if (brain.spikes[brain.control_neurons[k]] >= brain.settings.held_at_spikes) {
                decision.keys |= (uint16_t)(1 << bit);
            }
        } else if (name == TURN_LEFT) {
            decision.turn_yaw -= amount_to_turn(amounts[k]);
        } else if (name == TURN_RIGHT) {
            decision.turn_yaw += amount_to_turn(amounts[k]);
        } else if (name == LOOK_UP) {
            decision.turn_pitch -= amount_to_turn(amounts[k]);
        } else if (name == LOOK_DOWN) {
            decision.turn_pitch += amount_to_turn(amounts[k]);
        }
    }
    return decision;
}

void Score::add(const std::vector<float>& you, const std::vector<float>& brain) {
    overlap.resize(you.size(), 0.0);
    either.resize(you.size(), 0.0);
    for (size_t k = 0; k < you.size(); k++) {
        overlap[k] += (std::min(you[k], brain[k]) - overlap[k]) * SCORE_FADE;
        either[k] += (std::max(you[k], brain[k]) - either[k]) * SCORE_FADE;
    }
    ticks++;
}

double Score::match() const {
    double both = 0;
    double any = 0;
    for (size_t k = 0; k < overlap.size(); k++) {
        both += overlap[k];
        any += either[k];
    }
    return any > 1e-9 ? both / any : -1;
}

double Score::match(int control) const {
    if (control >= (int)either.size() || either[control] <= 1e-9) {
        return -1;
    }
    return overlap[control] / either[control];
}
