#pragma once
#include <cstdint>
#include <string>
#include <vector>

// What the recorder sends and what a recording file holds: a header whenever a world starts, then
// one record per game tick. The layouts here must match recorder/src/recorder/RayView.java and
// Recorder.java byte for byte. Everything is little-endian.

#pragma pack(push, 1)

/** One ray of the view. Distances are in 256ths of a block; 0xFFFF means the ray hit nothing. */
struct Cell {
    uint16_t block;
    uint16_t distance;
    uint8_t face;
    uint8_t entity;           // entity type number plus one, or 0 for none
    uint16_t entity_distance;
};

struct TickFixed {
    uint32_t magic;           // "TICK"
    uint32_t tick;
    uint8_t source;           // who had the controls: see Source below
    uint8_t flags;
    uint8_t hotbar;
    uint8_t crosshair_kind;   // 0 nothing, 1 a block, 2 an entity
    uint16_t crosshair_number;
    uint16_t keys;            // bits in the order of KEY_NAMES
    float crosshair_distance;
    float x, y, z;
    float yaw, pitch;
    float speed_x, speed_y, speed_z;
    float health, food;
    float turn_yaw;           // degrees the view turned this tick, right is positive
    float turn_pitch;         // down is positive
};

struct HeaderFixed {
    char magic[8];            // "MCBRHDR1"
    uint32_t header_bytes;    // the whole header, tables included
    uint32_t record_bytes;
    uint16_t grid_width;
    uint16_t grid_height;
    float fov_degrees;        // top to bottom
    float aspect;
    float max_distance;
    float reach;              // how far the player can reach a block
    uint16_t block_count;
    uint16_t entity_count;
};

struct ControlMessage {
    uint32_t magic;           // "CTRL"
    uint32_t tick;            // the record this answers
    uint8_t mode;             // 0 watch, 1 play
    uint8_t spare;
    uint16_t keys;
    float turn_yaw;
    float turn_pitch;
};

#pragma pack(pop)

static_assert(sizeof(Cell) == 8, "a cell is 8 bytes");
static_assert(sizeof(TickFixed) == 68, "the fixed part of a record is 68 bytes");
static_assert(sizeof(HeaderFixed) == 40, "the fixed part of a header is 40 bytes");
static_assert(sizeof(ControlMessage) == 20, "a control message is 20 bytes");

const uint32_t TICK_MAGIC = 0x4B434954;     // "TICK"
const uint32_t CONTROL_MAGIC = 0x4C525443;  // "CTRL"
const char HELLO[] = "MCBRAIN1";
const char HEADER_MAGIC[] = "MCBRHDR1";
const uint16_t NOTHING = 0xFFFF;
const float DISTANCE_STEPS_PER_BLOCK = 256.0f;

enum Source { NOBODY = 0, YOU = 1, ANOTHER_PROGRAM = 2, THE_BRAIN = 3 };
enum TickFlags { ON_GROUND = 1, IN_WATER = 2, BLOCKED = 4, SCREEN_OPEN = 8, WINDOW_FOCUSED = 16 };
enum BlockFlags { IS_LOG = 1, IS_LEAVES = 2, IS_AIR = 4, IS_FLUID = 8 };
enum CrosshairKind { CROSSHAIR_NOTHING = 0, CROSSHAIR_BLOCK = 1, CROSSHAIR_ENTITY = 2 };
/** The face of a block a ray hit, numbered as the game does. 2 to 5 are the four sides, 6 is no hit. */
enum Face { FACE_DOWN = 0, FACE_UP = 1 };

const int KEY_COUNT = 9;
extern const char* const KEY_NAMES[KEY_COUNT];

/** A header, unpacked: the shape of the view and the game's tables. */
struct View {
    int width = 0;
    int height = 0;
    int record_bytes = 0;
    float fov_degrees = 0;
    float aspect = 0;
    float max_distance = 0;
    float reach = 0;
    std::vector<uint8_t> block_flags;
    std::vector<std::string> block_names;
    std::vector<std::string> entity_names;

    bool is(uint16_t block, int flag) const { return block < block_flags.size() && (block_flags[block] & flag) != 0; }
};

/** One record, unpacked. */
struct Tick {
    TickFixed fixed{};
    std::vector<Cell> cells;
};

/** Anything bytes can be read from in order: a file or the connection to the game. */
struct ByteSource {
    virtual ~ByteSource() = default;
    /** Fills the whole of into, or returns false if the bytes ran out or reading was stopped. */
    virtual bool read(void* into, size_t bytes) = 0;
};

enum class Message { HEADER, TICK, END, BAD };

/**
 * Reads the next message. A header fills view, a record fills tick. raw gets the message's bytes
 * exactly as they arrived, so a recording is just these written one after another. why says what
 * was wrong when the answer is BAD.
 */
Message read_message(ByteSource& source, View& view, Tick& tick, std::vector<uint8_t>& raw, std::string& why);

std::vector<uint8_t> pack_header(const View& view);
std::vector<uint8_t> pack_tick(const Tick& tick);
