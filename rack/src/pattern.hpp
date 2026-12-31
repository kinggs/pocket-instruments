// The pattern, every sound at once, for the module beside Rhythm (issue 5; D177, D187, D190, D213,
// D218; ENGINE.md §22): what it shows, where it answers and what a press sends. No Rack, no drawing
// and no thread is here, so rack/test/pattern.cpp holds all of it on the native core; Pattern.cpp
// draws it and passes the presses on. web/patterns.mjs is the page's half of the same rules.
//
// SPDX-License-Identifier: MIT
#pragma once

#include <cstdint>
#include <cstdio>

#include "handoff.hpp"
#include "pi_engine.h"
#include "taking.hpp"

namespace pi {

// ---- What is shown. ----

struct PatternPicture {
    uint8_t active, chosen;    // the pattern that plays, whose rows these are; the sound
    uint16_t rows[PI_TRACKS];  // bit s: step s is on
    uint8_t length;
    bool playing;
    int step;                   // the playhead, or -1
    uint8_t line[16], lineLen;  // the chain line: the chain that waits, if one does, else the chain
    bool waiting;
    int place;              // the line's place that plays, or -1: stopped, or the line waits
    uint8_t pick, pickLen;  // the loop asked for: its first place on the line, how many; 0 for none
    bool moving;            // something waits for the end of the bar: a chain, a loop or one let go
    uint8_t then;           // the place that plays next
    uint16_t used;          // bit p: pattern p has something in it
    uint32_t held;          // the keys down
    uint8_t heard;          // the effect heard, 1 to 16, or 0
    uint16_t through;       // bit t: sound t goes through the effects
};

// The chosen sound's row, the playhead and the chain are the view's, live. The other rows are the
// snapshot's, up to 250 ms late (§22, E2). A row seen
// live is remembered until a newer snapshot has it, or a row just edited and left would show its old
// steps for a moment. `seen` is how many snapshots Rhythm had published when the view was taken,
// `snapSeen` how many when the snapshot was read: a snapshot of a higher number is newer.
class PatternReader {
    struct Live {
        int p = -1;
        uint16_t steps = 0;
        uint32_t seen = 0;
    } live[PI_TRACKS];

    static uint16_t u16(const uint8_t* b) { return uint16_t(b[0] | b[1] << 8); }
    static uint8_t entry(const uint8_t* b, int i) { return uint8_t(b[i >> 1] >> 4 * (i & 1) & 15); }

   public:
    // `snap` may be null: no snapshot yet.
    void read(const uint8_t* v, uint32_t seen, const uint8_t* snap, uint32_t snapSeen,
              PatternPicture& g) {
        // Snapshot version 5 (ENGINE.md §21; core/src/snapshot_layout.rs), as web/patterns.mjs.
        const uint32_t WRITTEN = 92, BLOCKS = 272;
        g.active = v[PI_VIEW_PATTERN] & 15;
        g.chosen = v[PI_VIEW_SEL] & 15;
        g.held = uint32_t(u16(v + PI_VIEW_HELD)) | uint32_t(u16(v + PI_VIEW_HELD + 2)) << 16;
        // With sound, pattern or bpm held the field is not the chosen sound's steps (§14).
        const uint32_t HOLDS = 1u << PI_KEY_SOUND | 1u << PI_KEY_PATTERN | 1u << PI_KEY_BPM;
        bool now = !(g.held & HOLDS);
        if (now) {
            Live& l = live[g.chosen];
            l.p = g.active;
            l.steps = u16(v + PI_VIEW_FIELD);
            l.seen = seen;
        }
        uint32_t written = snap ? u16(snap + WRITTEN) : 0u, at = BLOCKS;
        for (int q = 0; q < g.active; q++) at += (written >> q & 1) * PI_SNAPSHOT_PATTERN;
        const uint8_t* block = written >> g.active & 1 ? snap + at : nullptr;
        for (uint32_t t = 0; t < PI_TRACKS; t++) {
            g.rows[t] = block ? u16(block + 2 * t) : uint16_t(0);
            if (live[t].p == g.active && int32_t(live[t].seen - snapSeen) >= 0)
                g.rows[t] = live[t].steps;
        }
        if (now) g.rows[g.chosen] = live[g.chosen].steps;
        g.length = v[PI_VIEW_LENGTH];
        uint8_t flags = v[PI_VIEW_FLAGS];
        g.playing = flags & PI_VIEW_FLAG_PLAYING;
        g.step = g.playing && (flags & PI_VIEW_FLAG_STEP) ? int(v[PI_VIEW_STEP] & 15) : -1;
        g.waiting = v[PI_VIEW_NEXT_LEN];
        g.lineLen = v[g.waiting ? PI_VIEW_NEXT_LEN : PI_VIEW_CHAIN_LEN];
        if (g.lineLen > 16) g.lineLen = 16;
        for (int i = 0; i < 16; i++)
            g.line[i] = entry(v + (g.waiting ? PI_VIEW_NEXT : PI_VIEW_CHAIN), i);
        g.place = g.playing && !g.waiting ? int(v[PI_VIEW_POS] & 15) : -1;
        // Bytes 88 to 92 (ENGINE.md §21, D214): the loop playing is in the chain, the one asked for in
        // the chain on show, which is the line.
        g.pick = v[PI_VIEW_ASK] & 15;
        g.pickLen = v[PI_VIEW_ASK_LEN];
        g.moving = g.waiting || v[PI_VIEW_LOOP] != v[PI_VIEW_ASK] ||
                   v[PI_VIEW_LOOP_LEN] != v[PI_VIEW_ASK_LEN];
        g.then = v[PI_VIEW_THEN] & 15;
        g.used = u16(v + PI_VIEW_USED);
        g.heard = v[PI_VIEW_HEARD];
        g.through = u16(v + PI_VIEW_FX_SOUNDS);
    }
};

// The next free pattern for a copy of `source`: the first unused that is neither it nor the one
// playing, or -1.
inline int patternFree(const PatternPicture& g, int source) {
    for (int n = 0; n < 16; n++)
        if (n != g.active && n != source && !(g.used >> n & 1)) return n;
    return -1;
}

// ---- Where it answers, in mm from the panel's top left (D177 item 4; the chain line and its keys,
// D218 item 1, the canvas's PatRack). ----

const float PATTERN_WIDTH = 101.6f, PATTERN_CELL_MM = 4.58f, PATTERN_PITCH = 5.08f;
const float PATTERN_X = 15.57f, PATTERN_Y = 17.85f;           // the first cell's corner
const float PATTERN_NUMBER_X = 5.f, PATTERN_NUMBER_W = 9.8f;  // a row's number
const float PATTERN_LINE_Y = 100.f;  // the chain line: places under the steps, on their own x
const float PATTERN_KEYS_Y = 106.7f, PATTERN_KEYS_H = 5.76f, PATTERN_KEYS_W = 19.82f;
const float PATTERN_COPY_X = 15.57f, PATTERN_REMOVE_X = 35.89f;
const float PATTERN_JACK_X[3] = {68.95f, 80.65f, 92.35f}, PATTERN_JACK_Y = 116.3f;  // D221 item 13
const float PATTERN_HEAD_Y = 7.f, PATTERN_HEAD_H = 5.f;

enum PatternKind {
    PATTERN_NOTHING,
    PATTERN_SOUND,  // a: the row
    PATTERN_CELL,   // a: the row, b: the step
    PATTERN_PLACE,  // a: the place on the chain line, whatever is there
    PATTERN_COPY,
    PATTERN_REMOVE
};
struct PatternTarget {
    PatternKind kind;
    uint8_t a, b;
};

// The gap between two cells is the nearest one's, as on the page: a press between them is not lost.
inline PatternTarget patternAt(float x, float y) {
    const PatternTarget none = {PATTERN_NOTHING, 0, 0};
    const float half = (PATTERN_PITCH - PATTERN_CELL_MM) / 2;
    auto within = [](float v, float from, float size) { return v >= from && v < from + size; };
    if (within(y, PATTERN_KEYS_Y, PATTERN_KEYS_H)) {
        if (within(x, PATTERN_COPY_X, PATTERN_KEYS_W)) return PatternTarget{PATTERN_COPY, 0, 0};
        if (within(x, PATTERN_REMOVE_X, PATTERN_KEYS_W)) return PatternTarget{PATTERN_REMOVE, 0, 0};
        return none;
    }
    bool across = within(x, PATTERN_X - half, 16 * PATTERN_PITCH);
    uint8_t s = across ? uint8_t((x - PATTERN_X + half) / PATTERN_PITCH) : uint8_t(0);
    if (across && within(y, PATTERN_LINE_Y - half, PATTERN_PITCH))
        return PatternTarget{PATTERN_PLACE, uint8_t(s & 15), 0};
    if (!within(y, PATTERN_Y - half, 16 * PATTERN_PITCH)) return none;
    uint8_t t = uint8_t(uint8_t((y - PATTERN_Y + half) / PATTERN_PITCH) & 15);
    if (across) return PatternTarget{PATTERN_CELL, t, uint8_t(s & 15)};
    if (within(x, PATTERN_NUMBER_X, PATTERN_NUMBER_W)) return PatternTarget{PATTERN_SOUND, t, 0};
    return none;
}

// The place a drag along the line is on: by x alone, and held to the chain's own `len` places.
inline int patternDragAt(float x, int len) {
    float i = (x - PATTERN_X + (PATTERN_PITCH - PATTERN_CELL_MM) / 2) / PATTERN_PITCH;
    return i < 0 ? 0 : i >= float(len) ? len - 1 : int(i);
}

// ---- What a press sends (D51: a finger the instrument already sends, or an edit ENGINE.md names).

struct PatternSent {
    pi_cmd c[4];
    uint32_t n;
};

// What waits for one of Rhythm's keys (D218 item 4). It is not saved: a patch opens with nothing
// waiting.
struct PatternHand {
    bool adding = false;   // `+`: each key adds its pattern to the end of the chain
    bool copying = false;  // `copy`: a key says where to
    int again = -1;        // a used pattern's key pressed once: the second press copies over it
    int from = -1;         // the pattern `copy` would have copied when it last looked
    // The mouse button is down on the line: where it went down, where it is, whether it has been held a
    // quarter of a second, and whether a key has been pressed for it since.
    int down = -1, to = -1;
    bool late = false, spent = false;

    // Whether anything is at `t` now: past the `+` the line is empty, and a press there is Rack's.
    bool answers(PatternTarget t, const PatternPicture& g) const {
        return t.kind != PATTERN_NOTHING && (t.kind != PATTERN_PLACE || t.a <= g.lineLen);
    }
    // A place held, for a key on Rhythm to say where its pattern goes (D213 gesture 5). A click is over
    // sooner and a drag has moved off, so neither takes Rhythm's keys.
    bool holding(const PatternPicture& g) const {
        return late && down >= 0 && to == down && down < g.lineLen;
    }
    // The pattern a copy is of: the held place's, the looped one's (a range's first), or the one playing.
    int source(const PatternPicture& g) const {
        return holding(g) ? g.line[down] : g.pickLen ? g.line[g.pick] : g.active;
    }
    // Each frame: the sixteenth place finishes `+`; and another pattern to copy means a used key asks
    // afresh. `heldLong`: the button has been down a quarter of a second.
    void follow(const PatternPicture& g, bool heldLong = false) {
        if (g.lineLen >= 16) adding = false;
        late = heldLong && down >= 0;
        int now = source(g);
        if (from != now) again = -1;
        from = now;
    }
    PatternSent press(PatternTarget t, const PatternPicture& g) {
        PatternSent s = {};
        if (t.kind == PATTERN_CELL) {
            // D198: this and nothing else. The core chooses the row, flips the step and says whether
            // it is heard.
            add(s, PI_CMD_CELL, t.a, t.b, g.active);
        } else if (t.kind == PATTERN_SOUND) {
            // The finger sound + key n (§22, E7). With bpm held key n is a volume; a key already
            // down has nothing to press; sound already held stays held.
            bool sound = g.held >> PI_KEY_SOUND & 1;
            if ((g.held >> PI_KEY_BPM & 1) || (g.held >> t.a & 1)) return s;
            if (!sound) add(s, PI_CMD_KEY_DOWN, PI_KEY_SOUND, 0, 0);
            add(s, PI_CMD_KEY_DOWN, t.a, 0, 0);
            add(s, PI_CMD_KEY_UP, t.a, 0, 0);
            if (!sound) add(s, PI_CMD_KEY_UP, PI_KEY_SOUND, 0, 0);
        } else if (t.kind == PATTERN_PLACE && t.a == g.lineLen) {
            wait(!adding, false);
        } else if (t.kind == PATTERN_PLACE && t.a < g.lineLen) {
            down = to = t.a;  // what it is, a click, a drag or a hold, is known at release
            late = spent = false;
        } else if (t.kind == PATTERN_COPY) {
            wait(false, !copying);
        } else if (t.kind == PATTERN_REMOVE) {
            add(s, PI_CMD_REMOVE, 0, 0, 0);  // the engine knows what is looped (D214 item 7)
        }
        return s;
    }
    void drag(float x, const PatternPicture& g) {
        if (down >= 0) to = patternDragAt(x, g.lineLen);
    }
    // The button comes up: the places from one end to the other loop, once. The same again lets go: the
    // engine decides that, never this picture (D214 item 1).
    PatternSent release(const PatternPicture& g) {
        PatternSent s = {};
        if (down >= 0 && !spent && down < g.lineLen && to < g.lineLen)
            add(s, PI_CMD_LOOP, uint8_t(down < to ? down : to), uint8_t(down < to ? to : down), 1);
        if (spent) again = -1;
        drop();
        return s;
    }
    // Key n + 1, pressed on Rhythm while something waits (taking.hpp).
    PatternSent key(int n, const PatternPicture& g) {
        PatternSent s = {};
        bool hand = holding(g);
        spent = spent || hand;
        if (adding && !hand) {
            add(s, PI_CMD_CHAIN, 0, 0, uint32_t(n));
        } else if (copying || hand) {
            int of = source(g);
            if (n == of)
                again = -1;  // never onto itself
            else if ((g.used >> n & 1) && again != n)
                again = n;
            else {
                add(s, PI_CMD_COPY_FROM, uint8_t(of), 0, uint32_t(n));  // D215
                if (hand)
                    again = -1;
                else
                    wait(false, false);
            }
        }
        return s;
    }
    // esc: a step back. False when there is nothing of ours to let go.
    bool back() {
        bool ours = adding || copying || down >= 0;
        if (down >= 0) {
            again = -1;
            drop();
        } else
            wait(false, false);
        return ours;
    }
    Taking taking(const PatternPicture& g) const {
        bool copy = holding(g) || copying;
        return Taking{uint8_t(copy     ? TAKING_COPY
                              : adding ? TAKING_ADD
                                       : TAKING_NOTHING),
                      copy ? patternFree(g, source(g)) : -1, copy ? again : -1};
    }

   private:
    void drop() {
        down = to = -1;
        late = spent = false;
    }
    void wait(bool toAdd, bool toCopy) {
        adding = toAdd;
        copying = toCopy;
        again = -1;
    }
    static void add(PatternSent& s, uint32_t type, uint8_t a, uint8_t b, uint32_t value) {
        s.c[s.n++] = pi_cmd{0, uint8_t(type), a, b, 0, value};
    }
};

// ---- The lights, each one's meaning a key's (D213 h; design/DESIGN.md, "A key's lights"). `sounds`:
// that sound's key has its centre lit now (Rhythm's clock, half a step after it fired). ----

struct PatternCell {
    bool past, frame, field, core, fern, bar;
};
inline PatternCell patternCell(const PatternPicture& g, int t, int s, bool sounds) {
    PatternCell l = {};
    l.field = g.rows[t] >> s & 1;
    l.past = s >= g.length;
    if (l.past) return l;
    l.frame = g.step == s;
    l.core = l.frame && l.field && sounds;
    l.fern = l.core && g.heard && (g.through >> t & 1);
    l.bar = g.chosen == t;
    return l;
}

struct PatternNumber {
    bool lit, chosen, twill;
};
inline PatternNumber patternNumber(const PatternPicture& g, int t, bool sounds) {
    return PatternNumber{sounds, g.chosen == t, g.heard == t + 1};
}

enum PlaceKind : uint8_t { PLACE_EMPTY, PLACE_PATTERN, PLACE_PLUS };
struct PatternPlace {
    PlaceKind kind;
    uint8_t pattern;
    bool lit, frame, dark;  // dark: outside the loop, so it does not play
};
// `turn`: the flicker's (pi::patternFlicker), for the place that plays next while something waits.
// Under a drag, the places it is over are shown as the loop they would be.
inline PatternPlace patternPlace(const PatternPicture& g, const PatternHand& h, int i, bool turn) {
    PatternPlace l = {PLACE_EMPTY, 0, false, false, false};
    if (i < g.lineLen) {
        l.kind = PLACE_PATTERN;
        l.pattern = g.line[i];
        bool drag = h.down >= 0 && h.to != h.down;
        int first = !drag ? g.pick : h.down < h.to ? h.down : h.to;
        int last = !drag ? g.pick + g.pickLen - 1 : h.down < h.to ? h.to : h.down;
        l.dark = (drag || g.pickLen) && (i < first || i > last);
        l.lit = !l.dark && (!g.moving || i != g.then || turn);
        l.frame = g.place == i;
    } else if (i == g.lineLen) {
        l.kind = PLACE_PLUS;
        l.lit = h.adding || (g.held >> PI_KEY_PATTERN & 1);  // the next key adds
    }
    return l;
}

// The head's line. ⚠ The words are the build's, where the canvas has none.
inline void patternWords(const PatternPicture* g, const PatternHand& h, char* out, size_t cap) {
    if (!g)
        std::snprintf(out, cap, "no Rhythm beside me");
    else if ((h.copying || h.holding(*g)) && h.again >= 0)
        std::snprintf(out, cap, "%d is used: press it again", h.again + 1);
    else if (h.copying || h.holding(*g))
        std::snprintf(out, cap, "copy %d to: press a key on Rhythm", h.source(*g) + 1);
    else if (h.adding)
        std::snprintf(out, cap, "add to the chain: press keys on Rhythm");
    else
        std::snprintf(out, cap, "pattern %d \xC2\xB7 %d step%s", g->active + 1, g->length,
                      g->length == 1 ? "" : "s");
}

}  // namespace pi
