// What Rhythm lets a pattern module beside it use (issue 5; D177, D187, D220; docs/EXPANDERS.md): its
// view, its newest snapshot and its edit queue, the menu's own. All of it is Rack's drawing thread's,
// as the menu's edits are; a headless Rack draws nothing, and there the pattern module's self-test is
// that thread (Pattern.cpp). The audio thread's one part in it: a grid key pressed while that module
// waits for one goes to it (taking.hpp; D218 item 4). Rhythm's display says what to do next for both (D222).
//
// ⚠ One module reaching another this way is outside Rack's documented API (D177 item 4).
// SPDX-License-Identifier: MIT
#pragma once

#include <mutex>
#include <vector>

#include "choosing.hpp"
#include "pi_engine.h"
#include "taking.hpp"

struct BesideView {
    uint8_t v[PI_VIEW_SIZE] = {};
    bool have = false;
    uint32_t seen = 0;                 // how many snapshots were published when it was taken
    double coreUntil[PI_TRACKS] = {};  // until when each sound's core is lit (Rhythm::takeView)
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
    // D218 item 4: what the module waits for, said every frame; and each grid key taken for it since,
    // 0 to 15, BESIDE_ESC for esc pressed over Rhythm, or -1 for no more. `side`: which of Rhythm's
    // edges the module touches. besideTaking is false when the module on the other side has the keys
    // since (D220 item 6): then let go.
    enum { BESIDE_ESC = 16 };
    enum { LEFT, RIGHT };
    virtual bool besideTaking(int side, const pi::Taking& t) = 0;
    // D222: what `pattern` has begun (pi::GestureState); it comes up, as a finish does (the KEY_UP is the
    // caller's to send, in its order); what the module's hand does that Rhythm's display has words for;
    // and the answer that stands there, one for both sides ("" takes it away).
    virtual uint8_t besideGesture() = 0;
    virtual void besideFinish() = 0;
    virtual void besideGrip(int side, const pi::Grip& g) = 0;
    virtual void besideAnswer(const char* s) = 0;
    virtual pi::ChainWords wordsShown() = 0;  // what the display says now
    // The clock holds are counted on, in seconds; a self-test stops it at `at` (below 0: Rack's own again).
    virtual double besideNow() = 0;
    virtual void besideClock(double at) = 0;
    virtual int besideKey(int side) = 0;
    virtual pi::Taking takingShown() const = 0;  // what Rhythm's keys show for it
    // A self-test's: a key held or let go by the function a mouse calls.
    virtual void besideHold(int key, bool on) = 0;
    // A self-test's: true, and the cell, when more cells were asked for than `answered`.
    virtual bool besideAsks(uint32_t answered, BesideCell& c) = 0;
};

// Held by a self-test while it uses a neighbour, and by Rhythm as it goes. The drawing thread needs
// no lock: Rack removes a module on that same thread.
std::mutex& besideTurn();
