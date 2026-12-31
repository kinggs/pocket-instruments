// The three jacks of the pattern module that drive the chain (D221; issue 362): NEXT BAR, NEXT NOW and
// RESET. What is a trigger is worked out in that module, on the audio thread; what the triggers come to in
// Rhythm, a frame later, from the engine's own view. Between them goes a DriveMessage, by Rack's
// expander messages. No Rack is here, so rack/test/pattern.cpp holds it.
//
// SPDX-License-Identifier: MIT
#pragma once

#include <cstdint>

#include "pi_engine.h"

namespace pi {

struct DriveMessage {
    uint8_t bar, now, reset;  // how many triggers, this frame
    bool any() const { return bar | now | reset; }
};

// The jacks as Rhythm's CLOCK reads: a rise at 2 V, low again at 0.1 V (docs/RACK-RULES.md), one already
// high when the patch opens no trigger. After a RESET the other two are not read for a millisecond.
class DriveIn {
    bool high[3];
    uint32_t since;

    bool rise(int i, float volts) {
        if (high[i]) {
            high[i] = volts > 0.1f;
            return false;
        }
        return high[i] = volts >= 2.f;
    }

   public:
    DriveIn() : high{true, true, true}, since(0xffffffffu) {}
    DriveMessage frame(float bar, float now, float reset, uint32_t msFrames) {
        bool b = rise(0, bar), n = rise(1, now), r = rise(2, reset);
        if (r)
            since = 0;
        else if (since < msFrames)
            since++;
        if (since < msFrames) b = n = false;
        return DriveMessage{b, n, r};
    }
};

// What they ask of the engine: at most two commands, and how many. `v` is the engine's view now.
//
// LOOP of the range asked for already lets it go (D214), so it is never sent for the place that loops.
// A RESET lands what is asked for on its first step (ENGINE.md section 21), which is what "at once" is.
inline uint32_t driveChain(const uint8_t* v, const DriveMessage& m, pi_cmd* out) {
    if (!m.any()) return 0;
    uint32_t n = 0, next = v[PI_VIEW_NEXT_LEN], len = next ? next : v[PI_VIEW_CHAIN_LEN];
    uint32_t first = v[PI_VIEW_ASK], many = v[PI_VIEW_ASK_LEN], on = uint32_t(m.bar) + m.now;
    if (m.now || m.reset) out[n++] = pi_cmd{0, PI_CMD_RESET, 0, 0, 0, 0};
    if (len < 2 || (!on && !many)) return n;  // a RESET with nothing looped loops nothing
    uint32_t from;
    if (m.reset)
        from = 0;
    else if (many)
        from = first + many - 1;
    else if (!(v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_STEP))
        from = v[PI_VIEW_THEN];  // where play begins
    else if (next)
        from = v[PI_VIEW_THEN] + len - 1;  // so that one on is the place that plays next
    else
        from = v[PI_VIEW_POS];
    uint8_t place = uint8_t((from + on) % len);
    if (many != 1 || first != place) out[n++] = pi_cmd{0, PI_CMD_LOOP, place, place, 0, 1};
    return n;
}

}  // namespace pi
