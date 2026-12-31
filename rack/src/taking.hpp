// A key on Rhythm that completes a gesture begun on the pattern module beside it (D213 gestures 2 and
// 5; D218 item 4; D222): `+` or `copy` waits there, and until it is done Rhythm hands the number of a grid key
// pressed on it to that module in place of playing it. The module sends the command (pattern.hpp,
// PatternHand::key). No Rack is here, so rack/test/pattern.cpp holds it.
//
// SPDX-License-Identifier: MIT
#pragma once

#include <atomic>
#include <cstdint>

#include "handoff.hpp"
#include "pi_engine.h"

namespace pi {

enum TakingMode : uint8_t { TAKING_NOTHING, TAKING_ADD, TAKING_COPY };
struct Taking {
    uint8_t mode;
    // For Rhythm's keys, of a copy: the next free pattern, a used one that asks, the source; -1 for none.
    int free, again, of;
};
// The word on Rhythm's key k meanwhile, or null (D222, "What is lit").
inline const char* takingWord(const Taking& t, int k) {
    return !t.mode        ? nullptr
           : t.again == k ? "again"
           : t.free == k  ? "free"
           : t.of == k    ? "copy"
                          : nullptr;
}

class KeyTaker {
    std::atomic<uint32_t> what;  // the mode, and free, again and of, each + 1, in a byte each
    Queue<uint8_t, 32> keys;     // the audio thread writes, the drawing thread reads
    uint32_t down;               // audio thread: the keys whose press went to the module

   public:
    // Whether a key held on Rhythm gives its grid a meaning of its own.
    static const uint32_t OWN = 1u << PI_KEY_SOUND | 1u << PI_KEY_PATTERN | 1u << PI_KEY_BPM |
                                1u << PI_KEY_FUNCTION | 1u << PI_KEY_FX;
    static bool own(uint32_t held) { return held & OWN; }
    KeyTaker() : what(0), keys(), down(0) {}

    // Drawing thread. Stored only when it changes: the module says it every frame.
    void arm(const Taking& t) {
        uint32_t w = t.mode ? t.mode | uint32_t(t.free + 1) << 8 | uint32_t(t.again + 1) << 16 |
                                  uint32_t(t.of + 1) << 24
                            : 0u;
        if (w != what.load(std::memory_order_relaxed)) what.store(w, std::memory_order_relaxed);
    }
    Taking armed() const {
        uint32_t w = what.load(std::memory_order_relaxed);
        return Taking{uint8_t(w & 255), int(w >> 8 & 255) - 1, int(w >> 16 & 255) - 1,
                      int(w >> 24) - 1};
    }
    int next() {  // the next key taken, or -1
        uint8_t k;
        return keys.pop(k) ? int(k) : -1;
    }

    // Audio thread, when key k has just gone down or come up: true if that is the module's and the core
    // is not told. `held`: the keys down. One of the five that give the grid a meaning keeps it
    // Rhythm's. A press and its release always go the same way.
    bool takes(int k, bool on, uint32_t held) {
        if (k > 15) return false;
        uint32_t bit = 1u << k;
        if (!on) {
            bool ours = down & bit;
            down &= ~bit;
            return ours;
        }
        if (!what.load(std::memory_order_relaxed) || own(held)) return false;
        keys.push(uint8_t(k));
        down |= bit;
        return true;
    }
};

// A pattern module on each side of Rhythm (D220 item 6): its keys go to one of them, where something
// began to wait last. Drawing thread. Side 0 is Rhythm's left, 1 its right.
class KeySides {
    Taking asked[2];
    int who;

   public:
    KeySides() : asked{}, who(-1) {}
    // What side `side` waits for, said every frame. False: the other side has the keys now, let go.
    bool ask(int side, const Taking& t, KeyTaker& keys) {
        bool began = t.mode && !asked[side].mode;
        asked[side] = t;
        if (began) {
            while (keys.next() >= 0) {
            }  // a key pressed for the other side is not this one's
            who = side;
        } else if (!t.mode && who == side)
            who = -1;
        bool ok = !t.mode || who == side;
        if (!ok) asked[side] = Taking{};
        keys.arm(who >= 0 ? asked[who] : Taking{});
        return ok;
    }
    bool mine(int side) const { return who < 0 || who == side; }
};

}  // namespace pi
