#include "link.h"

#include <winsock2.h>
#include <ws2tcpip.h>

#include <cstring>

#pragma comment(lib, "ws2_32.lib")

namespace {

/** How often a waiting read checks whether it should give up. */
const DWORD WAIT_MS = 200;

std::string last_error(const char* doing) {
    return std::string(doing) + " failed (Windows socket error " + std::to_string(WSAGetLastError()) + ")";
}

}  // namespace

Link::Link() {
    WSADATA data;
    WSAStartup(MAKEWORD(2, 2), &data);
}

Link::~Link() {
    close();
    WSACleanup();
}

bool Link::open(int port, std::string& error) {
    close();
    SOCKET s = ::socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    if (s == INVALID_SOCKET) {
        error = last_error("opening a socket");
        return false;
    }
    sockaddr_in address{};
    address.sin_family = AF_INET;
    address.sin_port = htons((u_short)port);
    address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    if (::connect(s, (const sockaddr*)&address, sizeof(address)) != 0) {
        error = "nothing is listening on port " + std::to_string(port);
        ::closesocket(s);
        return false;
    }
    int no_delay = 1;
    ::setsockopt(s, IPPROTO_TCP, TCP_NODELAY, (const char*)&no_delay, sizeof(no_delay));
    DWORD wait = WAIT_MS;
    ::setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (const char*)&wait, sizeof(wait));
    socket_ = (uintptr_t)s;
    if (!write(HELLO, std::strlen(HELLO))) {
        error = last_error("saying hello");
        close();
        return false;
    }
    return true;
}

void Link::close() {
    if (socket_ != INVALID) {
        ::closesocket((SOCKET)socket_);
        socket_ = INVALID;
    }
}

bool Link::read(void* into, size_t bytes) {
    char* at = (char*)into;
    while (bytes > 0) {
        if (socket_ == INVALID) {
            return false;
        }
        int got = ::recv((SOCKET)socket_, at, (int)bytes, 0);
        if (got > 0) {
            at += got;
            bytes -= (size_t)got;
        } else if (got < 0 && WSAGetLastError() == WSAETIMEDOUT) {
            // Nothing yet. The bytes read so far are kept, so a slow record isn't lost.
            if (keep_waiting && !keep_waiting()) {
                return false;
            }
        } else {
            return false;  // the game closed the connection, or it broke
        }
    }
    return true;
}

bool Link::write(const void* from, size_t bytes) {
    const char* at = (const char*)from;
    while (bytes > 0) {
        if (socket_ == INVALID) {
            return false;
        }
        int sent = ::send((SOCKET)socket_, at, (int)bytes, 0);
        if (sent <= 0) {
            return false;
        }
        at += sent;
        bytes -= (size_t)sent;
    }
    return true;
}

FileSource::FileSource(const std::string& path) {
    file_ = std::fopen(path.c_str(), "rb");
}

FileSource::~FileSource() {
    if (file_ != nullptr) {
        std::fclose(file_);
    }
}

bool FileSource::read(void* into, size_t bytes) {
    return file_ != nullptr && std::fread(into, 1, bytes, file_) == bytes;
}
