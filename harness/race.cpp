// P6, the ThreadSanitizer half: the core on an audio thread while a second thread edits the
// pattern, presses keys and moves sliders (ABI 4), loads snapshots, and takes snapshots and
// views, through rack/src/handoff.hpp, which is the same file the Rack module uses.
//
//   race <fixtures dir> <out file> [mode] [idle]    exits 0 only if nothing went wrong
//
// `idle` is microseconds the audio thread sleeps between blocks. 0 runs it flat out, which
// crowds the most blocks against each edit. A real callback is idle most of the time, so a
// burst from the other thread lands whole inside one block: 50 runs it that way.
//
// Four checks, each independent of the others:
//   1. ThreadSanitizer reports nothing (it exits 66 itself when it does).
//   2. Every snapshot the second thread takes is whole: a private engine loads it (the CRC).
//   3. Nothing is lost or reordered: the second thread keeps a model engine, gives it every
//      edit and load in the order it sent them, and after each round the published snapshot
//      must be the model's, byte for byte.
//   4. (Issue 325) After each round the audio thread's view has the keys, write mode, playing, the
//      chosen sound and the caps the messages make, and its snapshot saves again as the same bytes.
// Since ABI 4 the messages include keys and sliders (ENGINE.md §13), which reach the pattern
// through the workflow: the model is pressed the same keys in the same order. And the audio
// thread hands a view out after every block, the way a module's drawing thread will get it;
// the second thread reads each one and holds it to what a view can be (check 2's kind).
// Since issue 325 the second thread also records sliders (section 20, D188): write held, a slider
// moved, the beat playing. Which steps arrive meanwhile is the audio thread's pace, so the model
// stays the reading in which none did, and Allowed keeps, for each step, every pair the rule could
// have left there; check 3 holds each step to that, and every other byte to the model as before.
// (Pull request 319 built the recording and let write go before each slider move here, since the
// model could not say which steps took a value. So from c67a9fc to issue 325 nothing was recorded
// under a race. docs/PROOFS.md, P6, has the bar and the result.)
// Since issue 5 (D187 item 3) a third thread reads the snapshots too, as the pattern module's drawing
// does beside the thread that saves: through pi::Shared, whose readers take turns. Every one it reads
// must be whole (check 2, by an engine of its own), and the sanitizer says if two ever overlap.
// At the end each fixture's pattern is entered as edits while the core plays, and the
// snapshot taken is written to <out file>. The Makefile then looks for those bytes in the
// Node report: the wasm host loaded the same snapshot and gave that fixture's trace.
//
// What the sanitizer cannot see: the core is Rust, and stable Rust cannot be built with
// ThreadSanitizer. So every call into the core goes through Core below, which touches one
// plain byte first: a write for a call that changes the engine, a read for one that does
// not. Two threads in the core at once then race on that byte, where the sanitizer looks.
//
// The modes other than `safe` are faults put in on purpose, to show each check can fail:
//   two-buffers   ENGINE.md §8 as first written: two buffers and an atomic index
//   direct-save   the second thread calls pi_save on the live engine
//   split-load    a load travels on its own channel, beside the edits rather than among them
//   drop-edit     the audio thread loses one edit in a thousand
//   torn          one published snapshot in five hundred has a bit flipped
//   torn-view     one view in five hundred is handed over with its volume byte cleared
//   bare-slider   a slider's value goes to the audio thread beside the queue, in a plain variable
//   loose-slider  the same in an atomic: no data race, but the audio thread may read a value
//                 newer than the message, one moved after write came up. It starts on a queue
//                 six blocks after it last found it empty, so that it is behind in every run
//   bare-reader   a third thread reads the snapshots without the lock the two readers share
//   lost-end      the audio thread drops the end of a slider's drag (D193): the recording outlives
//                 the drag, and the steps after it take the resting value
//
// SPDX-License-Identifier: MIT
#include "fixture.hpp"

#include "../rack/src/handoff.hpp"

#include <algorithm>
#include <atomic>
#include <chrono>
#include <filesystem>
#include <map>
#include <thread>

enum Mode {
    SAFE,
    TWO_BUFFERS,
    DIRECT_SAVE,
    SPLIT_LOAD,
    DROP_EDIT,
    TORN,
    TORN_VIEW,
    BARE_SLIDER,
    LOOSE_SLIDER,
    BARE_READER,
    LOST_END
};

// Since ABI 16 (ENGINE.md section 21) a snapshot is as long as pi_save says, up to
// PI_SNAPSHOT_SIZE: the length travels with the bytes, and only that many are compared.
struct Snap {
    uint8_t b[PI_SNAPSHOT_SIZE];
    uint32_t len = 0;
    bool operator==(const Snap& o) const { return len == o.len && std::memcmp(b, o.b, len) == 0; }
};
// What the audio thread hands over: the snapshot, and how far through the second thread's
// messages it had got when it took it. Without the counts the second thread cannot know
// whether a snapshot holds its last edit.
struct Published {
    Snap snap;
    uint32_t edits, loads;
};
// ENGINE.md §14: what the drawing thread is handed.
struct Seen {
    uint8_t b[PI_VIEW_SIZE];
};

// Where a snapshot keeps what the recording check reads (ENGINE.md section 21, version 5; the
// table is core/src/snapshot_layout.rs). The harness's own reading, not the core's.
static uint16_t u16_at(const uint8_t* b) { return uint16_t(b[0] | b[1] << 8); }
struct Layout {
    static const uint32_t CHOSEN = 22, SLIDERS = 24, WRITTEN = 92, CHAIN_LEN = 94, CHAIN = 96,
                          BLOCKS = 272;
    static const uint32_t KEEPS = 304, VALUES = 336, LENGTH = 1360;  // from a pattern's block

    // Pattern p's block, or null if the snapshot does not write it (a cleared pattern).
    static const uint8_t* block(const Snap& s, uint32_t p) {
        uint32_t written = u16_at(s.b + WRITTEN), at = BLOCKS;
        if (!(written >> p & 1)) return nullptr;
        for (uint32_t i = 0; i < p; i++) at += (written >> i & 1) * PI_SNAPSHOT_PATTERN;
        return s.b + at;
    }
    static uint32_t active(const Snap& s) {
        // Every entry of the chain is one pattern: no pattern key is pressed here, and only the
        // active pattern is added (ABI 22). Were they to differ, the audio thread's pace would
        // choose the pattern edited.
        for (uint32_t i = 1; i < s.b[CHAIN_LEN]; i++)
            if (s.b[CHAIN + i] != s.b[CHAIN]) die("race.cpp expects a chain of one pattern");
        return s.b[CHAIN];
    }
};

// What one step keeps: nothing, or a pair.
struct Kept {
    bool keeps;
    uint16_t v[2];
    bool operator==(const Kept& o) const {
        return keeps == o.keeps && v[0] == o.v[0] && v[1] == o.v[1];
    }
};
static Kept kept_at(const uint8_t* block, uint32_t t, uint32_t st) {
    if (!block) return Kept{false, {0, 0}};
    const uint8_t* v = block + Layout::VALUES + 4 * (16 * t + st);
    return Kept{bool(u16_at(block + Layout::KEEPS + 2 * t) >> st & 1), {u16_at(v), u16_at(v + 2)}};
}

// Section 20, "designed 2026-12-29" (D188), written from the document: what a recording may have
// left in each step, whichever steps arrived. `sent` follows each message, told the model's
// snapshot and view before and after it; the model itself never has a step arrive.
struct Allowed {
    // Every pair a step may keep now, by (pattern, track, step). A step not here keeps what the
    // model's does. Each step alone: that two neighbours could not both hold what they do, given
    // the order steps arrive in, is not caught.
    std::map<uint32_t, std::vector<Kept>> steps;
    uint8_t rec = 0;                     // the sliders being recorded: bit 0 A, bit 1 B
    bool write = false, before = false;  // write mode, and what it was before write went down

    static uint32_t at(uint32_t p, uint32_t t, uint32_t st) { return p << 8 | t << 4 | st; }

    // D231: a load ends the recording; write and write mode stay.
    void loaded() {
        steps.clear();
        rec = 0;
    }

    void sent(const pi_cmd& c, const Snap& was, const Snap& now, const Seen& view) {
        uint32_t held = u16_at(view.b + PI_VIEW_HELD) | uint32_t(u16_at(view.b + PI_VIEW_HELD + 2))
                                                            << 16;  // before the message
        bool playing = view.b[PI_VIEW_FLAGS] & PI_VIEW_FLAG_PLAYING;
        uint32_t p = Layout::active(now);

        // The keys' table. When a recording stops is here and nowhere else.
        if (c.type == PI_CMD_KEY_DOWN && c.a == PI_KEY_WRITE && !(held >> PI_KEY_WRITE & 1)) {
            rec = 0;
            before = write;
            write = !write;
        } else if (c.type == PI_CMD_KEY_UP && c.a == PI_KEY_WRITE && (held >> PI_KEY_WRITE & 1))
            rec = 0;  // a key that is not down does not come up: in write mode nothing ends (D199)
        else if (c.type == PI_CMD_PARAM_END)
            rec &= uint8_t(~(1u << c.a));  // D193: that slider alone; write and write mode stay
        else if (c.type == PI_CMD_PARAM && (held >> PI_KEY_WRITE & 1 || write) &&
                 !(held >> PI_KEY_BPM & 1) && playing &&
                 c.value != u16_at(view.b + (c.a ? PI_VIEW_B : PI_VIEW_A))) {
            // D188 item 9, a hold's; since D199 write mode on records too, and stays on.
            if (rec == 0 && (held >> PI_KEY_WRITE & 1)) write = before;
            rec |= uint8_t(1 << c.a);
        }
        // D194: another sound chosen, whichever way (a cell on its row, D198); its sliders have not been moved.
        if (was.b[Layout::CHOSEN] != now.b[Layout::CHOSEN]) rec = 0;

        // What the message itself does to what a step keeps: as today, whatever was recorded.
        // A copy, from the active pattern or (ABI 22, D215) from the one named.
        bool copy = c.type == PI_CMD_COPY || c.type == PI_CMD_COPY_FROM;
        uint32_t source = c.type == PI_CMD_COPY_FROM ? c.a : p;
        if (copy && c.value != source) {
            for (uint32_t i = 0; i < 256; i++) {
                auto from = steps.find(source << 8 | i);
                if (from == steps.end())
                    steps.erase(c.value << 8 | i);
                else
                    steps[c.value << 8 | i] = from->second;
            }
        } else if (copy) {
            // Onto itself: nothing.
        } else if (c.type == PI_CMD_KEEP || (c.type == PI_CMD_STEP && c.value == 0)) {
            steps.erase(at(p, c.a, c.b));  // a pair set, or forgotten
        } else {
            // A grid key in write mode, or a cell: the step it put on keeps the hand, or off, forgets.
            const uint8_t *a = Layout::block(was, p), *b = Layout::block(now, p);
            for (uint32_t t = 0; t < 16; t++) {
                uint32_t moved = (a ? u16_at(a + 2 * t) : 0u) ^ (b ? u16_at(b + 2 * t) : 0u);
                for (uint32_t st = 0; moved >> st; st++)
                    if (moved >> st & 1) steps.erase(at(p, t, st));
            }
        }
        arrive(now);
    }

    // Any step may arrive now, or none: the pseudo-code of section 20, for each it could be.
    void arrive(const Snap& now) {
        if (rec == 0) return;
        uint32_t p = Layout::active(now), t = now.b[Layout::CHOSEN];
        const uint8_t* b = Layout::block(now, p);
        if (!b) return;
        uint16_t own[2] = {u16_at(now.b + Layout::SLIDERS + 4 * t),
                           u16_at(now.b + Layout::SLIDERS + 4 * t + 2)};
        for (uint32_t st = 0; st < b[Layout::LENGTH]; st++) {
            if (!(u16_at(b + 2 * t) >> st & 1)) continue;
            auto& may =
                steps.emplace(at(p, t, st), std::vector<Kept>{kept_at(b, t, st)}).first->second;
            for (size_t i = 0, n = may.size(); i < n; i++) {
                Kept k = may[i];
                for (int s = 0; s < 2; s++)
                    if (!k.keeps || rec >> s & 1) k.v[s] = own[s];
                k.keeps = true;
                if (std::find(may.begin(), may.end(), k) == may.end()) may.push_back(k);
            }
        }
    }

    // Holds the audio thread's snapshot to this. Puts each pair it may keep into `want`, the
    // model's, so that the rest can be compared byte for byte, and goes on from what was found.
    // Returns how many steps kept something they may not; `took` counts the recorded ones.
    uint64_t settle(const Snap& got, Snap& want, uint64_t& took) {
        uint64_t strayed = 0;
        for (auto it = steps.begin(); it != steps.end();) {
            uint32_t p = it->first >> 8, t = it->first >> 4 & 15, st = it->first & 15;
            const uint8_t *g = Layout::block(got, p), *w = Layout::block(want, p);
            Kept k = kept_at(g, t, st), plain = kept_at(w, t, st);
            if (std::find(it->second.begin(), it->second.end(), k) == it->second.end()) strayed++;
            if (g && w) {
                uint8_t* to = want.b + (w - want.b);
                uint32_t bits = Layout::KEEPS + 2 * t + st / 8,
                         v = Layout::VALUES + 4 * (16 * t + st);
                to[bits] = uint8_t((to[bits] & ~(1u << st % 8)) | (g[bits] & 1u << st % 8));
                std::memcpy(to + v, g + v, 4);
            }
            if (k == plain)
                it = steps.erase(it);
            else {
                took += !(k == it->second[0]);  // [0]: what it kept when the round began
                it->second.assign(1, k);
                ++it;
            }
        }
        return strayed;
    }
};

// What the second thread sends: an edit, or "load the next snapshot in `loads`", in one
// queue so that the order is the order they were sent in.
struct Msg {
    bool load;
    pi_cmd cmd;
};

// The engine. See the note above on why every call touches `mark`.
struct Core {
    std::vector<uint64_t> mem;
    pi_engine* e;
    char mark = 0;
    Core(uint32_t rate, uint32_t seed) : mem((pi_size() + 7) / 8) {
        e = pi_init(mem.data(), uint32_t(mem.size() * 8), rate, seed);
        if (!e) die("pi_init refused good memory");
    }
    // A second engine in the state this one is in: the model's two readings of a bpm release
    // (Other::edit). The engine is plain memory the caller owns (ENGINE.md §8) and this one
    // holds no pointer (no sample, no delay line is lent here), so a copy of the bytes is a
    // whole engine; pi_init puts it at the start of the memory it is given.
    Core(const Core& o) : mem(o.mem), e(reinterpret_cast<pi_engine*>(mem.data())) {}
    Core& operator=(const Core& o) {
        mem = o.mem;
        e = reinterpret_cast<pi_engine*>(mem.data());
        return *this;
    }
    void changes() { mark = char(mark + 1); }
    void reads() const {
        volatile char seen = mark;
        (void)seen;
    }
    uint32_t process(uint32_t frames, const pi_cmd* cmds, uint32_t n, pi_event* ev, uint32_t cap) {
        changes();
        return pi_process(e, frames, cmds, n, ev, cap, nullptr, PI_AUDIO_NONE);
    }
    int32_t load(const Snap& s) {
        changes();
        return pi_load(e, s.b, s.len);
    }
    void save(Snap& s) const {
        reads();
        s.len = pi_save(e, s.b, PI_SNAPSHOT_SIZE);
        if (s.len < PI_SNAPSHOT_SIZE_MIN) die("pi_save");
    }
    uint32_t generation() const {
        reads();
        return pi_generation(e);
    }
    void view(Seen& v) const {
        reads();
        if (pi_view(e, v.b, PI_VIEW_SIZE) != PI_VIEW_SIZE) die("pi_view");
    }
    uint32_t dropped() const {
        reads();
        return pi_dropped(e);
    }
};

// The snapshots, and the door the fault bare-reader goes in by.
struct Saved : pi::Shared<Published> {
    const Published* unlocked() { return newest.latest(); }
};

struct Shared {
    Mode mode;
    Core core{48000, 1};
    pi::Queue<Msg, 1024> msgs;
    pi::Queue<Snap, 8> loads;  // the bytes a `load` message refers to, in the same order
    Saved saved;               // the audio thread's snapshots, for the other threads
    pi::Latest<Seen> seen;     // and its views
    pi::Latest<Snap> inbox;    // split-load only
    Published two[2];          // two-buffers only
    std::atomic<int> twoIndex{0};
    std::atomic<uint32_t> edits{0},
        loadsDone{0};                     // direct-save only: the counts, without a snapshot
    uint32_t bare[2] = {};                // bare-slider only: where the sliders are
    std::atomic<uint32_t> loose[2] = {};  // loose-slider only
    std::atomic<bool> stop{false};
    int idle = 0;
    uint64_t blocks = 0, publishes = 0;  // the audio thread's; read after join
    uint64_t drawn = 0, drawnTorn = 0;   // the third thread's reads; read after join
    uint64_t recorded = 0;               // its blocks in which a step that arrived took a slider
    explicit Shared(Mode m) : mode(m) {}
};

static void audio(Shared& s) {
    Core& core = s.core;
    pi_event ev[256];
    pi_cmd play = pi_cmd{0, PI_CMD_PLAY, 0, 0, 0, 1};
    core.process(1, &play, 1, ev, 256);
    uint32_t edits = 0, loads = 0, generation = core.generation();
    bool dirty = true, held = false;
    int behind = 0;  // loose-slider only: blocks before the queue is read again
    Msg hold{};
    Snap snap;

    while (!s.stop.load(std::memory_order_acquire)) {
        // A block. A real host has room for only so many commands in one; two here, so that
        // a burst of edits spreads over several blocks and several publishes.
        if (s.idle)
            std::this_thread::sleep_for(
                std::chrono::microseconds(s.idle));  // idle, then the callback
        pi_cmd cmds[2];
        uint32_t n = 0;
        if (behind > 0) behind--;
        while (behind == 0) {
            Msg m;
            if (held) {
                m = hold;
                held = false;
            } else if (n == 2)
                break;
            else if (!s.msgs.pop(m)) {
                if (s.mode == LOOSE_SLIDER) behind = 6;
                break;
            }
            if (m.load) {
                // A load happens between blocks. If this block already has edits before it,
                // it waits for the next one: pi_process cannot be asked to apply them first.
                if (n > 0) {
                    hold = m;
                    held = true;
                    break;
                }
                if (!s.loads.pop(snap)) die("a load message with no bytes behind it");
                if (core.load(snap) != PI_OK) die("the audio thread was sent a bad snapshot");
                loads++;
                dirty = true;
            } else {
                edits++;
                dirty = true;
                if (s.mode == DROP_EDIT && edits % 1000 == 0) continue;
                if (m.cmd.type == PI_CMD_PARAM_END && s.mode == LOST_END) continue;
                if (m.cmd.type == PI_CMD_PARAM && s.mode == BARE_SLIDER)
                    m.cmd.value = s.bare[m.cmd.a];
                if (m.cmd.type == PI_CMD_PARAM && s.mode == LOOSE_SLIDER)
                    m.cmd.value = s.loose[m.cmd.a].load(std::memory_order_relaxed);
                cmds[n++] = m.cmd;
            }
        }
        uint32_t from = core.generation();
        core.process(64, cmds, n, ev, 256);
        s.blocks++;
        // With no message in the block, only a step that arrived can move the generation: the
        // lane's write (section 17), and fx is never held here, or a recorded slider's (20).
        if (n == 0 && core.generation() != from) s.recorded++;
        // The view, after every block: pi_view on this thread, the copy handed over.
        core.view(s.seen.write());
        if (s.mode == TORN_VIEW && s.blocks % 500 == 0) s.seen.write().b[PI_VIEW_VOLUME] = 0;
        s.seen.publish();
        if (s.mode == SPLIT_LOAD)
            if (const Snap* in = s.inbox.take()) {
                if (core.load(*in) != PI_OK) die("the audio thread was sent a bad snapshot");
                loads++;
                dirty = true;
            }

        // ENGINE.md §8: publish when what a snapshot would hold has changed. Here also when
        // a message was taken that changed nothing, so the counts reach the other thread.
        uint32_t g = core.generation();
        if (g != generation || dirty) {
            generation = g;
            dirty = false;
            s.publishes++;
            if (s.mode == TWO_BUFFERS) {
                int next = 1 - s.twoIndex.load(std::memory_order_relaxed);
                core.save(s.two[next].snap);
                s.two[next].edits = edits;
                s.two[next].loads = loads;
                s.twoIndex.store(next, std::memory_order_release);
            } else if (s.mode == DIRECT_SAVE) {
                s.edits.store(edits, std::memory_order_release);
                s.loadsDone.store(loads, std::memory_order_release);
            } else {
                Published& p = s.saved.write();
                core.save(p.snap);
                if (s.mode == TORN && s.publishes % 500 == 0) p.snap.b[40] ^= 1;
                p.edits = edits;
                p.loads = loads;
                s.saved.publish();
            }
        }
    }
    if (core.dropped() != 0) die("events were dropped");
}

// The third thread: the pattern module's drawing, which wants the newest snapshot and no more.
static void draw(Shared& s) {
    Core own(48000, 1);
    Published p{};
    while (!s.stop.load(std::memory_order_acquire)) {
        bool got = false;
        if (s.mode == BARE_READER) {
            const Published* q = s.saved.unlocked();
            if ((got = q)) p = *q;
        } else
            got = s.saved.read([&](const Published& q) { p = q; });
        if (got) {
            s.drawn++;
            if (own.load(p.snap) != PI_OK) s.drawnTorn++;
        }
        std::this_thread::sleep_for(std::chrono::microseconds(100));
    }
}

// The second thread: what a UI and a saver do between them.
struct Other {
    Shared& s;
    // The model: every state the audio thread's engine may be in, given the messages sent. One,
    // but for a bpm release: D130 makes it the preset's step when bpm was down under half a
    // second of the engine's frames and nothing used it, and the frames between two messages
    // are the audio thread's to count, which runs blocks whether or not a message waits. So at
    // each bpm release the model keeps both: a press, and a hold of half a second. A round
    // passes if the snapshot is any model's, and that one goes on. (Until issue 169 there was
    // one model, a frame a message, which a slow second thread proved wrong: issue 139's
    // 2 to 10 rounds in 6 400, and after bpm was pressed only as a used hold, one round in
    // some hundred runs, when the grid key that should have used it was already down.)
    // Since issue 325 the model plays when the audio thread does, so that a slider moved with write
    // down does to write mode what it does there; but on edges, and none is ever sent, so no step
    // arrives in it and it records nothing. (Until then it was stopped while the other played.)
    std::vector<Core> models{Core{48000, 1}};
    Core checker{48000, 1};
    uint32_t pushedEdits = 0, pushedLoads = 0, x = 2463534242u;
    Allowed allowed;
    Snap plain;   // the model's snapshot after the last message
    Seen last{};  // the last view taken
    uint64_t reads = 0, torn = 0, wrong = 0, rounds = 0, views = 0, holds = 0;
    uint64_t strayed = 0, modes = 0, reloads = 0, took = 0, gestures = 0;
    uint64_t outlived = 0;  // drags let go after which a step still took the slider (D193)
    explicit Other(Shared& shared) : s(shared) {
        pi_cmd start[2] = {pi_cmd{0, PI_CMD_SOURCE, 0, 0, 0, PI_SOURCE_EDGES},
                           pi_cmd{0, PI_CMD_PLAY, 0, 0, 0, 1}};
        pi_event ev[4];
        models[0].process(1, start, 2, ev, 4);
        models[0].save(plain);
    }

    uint32_t rnd() {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        return x;
    }

    bool read(Published& out) {
        if (s.mode == TWO_BUFFERS)
            out = s.two[s.twoIndex.load(std::memory_order_acquire)];
        else if (s.mode == DIRECT_SAVE) {
            out.edits = s.edits.load(std::memory_order_acquire);
            out.loads = s.loadsDone.load(std::memory_order_acquire);
            s.core.save(out.snap);
        } else {
            if (!s.saved.read([&](const Published& p) { out = p; })) return false;
        }
        reads++;
        if (checker.load(out.snap) != PI_OK) torn++;
        look();
        return true;
    }

    // A view has no checksum, so hold it to what any view is: a volume and a chosen sound in
    // range, no key past 22, its zero bytes zero, and the grid's rows as ENGINE.md §14 gives
    // them (a bar is one key; with bpm held the field is the volume's row). 55 is the effect
    // heard, 0 to 16 (§17). Since ABI 10, 48 to 54 are the weave's (§16): a cloth of fewer
    // than sixteen steps has no step older than its first, at most sixteen tracks have fired
    // on a step, and none unless a step has arrived since play.
    // Since ABI 15, 30 and 31 are `ext` (§14, designed 2026-11-25): zero on the table, the
    // only source this harness runs. (Until Session 34 they were held to zero always.)
    // (Until Session 16 all of 48 to 63 were zero; until Session 21, 60 to 63, which are now
    // §20's second mark, any two u16s; until Session 14, 48 to 54.)
    void look() {
        const Seen* v = s.seen.take();
        if (!v) return;
        views++;
        last = *v;
        const uint8_t* b = v->b;
        uint32_t held = uint32_t(b[PI_VIEW_HELD]) | uint32_t(b[PI_VIEW_HELD + 1]) << 8 |
                        uint32_t(b[PI_VIEW_HELD + 2]) << 16 | uint32_t(b[PI_VIEW_HELD + 3]) << 24;
        unsigned field = b[PI_VIEW_FIELD] | b[PI_VIEW_FIELD + 1] << 8,
                 bar = b[PI_VIEW_BAR] | b[PI_VIEW_BAR + 1] << 8;
        unsigned volume = b[PI_VIEW_VOLUME];
        bool ok = volume >= 1 && volume <= PI_VOLUME_MAX && b[PI_VIEW_SEL] < PI_TRACKS &&
                  held >> 23 == 0 &&
                  ((b[PI_VIEW_FLAGS] & PI_VIEW_FLAG_EDGES) ||
                   (b[PI_VIEW_EXT] == 0 && b[PI_VIEW_EXT + 1] == 0)) &&
                  (bar & (bar - 1)) == 0 && b[PI_VIEW_LENGTH] >= 1 &&
                  b[PI_VIEW_LENGTH] <= PI_STEPS && b[PI_VIEW_SWING] <= PI_SWING_MAX;
        uint32_t woven = uint32_t(b[PI_VIEW_WOVEN]) | uint32_t(b[PI_VIEW_WOVEN + 1]) << 8 |
                         uint32_t(b[PI_VIEW_WOVEN + 2]) << 16 |
                         uint32_t(b[PI_VIEW_WOVEN + 3]) << 24;
        // Section 16, ABI 18: the cloth's entries past woven are zero, and an entry's effect
        // is 0 to 16 and its density 0 to 16.
        for (uint32_t a = 0; a < PI_VIEW_CLOTH_STEPS; a++) {
            const uint8_t* e = b + PI_VIEW_CLOTH + PI_VIEW_CLOTH_ENTRY * a;
            ok = ok && e[2] <= PI_FX_MAX && e[3] <= PI_STEPS;
            if (a >= woven) ok = ok && e[0] == 0 && e[1] == 0 && e[2] == 0 && e[3] == 0;
        }
        if (!(b[PI_VIEW_FLAGS] & PI_VIEW_FLAG_STEP))
            ok = ok && b[PI_VIEW_SHED] == 0 && b[PI_VIEW_SHED + 1] == 0;
        ok = ok && b[PI_VIEW_HEARD] <= PI_FX_MAX;
        // Section 21, ABI 22: both loops are places of their chains, and so is the next place.
        unsigned chain = b[PI_VIEW_CHAIN_LEN],
                 shown = b[PI_VIEW_NEXT_LEN] ? b[PI_VIEW_NEXT_LEN] : chain;
        ok = ok && b[PI_VIEW_LOOP] + b[PI_VIEW_LOOP_LEN] <= chain && b[PI_VIEW_POS] < chain &&
             b[PI_VIEW_ASK] + b[PI_VIEW_ASK_LEN] <= shown && b[PI_VIEW_THEN] < shown &&
             b[93] == 0 && b[94] == 0 && b[95] == 0;
        // Since D121 (2026-11-26) the bar is the chosen sound with bpm held (it was 0).
        if (held >> PI_KEY_BPM & 1)
            ok = ok && field == (1u << volume) - 1 && bar == 1u << b[PI_VIEW_SEL];
        if (!ok) torn++;
    }

    void edit(const pi_cmd& c) {
        Published scratch;
        if (c.type == PI_CMD_PARAM && s.mode == BARE_SLIDER) s.bare[c.a] = c.value;
        if (c.type == PI_CMD_PARAM && s.mode == LOOSE_SLIDER)
            s.loose[c.a].store(c.value, std::memory_order_relaxed);
        while (!s.msgs.push(Msg{false, c})) read(scratch);  // full: the audio thread will catch up
        pushedEdits++;
        Seen view;
        models[0].view(view);
        pi_event ev[64];
        if (c.type == PI_CMD_KEY_UP && c.a == PI_KEY_BPM) {
            // Both readings of the release: as it comes (a press, if nothing used bpm), and after
            // half a second of frames with nothing sent (a hold).
            size_t n = models.size();
            for (size_t i = 0; i < n; i++) {
                Core held = models[i];
                for (uint32_t f = 0; f < 48000 / 2; f += 4000)
                    held.process(4000, nullptr, 0, ev, 64);
                held.process(1, &c, 1, ev, 64);
                models[i].process(1, &c, 1, ev, 64);
                models.push_back(held);
            }
            if (models.size() > 64) die("the model forked past 64 states");
        } else
            for (Core& m : models) m.process(1, &c, 1, ev, 64);
        // The first model stands for all: they differ in the tempo alone.
        Snap was = plain;
        models[0].save(plain);
        allowed.sent(c, was, plain, view);
        read(scratch);  // a saver may look at any moment
    }

    void load(const Snap& snap) {
        if (s.mode == SPLIT_LOAD) {
            // The channel keeps the newest alone, so the load before this one is taken first. (Until
            // issue 325 `enter` sent two together, and half the runs ended on settle's 20 s limit:
            // the right exit, but not by the check this fault is here for.)
            Published p{};
            while (!read(p) || p.loads != pushedLoads) std::this_thread::yield();
            s.inbox.write() = snap;
            s.inbox.publish();
        } else {
            while (!s.loads.push(snap)) std::this_thread::yield();
            while (!s.msgs.push(Msg{true, pi_cmd{}})) std::this_thread::yield();
        }
        pushedLoads++;
        for (Core& m : models)
            if (m.load(snap) != PI_OK) die("the model refused a snapshot");
        models[0].save(plain);
        allowed.loaded();
    }

    // Wait until the audio thread has taken everything sent, then compare with the model.
    Published settle() {
        Published got{};
        auto give_up = std::chrono::steady_clock::now() + std::chrono::seconds(20);
        while (!read(got) || got.edits != pushedEdits || got.loads != pushedLoads)
            if (std::chrono::steady_clock::now() > give_up) die("the audio thread never caught up");
        // Any state the model allows; that one goes on. A model whose snapshot matches but whose
        // engine differs (frames run, the playhead) differs only in what the next bpm release
        // reads, and both readings of that are kept again.
        // Each step the recording may have reached is held to what it may keep, and put into the
        // model's snapshot; then every byte must be the model's. The four of the CRC are left out
        // where a step was put in: the checker has loaded this snapshot, which reads them.
        size_t match = models.size();
        Allowed found;
        uint64_t bad = 0, more = 0;
        for (size_t i = 0; i < models.size() && match == models.size(); i++) {
            Snap want;
            models[i].save(want);
            bool exact = allowed.steps.empty();
            found = allowed;
            more = 0;
            bad = found.settle(got.snap, want, more);
            if (exact ? want == got.snap
                      : want.len == got.snap.len &&
                            std::memcmp(want.b, got.snap.b, want.len - 4) == 0)
                match = i;
        }
        allowed = found;
        strayed += bad;
        took += more;
        if (match == models.size()) {
            wrong++;
            match = 0;
        } else if (match != 0)
            holds++;
        Core kept = models[match];
        models.assign(1, kept);
        models[0].save(plain);
        allowed.arrive(plain);  // write may still be held, and steps still arriving
        // The last view taken is of the block that published this snapshot, or a later one: with
        // no message since, what it says of the keys and of write mode is what they made it.
        Seen view;
        models[0].view(view);
        const uint8_t flags = PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_WRITE;
        if (std::memcmp(view.b + PI_VIEW_HELD, last.b + PI_VIEW_HELD, 4) != 0 ||
            std::memcmp(view.b + PI_VIEW_A, last.b + PI_VIEW_A, 4) != 0 ||
            ((view.b[PI_VIEW_FLAGS] ^ last.b[PI_VIEW_FLAGS]) & flags) != 0 ||
            view.b[PI_VIEW_SEL] != last.b[PI_VIEW_SEL] ||
            std::memcmp(view.b + PI_VIEW_ASK, last.b + PI_VIEW_ASK, 2) != 0 ||  // no step moves it
            bool(last.b[PI_VIEW_FLAGS] & PI_VIEW_FLAG_WRITE) != allowed.write)
            modes++;
        Snap again;
        if (checker.load(got.snap) != PI_OK) torn++;
        checker.save(again);
        if (!(again == got.snap)) reloads++;
        rounds++;
        return got;
    }

    // One edit or press, as a player or an editor might.
    void any() {
        uint8_t a = uint8_t(rnd() % 16), b = uint8_t(rnd() % 16);
        // Half edits, half what a finger does: any key down or up, a tap, a slider.
        // Any key but fx (ABI 6): held while playing, it lets the steps that arrive
        // write the lane (§17), and when they arrive is the audio thread's pace, which
        // the model, a frame an edit, does not keep. The lane is edited by FX instead.
        // Nor pattern (ABI 16, section 21), for the same reason: the audio thread plays,
        // so a choice there waits for the end of the bar, which the model, with no step
        // arriving, never reaches. Patterns are reached by COPY instead, which does not wait.
        // Bpm is pressed as any key: tapped, held alone over other messages, held over a
        // slider (swing and tempo). Its release, timed in the engine's frames (D130), is
        // the one press whose result the model cannot know, so it keeps both (above).
        // (Issue 139's build pressed bpm only as a used hold, which issue 169 undid.)
        uint8_t key = uint8_t(rnd() % 22);
        if (key == PI_KEY_FX || key == PI_KEY_PATTERN) key = PI_KEY_WRITE;
        uint32_t how = rnd() % 8;
        switch (how) {
            case 4:
                edit(pi_cmd{0, PI_CMD_KEY_DOWN, key, 0, 0, 0});
                break;
            case 5:
                edit(pi_cmd{0, PI_CMD_KEY_UP, key, 0, 0, 0});
                break;
            case 6:
                edit(pi_cmd{0, PI_CMD_KEY_DOWN, key, 0, 0, 0});
                edit(pi_cmd{0, PI_CMD_KEY_UP, key, 0, 0, 0});
                break;
            case 7:
                // With write down while playing, recorded into the steps that arrive (section 20,
                // D188): Allowed says which pairs each may then keep.
                // Or a slider let go (D193), whatever is held and whether or not it was moved.
                if (rnd() % 4 == 0)
                    edit(pi_cmd{0, PI_CMD_PARAM_END, uint8_t(rnd() % 2), 0, 0, 0});
                else
                    edit(pi_cmd{0, PI_CMD_PARAM, uint8_t(rnd() % 2), 0, 0, rnd() % 65536});
                break;
            case 0:
                // A step by an edit, or by a finger on its cell (section 13, D198), which also
                // chooses the row. Now and then of a pattern that is not the active one: nothing.
                if (rnd() % 2)
                    edit(pi_cmd{0, PI_CMD_STEP, a, b, 0, rnd() % 2});
                else
                    edit(pi_cmd{0, PI_CMD_CELL, a, b, 0,
                                (last.b[PI_VIEW_PATTERN] + (rnd() % 8 == 0)) % 16u});
                break;
            case 1:
                // A probability, or (ABI 8) what a step keeps.
                if (rnd() % 4)
                    edit(pi_cmd{0, PI_CMD_PROB, a, b, 0, rnd() % 101});
                else
                    edit(pi_cmd{0, PI_CMD_KEEP, a, b, 0, rnd()});
                break;
            case 2:
                // Swing, or (ABI 6) one of the effects' two edits.
                // Since ABI 16, or the active pattern copied to a slot (section 21), so the
                // snapshots handed over grow to several patterns and shrink back.
                if (rnd() % 2)
                    edit(pi_cmd{0, PI_CMD_SWING, 0, 0, 0, rnd() % 49});
                else if (rnd() % 2)
                    edit(pi_cmd{0, PI_CMD_FX, a, 0, 0, rnd() % 17});
                else if (rnd() % 2)
                    edit(pi_cmd{0, PI_CMD_FXSOUND, a, 0, 0, rnd() % 2});
                else if (rnd() % 2)
                    edit(pi_cmd{0, PI_CMD_COPY, 0, 0, 0, b});
                else  // ABI 22 (D215): from any pattern, onto any, the active one too
                    edit(pi_cmd{0, PI_CMD_COPY_FROM, a, 0, 0, b});
                break;
            default:
                // The pattern's length, or (ABI 22, D214) the chain's places: added, looped, taken
                // out. Only the active pattern is added, so whichever place the audio thread has
                // reached the same pattern plays; what is on show, asked for and saved does not
                // depend on it.
                if (rnd() % 2)
                    edit(pi_cmd{0, PI_CMD_LENGTH, 0, 0, 0, 1 + rnd() % 16});
                else if (rnd() % 2)
                    edit(pi_cmd{0, PI_CMD_CHAIN, 0, 0, 0, Layout::active(plain)});
                else if (rnd() % 3)
                    edit(pi_cmd{0, PI_CMD_LOOP, uint8_t(a % 6), uint8_t(b % 6), 0, rnd() % 4});
                else
                    edit(pi_cmd{0, PI_CMD_REMOVE, 0, 0, 0, 0});
                break;
        }
    }

    // The recording as a player does it (section 20, D188): the beat playing and write held, a
    // slider moved until three steps have arrived, among other edits. The random edits above reach
    // it too, but seldom hold write and move a slider for as long as a step lasts.
    void record() {
        Published scratch;
        gestures++;
        for (uint8_t k : {PI_KEY_BPM, PI_KEY_PLAY, PI_KEY_WRITE})
            edit(pi_cmd{0, PI_CMD_KEY_UP, k, 0, 0, 0});
        Seen v;
        models[0].view(v);
        if (!(v.b[PI_VIEW_FLAGS] & PI_VIEW_FLAG_PLAYING))
            edit(pi_cmd{0, PI_CMD_KEY_DOWN, PI_KEY_PLAY, 0, 0, 0});
        edit(pi_cmd{0, PI_CMD_TEMPO, 0, 0, 0, 300000});  // the fastest: the least time waiting
        for (uint32_t i = 0; i < 8; i++)
            edit(pi_cmd{0, PI_CMD_STEP, v.b[PI_VIEW_SEL], uint8_t(rnd() % 16), 0, 1});
        edit(pi_cmd{0, PI_CMD_KEY_DOWN, PI_KEY_WRITE, 0, 0, 0});
        uint32_t sliders = 1 + rnd() % 3, arrived = 0, step = last.b[PI_VIEW_STEP];
        for (uint32_t i = 0; i < 64 && arrived < 3; i++) {
            uint8_t slider = sliders == 3 ? uint8_t(rnd() % 2) : uint8_t(sliders - 1);
            edit(pi_cmd{0, PI_CMD_PARAM, slider, 0, 0, rnd() % 65536});
            if (rnd() % 8 == 0) any();
            for (uint64_t until = views + 4; views < until;) read(scratch);
            if (last.b[PI_VIEW_STEP] != step) arrived++;
            step = last.b[PI_VIEW_STEP];
            if (i % 8 == 7) settle();  // a save in the middle of a recording
        }
        // D193: the sliders let go, write still down. A step may keep what it took while they were
        // held, so the round is settled first; no step that arrives after that may change.
        edit(pi_cmd{0, PI_CMD_PARAM_END, 0, 0, 0, 0});
        edit(pi_cmd{0, PI_CMD_PARAM_END, 1, 0, 0, 0});
        edit(pi_cmd{0, PI_CMD_PLAY, 0, 0, 0, 1});  // an edit above may have stopped it
        settle();
        // Three steps, by the tick: a pattern one step long never shows another step number.
        auto tick = [&] { return u16_at(last.b) | uint32_t(u16_at(last.b + 2)) << 16; };
        uint32_t from = tick();
        auto give_up = std::chrono::steady_clock::now() + std::chrono::seconds(20);
        while (tick() - from < 3 * PI_TICKS_PER_STEP) {
            if (std::chrono::steady_clock::now() > give_up) die("no step arrived after a drag");
            read(scratch);
        }
        uint64_t before = strayed;
        settle();
        outlived += strayed != before;
        // And quickly: the last moves, write let go, and the hand still moving. What it moves to
        // after write came up must be in no step.
        for (int i = 0; i < 4; i++) {
            edit(pi_cmd{0, PI_CMD_KEY_DOWN, PI_KEY_WRITE, 0, 0, 0});
            for (int j = 0; j < 6; j++)
                edit(pi_cmd{0, PI_CMD_PARAM, uint8_t(rnd() % 2), 0, 0, rnd() % 65536});
            if (i == 3 && rnd() % 2) break;  // or held, into the edits that follow
            edit(pi_cmd{0, PI_CMD_KEY_UP, PI_KEY_WRITE, 0, 0, 0});
            edit(pi_cmd{0, PI_CMD_PARAM, uint8_t(rnd() % 2), 0, 0, rnd() % 65536});
        }
    }

    void churn(int n) {
        Snap kept;
        models[0].save(kept);
        for (int r = 0; r < n; r++) {
            if (r % 5 == 4) {
                // Load, then edit at once: the edit must land on what was loaded.
                load(kept);
                edit(pi_cmd{0, PI_CMD_STEP, uint8_t(rnd() % 16), uint8_t(rnd() % 16), 0, 1});
            }
            for (uint32_t i = 0, count = 1 + rnd() % 8; i < count; i++) any();
            if (r % 50 == 7) record();
            Published got = settle();
            if (r % 11 == 0) kept = got.snap;
        }
    }

    // Enter a fixture's opening pattern over whatever is there, as a player would have to:
    // every step and probability, then swing, length and tempo. Since snapshot version 2
    // (§15) also what the churn left in the sliders, the switches, the volume and the chosen
    // sound: every key let go, volume 12 (pi_init's since D168; 16 until then) and key 1 by
    // their keys, then each track's sliders
    // at their middles and back on code. (Until Session 11 the pattern alone was enough.)
    // Since version 3 (§17) also the whole lane and every sound's fx switch. Since version 4
    // (§20) what every step keeps: each step goes off first, which forgets, then on as the
    // fixture has it, then the fixture's own keeps.
    // Since ABI 16 (section 21) every pattern and the chain first: a load of pi_init's, through
    // the queue like any load, since no edit reaches a pattern but the active one without a
    // choice, which waits while the core plays. A fixture whose step-0 edits choose, chain or
    // copy is entered whole that way, as a load of its own snapshot built on a private engine:
    // the core plays, so entered as edits its choices would wait for the bar.
    Snap enter(const Json& fx) {
        auto built = [&](bool edits) {
            Core own(48000, 1);
            pi_event ev[64];
            std::vector<pi_cmd> c{pi_cmd{0, PI_CMD_TEMPO, 0, 0, 0, uint32_t(fx.n("mbpm"))}};
            if (edits)
                for (const Json& j : fx.at("commands").arr)
                    if (j.n("at") == 0 && is_edit(j.at("cmd").str)) c.push_back(to_cmd(j));
            own.process(1, c.data(), uint32_t(c.size()), ev, 64);
            Snap s;
            own.save(s);
            return s;
        };
        bool patterns = false;
        for (const Json& c : fx.at("commands").arr) {
            const std::string& name = c.at("cmd").str;
            patterns |= c.n("at") == 0 && (name == "pattern" || name == "chain" || name == "copy");
        }
        load(built(false));
        // Every key let go, and both sliders: since D199 write mode records with write up, so the keys
        // let go do not end a recording, and a step that arrived would write over what is entered
        // below. Before the return for patterns too: until issue 358 that came first, and a recording
        // the churn had left running wrote into one run's snapshot and not the other's.
        for (uint8_t k = 0; k <= PI_KEY_WRITE; k++) edit(pi_cmd{0, PI_CMD_KEY_UP, k, 0, 0, 0});
        for (uint8_t i : {0, 1}) edit(pi_cmd{0, PI_CMD_PARAM_END, i, 0, 0, 0});
        if (patterns) {
            load(built(true));
            Snap whole = settle().snap;
            // A chain of several patterns (patterns-loop) is not one the churn after can edit.
            bool one = true;
            for (uint32_t i = 1; i < whole.b[Layout::CHAIN_LEN]; i++)
                one = one && whole.b[Layout::CHAIN + i] == whole.b[Layout::CHAIN];
            if (!one) load(built(false));
            return whole;
        }
        for (uint8_t k : {PI_KEY_BPM, 11u}) edit(pi_cmd{0, PI_CMD_KEY_DOWN, k, 0, 0, 0});
        for (uint8_t k : {11u, PI_KEY_BPM}) edit(pi_cmd{0, PI_CMD_KEY_UP, k, 0, 0, 0});
        for (uint8_t k : {PI_KEY_SOUND, 0u}) edit(pi_cmd{0, PI_CMD_KEY_DOWN, k, 0, 0, 0});
        for (uint8_t k : {0u, PI_KEY_SOUND}) edit(pi_cmd{0, PI_CMD_KEY_UP, k, 0, 0, 0});
        for (uint8_t t = 0; t < 16; t++) {
            edit(pi_cmd{0, PI_CMD_SOUND, t, 0, 0, 32768});
            edit(pi_cmd{0, PI_CMD_SOUND, t, 1, 0, 32768});
            edit(pi_cmd{0, PI_CMD_VOICE, t, 0, 0, 0});
        }
        uint16_t on[16] = {};
        uint8_t prob[16][16];
        std::memset(prob, 100, sizeof prob);
        uint32_t swing = 0, length = 16;
        uint8_t lane[16] = {};
        uint16_t through = 0xFFFF;
        std::vector<pi_cmd> keeps;
        for (const Json& c : fx.at("commands").arr) {
            const std::string& name = c.at("cmd").str;
            if (c.n("at") != 0 || !is_edit(name)) continue;
            pi_cmd k = to_cmd(c);
            if (name == "step")
                on[k.a] = uint16_t(k.value ? on[k.a] | 1u << k.b : on[k.a] & ~(1u << k.b));
            else if (name == "prob")
                prob[k.a][k.b] = uint8_t(k.value);
            else if (name == "swing")
                swing = k.value;
            else if (name == "fx")
                lane[k.a] = uint8_t(k.value);
            else if (name == "fxsound")
                through = uint16_t(k.value ? through | 1u << k.a : through & ~(1u << k.a));
            else if (name == "length")
                length = k.value;
            else if (name == "keep")
                keeps.push_back(k);
            else
                die("race.cpp does not know how to enter the edit " + name);
        }
        for (uint8_t t = 0; t < 16; t++)
            for (uint8_t st = 0; st < 16; st++) {
                edit(pi_cmd{0, PI_CMD_STEP, t, st, 0, 0});
                if (on[t] >> st & 1) edit(pi_cmd{0, PI_CMD_STEP, t, st, 0, 1});
                edit(pi_cmd{0, PI_CMD_PROB, t, st, 0, prob[t][st]});
            }
        for (uint8_t i = 0; i < 16; i++) {
            edit(pi_cmd{0, PI_CMD_FX, i, 0, 0, lane[i]});
            edit(pi_cmd{0, PI_CMD_FXSOUND, i, 0, 0, uint32_t(through >> i & 1)});
        }
        for (const pi_cmd& k : keeps) edit(k);
        edit(pi_cmd{0, PI_CMD_SWING, 0, 0, 0, swing});
        edit(pi_cmd{0, PI_CMD_LENGTH, 0, 0, 0, length});
        edit(pi_cmd{0, PI_CMD_TEMPO, 0, 0, 0, uint32_t(fx.n("mbpm"))});
        return settle().snap;
    }
};

int main(int argc, char** argv) {
    if (argc < 3)
        die("usage: race <fixtures dir> <out file> "
            "[safe|two-buffers|direct-save|split-load|drop-edit|torn|torn-view|bare-slider|"
            "loose-slider|bare-reader|lost-end] [idle us]");
    std::string m = argc > 3 ? argv[3] : "safe";
    Mode mode = m == "safe"           ? SAFE
                : m == "two-buffers"  ? TWO_BUFFERS
                : m == "direct-save"  ? DIRECT_SAVE
                : m == "split-load"   ? SPLIT_LOAD
                : m == "drop-edit"    ? DROP_EDIT
                : m == "torn"         ? TORN
                : m == "torn-view"    ? TORN_VIEW
                : m == "bare-slider"  ? BARE_SLIDER
                : m == "loose-slider" ? LOOSE_SLIDER
                : m == "bare-reader"  ? BARE_READER
                : m == "lost-end"     ? LOST_END
                                      : (die("unknown mode " + m), SAFE);

    std::vector<std::filesystem::path> files;
    for (auto& entry : std::filesystem::directory_iterator(argv[1]))
        if (entry.path().extension() == ".json") files.push_back(entry.path());
    std::sort(files.begin(), files.end());
    if (files.size() < 9) die("expected the nine fixtures");

    Shared shared(mode);
    shared.idle = argc > 4 ? std::atoi(argv[4]) : 0;
    Other other(shared);
    std::thread audio_thread(audio, std::ref(shared));
    // Not in the two modes whose fault is how the snapshots travel: they publish none here.
    bool drawing = mode != TWO_BUFFERS && mode != DIRECT_SAVE;
    std::thread drawing_thread;
    if (drawing) drawing_thread = std::thread(draw, std::ref(shared));

    other.churn(3000);
    std::string out;
    for (auto& path : files) {
        Json fx = read_fixture(path.string());
        // A fixture with a beat file (issue 140) starts from the beat, not from edits a host
        // enters: nothing here to race, and no snapshot run in the Node report to match.
        if (fx.find("beat")) continue;
        if (fx.n("seed") != 1)
            die("race.cpp starts its engine from seed 1, as every fixture so far does");
        Snap snap = other.enter(fx);
        out += path.stem().string() + " ";
        for (uint32_t i = 0; i < snap.len; i++) {
            char two[3];
            std::snprintf(two, sizeof two, "%02x", snap.b[i]);
            out += two;
        }
        out += "\n";
        other.churn(200);  // and disturb it again before the next
    }

    shared.stop.store(true, std::memory_order_release);
    audio_thread.join();
    if (drawing) drawing_thread.join();
    std::ofstream(argv[2], std::ios::binary) << out;
    std::printf(
        "race (%s, idle %d): %llu rounds, %u edits and %u loads sent, %llu blocks, %llu publishes, "
        "%llu snapshots and %llu views taken; "
        "%llu torn, %llu rounds where the snapshot was not the model's (%llu where a bpm release "
        "was a hold)\n",
        m.c_str(), shared.idle, (unsigned long long)other.rounds, other.pushedEdits,
        other.pushedLoads, (unsigned long long)shared.blocks, (unsigned long long)shared.publishes,
        (unsigned long long)other.reads, (unsigned long long)other.views,
        (unsigned long long)other.torn, (unsigned long long)other.wrong,
        (unsigned long long)other.holds);
    std::printf(
        "race (%s, idle %d): sliders recorded: %llu holds of write, %llu blocks in which a step "
        "took "
        "a slider, %llu recorded steps judged; %llu steps kept what they may not, %llu rounds "
        "where "
        "the keys or write mode were not the model's, %llu snapshots that saved as other bytes\n",
        m.c_str(), shared.idle, (unsigned long long)other.gestures,
        (unsigned long long)shared.recorded, (unsigned long long)other.took,
        (unsigned long long)other.strayed, (unsigned long long)other.modes,
        (unsigned long long)other.reloads);
    if (other.outlived)
        std::printf("race: a recording outlived its drag: %llu times a step took a slider let go\n",
                    (unsigned long long)other.outlived);
    std::printf("race (%s, idle %d): %llu snapshots read by a third thread, %llu torn\n", m.c_str(),
                shared.idle, (unsigned long long)shared.drawn,
                (unsigned long long)shared.drawnTorn);
    bool idleReader = drawing && shared.drawn < 100;
    if (idleReader) std::printf("race: the third thread read too few snapshots to have raced\n");
    // A run that recorded next to nothing has not checked it (docs/PROOFS.md, P6: the bar).
    bool blind = shared.recorded < 100 || other.took < 100;
    if (blind) std::printf("race: too few sliders were recorded for the check to mean anything\n");
    return other.torn == 0 && other.wrong == 0 && other.strayed == 0 && other.modes == 0 &&
                   other.reloads == 0 && !blind && shared.drawnTorn == 0 && !idleReader
               ? 0
               : 1;
}
