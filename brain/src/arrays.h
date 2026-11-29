#pragma once
#include "settings.h"

/**
 * One brain's numbers as plain arrays, either in the computer's memory or on the GPU. The same
 * two functions below work on both.
 *
 * Connections are grouped by the neuron that receives them: neuron i's incoming connections are
 * numbers first[i] up to first[i + 1]. A neuron only ever writes its own numbers and those of its
 * incoming connections, so every neuron can take its step at the same time without clashing.
 */
struct Arrays {
    int neurons = 0;
    int connections = 0;
    int controls = 0;

    // ---- One per neuron ----
    float* voltage = nullptr;
    float* input = nullptr;         // recent pushes, fading
    float* fatigue = nullptr;       // added to the threshold, fading
    int* pause = nullptr;           // ms left before it can fire again
    float* closeness = nullptr;     // how near firing it was last ms, 0 to 1
    float* sign = nullptr;          // +1 for a pusher, -1 for a holder, fixed for life
    float* drive = nullptr;         // push per ms from its sense this tick, 0 for other neurons
    unsigned* fired_before = nullptr; // bit k is set if it fired k + 1 ms ago
    unsigned* fired_now = nullptr;    // the same, being written for the next ms
    int* spikes = nullptr;          // spikes so far this tick
    int* control_of = nullptr;      // which control this neuron works, or -1
    int* learns = nullptr;          // 1 if its incoming connections change (inner and control neurons)
    float* feedback = nullptr;      // neurons x controls: each inner neuron's fixed mix of the control signals

    // ---- One per connection ----
    int* first = nullptr;           // neurons + 1 entries
    int* sender = nullptr;
    float* strength = nullptr;      // the one number learning changes
    unsigned char* delay = nullptr; // ms from the sender's spike to its arrival, 1 to 32
    float* trace = nullptr;         // recent arrivals on this connection, fading
    float* tag = nullptr;           // how much it pushed lately while the receiver was near firing
};

/**
 * One millisecond of one neuron: take in the spikes arriving now, let the voltage leak and
 * charge, and fire if it reaches the threshold.
 */
BOTH inline void step_neuron(const Settings& s, const Arrays& a, int i, bool first_ms_of_tick) {
    float input = a.input[i];
    input -= input / s.input_fade_ms;
    float closeness = a.closeness[i];
    for (int c = a.first[i]; c < a.first[i + 1]; c++) {
        int from = a.sender[c];
        float trace = a.trace[c];
        trace -= trace / s.trace_fade_ms;
        // A spike sent delay ms ago arrives now.
        if ((a.fired_before[from] >> (a.delay[c] - 1)) & 1u) {
            input += a.sign[from] * a.strength[c];
            trace += 1.0f;
        }
        a.trace[c] = trace;
        // The tag follows how hard this connection has been pushing while the receiver was close
        // to firing. A holder's tag is negative: it was holding the receiver back.
        a.tag[c] += (a.sign[from] * closeness * trace - a.tag[c]) / s.tag_fade_ms;
    }
    a.input[i] = input;

    float fatigue = a.fatigue[i];
    fatigue -= fatigue / s.fatigue_fade_ms;
    float voltage = a.voltage[i];
    int pause = a.pause[i];
    bool fired = false;
    if (pause > 0) {
        pause--;
        voltage = s.reset;
        closeness = 0.0f;
    } else {
        voltage += (s.rest - voltage) / s.leak_ms + input / s.input_fade_ms + a.drive[i];
        float gap = voltage - (s.threshold + fatigue);
        if (gap < 0.0f) {
            gap = -gap;
        }
        closeness = 1.0f - gap / s.closeness_width;
        if (closeness < 0.0f) {
            closeness = 0.0f;
        }
        fired = voltage >= s.threshold + fatigue;
    }
    if (fired) {
        voltage = s.reset;
        fatigue += s.fatigue_per_spike;
        pause = s.pause_ms;
    }
    a.voltage[i] = voltage;
    a.fatigue[i] = fatigue;
    a.pause[i] = pause;
    a.closeness[i] = closeness;
    a.spikes[i] = (first_ms_of_tick ? 0 : a.spikes[i]) + (fired ? 1 : 0);
    a.fired_now[i] = (a.fired_before[i] << 1) | (fired ? 1u : 0u);
}

/**
 * The learning step for one neuron, once per game tick. error holds, for each control, what the
 * player did minus how active the brain's own control neuron was. A control neuron's signal is
 * its own control's error. An inner neuron has no control of its own, so its signal is its fixed
 * mix of all of them. Every incoming connection then moves by rate x signal x tag.
 */
BOTH inline void learn_neuron(const Settings& s, const Arrays& a, const float* error, int i) {
    if (!a.learns[i]) {
        return;
    }
    float signal = 0.0f;
    int control = a.control_of[i];
    if (control >= 0) {
        signal = error[control];
    } else {
        for (int k = 0; k < a.controls; k++) {
            signal += a.feedback[i * a.controls + k] * error[k];
        }
    }
    if (signal == 0.0f) {
        return;
    }
    for (int c = a.first[i]; c < a.first[i + 1]; c++) {
        float strength = a.strength[c] + s.learning_rate * signal * a.tag[c];
        if (strength < 0.0f) {
            strength = 0.0f;
        }
        if (strength > s.max_strength) {
            strength = s.max_strength;
        }
        a.strength[c] = strength;
    }
}
