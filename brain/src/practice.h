#pragma once
#include <cstdint>
#include <vector>

#include "record.h"
#include "senses.h"

/**
 * A tiny stand-in for the game, for testing the brain without Minecraft: a field with a few trees
 * and low hills of one-block steps, a player who can walk, jump, turn and chop, and the same ray
 * view and records the real recorder produces. Some trees are taller than the player can reach, so
 * their top logs have to be left. When a tree loses its first log another tree comes up somewhere
 * else, so there are always whole trees to go to. It is far simpler than the game. There are no
 * mobs, tools or drops, and no step is taller than one block.
 */
class Practice {
public:
    explicit Practice(uint64_t seed);

    View view() const;
    /** What the player sees now, with the controls used in the last tick. */
    Tick observe(Source who) const;
    /** One game tick with these controls. */
    void act(const Decision& decision);

    /**
     * From now on the player's view is knocked to a random direction now and then, as if the mouse
     * had been bumped: once in every_ticks ticks on average, and never when that is 0. Lessons use
     * it so that the teacher shows the way back from places it would never get into by itself.
     */
    void knock_view_every(int every_ticks) { knock_every_ticks_ = every_ticks; }

    int logs_chopped() const { return logs_chopped_; }
    int knocks() const { return knocks_; }

private:
    struct Hit {
        int block = 0;
        float distance = 0;
        int face = 6;
        int x = 0, y = 0, z = 0;
        bool found = false;
    };

    int block_at(int x, int y, int z) const;
    void set_block(int x, int y, int z, int block);
    Hit cast(float from_x, float from_y, float from_z, float dx, float dy, float dz, float limit) const;
    void view_axes(float forward[3], float right[3], float up[3]) const;
    /** Whether the player's body has room with its feet at this spot. */
    bool fits(float x, float y, float z) const;
    /** The height of the highest ground block in this column. */
    int ground_top(int x, int z) const;
    struct Tree {
        int x = 0, z = 0;
        int base = 0;     // the height of the ground it stands on
        int height = 0;   // how many logs its trunk had when it came up
        int started = 0;  // 0 while it has every log; after that, its place in the order trees were started in
    };

    void raise_hills();
    void plant_tree();
    void set_leaves(const Tree& tree, int block);
    /** Takes away what is left of a tree, logs and leaves. */
    void clear_tree(const Tree& tree);
    /** Keeps the trees coming, after a log of the tree in this column has been chopped. */
    void after_chopping(int x, int z);
    double random();

    std::vector<uint8_t> blocks_;
    std::vector<Tree> trees_;
    int trees_started_ = 0;
    uint64_t random_state_;
    float x_, z_;
    float y_ = 1;        // the height of the feet
    float rising_ = 0;   // blocks a tick upwards; negative when falling
    bool on_ground_ = true;
    float yaw_ = 0, pitch_ = 0;
    bool blocked_ = false;
    uint32_t tick_ = 0;
    int knock_every_ticks_ = 0;
    int knocks_ = 0;
    int logs_chopped_ = 0;
    int mining_x_ = -1, mining_y_ = -1, mining_z_ = -1;
    int mining_ticks_ = 0;
    uint16_t last_keys_ = 0;
    float last_turn_yaw_ = 0, last_turn_pitch_ = 0;
};

/**
 * A scripted player for the practice world: turn toward the nearest log, walk up to it, jump when
 * something stops it, hold attack while the crosshair is on a log, and look around when no log is
 * in view. It sees only what the brain's senses see, so everything it does is something the brain
 * could learn.
 */
Decision teacher(const View& view, const Tick& tick);
