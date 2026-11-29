#include "inspect.h"

#include <algorithm>
#include <cmath>
#include <cstdio>
#include <map>
#include <vector>

#include "link.h"
#include "record.h"
#include "senses.h"

namespace {

const int BLOCKS_TO_LIST = 8;
const int TICKS_PER_SECOND = 20;

/** One character for one ray: what kind of thing it hit. */
char symbol(const View& view, const Cell& cell) {
    if (cell.entity != 0) {
        return 'E';
    }
    if (cell.distance == NOTHING) {
        return ' ';
    }
    if (view.is(cell.block, IS_LOG)) {
        return '#';
    }
    if (view.is(cell.block, IS_LEAVES)) {
        return '%';
    }
    if (view.is(cell.block, IS_FLUID)) {
        return '~';
    }
    // Other blocks by distance, so the shape of the ground shows: near ones are darker.
    float distance = cell.distance / DISTANCE_STEPS_PER_BLOCK;
    return distance < 4 ? 'O' : distance < 12 ? 'o' : distance < 28 ? ':' : '.';
}

void print_picture(const View& view, const Tick& tick, long long number) {
    std::printf("\nThe view at tick %lld (# log, %% leaves, ~ water or lava, E entity, O o : . other blocks from near to far):\n",
                number);
    for (int row = 0; row < view.height; row++) {
        std::string line(view.width, ' ');
        for (int column = 0; column < view.width; column++) {
            line[column] = symbol(view, tick.cells[(size_t)row * view.width + column]);
        }
        // The crosshair sits between the two middle rows and the two middle columns.
        std::printf("  |%s|%s\n", line.c_str(), row == view.height / 2 - 1 || row == view.height / 2 ? " <" : "");
    }
    const TickFixed& f = tick.fixed;
    std::string target = "nothing";
    if (f.crosshair_kind == CROSSHAIR_BLOCK && f.crosshair_number < view.block_names.size()) {
        target = view.block_names[f.crosshair_number];
    } else if (f.crosshair_kind == CROSSHAIR_ENTITY && f.crosshair_number < view.entity_names.size()) {
        target = view.entity_names[f.crosshair_number];
    }
    std::printf("  at %.1f %.1f %.1f, facing yaw %.1f pitch %.1f, health %.0f, food %.0f\n", f.x, f.y, f.z, f.yaw, f.pitch,
                f.health, f.food);
    std::printf("  crosshair on: %s", target.c_str());
    if (f.crosshair_kind != CROSSHAIR_NOTHING) {
        std::printf(", %.2f blocks away", f.crosshair_distance);
    }
    std::printf("\n  senses:");
    std::vector<std::string> names = starting_senses();
    std::vector<float> readings = read_senses(view, tick, names);
    bool any = false;
    for (size_t i = 0; i < names.size(); i++) {
        if (readings[i] > 0) {
            std::printf(" %s %.2f,", names[i].c_str(), readings[i]);
            any = true;
        }
    }
    std::printf("%s\n", any ? "" : " all quiet");
}

}  // namespace

int inspect_recording(const std::string& path, long long picture_at) {
    FileSource file(path);
    if (!file.is_open()) {
        std::printf("Can't open %s.\n", path.c_str());
        return 1;
    }
    View view;
    Tick tick;
    Tick pictured;
    View pictured_view;
    long long pictured_number = -1;
    std::vector<uint8_t> raw;
    std::string why;
    long long ticks = 0;
    long long headers = 0;
    long long bytes = 0;
    long long by_source[4] = {0, 0, 0, 0};
    long long key_ticks[KEY_COUNT] = {};
    long long screen_ticks = 0;
    double turned = 0;
    std::map<uint16_t, long long> seen;
    long long cells = 0;
    long long entity_cells = 0;
    bool whole = true;

    while (true) {
        Message message = read_message(file, view, tick, raw, why);
        if (message == Message::END) {
            break;
        }
        if (message == Message::BAD) {
            std::printf("The file stops making sense after %lld ticks: %s.\n", ticks, why.c_str());
            whole = false;
            break;
        }
        bytes += (long long)raw.size();
        if (message == Message::HEADER) {
            headers++;
            int logs = (int)std::count_if(view.block_flags.begin(), view.block_flags.end(), [](uint8_t f) { return f & IS_LOG; });
            int leaves = (int)std::count_if(view.block_flags.begin(), view.block_flags.end(), [](uint8_t f) { return f & IS_LEAVES; });
            std::printf("A world starts: view %d by %d rays, %.0f degrees tall, reaching %.0f blocks; the player reaches %.1f.\n",
                        view.width, view.height, view.fov_degrees, view.max_distance, view.reach);
            std::printf("  %zu kinds of block (%d logs, %d leaves), %zu kinds of entity.\n", view.block_names.size(), logs,
                        leaves, view.entity_names.size());
            continue;
        }
        by_source[std::min<int>(tick.fixed.source, 3)]++;
        for (int bit = 0; bit < KEY_COUNT; bit++) {
            key_ticks[bit] += tick.fixed.keys >> bit & 1;
        }
        screen_ticks += (tick.fixed.flags & SCREEN_OPEN) ? 1 : 0;
        turned += std::fabs(tick.fixed.turn_yaw) + std::fabs(tick.fixed.turn_pitch);
        for (const Cell& cell : tick.cells) {
            cells++;
            entity_cells += cell.entity != 0 ? 1 : 0;
            if (cell.distance != NOTHING) {
                seen[cell.block]++;
            }
        }
        if (picture_at < 0 || ticks == picture_at) {
            pictured = tick;
            pictured_view = view;
            pictured_number = ticks;
        }
        ticks++;
    }

    if (ticks == 0) {
        std::printf("No ticks in %s.\n", path.c_str());
        return 1;
    }
    double share = 100.0 / ticks;
    std::printf("%lld ticks, %.1f seconds of play, %.1f MB, in %lld world session%s.\n", ticks,
                ticks / (double)TICKS_PER_SECOND, bytes / 1048576.0, headers, headers == 1 ? "" : "s");
    std::printf("Who had the controls: you %.0f%%, another program %.0f%%, the brain %.0f%%, nobody %.0f%%. A screen was open %.0f%% of the time.\n",
                by_source[YOU] * share, by_source[ANOTHER_PROGRAM] * share, by_source[THE_BRAIN] * share,
                by_source[NOBODY] * share, screen_ticks * share);
    std::printf("Keys held, as a share of the time:");
    for (int bit = 0; bit < KEY_COUNT; bit++) {
        if (key_ticks[bit] > 0) {
            std::printf(" %s %.0f%%,", KEY_NAMES[bit], key_ticks[bit] * share);
        }
    }
    std::printf(" and the view turned %.1f degrees a tick on average.\n", turned / ticks);

    std::vector<std::pair<long long, uint16_t>> most;
    for (const auto& entry : seen) {
        most.push_back({entry.second, entry.first});
    }
    std::sort(most.rbegin(), most.rend());
    std::printf("Seen most:");
    for (size_t i = 0; i < most.size() && i < (size_t)BLOCKS_TO_LIST; i++) {
        uint16_t block = most[i].second;
        std::printf(" %s %.0f%%,", block < view.block_names.size() ? view.block_names[block].c_str() : "?",
                    100.0 * most[i].first / cells);
    }
    std::printf(" and an entity was in front in %.1f%% of rays.\n", 100.0 * entity_cells / cells);

    if (pictured_number >= 0) {
        print_picture(pictured_view, pictured, pictured_number);
    } else {
        std::printf("There is no tick %lld to picture.\n", picture_at);
    }
    return whole ? 0 : 1;
}
