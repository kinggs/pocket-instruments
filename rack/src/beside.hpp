// What Rhythm lets the pattern module on its left use (issue 5; D177, D187; docs/EXPANDERS.md): its
// view, its newest snapshot and its edit queue, the menu's own. All of it is Rack's drawing thread's,
// as the menu's edits are; a headless Rack draws nothing, and there the pattern module's self-test is
// that thread (Pattern.cpp). Nothing here touches the audio thread's work.
//
// ⚠ One module reaching another this way is outside Rack's documented API (D177 item 4).
// SPDX-License-Identifier: MIT
#pragma once

#include <mutex>
#include <vector>

#include "pi_engine.h"

struct BesideView {
    uint8_t v[PI_VIEW_SIZE] = {};
    bool have = false;
    uint32_t seen = 0;                 // how many snapshots were published when it was taken
    double coreUntil[PI_TRACKS] = {};  // until when each sound's core is lit (Rhythm's Face)
};

struct BesideCell {  // a cell a self-test wants pressed
    uint8_t row, step, pattern;
};

struct Beside {
    virtual ~Beside() {}
    virtual const BesideView& besideView() = 0;
    virtual uint32_t besideCount() = 0;  // snapshots published
    virtual std::vector<uint8_t> besideSnapshot() = 0;
    virtual bool besideRoom(uint32_t n) = 0;
    virtual bool besideSend(const pi_cmd* c, uint32_t n) = 0;  // all n, or none and false
    virtual void besideTake() = 0;  // the view: Rhythm's widget calls the same thing each frame
    // A self-test's: true, and the cell, when more cells were asked for than `answered`.
    virtual bool besideAsks(uint32_t answered, BesideCell& c) = 0;
};

// Held by a self-test while it uses a neighbour, and by Rhythm as it goes. The drawing thread needs
// no lock: Rack removes a module on that same thread.
std::mutex& besideTurn();
