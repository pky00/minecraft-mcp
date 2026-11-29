#pragma once

// Code marked BOTH runs unchanged on the CPU and on the GPU.
#ifdef __CUDACC__
#define BOTH __host__ __device__
#else
#define BOTH
#endif

/**
 * The numbers every neuron and connection share, stored once. Voltages are in millivolts and
 * times in milliseconds. One game tick is 50 ms, and the brain takes one step per millisecond.
 */
struct Settings {
    // ---- The neuron ----
    float rest = -70.0f;              // where the voltage settles with no input
    float threshold = -55.0f;         // it fires on reaching this, plus its fatigue
    float reset = -75.0f;             // where a spike leaves the voltage
    float leak_ms = 20.0f;            // how fast the voltage drifts back to rest
    float input_fade_ms = 5.0f;       // how long a push keeps pushing
    float fatigue_per_spike = 2.0f;   // each spike raises the neuron's own threshold by this
    float fatigue_fade_ms = 200.0f;
    int pause_ms = 2;                 // after a spike it can't fire for this long
    float sense_drive = 6.0f;         // push per ms on a sense neuron whose sense reads 1.0
    int tick_ms = 50;

    // ---- The connection ----
    float trace_fade_ms = 20.0f;      // how long a connection remembers a spike that arrived on it
    float tag_fade_ms = 100.0f;       // how long the tag, the note learning reads, lasts
    float closeness_width = 30.0f;    // how far from firing the receiver can be and still tag a push
    float max_strength = 100.0f;

    // ---- Learning, once per game tick ----
    float learning_rate = 0.5f;
    int fully_on_spikes = 3;          // this many spikes in a tick counts as a control fully on
    int held_at_spikes = 2;           // a key counts as held from this many spikes in a tick

    // ---- Rewiring, every few seconds (CPU only) ----
    int rewire_every_ticks = 60;
    int max_incoming = 12;            // most connections one neuron may receive
    float sprout_strength = 1.0f;     // new connections start weak, on trial
    float sprout_chance = 0.5f;
    int trial_ticks = 600;            // a new connection has this long to prove itself
    float prune_below = 1.5f;         // after its trial, a connection weaker than this is removed
    float rate_window_ticks = 2400.0f; // each neuron's average rate is taken over about two minutes
    float quiet_rate = 0.05f;         // spikes a tick: an inner neuron below this gets its inputs turned up
    float busy_rate = 3.0f;           // and one above this gets them turned down
    float balance_step = 0.05f;
    float needs_input_above = 0.05f;  // a control this far off, on average, goes looking for new senders
    float credit_window_ticks = 600.0f; // how long a control remembers which neurons could have helped it
    float credit_worth = 0.01f;       // a neuron with at least this much credit is worth a connection

    // ---- Growing, when learning has stalled (CPU only) ----
    int growth_patience_ticks = 6000; // this long without the match improving, and it adds neurons
    int growth_step = 2;
    int max_inner_neurons = 64;
    float good_enough_match = 0.9f;   // matching the player this well, it has no need to grow

    // ---- Turning ----
    // This must stay the last field. A brain file saved before it existed is told apart by the
    // size of its settings, and is given 2, which is how its spikes were turned into degrees.
    float turn_power = 2.0f;          // a turn control's share of fully on, to this power, is its share of the
                                      // fastest turn: with 2, one spike of three turns a ninth as far as three
};
