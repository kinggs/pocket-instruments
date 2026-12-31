// The pattern, every sound at once, for the module beside Rhythm (issue 5; D177, D187, D190, D213,
// D218, D222; ENGINE.md §22): what it shows, where it answers and what a press sends. No Rack, no drawing
// and no thread is here, so rack/test/pattern.cpp holds all of it on the native core; Pattern.cpp
// draws it and passes the presses on. web/patterns.mjs is the page's half of the same rules.
//
// SPDX-License-Identifier: MIT
#pragma once

#include <cstdint>
#include <cstdio>

#include "choosing.hpp"
#include "handoff.hpp"
#include "pi_engine.h"
#include "taking.hpp"

namespace pi {

// ---- What is shown. ----

struct PatternPicture : ChainShown {
    uint8_t chosen;            // the sound
    uint16_t rows[PI_TRACKS];  // the rows of the pattern that plays; bit s: step s is on
    uint8_t length;
    int step;          // the playhead, or -1
    uint32_t held;     // the keys down
    uint8_t heard;     // the effect heard, 1 to 16, or 0
    uint16_t through;  // bit t: sound t goes through the effects
    uint8_t
        gesture;  // what `pattern` has begun on Rhythm (GestureState): not the view's, Rhythm says it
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

   public:
    // `snap` may be null: no snapshot yet.
    void read(const uint8_t* v, uint32_t seen, const uint8_t* snap, uint32_t snapSeen,
              PatternPicture& g) {
        // Snapshot version 5 (ENGINE.md §21; core/src/snapshot_layout.rs), as web/patterns.mjs.
        const uint32_t WRITTEN = 92, BLOCKS = 272;
        g.ChainShown::read(v);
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
        g.step = g.playing && (flags & PI_VIEW_FLAG_STEP) ? int(v[PI_VIEW_STEP] & 15) : -1;
        g.heard = v[PI_VIEW_HEARD];
        g.through = u16(v + PI_VIEW_FX_SOUNDS);
    }
};

// The next free pattern for a copy of `source`: the first unused after it, 1 following 16, or -1.
inline int patternFree(const PatternPicture& g, int source) {
    for (int i = 1; i < 16; i++)
        if (!(g.used >> (source + i) % 16 & 1)) return (source + i) % 16;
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

// `finish`: `pattern` on Rhythm comes up too, by Rhythm's own hold (its KEY_UP is among the commands).
// `clear`: the answer on Rhythm's display goes. `answer`, if any: it stands from now. `ours`: esc had
// something of ours to let go.
struct PatternSent {
    pi_cmd c[4];
    uint32_t n;
    bool finish, clear, ours;
    char answer[56];
};

// D222's holds of `remove`, on every host: its warning, and its clear.
const double REMOVE_WARNS = 0.25, REMOVE_CLEARS = 0.75;

// The hand on the chain line (D222, "The contract"). Rest, New, Adding and Copying: New, and Adding begun
// by `pattern`, are Rhythm's (PatternPicture::gesture), and win; the rest is here. It is not saved: a patch
// opens at Rest. Every time is given, in seconds of whatever clock the caller has.
enum PatternState : uint8_t { STATE_REST, STATE_NEW, STATE_ADDING, STATE_COPYING };
struct PatternHand {
    bool adding = false;   // `+`: each pattern pressed is added
    bool copying = false;  // `copy`, or a place held: a pattern pressed says where to
    int of = -1;           // what is copied: fixed when Copying begins
    int again = -1;        // a used pattern pressed once: the second press copies over it
    // The mouse button is down on a place: where it went down, where it is, and whether it has left the
    // first. Or on `remove`, and whether it warns.
    int down = -1, to = -1;
    bool left = false, removing = false, warns = false;
    double since = 0;  // when the button went down
    uint32_t held = 0;

    PatternState state(const PatternPicture& g) const {
        return g.gesture == GESTURE_NEW                ? STATE_NEW
               : g.gesture == GESTURE_ADDING || adding ? STATE_ADDING
               : copying                               ? STATE_COPYING
                                                       : STATE_REST;
    }
    // `remove` does nothing now, and is drawn so.
    bool dim(const PatternPicture& g) const {
        PatternState s = state(g);
        return s == STATE_NEW || s == STATE_COPYING || g.lineLen <= 1;
    }

    // Each frame, and before each press: what has ended, and what has been held long enough.
    PatternSent follow(const PatternPicture& g, double t) {
        PatternSent s = {};
        if (g.gesture) {  // `pattern` went down on Rhythm: a copy is dropped, and a place down
            choose(false, false);
            down = to = -1;
        }
        // A key that gives the grid a meaning of its own has gone down on Rhythm: finished, or cancelled.
        uint32_t own = g.held & KeyTaker::OWN & ~(1u << PI_KEY_PATTERN), now = own & ~held;
        held = own;
        if (now && (adding || copying)) end(s, g);
        if (down >= g.lineLen) down = to = -1;
        if (down >= 0 && !left && t - since >= PLACE_HELD) {
            choose(false, true);
            of = g.line[down];
            down = to = -1;  // its lifting does nothing
        }
        if (removing && dim(g)) removing = false;
        warns = removing && t - since >= REMOVE_WARNS;
        if (removing && t - since >= REMOVE_CLEARS) {
            removing = warns = false;
            if (state(g) == STATE_ADDING) end(s, g);
            add(s, PI_CMD_PATTERN, 0, 0, g.active);
            std::snprintf(s.answer, sizeof s.answer, "cleared to pattern %d", g.active + 1);
        }
        return s;
    }
    // The button goes down at `t`, after follow().
    PatternSent press(PatternTarget at, const PatternPicture& g, double t) {
        PatternSent s = {};
        PatternState now = state(g);
        if (at.kind == PATTERN_CELL) {
            // D198: this and nothing else. The core chooses the row, flips the step and says whether
            // it is heard.
            add(s, PI_CMD_CELL, at.a, at.b, g.active);
        } else if (at.kind == PATTERN_SOUND) {
            // The finger sound + key n (§22, E7). With bpm held key n is a volume; a key already
            // down has nothing to press; sound already held stays held.
            bool sound = g.held >> PI_KEY_SOUND & 1;
            if ((g.held >> PI_KEY_BPM & 1) || (g.held >> at.a & 1)) return s;
            if (!sound) add(s, PI_CMD_KEY_DOWN, PI_KEY_SOUND, 0, 0);
            add(s, PI_CMD_KEY_DOWN, at.a, 0, 0);
            add(s, PI_CMD_KEY_UP, at.a, 0, 0);
            if (!sound) add(s, PI_CMD_KEY_UP, PI_KEY_SOUND, 0, 0);
        } else if (at.kind == PATTERN_PLACE && now != STATE_REST) {
            number(s, at.a, g);
        } else if (at.kind == PATTERN_PLACE) {
            s.clear = true;
            if (at.a == g.lineLen) choose(true, false);  // `+`
            if (at.a >= g.lineLen) return s;             // past it, nothing
            down = to = at.a;                            // a tap, a drag or a hold is known later
            left = false;
            since = t;
        } else if (at.kind == PATTERN_COPY && now != STATE_REST) {
            end(s, g);
        } else if (at.kind == PATTERN_COPY) {
            s.clear = true;
            choose(false, true);
            of = g.pickLen ? g.line[g.pick] : g.active;  // a range's first
        } else if (at.kind == PATTERN_REMOVE && !dim(g)) {
            s.clear = removing = true;
            since = t;
        }
        return s;
    }
    void drag(float x, const PatternPicture& g) {
        if (down < 0) return;
        to = patternDragAt(x, g.lineLen);
        left = left || to != down;
    }
    // The button comes up, after follow(): so a hold no frame saw is one all the same.
    PatternSent release(const PatternPicture& g) {
        PatternSent s = {};
        if (down >= 0 && g.lineLen == 1) {
            std::snprintf(s.answer, sizeof s.answer, "only one place. Press + to add");
        } else if (down >= 0) {
            // Once, and the same again lets go: the engine decides that, never this picture (D214 item 1).
            add(s, PI_CMD_LOOP, uint8_t(down < to ? down : to), uint8_t(down < to ? to : down), 1);
        } else if (removing && !warns) {
            // The engine knows what is looped (D214 item 7). While Adding it is the last place, so a
            // loop goes first, and the label shows the chain get shorter.
            bool rest = state(g) == STATE_REST;
            if (!rest && g.pickLen) add(s, PI_CMD_LOOP, 0, 0, 0);
            add(s, PI_CMD_REMOVE, 0, 0, 0);
            if (rest && g.pickLen > 1)
                std::snprintf(s.answer, sizeof s.answer, "took them out. Patterns kept");
            else if (rest) {
                int p = g.line[g.pickLen ? g.pick : g.lineLen - 1] + 1;
                std::snprintf(s.answer, sizeof s.answer, "took out %d. Pattern %d is kept", p, p);
            }
        }
        drop();
        return s;
    }
    // Pattern n + 1, by a key on Rhythm while something waits here (taking.hpp).
    PatternSent key(int n, const PatternPicture& g) {
        PatternSent s = {};
        if (!g.gesture) number(s, n, g);  // or it is a finger, and the core has it already
        return s;
    }
    // esc: a place down or a drag is dropped; else what waits is finished, or a copy cancelled.
    PatternSent back(const PatternPicture& g) {
        PatternSent s = {};
        s.ours = down >= 0 || removing || state(g) != STATE_REST;
        if (state(g) != STATE_REST) end(s, g);
        drop();
        return s;
    }
    Taking taking(const PatternPicture& g) const {
        PatternState s = state(g);
        if (g.gesture || s == STATE_REST) return Taking{TAKING_NOTHING, -1, -1, -1};
        return s == STATE_ADDING ? Taking{TAKING_ADD, -1, -1, -1}
                                 : Taking{TAKING_COPY, patternFree(g, of), again, of};
    }
    Grip grip() const {
        bool drag = down >= 0 && left;
        return Grip{!drag ? -1 : down < to ? down : to, !drag ? -1 : down < to ? to : down, warns};
    }

   private:
    void drop() {
        down = to = -1;
        left = removing = warns = false;
    }
    void choose(bool toAdd, bool toCopy) {
        adding = toAdd;
        copying = toCopy;
        again = -1;
    }
    // Finish, or cancel: to Rest with no answer.
    void end(PatternSent& s, const PatternPicture& g) {
        if (g.gesture) {
            add(s, PI_CMD_KEY_UP, PI_KEY_PATTERN, 0, 0);
            s.finish = true;
        }
        s.clear = true;
        choose(false, false);
    }
    void number(PatternSent& s, int n, const PatternPicture& g) {
        PatternState now = state(g);
        if (g.gesture) {  // a finger on that key
            add(s, PI_CMD_KEY_DOWN, uint8_t(n), 0, 0);
            add(s, PI_CMD_KEY_UP, uint8_t(n), 0, 0);
        } else if (now == STATE_ADDING) {
            add(s, PI_CMD_CHAIN, 0, 0, uint32_t(n));
        } else if (now == STATE_COPYING && n == of) {
            end(s, g);
        } else if (now == STATE_COPYING && (g.used >> n & 1) && again != n) {
            again = n;
        } else if (now == STATE_COPYING) {
            add(s, PI_CMD_COPY_FROM, uint8_t(of), 0, uint32_t(n));  // D215
            bool in = g.has(n), full = g.lineLen >= 16;
            if (!in && !full) add(s, PI_CMD_CHAIN, 0, 0, uint32_t(n));
            std::snprintf(s.answer, sizeof s.answer, "copied %d to %d%s", of + 1, n + 1,
                          in     ? ""
                          : full ? ". Chain is full"
                                 : " and added it");
            choose(false, false);
        }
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

enum PlaceKind : uint8_t { PLACE_EMPTY, PLACE_PATTERN, PLACE_PLUS, PLACE_NUMBER };
struct PatternPlace {
    PlaceKind kind;
    uint8_t pattern;
    bool lit, frame, dark;  // dark: outside the loop, so it does not play
    // While choosing (D222, "What is lit"), the line is patterns 1 to 16: in the chain on show, the next
    // free one of a copy, and a used one that asks.
    bool in, free, sure;
};
// `turn`: the flicker's (pi::patternFlicker), for the place that plays next while something waits.
// Under a drag, the places it is over are shown as the loop they would be.
inline PatternPlace patternPlace(const PatternPicture& g, const PatternHand& h, int i, bool turn) {
    PatternPlace l = {PLACE_EMPTY, 0, false, false, false, false, false, false};
    PatternState now = h.state(g);
    if (now != STATE_REST) {
        bool copy = now == STATE_COPYING;
        l.kind = PLACE_NUMBER;
        l.pattern = uint8_t(i);
        l.lit = g.used >> i & 1;
        l.in = g.has(i);
        l.frame = !copy && g.active == i;
        l.free = copy && patternFree(g, h.of) == i;
        l.sure = copy && h.again == i;
    } else if (i < g.lineLen) {
        l.kind = PLACE_PATTERN;
        l.pattern = g.line[i];
        Grip drag = h.grip();
        int first = drag.first >= 0 ? drag.first : g.pick;
        int last = drag.first >= 0 ? drag.last : g.pick + g.pickLen - 1;
        l.dark = (drag.first >= 0 || g.pickLen) && (i < first || i > last);
        l.lit = !l.dark && (!g.moving || i != g.then || turn);
        l.frame = g.place == i;
    } else if (i == g.lineLen) {
        l.kind = PLACE_PLUS;
    }
    return l;
}

// The module's head: the pattern whose steps these are. What to do next is Rhythm's display's to say.
inline void patternWords(const PatternPicture* g, char* out, size_t cap) {
    if (!g)
        std::snprintf(out, cap, "no Rhythm beside me");
    else
        std::snprintf(out, cap, "pattern %d \xC2\xB7 %d step%s", g->active + 1, g->length,
                      g->length == 1 ? "" : "s");
}

}  // namespace pi
