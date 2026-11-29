#include "practice.h"

#include <algorithm>
#include <cmath>

namespace {

const int SIZE_X = 48;
const int SIZE_Y = 16;
const int SIZE_Z = 48;
const int AIR = 0;
const int GROUND = 1;
const int LOG = 2;
const int LEAVES = 3;

// The same view the real recorder sends.
const int GRID_WIDTH = 32;
const int GRID_HEIGHT = 18;
const float FOV_DEGREES = 70;
const float ASPECT = 16.0f / 9.0f;
const float MAX_DISTANCE = 48;
const float REACH = 4.5f;

const float EYE_HEIGHT = 1.62f;
const float BODY_RADIUS = 0.3f;
const float BODY_HEIGHT = 1.8f;
const float WALK_PER_TICK = 0.216f;
const float MAX_TURN_PER_TICK = 30;
// Up and down as in the game: a jump starts at 0.42 blocks a tick, and every tick after it gravity
// takes 0.08 off and the air a fiftieth of what is left. That lifts the feet 1.25 blocks: enough
// for a step of one block and not for two.
const float JUMP_SPEED = 0.42f;
const float GRAVITY = 0.08f;
const float AIR_DRAG = 0.98f;

const int HILLS = 6;
const int HILL_LEVELS = 2;  // the tallest hill, in blocks; every level is one step up from the last
const int TERRACE = 3;      // how many blocks wide each level is

const int TREES = 8;  // whole trees, with every log still on them
// A trunk has this many logs, picked evenly. A player on the ground at the foot of a tree reaches
// its seventh log and no higher, so a tree in three keeps a log or two out of reach, as trees in
// the game do.
const int SHORTEST_TRUNK = 4;
const int TALLEST_TRUNK = 9;
/** How many trees that have lost a log are kept. When there are more, the one started first goes. */
const int STARTED_TREES_KEPT = 4;
const int TREE_SPACING = 5;
const int EDGE_MARGIN = 4;
const float CLEAR_AROUND_PLAYER = 4;
/** Faster than the game, where a log takes three seconds by hand, so a practice run covers more trees. */
const int LOG_TICKS = 30;
const int LEAVES_TICKS = 6;

const int FORWARD_BIT = 0;
const int JUMP_BIT = 4;
const int ATTACK_BIT = 7;
const int NO_FACE = 6;

// The teacher's habits.
const float SEARCH_TURN = 6;    // degrees a tick, when no log is in view
const float LEVEL_GAIN = 0.3f;  // how briskly it brings the view back to level while searching
const float LEVEL_MAX = 4;
const float AIM_GAIN = 0.35f;   // the share of the remaining angle it turns each tick

const float PI = 3.14159265358979f;

float radians(float degrees) {
    return degrees * PI / 180;
}

float degrees(float radians) {
    return radians * 180 / PI;
}

float clamp(float value, float limit) {
    return std::min(limit, std::max(-limit, value));
}

}  // namespace

Practice::Practice(uint64_t seed) {
    random_state_ = 0x9E3779B97F4A7C15ull ^ (seed * 0xD1342543DE82EF95ull + 1);
    blocks_.assign((size_t)SIZE_X * SIZE_Y * SIZE_Z, AIR);
    for (int x = 0; x < SIZE_X; x++) {
        for (int z = 0; z < SIZE_Z; z++) {
            set_block(x, 0, z, GROUND);
        }
    }
    raise_hills();
    x_ = SIZE_X / 2 + 0.5f;
    z_ = SIZE_Z / 2 + 0.5f;
    y_ = (float)(ground_top((int)x_, (int)z_) + 1);
    yaw_ = (float)(random() * 360);
    for (int tree = 0; tree < TREES; tree++) {
        plant_tree();
    }
}

void Practice::raise_hills() {
    // Low hills made of flat levels. From one block to the next the ground never rises or drops
    // by more than one, so every way up is a step that takes a jump, and none is too tall for one.
    for (int hill = 0; hill < HILLS; hill++) {
        int centre_x = (int)(random() * SIZE_X);
        int centre_z = (int)(random() * SIZE_Z);
        int half_x = 1 + (int)(random() * 4);  // half the size of the top level
        int half_z = 1 + (int)(random() * 4);
        int levels = 1 + (int)(random() * HILL_LEVELS);
        for (int x = 0; x < SIZE_X; x++) {
            for (int z = 0; z < SIZE_Z; z++) {
                int outside = std::max(0, std::max(std::abs(x - centre_x) - half_x, std::abs(z - centre_z) - half_z));
                int height = levels - (outside + TERRACE - 1) / TERRACE;
                for (int y = 1; y <= height; y++) {
                    set_block(x, y, z, GROUND);
                }
            }
        }
    }
}

int Practice::ground_top(int x, int z) const {
    int y = 0;
    while (block_at(x, y + 1, z) == GROUND) {
        y++;
    }
    return y;
}

double Practice::random() {
    random_state_ ^= random_state_ >> 12;
    random_state_ ^= random_state_ << 25;
    random_state_ ^= random_state_ >> 27;
    return ((random_state_ * 0x2545F4914F6CDD1Dull) >> 11) * (1.0 / 9007199254740992.0);
}

int Practice::block_at(int x, int y, int z) const {
    if (x < 0 || y < 0 || z < 0 || x >= SIZE_X || y >= SIZE_Y || z >= SIZE_Z) {
        return AIR;
    }
    return blocks_[((size_t)y * SIZE_Z + z) * SIZE_X + x];
}

void Practice::set_block(int x, int y, int z, int block) {
    if (x < 0 || y < 0 || z < 0 || x >= SIZE_X || y >= SIZE_Y || z >= SIZE_Z) {
        return;
    }
    blocks_[((size_t)y * SIZE_Z + z) * SIZE_X + x] = (uint8_t)block;
}

void Practice::set_leaves(const Tree& tree, int block) {
    // Leaves sit on top of the trunk only, so they never hide a log from the side.
    for (int dx = -2; dx <= 2; dx++) {
        for (int dz = -2; dz <= 2; dz++) {
            if (std::abs(dx) + std::abs(dz) < 4) {
                set_block(tree.x + dx, tree.base + tree.height + 1, tree.z + dz, block);
            }
            if (std::abs(dx) <= 1 && std::abs(dz) <= 1) {
                set_block(tree.x + dx, tree.base + tree.height + 2, tree.z + dz, block);
            }
        }
    }
}

void Practice::clear_tree(const Tree& tree) {
    for (int y = 1; y <= tree.height; y++) {
        set_block(tree.x, tree.base + y, tree.z, AIR);
    }
    set_leaves(tree, AIR);
}

void Practice::plant_tree() {
    for (int attempt = 0; attempt < 2000; attempt++) {
        Tree tree;
        tree.x = EDGE_MARGIN + (int)(random() * (SIZE_X - 2 * EDGE_MARGIN));
        tree.z = EDGE_MARGIN + (int)(random() * (SIZE_Z - 2 * EDGE_MARGIN));
        bool room = std::hypot(tree.x + 0.5f - x_, tree.z + 0.5f - z_) >= CLEAR_AROUND_PLAYER;
        for (const Tree& other : trees_) {
            if (std::abs(other.x - tree.x) < TREE_SPACING && std::abs(other.z - tree.z) < TREE_SPACING) {
                room = false;
            }
        }
        if (!room) {
            continue;
        }
        tree.base = ground_top(tree.x, tree.z);
        tree.height = SHORTEST_TRUNK + (int)(random() * (TALLEST_TRUNK - SHORTEST_TRUNK + 1));
        for (int y = 1; y <= tree.height; y++) {
            set_block(tree.x, tree.base + y, tree.z, LOG);
        }
        set_leaves(tree, LEAVES);
        trees_.push_back(tree);
        return;
    }
}

void Practice::after_chopping(int x, int z) {
    size_t chopped = 0;
    while (chopped < trees_.size() && (trees_[chopped].x != x || trees_[chopped].z != z)) {
        chopped++;
    }
    if (chopped == trees_.size()) {
        return;
    }
    bool first_log = trees_[chopped].started == 0;
    bool standing = false;
    for (int y = 1; y <= trees_[chopped].height; y++) {
        standing = standing || block_at(x, trees_[chopped].base + y, z) == LOG;
    }
    if (standing) {
        if (first_log) {
            trees_[chopped].started = ++trees_started_;
        }
    } else {
        // The last log is gone, and its leaves go with it.
        clear_tree(trees_[chopped]);
        trees_.erase(trees_.begin() + chopped);
    }
    if (!first_log) {
        return;
    }
    // A tree has lost its first log, so another comes up somewhere else: there are always whole
    // trees to go to, as in the game, whatever is left behind on this one. Logs out of reach at
    // the top of a tall tree are always left behind. What is left stays, up to a few trees.
    plant_tree();
    while (true) {
        int started = 0;
        size_t oldest = trees_.size();
        for (size_t i = 0; i < trees_.size(); i++) {
            if (trees_[i].started == 0) {
                continue;
            }
            started++;
            if (oldest == trees_.size() || trees_[i].started < trees_[oldest].started) {
                oldest = i;
            }
        }
        if (started <= STARTED_TREES_KEPT) {
            return;
        }
        clear_tree(trees_[oldest]);
        trees_.erase(trees_.begin() + oldest);
    }
}
Practice::Hit Practice::cast(float from_x, float from_y, float from_z, float dx, float dy, float dz, float limit) const {
    Hit hit;
    const float origin[3] = {from_x, from_y, from_z};
    const float direction[3] = {dx, dy, dz};
    int cell[3];
    int step[3];
    float next[3];      // distance along the ray to the next block boundary on each axis
    float per_cell[3];  // distance along the ray between boundaries on each axis
    for (int axis = 0; axis < 3; axis++) {
        cell[axis] = (int)std::floor(origin[axis]);
        if (direction[axis] > 0) {
            step[axis] = 1;
            next[axis] = (cell[axis] + 1 - origin[axis]) / direction[axis];
            per_cell[axis] = 1 / direction[axis];
        } else if (direction[axis] < 0) {
            step[axis] = -1;
            next[axis] = (cell[axis] - origin[axis]) / direction[axis];
            per_cell[axis] = -1 / direction[axis];
        } else {
            step[axis] = 0;
            next[axis] = 1e30f;
            per_cell[axis] = 1e30f;
        }
    }
    while (true) {
        int axis = next[0] <= next[1] && next[0] <= next[2] ? 0 : next[1] <= next[2] ? 1 : 2;
        float distance = next[axis];
        if (distance > limit) {
            return hit;
        }
        cell[axis] += step[axis];
        next[axis] += per_cell[axis];
        if (cell[0] < 0 || cell[1] < 0 || cell[2] < 0 || cell[0] >= SIZE_X || cell[1] >= SIZE_Y || cell[2] >= SIZE_Z) {
            return hit;  // off the edge of the field: nothing there
        }
        int block = block_at(cell[0], cell[1], cell[2]);
        if (block != AIR) {
            hit.found = true;
            hit.block = block;
            hit.distance = distance;
            hit.x = cell[0];
            hit.y = cell[1];
            hit.z = cell[2];
            // The face that was entered, numbered as the game does: down, up, north, south, west, east.
            hit.face = axis == 1 ? (step[1] > 0 ? 0 : 1) : axis == 2 ? (step[2] > 0 ? 2 : 3) : (step[0] > 0 ? 4 : 5);
            return hit;
        }
    }
}

void Practice::view_axes(float forward[3], float right[3], float up[3]) const {
    // As in the game: yaw 0 looks along +z and grows turning right, pitch grows looking down.
    float yaw = radians(yaw_);
    float pitch = radians(pitch_);
    forward[0] = -std::sin(yaw) * std::cos(pitch);
    forward[1] = -std::sin(pitch);
    forward[2] = std::cos(yaw) * std::cos(pitch);
    right[0] = -std::cos(yaw);
    right[1] = 0;
    right[2] = -std::sin(yaw);
    up[0] = right[1] * forward[2] - right[2] * forward[1];
    up[1] = right[2] * forward[0] - right[0] * forward[2];
    up[2] = right[0] * forward[1] - right[1] * forward[0];
}

View Practice::view() const {
    View view;
    view.width = GRID_WIDTH;
    view.height = GRID_HEIGHT;
    view.record_bytes = (int)(sizeof(TickFixed) + (size_t)GRID_WIDTH * GRID_HEIGHT * sizeof(Cell));
    view.fov_degrees = FOV_DEGREES;
    view.aspect = ASPECT;
    view.max_distance = MAX_DISTANCE;
    view.reach = REACH;
    view.block_flags = {IS_AIR, 0, IS_LOG, IS_LEAVES};
    view.block_names = {"air", "grass_block", "oak_log", "oak_leaves"};
    return view;
}

Tick Practice::observe(Source who) const {
    float forward[3], right[3], up[3];
    view_axes(forward, right, up);
    float eye_y = y_ + EYE_HEIGHT;

    Tick tick;
    tick.fixed.magic = TICK_MAGIC;
    tick.fixed.tick = tick_;
    tick.fixed.source = (uint8_t)who;
    tick.fixed.flags = (uint8_t)((on_ground_ ? ON_GROUND : 0) | WINDOW_FOCUSED | (blocked_ ? BLOCKED : 0));
    tick.fixed.keys = last_keys_;
    tick.fixed.x = x_;
    tick.fixed.y = y_;
    tick.fixed.z = z_;
    tick.fixed.yaw = yaw_;
    tick.fixed.pitch = pitch_;
    tick.fixed.health = 20;
    tick.fixed.food = 20;
    tick.fixed.turn_yaw = last_turn_yaw_;
    tick.fixed.turn_pitch = last_turn_pitch_;

    Hit crosshair = cast(x_, eye_y, z_, forward[0], forward[1], forward[2], REACH);
    if (crosshair.found) {
        tick.fixed.crosshair_kind = CROSSHAIR_BLOCK;
        tick.fixed.crosshair_number = (uint16_t)crosshair.block;
        tick.fixed.crosshair_distance = crosshair.distance;
    }

    float half_height = std::tan(radians(FOV_DEGREES / 2));
    float half_width = half_height * ASPECT;
    tick.cells.resize((size_t)GRID_WIDTH * GRID_HEIGHT);
    for (int row = 0; row < GRID_HEIGHT; row++) {
        float v = (1 - 2 * (row + 0.5f) / GRID_HEIGHT) * half_height;
        for (int column = 0; column < GRID_WIDTH; column++) {
            float u = (2 * (column + 0.5f) / GRID_WIDTH - 1) * half_width;
            float direction[3];
            float length = 0;
            for (int axis = 0; axis < 3; axis++) {
                direction[axis] = forward[axis] + u * right[axis] + v * up[axis];
                length += direction[axis] * direction[axis];
            }
            length = std::sqrt(length);
            Hit hit = cast(x_, eye_y, z_, direction[0] / length, direction[1] / length, direction[2] / length, MAX_DISTANCE);
            Cell& cell = tick.cells[(size_t)row * GRID_WIDTH + column];
            cell.block = (uint16_t)(hit.found ? hit.block : AIR);
            cell.distance = hit.found
                    ? (uint16_t)std::min((float)(NOTHING - 1), std::round(hit.distance * DISTANCE_STEPS_PER_BLOCK))
                    : NOTHING;
            cell.face = (uint8_t)(hit.found ? hit.face : NO_FACE);
            cell.entity = 0;
            cell.entity_distance = NOTHING;
        }
    }
    return tick;
}

bool Practice::fits(float x, float y, float z) const {
    if (x < 1 + BODY_RADIUS || z < 1 + BODY_RADIUS || x > SIZE_X - 1 - BODY_RADIUS || z > SIZE_Z - 1 - BODY_RADIUS) {
        return false;
    }
    int lowest = (int)std::floor(y);
    int highest = (int)std::floor(y + BODY_HEIGHT - 0.001f);
    for (int corner = 0; corner < 4; corner++) {
        int cx = (int)std::floor(x + (corner & 1 ? BODY_RADIUS : -BODY_RADIUS));
        int cz = (int)std::floor(z + (corner & 2 ? BODY_RADIUS : -BODY_RADIUS));
        for (int cy = lowest; cy <= highest; cy++) {
            if (block_at(cx, cy, cz) != AIR) {
                return false;
            }
        }
    }
    return true;
}

void Practice::act(const Decision& decision) {
    yaw_ += clamp(decision.turn_yaw, MAX_TURN_PER_TICK);
    pitch_ = clamp(pitch_ + clamp(decision.turn_pitch, MAX_TURN_PER_TICK), 90);

    // Up and down first, then along the ground, as the game does it.
    if ((decision.keys >> JUMP_BIT & 1) && on_ground_) {
        rising_ = JUMP_SPEED;
    } else {
        rising_ = (rising_ - GRAVITY) * AIR_DRAG;
    }
    float new_y = y_ + rising_;
    if (fits(x_, new_y, z_)) {
        y_ = new_y;
        on_ground_ = false;
    } else {
        if (rising_ < 0) {
            y_ = std::floor(new_y) + 1;  // down onto the block its feet met
            on_ground_ = true;
        }
        rising_ = 0;
    }

    blocked_ = false;
    if (decision.keys >> FORWARD_BIT & 1) {
        float new_x = x_ - std::sin(radians(yaw_)) * WALK_PER_TICK;
        float new_z = z_ + std::cos(radians(yaw_)) * WALK_PER_TICK;
        if (fits(new_x, y_, new_z)) {
            x_ = new_x;
            z_ = new_z;
        } else {
            // Slide along whatever is in the way, as the game does.
            blocked_ = true;
            if (fits(new_x, y_, z_)) {
                x_ = new_x;
            } else if (fits(x_, y_, new_z)) {
                z_ = new_z;
            }
        }
    }

    Hit target;
    if (decision.keys >> ATTACK_BIT & 1) {
        float forward[3], right[3], up[3];
        view_axes(forward, right, up);
        target = cast(x_, y_ + EYE_HEIGHT, z_, forward[0], forward[1], forward[2], REACH);
    }
    if (!target.found || (target.block != LOG && target.block != LEAVES)) {
        mining_ticks_ = 0;
        mining_x_ = -1;
    } else {
        bool same = target.x == mining_x_ && target.y == mining_y_ && target.z == mining_z_;
        mining_ticks_ = same ? mining_ticks_ + 1 : 1;
        mining_x_ = target.x;
        mining_y_ = target.y;
        mining_z_ = target.z;
        if (mining_ticks_ >= (target.block == LOG ? LOG_TICKS : LEAVES_TICKS)) {
            set_block(target.x, target.y, target.z, AIR);
            if (target.block == LOG) {
                logs_chopped_++;
                after_chopping(target.x, target.z);
            }
            mining_ticks_ = 0;
            mining_x_ = -1;
        }
    }

    last_keys_ = decision.keys;
    last_turn_yaw_ = decision.turn_yaw;
    last_turn_pitch_ = decision.turn_pitch;
    tick_++;
    // A knock comes after the player's own turn and is not recorded as one, so whoever is
    // watching sees the view jump and then what the player does about it.
    if (knock_every_ticks_ > 0 && random() * knock_every_ticks_ < 1) {
        yaw_ = (float)(random() * 360);
        pitch_ = (float)(random() * 180 - 90);
        knocks_++;
    }
}

namespace {

/** What the teacher does about the logs it can see, wherever its feet are. */
Decision chop_or_approach(const View& view, const Tick& tick) {
    Seen seen = look(view, tick);
    Decision decision;
    if (seen.at_crosshair) {
        decision.keys = (uint16_t)(1 << ATTACK_BIT);
        return decision;
    }
    if (!seen.log_visible) {
        decision.turn_yaw = SEARCH_TURN;
        decision.turn_pitch = clamp(-tick.fixed.pitch * LEVEL_GAIN, LEVEL_MAX);
        return decision;
    }
    // It goes for the log the "Aim" senses point at, the way a person was measured to: with a
    // log well within reach it stands still and turns to the one nearest its crosshair; with
    // none it turns to the nearest log and walks.
    float half_height = std::tan(radians(view.fov_degrees / 2));
    float half_width = half_height * view.aspect;
    decision.turn_yaw = clamp(AIM_GAIN * degrees(std::atan(seen.aim_side * half_width)), MAX_TURN_DEGREES);
    decision.turn_pitch = clamp(-AIM_GAIN * degrees(std::atan(seen.aim_height * half_height)), MAX_TURN_DEGREES);
    if (!seen.in_reach) {
        decision.keys |= (uint16_t)(1 << FORWARD_BIT);
        // Walking into something stops it, and then it jumps: that gets it up a step.
        if (tick.fixed.flags & BLOCKED) {
            decision.keys |= (uint16_t)(1 << JUMP_BIT);
        }
    }
    return decision;
}

}  // namespace

Decision teacher(const View& view, const Tick& tick) {
    Decision decision = chop_or_approach(view, tick);
    // Off the ground it keeps walking, whatever else it is doing. A log often comes into reach at
    // the top of a jump; if it stopped there to chop, it would drop back and jump again for ever.
    if (!(tick.fixed.flags & ON_GROUND)) {
        decision.keys |= (uint16_t)(1 << FORWARD_BIT);
    }
    return decision;
}
