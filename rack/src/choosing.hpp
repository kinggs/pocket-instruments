// Choosing patterns (D222): while `pattern` is on, or `+` or `copy` waits on a pattern module, the chain
// line and Rhythm's sixteen keys are the patterns, and one sentence on Rhythm's display says what to do
// next. Here is what Rhythm and the module both need of it: the chain on show, what `pattern` has begun,
// and the words. What a press on the module does is pattern.hpp's. No Rack, no drawing and no thread is
// here, so rack/test/pattern.cpp holds it on the native core.
//
// SPDX-License-Identifier: MIT
#pragma once

#include <cstdint>
#include <cstdio>
#include <cstring>

#include "pi_engine.h"
#include "taking.hpp"

namespace pi {

// Half a second, on every host (D222, B3): a place held this long begins a copy, and `pattern` held this
// long lets go as it comes up.
const double PLACE_HELD = 0.5;

// What `pattern` has begun: New until a pattern is pressed, then Adding, until it comes up. Worked out
// from the keys the engine is told of, so by whoever tells it (Rhythm's audio thread): a key by a hand,
// by MIDI-Map and by the module's line all count.
enum GestureState : uint8_t { GESTURE_NONE, GESTURE_NEW, GESTURE_ADDING };
class PatternGesture {
    uint32_t held;
    uint8_t state;
    bool down(uint32_t k) const { return held >> k & 1; }

   public:
    PatternGesture() : held(0), state(GESTURE_NONE) {}
    uint8_t now() const { return state; }
    void key(int k, bool on) {
        if (k == int(PI_KEY_PATTERN))
            // function or write already down is the chord, which begins nothing: clear, or copy.
            state = on && !down(PI_KEY_FUNCTION) && !down(PI_KEY_WRITE) ? GESTURE_NEW
                                                                        : GESTURE_NONE;
        else if (on && k < 16 && state && !down(PI_KEY_BPM) && !down(PI_KEY_SOUND) &&
                 !down(PI_KEY_FX) && !down(PI_KEY_WRITE))
            state = GESTURE_ADDING;  // as the core's grid_down has it (core/src/keys.rs)
        held = on ? held | 1u << k : held & ~(1u << k);
    }
};

// The chain on show and the loop asked for (ENGINE.md §21; D214): the chain that waits, if one does,
// else the chain.
struct ChainShown {
    uint8_t active;             // the pattern that plays, or will
    bool playing;
    uint8_t line[16], lineLen;
    bool waiting;           // the line is a chain that waits
    int place;              // the line's place that plays, or -1: stopped, or the line waits
    uint8_t pick, pickLen;  // the loop asked for: its first place on the line, how many; 0 for none
    bool moving;            // something waits for the end of the bar: a chain, a loop or one let go
    uint8_t then;           // the place that plays next
    uint16_t used;          // bit p: pattern p has something in it

    void read(const uint8_t* v) {
        active = v[PI_VIEW_PATTERN] & 15;
        playing = v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_PLAYING;
        waiting = v[PI_VIEW_NEXT_LEN];
        lineLen = v[waiting ? PI_VIEW_NEXT_LEN : PI_VIEW_CHAIN_LEN];
        if (lineLen > 16) lineLen = 16;
        const uint8_t* from = v + (waiting ? PI_VIEW_NEXT : PI_VIEW_CHAIN);
        for (int i = 0; i < 16; i++) line[i] = uint8_t(from[i >> 1] >> 4 * (i & 1) & 15);
        place = playing && !waiting ? int(v[PI_VIEW_POS] & 15) : -1;
        // Bytes 88 to 92: the loop playing is in the chain, the one asked for in the chain on show.
        pick = v[PI_VIEW_ASK] & 15;
        pickLen = v[PI_VIEW_ASK_LEN];
        moving = waiting || v[PI_VIEW_LOOP] != v[PI_VIEW_ASK] ||
                 v[PI_VIEW_LOOP_LEN] != v[PI_VIEW_ASK_LEN];
        then = v[PI_VIEW_THEN] & 15;
        used = uint16_t(v[PI_VIEW_USED] | v[PI_VIEW_USED + 1] << 8);
    }
    bool has(int p) const {
        for (int i = 0; i < lineLen; i++)
            if (line[i] == p) return true;
        return false;
    }
};

// What the hand on a module does that has words of its own: a drag that has left its first place, over
// places `first` to `last` (-1 for none), or `remove` held a quarter of a second.
struct Grip {
    int first, last;
    bool removing;
};

// Rhythm's display (D222, "The words"): a label over one sentence, the first row of D222's table that
// holds. A drag's sentences are the design session's of 2026-12-31 (⚠, not ruled): letting go does what
// the sentence says. The longest label is 53 characters and fits, so none is shortened.
struct ChainWords {
    char label[64], sentence[56];
};
inline ChainWords chainWords(const ChainShown& c, uint8_t gesture, const Taking& t, const Grip& grip,
                             const char* answer) {
    ChainWords w = {{0}, {0}};
    auto say = [&](const char* s) { std::snprintf(w.sentence, sizeof w.sentence, "%s", s); };
    if (!grip.removing && grip.first >= 0) {
        int first = grip.first + 1, last = grip.last + 1, len = last - first + 1;
        if (len >= c.lineLen || (len == c.pickLen && grip.first == c.pick))
            say("let go for the whole chain");
        else if (len == 1)
            std::snprintf(w.sentence, sizeof w.sentence, "let go to loop place %d", first);
        else
            std::snprintf(w.sentence, sizeof w.sentence, "let go to loop places %d to %d", first,
                          last);
        return w;
    }
    if (gesture == GESTURE_NONE && t.mode == TAKING_COPY) {
        std::snprintf(w.label, sizeof w.label, "copy pattern %d to", t.of + 1);
        if (t.again >= 0)
            std::snprintf(w.sentence, sizeof w.sentence, "%d is used. Press it again", t.again + 1);
        else
            say("press where the copy goes");
    } else if (gesture == GESTURE_NEW) {
        std::snprintf(w.label, sizeof w.label, "new chain");
        say("press patterns in order");
    } else if (gesture == GESTURE_ADDING || t.mode == TAKING_ADD) {
        size_t n = size_t(std::snprintf(w.label, sizeof w.label, "chain"));
        for (int i = 0; i < c.lineLen && n < sizeof w.label; i++)
            n += size_t(std::snprintf(w.label + n, sizeof w.label - n, " %d", c.line[i] + 1));
        say(c.lineLen >= 16 ? "the chain is full. Press done" : "press to add, then done");
    } else if (answer[0]) {
        say(answer);
    } else if (c.playing && c.moving) {
        say("Lands at the end of the bar");
    } else if (c.pickLen == 1) {
        std::snprintf(w.sentence, sizeof w.sentence, "looping place %d. Again for all", c.pick + 1);
    } else if (c.pickLen) {
        std::snprintf(w.sentence, sizeof w.sentence, "looping %d to %d. Again for all", c.pick + 1,
                      c.pick + c.pickLen);
    }
    if (grip.removing) say("keep holding to clear");
    return w;
}

}  // namespace pi
