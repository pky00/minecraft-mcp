// The brain on the graphics card. Every neuron takes its 1 ms step at the same time, one GPU
// thread per neuron, running the same step_neuron the CPU does.

#include <cuda_runtime.h>

#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

#include "brain.h"

namespace {

const int THREADS_PER_BLOCK = 256;

void check(cudaError_t result, const char* doing) {
    if (result != cudaSuccess) {
        throw std::runtime_error(std::string("GPU: ") + doing + " failed: " + cudaGetErrorString(result));
    }
}

__global__ void step_kernel(Settings settings, Arrays arrays, int first_ms_of_tick) {
    int neuron = blockIdx.x * blockDim.x + threadIdx.x;
    if (neuron < arrays.neurons) {
        step_neuron(settings, arrays, neuron, first_ms_of_tick != 0);
    }
}

__global__ void learn_kernel(Settings settings, Arrays arrays, const float* error) {
    int neuron = blockIdx.x * blockDim.x + threadIdx.x;
    if (neuron < arrays.neurons) {
        learn_neuron(settings, arrays, error, neuron);
    }
}

/** The smallest possible job, to find out whether this driver will run what the toolkit compiled. */
__global__ void probe_kernel(int* out) {
    *out = 42;
}

template <class T> void allocate(T*& on_gpu, size_t count) {
    // Never zero bytes, so an empty array still has somewhere to point.
    check(cudaMalloc((void**)&on_gpu, (count > 0 ? count : 1) * sizeof(T)), "reserving memory");
}

template <class T> void release(T*& on_gpu) {
    if (on_gpu != nullptr) {
        cudaFree(on_gpu);
        on_gpu = nullptr;
    }
}

template <class T> void push(T* on_gpu, const std::vector<T>& here) {
    if (!here.empty()) {
        check(cudaMemcpy(on_gpu, here.data(), here.size() * sizeof(T), cudaMemcpyHostToDevice), "copying to the GPU");
    }
}

template <class T> void pull(std::vector<T>& here, const T* on_gpu) {
    if (!here.empty()) {
        check(cudaMemcpy(here.data(), on_gpu, here.size() * sizeof(T), cudaMemcpyDeviceToHost), "copying from the GPU");
    }
}

struct GpuBackend : Backend {
    std::string card;
    Arrays gpu;
    float* error_on_gpu = nullptr;
    int sized_for_neurons = -1;
    int sized_for_connections = -1;
    int sized_for_controls = -1;

    ~GpuBackend() override { release_all(); }

    std::string name() const override { return "GPU (" + card + ")"; }

    void release_all() {
        release(gpu.voltage);
        release(gpu.input);
        release(gpu.fatigue);
        release(gpu.pause);
        release(gpu.closeness);
        release(gpu.sign);
        release(gpu.drive);
        release(gpu.fired_before);
        release(gpu.fired_now);
        release(gpu.spikes);
        release(gpu.control_of);
        release(gpu.learns);
        release(gpu.feedback);
        release(gpu.first);
        release(gpu.sender);
        release(gpu.strength);
        release(gpu.delay);
        release(gpu.trace);
        release(gpu.tag);
        release(error_on_gpu);
    }

    void upload(Brain& brain) override {
        int neurons = brain.neurons();
        int connections = brain.connections();
        int controls = (int)brain.controls.size();
        if (neurons != sized_for_neurons || connections != sized_for_connections || controls != sized_for_controls) {
            release_all();
            allocate(gpu.voltage, neurons);
            allocate(gpu.input, neurons);
            allocate(gpu.fatigue, neurons);
            allocate(gpu.pause, neurons);
            allocate(gpu.closeness, neurons);
            allocate(gpu.sign, neurons);
            allocate(gpu.drive, neurons);
            allocate(gpu.fired_before, neurons);
            allocate(gpu.fired_now, neurons);
            allocate(gpu.spikes, neurons);
            allocate(gpu.control_of, neurons);
            allocate(gpu.learns, neurons);
            allocate(gpu.feedback, (size_t)neurons * controls);
            allocate(gpu.first, (size_t)neurons + 1);
            allocate(gpu.sender, connections);
            allocate(gpu.strength, connections);
            allocate(gpu.delay, connections);
            allocate(gpu.trace, connections);
            allocate(gpu.tag, connections);
            allocate(error_on_gpu, controls);
            sized_for_neurons = neurons;
            sized_for_connections = connections;
            sized_for_controls = controls;
        }
        gpu.neurons = neurons;
        gpu.connections = connections;
        gpu.controls = controls;
        push(gpu.voltage, brain.voltage);
        push(gpu.input, brain.input);
        push(gpu.fatigue, brain.fatigue);
        push(gpu.pause, brain.pause);
        push(gpu.closeness, brain.closeness);
        push(gpu.sign, brain.sign);
        push(gpu.drive, brain.drive);
        push(gpu.fired_before, brain.fired_before);
        push(gpu.fired_now, brain.fired_now);
        push(gpu.spikes, brain.spikes);
        push(gpu.control_of, brain.control_of);
        push(gpu.learns, brain.learns);
        push(gpu.feedback, brain.feedback);
        push(gpu.first, brain.first);
        push(gpu.sender, brain.sender);
        push(gpu.strength, brain.strength);
        push(gpu.delay, brain.delay);
        push(gpu.trace, brain.trace);
        push(gpu.tag, brain.tag);
    }

    void download(Brain& brain) override {
        pull(brain.voltage, gpu.voltage);
        pull(brain.input, gpu.input);
        pull(brain.fatigue, gpu.fatigue);
        pull(brain.pause, gpu.pause);
        pull(brain.closeness, gpu.closeness);
        pull(brain.fired_before, gpu.fired_before);
        pull(brain.spikes, gpu.spikes);
        pull(brain.strength, gpu.strength);
        pull(brain.trace, gpu.trace);
        pull(brain.tag, gpu.tag);
    }

    void run_tick(Brain& brain, std::vector<std::vector<int>>* raster) override {
        int neurons = brain.neurons();
        int blocks = (neurons + THREADS_PER_BLOCK - 1) / THREADS_PER_BLOCK;
        if (raster) {
            raster->assign(neurons, {});
        }
        push(gpu.drive, brain.drive);
        std::vector<unsigned> fired(raster ? neurons : 0);
        for (int ms = 0; ms < brain.settings.tick_ms; ms++) {
            step_kernel<<<blocks, THREADS_PER_BLOCK>>>(brain.settings, gpu, ms == 0 ? 1 : 0);
            check(cudaGetLastError(), "starting a step");
            // Everyone read last millisecond's spikes and wrote this one's. Now this one's become the past.
            std::swap(gpu.fired_before, gpu.fired_now);
            if (raster) {
                pull(fired, gpu.fired_before);
                for (int i = 0; i < neurons; i++) {
                    if (fired[i] & 1u) {
                        (*raster)[i].push_back(ms + 1);
                    }
                }
            }
        }
        // Copying waits for the steps above to finish, and reports any error they hit.
        pull(brain.spikes, gpu.spikes);
    }

    void learn(Brain& brain, const std::vector<float>& error) override {
        int blocks = (brain.neurons() + THREADS_PER_BLOCK - 1) / THREADS_PER_BLOCK;
        push(error_on_gpu, error);
        learn_kernel<<<blocks, THREADS_PER_BLOCK>>>(brain.settings, gpu, error_on_gpu);
        check(cudaGetLastError(), "starting the learning step");
    }
};

/** Empty if the GPU ran a job, otherwise why it couldn't. */
std::string probe() {
    int cards = 0;
    cudaError_t result = cudaGetDeviceCount(&cards);
    if (result != cudaSuccess) {
        return cudaGetErrorString(result);
    }
    if (cards == 0) {
        return "no NVIDIA graphics card was found";
    }
    int* out = nullptr;
    result = cudaMalloc((void**)&out, sizeof(int));
    if (result != cudaSuccess) {
        return cudaGetErrorString(result);
    }
    probe_kernel<<<1, 1>>>(out);
    result = cudaGetLastError();
    int answer = 0;
    if (result == cudaSuccess) {
        result = cudaMemcpy(&answer, out, sizeof(int), cudaMemcpyDeviceToHost);
    }
    cudaFree(out);
    if (result == cudaErrorUnsupportedPtxVersion) {
        return "the graphics driver is older than the CUDA toolkit this program was built with. "
               "Update the NVIDIA driver, then run it again";
    }
    if (result != cudaSuccess) {
        return cudaGetErrorString(result);
    }
    return answer == 42 ? "" : "a test job on the GPU gave the wrong answer";
}

}  // namespace

Backend* make_gpu_backend(std::string& why_not) {
    why_not = probe();
    if (!why_not.empty()) {
        return nullptr;
    }
    GpuBackend* backend = new GpuBackend();
    cudaDeviceProp card;
    backend->card = cudaGetDeviceProperties(&card, 0) == cudaSuccess ? card.name : "unknown card";
    return backend;
}
