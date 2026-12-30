// The pattern, every sound at once, for the module beside Rhythm (issue 5; D177, D187, D190;
// ENGINE.md §22): what it shows, where it answers and what a press sends. No Rack, no drawing and
// no thread is here, so rack/test/pattern.cpp holds all of it on the native core; Pattern.cpp
// draws it and passes the presses on. web/patterns.mjs is the page's half of the same rules.
//
// SPDX-License-Identifier: MIT
#pragma once

#include <cstdint>
#include <cstdio>

#include "handoff.hpp"
#include "pi_engine.h"

namespace pi {

// ---- What is shown. ----

struct PatternPicture {
    uint8_t p, active, chosen;  // the pattern the rows are of; the one that plays; the sound
    uint16_t rows[PI_TRACKS];   // bit s: step s is on
    uint8_t length;
    bool playing;
    int step;  // the playhead, where the pattern shown is the one playing; else -1
    uint8_t chain[16], chainLen, next[16], nextLen;
    int place;         // the chain's place; stopped, where play starts: the first, or -1 (next's)
    uint16_t used;     // bit p: pattern p has something in it
    uint16_t chained;  // a slot's stitch (§21): the next chain while one waits, else the chain
    int free;          // where duplicate copies to (§22, E3), or -1: all sixteen used
    uint32_t held;     // the keys down
};

// The chosen sound's row, the playhead and the chain are the view's, live. The other rows, and every
// row of a pattern that is not active, are the snapshot's, up to 250 ms late (§22, E2). A row seen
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
    // `snap` may be null: no snapshot yet. `shown`: a pattern looked at, or -1 for the active one.
    void read(const uint8_t* v, uint32_t seen, const uint8_t* snap, uint32_t snapSeen, int shown,
              PatternPicture& g) {
        // Snapshot version 5 (ENGINE.md §21; core/src/snapshot_layout.rs), as web/patterns.mjs.
        const uint32_t WRITTEN = 92, BLOCKS = 272, LENGTH = 1360;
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
        g.p = shown < 0 ? g.active : uint8_t(shown & 15);
        uint32_t written = snap ? u16(snap + WRITTEN) : 0u, at = BLOCKS;
        for (int q = 0; q < g.p; q++) at += (written >> q & 1) * PI_SNAPSHOT_PATTERN;
        const uint8_t* block = written >> g.p & 1 ? snap + at : nullptr;
        for (uint32_t t = 0; t < PI_TRACKS; t++) {
            g.rows[t] = block ? u16(block + 2 * t) : uint16_t(0);
            if (live[t].p == g.p && int32_t(live[t].seen - snapSeen) >= 0)
                g.rows[t] = live[t].steps;
        }
        if (now && g.p == g.active) g.rows[g.chosen] = live[g.chosen].steps;
        g.length = g.p == g.active ? v[PI_VIEW_LENGTH] : block ? block[LENGTH] : uint8_t(PI_STEPS);
        uint8_t flags = v[PI_VIEW_FLAGS];
        g.playing = flags & PI_VIEW_FLAG_PLAYING;
        g.step = g.playing && (flags & PI_VIEW_FLAG_STEP) && g.p == g.active
                     ? int(v[PI_VIEW_STEP] & 15)
                     : -1;
        g.chainLen = v[PI_VIEW_CHAIN_LEN] > 16 ? uint8_t(16) : v[PI_VIEW_CHAIN_LEN];
        g.nextLen = v[PI_VIEW_NEXT_LEN] > 16 ? uint8_t(16) : v[PI_VIEW_NEXT_LEN];
        g.used = u16(v + PI_VIEW_USED);
        g.chained = 0;
        for (int i = 0; i < 16; i++) {
            g.chain[i] = entry(v + PI_VIEW_CHAIN, i);
            g.next[i] = entry(v + PI_VIEW_NEXT, i);
            if (i < g.nextLen)
                g.chained = uint16_t(g.chained | 1u << g.next[i]);
            else if (!g.nextLen && i < g.chainLen)
                g.chained = uint16_t(g.chained | 1u << g.chain[i]);
        }
        g.place = g.playing ? int(v[PI_VIEW_POS] & 15) : g.nextLen ? -1 : 0;
        g.free = -1;
        for (int n = 15; n >= 0; n--)
            if (n != g.active && !(g.used >> n & 1)) g.free = n;
    }
};

// ---- Where it answers, in mm from the panel's top left (design/DESIGN.md, "The row and chain
// editor", the table; D177 item 4). ----

const float PATTERN_WIDTH = 101.6f, PATTERN_CELL_MM = 4.58f, PATTERN_PITCH = 5.08f;
const float PATTERN_X = 15.57f, PATTERN_Y = 17.85f;           // the first cell's corner
const float PATTERN_NUMBER_X = 5.f, PATTERN_NUMBER_W = 9.8f;  // a row's number
const float PATTERN_CHAIN_Y = 100.f, PATTERN_NEXT_Y = 105.08f, PATTERN_SLOT_Y = 110.16f;
const float PATTERN_HEAD_Y = 7.f, PATTERN_HEAD_H = 5.f;
const float PATTERN_DUP_X = 57.4f, PATTERN_DUP_W = 21.f, PATTERN_COPY_X = 79.6f,
            PATTERN_COPY_W = 17.f;

enum PatternKind {
    PATTERN_NOTHING,
    PATTERN_SOUND,  // a: the row
    PATTERN_CELL,   // a: the row, b: the step
    PATTERN_SLOT,   // a: the pattern
    PATTERN_DUPLICATE,
    PATTERN_COPY_TO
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
    if (within(y, PATTERN_HEAD_Y, PATTERN_HEAD_H)) {
        if (within(x, PATTERN_DUP_X, PATTERN_DUP_W)) return PatternTarget{PATTERN_DUPLICATE, 0, 0};
        if (within(x, PATTERN_COPY_X, PATTERN_COPY_W)) return PatternTarget{PATTERN_COPY_TO, 0, 0};
        return none;
    }
    bool across = within(x, PATTERN_X - half, 16 * PATTERN_PITCH);
    uint8_t s = across ? uint8_t((x - PATTERN_X + half) / PATTERN_PITCH) : uint8_t(0);
    if (across && within(y, PATTERN_SLOT_Y - half, PATTERN_PITCH))
        return PatternTarget{PATTERN_SLOT, uint8_t(s & 15), 0};
    if (!within(y, PATTERN_Y - half, 16 * PATTERN_PITCH)) return none;
    uint8_t t = uint8_t(uint8_t((y - PATTERN_Y + half) / PATTERN_PITCH) & 15);
    if (across) return PatternTarget{PATTERN_CELL, t, uint8_t(s & 15)};
    if (within(x, PATTERN_NUMBER_X, PATTERN_NUMBER_W)) return PatternTarget{PATTERN_SOUND, t, 0};
    return none;
}

// ---- What a press sends (D51: a finger the instrument already sends, or an edit ENGINE.md names).

struct PatternSent {
    pi_cmd c[4];
    uint32_t n;
};

// What the module's own hand is in the middle of. It is not saved: a patch opens on what plays.
struct PatternHand {
    int shown = -1;        // a pattern looked at that is not the active one
    bool copying = false;  // `copy to` waits for a slot
    int again = -1;        // a used slot pressed once: the second press copies over it
    bool full = false;     // duplicate was pressed with every slot used

    PatternSent press(PatternTarget t, const PatternPicture& g) {
        PatternSent s = {};
        auto add = [&](uint32_t type, uint8_t a, uint8_t b, uint32_t value) {
            s.c[s.n++] = pi_cmd{0, uint8_t(type), a, b, 0, value};
        };
        if (t.kind == PATTERN_NOTHING) return s;
        full = false;
        if (t.kind == PATTERN_CELL) {
            // D198: this and nothing else, with the pattern looked at. The core chooses the row,
            // flips the step, says whether it is heard, and ignores a pattern that is not active.
            add(PI_CMD_CELL, t.a, t.b, g.p);
        } else if (t.kind == PATTERN_SOUND) {
            // The finger sound + key n (§22, E7). With bpm held key n is a volume; a key already
            // down has nothing to press; sound already held stays held.
            bool sound = g.held >> PI_KEY_SOUND & 1;
            if ((g.held >> PI_KEY_BPM & 1) || (g.held >> t.a & 1)) return s;
            if (!sound) add(PI_CMD_KEY_DOWN, PI_KEY_SOUND, 0, 0);
            add(PI_CMD_KEY_DOWN, t.a, 0, 0);
            add(PI_CMD_KEY_UP, t.a, 0, 0);
            if (!sound) add(PI_CMD_KEY_UP, PI_KEY_SOUND, 0, 0);
        } else if (t.kind == PATTERN_COPY_TO) {
            copying = !copying;
            again = -1;
        } else if (t.kind == PATTERN_DUPLICATE) {
            copying = false;
            again = -1;
            full = g.free < 0;
            if (!full) copy(uint8_t(g.free), add);
        } else if (copying) {  // a slot, copied to: an unused one at once (§22, E3)
            if (t.a == g.active)
                again = -1;  // never onto itself
            else if ((g.used >> t.a & 1) && again != t.a)
                again = t.a;
            else
                copy(t.a, add);
        } else {
            // ⚠ As on the page (the build's reading, Kenny's to rule): playing, a slot shows that
            // pattern and what plays does not change; stopped, it chooses it, as pattern + key n.
            if (t.a != g.active && !g.playing) add(PI_CMD_PATTERN, 0, 0, t.a);
            shown = t.a != g.active && g.playing && t.a != shown ? int(t.a) : -1;
        }
        return s;
    }
    // esc: a step back. A chain can bring what plays to the pattern shown (`active`): then that is
    // not a step. False when there is nothing of ours to let go.
    bool back(int active = -1) {
        full = false;
        if (copying) {
            copying = false;
            again = -1;
        } else if (shown >= 0 && shown != active)
            shown = -1;
        else
            return false;
        return true;
    }

   private:
    template <class Add>
    void copy(uint8_t to, Add add) {
        add(PI_CMD_COPY, 0, 0, to);
        copying = false;
        again = -1;
        shown = to;
    }
};

// The head's line. ⚠ The words are the canvas's (EdRack), or the build's where it has none.
inline void patternWords(const PatternPicture* g, const PatternHand& h, char* out, size_t cap) {
    if (!g)
        std::snprintf(out, cap, "no Rhythm beside me");
    else if (h.full)
        std::snprintf(out, cap, "all 16 slots are used");
    else if (h.copying && h.again >= 0)
        std::snprintf(out, cap, "%d is used: press it again", h.again + 1);
    else if (h.copying)
        std::snprintf(out, cap, "copy %d to: choose a slot", g->active + 1);
    else if (g->p != g->active)
        std::snprintf(out, cap, "showing %d \xC2\xB7 %d %s", g->p + 1, g->active + 1,
                      g->playing ? "plays" : "is active");
    else
        std::snprintf(out, cap, "pattern %d \xC2\xB7 %d step%s", g->p + 1, g->length,
                      g->length == 1 ? "" : "s");
}

}  // namespace pi
