#pragma once
#include <string>

/**
 * Prints what a recording holds: the view's shape, how long it is, who had the controls, which
 * keys were used, which blocks were seen most, and a picture of the ray view at one tick with
 * what the brain's senses read there. picture_at counts ticks from 0; -1 means the last one.
 * Returns 0 if the whole file could be read.
 */
int inspect_recording(const std::string& path, long long picture_at);
