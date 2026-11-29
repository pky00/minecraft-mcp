#include "record.h"

#include <cstring>

const char* const KEY_NAMES[KEY_COUNT] = {"Forward", "Back", "Left", "Right", "Jump", "Sneak", "Sprint", "Attack", "Use"};

namespace {

/** No real header comes near this. It stops a damaged length from asking for gigabytes. */
const uint32_t MAX_HEADER_BYTES = 16u << 20;
/** Far more rays across or down than any view will have. */
const int MAX_GRID_SIDE = 1024;

/** Reads count names, each one length byte then the name. Returns false if they run past the end. */
bool read_names(const std::vector<uint8_t>& raw, size_t& at, int count, std::vector<std::string>& names) {
    names.clear();
    for (int i = 0; i < count; i++) {
        if (at >= raw.size()) {
            return false;
        }
        size_t length = raw[at++];
        if (at + length > raw.size()) {
            return false;
        }
        names.emplace_back((const char*)&raw[at], length);
        at += length;
    }
    return true;
}

void write_names(std::vector<uint8_t>& raw, const std::vector<std::string>& names) {
    for (const std::string& name : names) {
        size_t length = name.size() < 255 ? name.size() : 255;
        raw.push_back((uint8_t)length);
        raw.insert(raw.end(), name.begin(), name.begin() + length);
    }
}

}  // namespace

Message read_message(ByteSource& source, View& view, Tick& tick, std::vector<uint8_t>& raw, std::string& why) {
    uint32_t magic = 0;
    if (!source.read(&magic, sizeof(magic))) {
        return Message::END;
    }
    if (magic == TICK_MAGIC) {
        if (view.record_bytes < (int)sizeof(TickFixed)) {
            why = "a record arrived before any header";
            return Message::BAD;
        }
        raw.resize(view.record_bytes);
        std::memcpy(raw.data(), &magic, sizeof(magic));
        if (!source.read(raw.data() + sizeof(magic), raw.size() - sizeof(magic))) {
            return Message::END;
        }
        std::memcpy(&tick.fixed, raw.data(), sizeof(TickFixed));
        tick.cells.resize((size_t)view.width * view.height);
        std::memcpy(tick.cells.data(), raw.data() + sizeof(TickFixed), tick.cells.size() * sizeof(Cell));
        return Message::TICK;
    }
    if (std::memcmp(&magic, HEADER_MAGIC, sizeof(magic)) != 0) {
        why = "the stream is out of step: this is neither a header nor a record";
        return Message::BAD;
    }
    HeaderFixed fixed{};
    std::memcpy(&fixed, &magic, sizeof(magic));
    if (!source.read((char*)&fixed + sizeof(magic), sizeof(fixed) - sizeof(magic))) {
        return Message::END;
    }
    if (std::memcmp(fixed.magic, HEADER_MAGIC, sizeof(fixed.magic)) != 0
            || fixed.header_bytes < sizeof(fixed) + fixed.block_count || fixed.header_bytes > MAX_HEADER_BYTES) {
        why = "the header doesn't add up";
        return Message::BAD;
    }
    raw.resize(fixed.header_bytes);
    std::memcpy(raw.data(), &fixed, sizeof(fixed));
    if (!source.read(raw.data() + sizeof(fixed), raw.size() - sizeof(fixed))) {
        return Message::END;
    }
    View read;
    read.width = fixed.grid_width;
    read.height = fixed.grid_height;
    read.record_bytes = (int)fixed.record_bytes;
    read.fov_degrees = fixed.fov_degrees;
    read.aspect = fixed.aspect;
    read.max_distance = fixed.max_distance;
    read.reach = fixed.reach;
    size_t at = sizeof(fixed);
    read.block_flags.assign(raw.begin() + at, raw.begin() + at + fixed.block_count);
    at += fixed.block_count;
    if (!read_names(raw, at, fixed.block_count, read.block_names)
            || !read_names(raw, at, fixed.entity_count, read.entity_names)) {
        why = "the header's name tables are cut short";
        return Message::BAD;
    }
    // Worked out in 64 bits and with the grid capped, so a damaged header can't wrap the sum
    // round to a small number and have the cells read from past the end of a record.
    uint64_t expected_bytes = sizeof(TickFixed) + (uint64_t)read.width * read.height * sizeof(Cell);
    if (read.width <= 0 || read.height <= 0 || read.width > MAX_GRID_SIDE || read.height > MAX_GRID_SIDE
            || fixed.record_bytes != expected_bytes) {
        why = "the header describes records this program doesn't know how to read";
        return Message::BAD;
    }
    view = std::move(read);
    return Message::HEADER;
}

std::vector<uint8_t> pack_header(const View& view) {
    HeaderFixed fixed{};
    std::memcpy(fixed.magic, HEADER_MAGIC, sizeof(fixed.magic));
    fixed.record_bytes = (uint32_t)(sizeof(TickFixed) + (size_t)view.width * view.height * sizeof(Cell));
    fixed.grid_width = (uint16_t)view.width;
    fixed.grid_height = (uint16_t)view.height;
    fixed.fov_degrees = view.fov_degrees;
    fixed.aspect = view.aspect;
    fixed.max_distance = view.max_distance;
    fixed.reach = view.reach;
    fixed.block_count = (uint16_t)view.block_flags.size();
    fixed.entity_count = (uint16_t)view.entity_names.size();
    std::vector<uint8_t> raw(sizeof(fixed));
    raw.insert(raw.end(), view.block_flags.begin(), view.block_flags.end());
    write_names(raw, view.block_names);
    write_names(raw, view.entity_names);
    fixed.header_bytes = (uint32_t)raw.size();
    std::memcpy(raw.data(), &fixed, sizeof(fixed));
    return raw;
}

std::vector<uint8_t> pack_tick(const Tick& tick) {
    std::vector<uint8_t> raw(sizeof(TickFixed) + tick.cells.size() * sizeof(Cell));
    std::memcpy(raw.data(), &tick.fixed, sizeof(TickFixed));
    std::memcpy(raw.data() + sizeof(TickFixed), tick.cells.data(), tick.cells.size() * sizeof(Cell));
    return raw;
}
