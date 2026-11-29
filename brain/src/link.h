#pragma once
#include <cstdint>
#include <cstdio>
#include <functional>
#include <string>

#include "record.h"

/** The connection to the recorder inside the game, on this computer only. */
class Link : public ByteSource {
public:
    Link();
    ~Link() override;

    /** Connects and says hello. Returns false with the reason if the game isn't there. */
    bool open(int port, std::string& error);
    void close();
    bool is_open() const { return socket_ != INVALID; }

    /**
     * Waits until all the bytes have arrived. While it waits it calls keep_waiting several times
     * a second, and gives up if that returns false.
     */
    bool read(void* into, size_t bytes) override;
    bool write(const void* from, size_t bytes);

    std::function<bool()> keep_waiting;

private:
    static const uintptr_t INVALID = ~(uintptr_t)0;
    uintptr_t socket_ = INVALID;
};

/** A recording on disk, read front to back. */
class FileSource : public ByteSource {
public:
    explicit FileSource(const std::string& path);
    ~FileSource() override;
    bool is_open() const { return file_ != nullptr; }
    bool read(void* into, size_t bytes) override;

private:
    std::FILE* file_ = nullptr;
};
