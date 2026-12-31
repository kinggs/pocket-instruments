// How a host moves things between its audio thread and its other thread (ENGINE.md §8).
// The core is called from one thread only; everything that crosses goes through one of these.
// harness/race.cpp runs both under ThreadSanitizer (P6), and the Rack module uses the same
// file, so what the sanitizer checked is what ships.
//
// Each has exactly one writing thread and one reading thread, but Shared, which has many readers.
// The audio thread's side never allocates, locks or waits. C++11, standard library only.
//
// SPDX-License-Identifier: MIT
#pragma once

#include <atomic>
#include <cstddef>
#include <cstdint>
#include <mutex>

namespace pi {

// The newest value wins: a snapshot going out, or one coming in to be loaded.
// Three buffers, not two. With two and an index, a reader that is still copying can have its
// buffer written again by the second publish after the one it saw (P6 found this; D43).
// Here each side owns one buffer outright and they swap through the third.
template <class T>
class Latest {
    static const uint8_t FRESH = 4;
    T buf[3];
    std::atomic<uint8_t> mid;
    uint8_t back, front;  // the writer's and the reader's own; never shared
    bool any;

   public:
    Latest() : buf(), mid(1), back(0), front(2), any(false) {}

    // Writer: fill this, then publish().
    T& write() { return buf[back]; }
    void publish() { back = mid.exchange(uint8_t(back | FRESH), std::memory_order_acq_rel) & 3; }

    // Reader: the newest published value if there is one since the last take(), else null.
    const T* take() {
        if (!(mid.load(std::memory_order_acquire) & FRESH)) return nullptr;
        front = mid.exchange(front, std::memory_order_acq_rel) & 3;
        any = true;
        return &buf[front];
    }
    // Reader: the newest published value, taken now or earlier; null if there never was one.
    const T* latest() {
        take();
        return any ? &buf[front] : nullptr;
    }
};

// The same, for more than one reader (D187 item 3): Rhythm's snapshots, read by the thread that saves
// and by the drawing thread. The readers take turns at a lock, held for one look and one copy; the
// writer never takes it, so the audio thread publishes as it does to a Latest and never waits.
template <class T>
class Shared {
    std::mutex turn;

   protected:  // harness/race.cpp plants a reader that does not take the lock
    Latest<T> newest;

   public:
    // Writer.
    T& write() { return newest.write(); }
    void publish() { newest.publish(); }

    // Readers, on any thread but the writer's: `look` is given the newest value published, whether
    // or not another reader has had it. False, and not called, if there never was one.
    template <class Look>
    bool read(Look look) {
        std::lock_guard<std::mutex> mine(turn);
        const T* v = newest.latest();
        if (!v) return false;
        look(*v);
        return true;
    }
};

// Every value arrives, in order: edits on their way to the audio thread.
// A ring of N (a power of two). push() says no when it is full; the caller decides.
template <class T, size_t N>
class Queue {
    T ring[N];
    std::atomic<uint32_t> head, tail;  // head: next to read; tail: next to write

   public:
    Queue() : ring(), head(0), tail(0) {}

    bool push(const T& v) {  // writer
        uint32_t t = tail.load(std::memory_order_relaxed);
        if (t - head.load(std::memory_order_acquire) == N) return false;
        ring[t & (N - 1)] = v;
        tail.store(t + 1, std::memory_order_release);
        return true;
    }
    // Several, which the reader sees together: all, or none and false.
    bool push(const T* v, size_t n) {
        uint32_t t = tail.load(std::memory_order_relaxed);
        if (room() < n) return false;
        for (size_t i = 0; i < n; i++) ring[(t + i) & (N - 1)] = v[i];
        tail.store(uint32_t(t + n), std::memory_order_release);
        return true;
    }
    // Writer: how many a push now would take at least; the reader can only make it more.
    size_t room() const {
        return N - (tail.load(std::memory_order_relaxed) - head.load(std::memory_order_acquire));
    }
    bool pop(T& v) {  // reader
        uint32_t h = head.load(std::memory_order_relaxed);
        if (h == tail.load(std::memory_order_acquire)) return false;
        v = ring[h & (N - 1)];
        head.store(h + 1, std::memory_order_release);
        return true;
    }
};

}  // namespace pi
