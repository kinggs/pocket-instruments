// The voice breakout's rules (issue 13; D178, D229): what its jacks carry, and where they are. Pure: no
// Rack and no core, so rack/test/breakout.cpp holds it. Everything is a copy: nothing is scaled or
// limited, and only what is not a number is changed, to 0 V (docs/RACK-RULES.md).
// SPDX-License-Identifier: MIT
#pragma once

#include <cmath>
#include <cstdint>

namespace pi {

const int BREAKOUT_OUTS = 16;

// Output n's volts, n from 0. `in` is IN's cable of `channels`, 0 with none in.
inline float breakoutOut(const float* in, int channels, int n) {
    return n < channels && std::isfinite(in[n]) ? in[n] : 0.f;
}
// REST: the same cable with every patched output's channel silent (bit n of `patched`: output n). Returns
// how many channels it carries. Rack has no patched cable of none, so with nothing in IN it is one, silent.
inline int breakoutRest(const float* in, int channels, uint32_t patched, float* rest) {
    if (channels == 0) {
        rest[0] = 0.f;
        return 1;
    }
    for (int n = 0; n < channels; n++)
        rest[n] = patched >> n & 1 ? 0.f : breakoutOut(in, channels, n);
    return channels;
}

// Sockets' centres, in mm (design/DESIGN.md, "The voice breakout"; design/make_panel.py draws round them).
struct BreakoutAt {
    float x, y;
};
inline BreakoutAt breakoutSocket(int n) {
    return {11.14f + 11.2f * float(n % 4), 51.f + 14.f * float(n / 4)};
}
const BreakoutAt BREAKOUT_IN = {22.29f, 116.3f}, BREAKOUT_REST = {33.59f, 116.3f};

}  // namespace pi
