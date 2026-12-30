// The pattern module beside Rhythm in Rack (issue 5; D177, D187, D190, D218), held where Rack is not
// needed: rack/src/pattern.hpp and rack/src/taking.hpp, on the native core. Every expected value was
// worked by hand from D177, D190, D198, D213 to D215 and D218 before the code was written.
//
//   face     where each target answers: a cell, and the half millimetre to its neighbour; a row's
//            number; a place of the chain line, and a drag's; copy and remove; nothing in the head, nor from
//            112.46 mm down, where cables from Rhythm's jack row hang.
//   read     the rows, the length and the chain line of the pattern playing, from the core's own view
//            and snapshot; the chosen row live from the view; a row just left kept until a newer
//            snapshot; while sound is held, the view's field is not steps.
//   loops    the loop asked for, what waits and the place that plays next, from the core's own view.
//   press    what each press and each key taken on Rhythm sends, in each state, and nothing more.
//   places   a click and a drag on the chain line, remove, and copy from a picked or a held place.
//   taking   which of Rhythm's keys go to the module, on the audio thread, and what Rhythm's keys show.
//   sides    a module on each side of Rhythm: whose its keys are (D220 item 6).
//   jacks    NEXT BAR, NEXT NOW and RESET: what is a trigger, what each asks of the engine, and when
//            it lands, on the engine's own tempo and on clock edges (D221).
//   lights   a step, a sound's number and a place of the line, each light by itself.
//   words    the head's line, in each state, and that each fits the 91 mm it has.
//   room     a gesture goes into Rhythm's queue whole or not at all.
//   readers  the locked snapshot reader gives the newest, again and again.
//
// SPDX-License-Identifier: MIT
#include "../src/drive.hpp"
#include "../src/jacks.hpp"
#include "../src/pattern.hpp"
#include "../src/taking.hpp"

#include <cstdio>
#include <cstdlib>
#include <string>
#include <vector>

static int checks = 0, bad = 0;
static void hold(bool ok, const std::string& what) {
    checks++;
    if (!ok) {
        bad++;
        std::printf("pattern: FAILED: %s\n", what.c_str());
    }
}

struct Core {
    std::vector<uint64_t> mem;
    pi_engine* e;
    uint8_t view[PI_VIEW_SIZE];
    std::vector<uint8_t> snap;
    Core() : mem((pi_size() + 7) / 8), e(pi_init(mem.data(), uint32_t(mem.size() * 8), 48000, 1)) {
        take();
    }
    void send(std::vector<pi_cmd> c, uint32_t frames = 1) {
        pi_event ev[64];
        pi_process(e, frames, c.data(), uint32_t(c.size()), ev, 64, nullptr, PI_AUDIO_NONE);
        pi_view(e, view, sizeof view);
    }
    void take() {
        pi_view(e, view, sizeof view);
        snap.resize(PI_SNAPSHOT_SIZE);
        snap.resize(pi_save(e, snap.data(), PI_SNAPSHOT_SIZE));
    }
};
static pi_cmd cmd(uint8_t type, uint8_t a, uint8_t b, uint32_t value) {
    return pi_cmd{0, type, a, b, 0, value};
}
static std::string said(const pi::PatternSent& s) {
    std::string out;
    for (uint32_t i = 0; i < s.n; i++)
        out += (i ? " | " : "") + std::to_string(s.c[i].type) + " " + std::to_string(s.c[i].a) +
               " " + std::to_string(s.c[i].b) + " " + std::to_string(s.c[i].value);
    return out;
}
static void same(const std::string& got, const std::string& want, const std::string& what) {
    hold(got == want, what + ": \"" + got + "\", not \"" + want + "\"");
}

static void face() {
    auto at = [](float x, float y) {
        pi::PatternTarget t = pi::patternAt(x, y);
        return std::to_string(int(t.kind)) + " " + std::to_string(t.a) + " " + std::to_string(t.b);
    };
    const std::string NOTHING = "0 0 0";
    // Row r's cells: y 17.85 + 5.08 r, 4.58 tall; step s: x 15.57 + 5.08 s, 4.58 wide.
    for (int r = 0; r < 16; r++)
        for (int s = 0; s < 16; s++) {
            float x = 15.57f + 5.08f * s, y = 17.85f + 5.08f * r;
            std::string want = "2 " + std::to_string(r) + " " + std::to_string(s);
            for (float dx : {-0.2f, 0.2f, 2.29f, 4.38f, 4.78f})
                for (float dy : {-0.2f, 0.2f, 2.29f, 4.38f, 4.78f})
                    same(at(x + dx, y + dy), want, "a cell and the gap round it");
        }
    for (int r = 0; r < 16; r++) {
        same(at(5.2f, 20.14f + 5.08f * r), "1 " + std::to_string(r) + " 0", "a row's number");
        same(at(14.6f, 20.14f + 5.08f * r), "1 " + std::to_string(r) + " 0", "a row's number");
        // The chain line, under the steps: y 100.0 to 104.58, and the gap round it.
        for (float y : {99.8f, 100.2f, 102.29f, 104.4f, 104.8f})
            same(at(17.86f + 5.08f * r, y), "3 " + std::to_string(r) + " 0", "a place of the line");
        same(at(17.86f + 5.08f * r, 105.7f), NOTHING, "between the line and its keys");
        same(at(17.86f + 5.08f * r, 112.6f), NOTHING, "nothing from 112.46 mm down: cables");
    }
    same(at(10.f, 102.29f), NOTHING, "the word chain");
    // copy: x 15.57 to 35.39; remove: 35.89 to 55.71; both y 106.7 to 112.46.
    same(at(15.7f, 106.8f), "4 0 0", "copy");
    same(at(35.3f, 112.4f), "4 0 0", "copy");
    same(at(35.6f, 109.f), NOTHING, "between copy and remove");
    same(at(36.f, 106.8f), "5 0 0", "remove");
    same(at(55.6f, 112.4f), "5 0 0", "remove");
    same(at(56.f, 109.f), NOTHING, "right of remove");
    same(at(15.f, 109.f), NOTHING, "left of copy");
    for (float x : {-1.f, 2.f, 30.f, 58.f, 79.f, 85.f, 98.5f, 102.f})
        same(at(x, 9.5f), NOTHING, "the head's words and the margins");
    same(at(98.f, 60.f), NOTHING, "the right margin");
    same(at(2.f, 60.f), NOTHING, "the left margin");
    // A drag goes by x alone and stays on the chain's own places. Place i begins at 15.57 + 5.08 i.
    hold(pi::patternDragAt(17.86f, 4) == 0 && pi::patternDragAt(28.02f, 4) == 2, "a drag's place");
    hold(pi::patternDragAt(-50.f, 4) == 0 && pi::patternDragAt(15.f, 4) == 0, "left of the line");
    hold(pi::patternDragAt(38.18f, 4) == 3 && pi::patternDragAt(500.f, 4) == 3, "past the last");
}

static std::string line(const pi::PatternPicture& g) {
    std::string out;
    for (int i = 0; i < g.lineLen; i++) out += (i ? " " : "") + std::to_string(g.line[i] + 1);
    return out + (g.waiting ? " waits" : "") + (g.place < 0 ? "" : " @" + std::to_string(g.place));
}

static void read() {
    Core c;
    pi::PatternReader reader;
    pi::PatternPicture g;
    // Pattern 1: sound 1 on 1 and 9, sound 4 on 16. Copied to 3, then 1 given sound 2 on 2. 3 made
    // twelve steps long. The chain 1 3; key 1 chosen.
    c.send({cmd(16, 0, 0, 1), cmd(16, 0, 8, 1), cmd(16, 3, 15, 1), cmd(29, 0, 0, 2),
            cmd(16, 1, 1, 1), cmd(27, 0, 0, 2), cmd(19, 0, 0, 12), cmd(27, 0, 0, 0),
            cmd(28, 0, 0, 2)});
    c.take();
    reader.read(c.view, 1, c.snap.data(), 1, g);
    hold(g.active == 0 && g.chosen == 0 && !g.playing && g.step == -1, "the start");
    hold(g.rows[0] == 0x0101 && g.rows[1] == 0x0002 && g.rows[3] == 0x8000 && g.rows[2] == 0,
         "pattern 1's rows");
    hold(g.length == 16, "pattern 1's length");
    same(line(g), "1 3", "the chain line, stopped: no place plays");
    hold(g.used == 0x0005, "used 1 3");
    hold(pi::patternFree(g, 0) == 1, "the next free pattern is 2");
    hold(pi::patternFree(g, 1) == 3, "of 2, which is empty too, it is 4: never onto itself");

    // Live: a cell on sound 6, step 3. The view has it at once; the snapshot not yet.
    c.send({cmd(36, 5, 2, 0)});
    reader.read(c.view, 1, c.snap.data(), 1, g);
    hold(g.chosen == 5 && g.rows[5] == 0x0004, "the chosen row is the view's, live");
    // Another row chosen before a snapshot came: sound 6's step stays.
    c.send({cmd(36, 0, 1, 0)});
    reader.read(c.view, 1, c.snap.data(), 1, g);
    hold(g.rows[5] == 0x0004 && g.rows[0] == 0x0103, "a row just left stays until a snapshot");
    // Sound held: the field is the sounds in use, not steps.
    c.send({cmd(32, 16, 0, 0)});
    reader.read(c.view, 1, c.snap.data(), 1, g);
    hold(g.rows[0] == 0x0103, "sound held: the field is not taken for the row");
    c.send({cmd(33, 16, 0, 0)});
    // A newer snapshot is the truth, whatever was seen before: here, the step taken off behind it.
    c.send({cmd(16, 5, 2, 0)});
    c.take();
    reader.read(c.view, 2, c.snap.data(), 2, g);
    hold(g.rows[5] == 0, "a newer snapshot replaces the row remembered");
    // No snapshot yet: the chosen row alone.
    pi::PatternReader fresh;
    fresh.read(c.view, 0, nullptr, 0, g);
    hold(g.rows[0] == 0x0103 && g.rows[1] == 0 && g.length == 16, "no snapshot: the view's row");

    // Playing. 120 bpm at 48 kHz: a step is 6000 frames, and play starts at the next boundary (the
    // header's PI_CMD_PLAY), 6000, since a few frames have run: steps 1, 2 and 3 at 6000, 12000
    // and 18000.
    c.send({cmd(5, 0, 0, 1)}, 6000 * 3 + 10);
    reader.read(c.view, 2, c.snap.data(), 2, g);
    hold(g.playing && g.step == 2, "the playhead on step 3");
    same(line(g), "1 3 @0", "the first place plays");
    // Added while it plays: at the end, and no restart.
    c.send({cmd(28, 0, 0, 0)});
    reader.read(c.view, 2, c.snap.data(), 2, g);
    same(line(g), "1 3 1 @0", "one more, the first still playing");
    hold(g.step == 2, "and the playhead where it was");
    // Pattern 1's bar ends 16 steps on from 6000, at 102000: then pattern 3, twelve steps.
    c.send({}, 102000 - 18000);
    reader.read(c.view, 2, c.snap.data(), 2, g);
    same(line(g), "1 3 1 @1", "the second place");
    hold(g.active == 2 && g.length == 12 && g.step == 0, "pattern 3, its twelve steps");
    hold(g.rows[0] == 0x0101 && g.rows[1] == 0 && g.rows[3] == 0x8000, "pattern 3's rows");
    // A new chain, 6 6, chosen while it plays: it is the line, and no place of it plays yet.
    c.send({cmd(27, 0, 0, 5), cmd(28, 0, 0, 5)});
    reader.read(c.view, 2, c.snap.data(), 2, g);
    same(line(g), "6 6 waits", "a chain that waits is the line");
    hold(g.active == 2, "and what plays has not changed");
    // It lands where pattern 3 wraps, 12 steps on, at 174000.
    c.send({}, 72000);
    reader.read(c.view, 2, c.snap.data(), 2, g);
    same(line(g), "6 6 @0", "it has landed");
    hold(g.active == 5 && g.length == 16 && g.rows[3] == 0,
         "an unwritten pattern: empty, 16 steps");
}

// The loop asked for, as its first and last place; then, while something waits, what plays next.
static std::string loop(const pi::PatternPicture& g) {
    return (g.pickLen ? std::to_string(g.pick) + "-" + std::to_string(g.pick + g.pickLen - 1)
                      : std::string("-")) +
           (g.moving ? " then " + std::to_string(g.then) : "");
}
// Patterns 1, 2 and 3, four steps each, a sound of its own on step 1; the chain 1 2 3.
static void three(Core& c) {
    c.send({cmd(19, 0, 0, 4), cmd(16, 0, 0, 1), cmd(27, 0, 0, 1), cmd(19, 0, 0, 4),
            cmd(16, 1, 0, 1), cmd(27, 0, 0, 2), cmd(19, 0, 0, 4), cmd(16, 2, 0, 1),
            cmd(27, 0, 0, 0), cmd(28, 0, 0, 1), cmd(28, 0, 0, 2)});
}

static void loops() {
    Core c;
    pi::PatternReader reader;
    pi::PatternPicture g;
    auto look = [&] {
        c.take();
        reader.read(c.view, 9, c.snap.data(), 9, g);
        return line(g) + ", " + loop(g);
    };
    three(c);
    same(look(), "1 2 3, -", "a chain, nothing looped");
    // LOOP is 37. Stopped, at once.
    c.send({cmd(37, 1, 1, 1)});
    same(look(), "1 2 3, 1-1", "stopped: the loop asked for is there, and nothing waits");
    hold(g.active == 1, "and play would start in it");
    c.send({cmd(37, 1, 1, 1)});
    same(look(), "1 2 3, -", "let go");
    // Playing: 6000 frames a step, from 6000; a pattern is 24000, so they wrap at 30000, 54000, ...
    c.send({cmd(5, 0, 0, 1)}, 6100);
    same(look(), "1 2 3 @0, -", "playing, the first place");
    c.send({cmd(37, 2, 2, 1)});
    same(look(), "1 2 3 @0, 2-2 then 2", "asked for: it waits, and place 3 plays next");
    c.send({}, 24000);
    same(look(), "1 2 3 @2, 2-2", "landed");
    c.send({cmd(37, 2, 2, 1)});
    same(look(), "1 2 3 @2, - then 0", "let go: that waits too, and the chain goes on");
    c.send({cmd(37, 0, 1, 1)});
    same(look(), "1 2 3 @2, 0-1 then 0", "a range asked for in its place");
    // REMOVE is 38. The two go; the chain that waits is 3 alone, and no place of it plays yet.
    c.send({cmd(38, 0, 0, 0)});
    same(look(), "3 waits, - then 0", "removed: the shorter chain waits");
    c.send({}, 24000);
    same(look(), "3 @0, -", "and lands");
    // A chain that waits goes on with what followed: 1 2 3 again, place 2 plays, 1 is taken out.
    c.send({cmd(28, 0, 0, 0), cmd(28, 0, 0, 1), cmd(37, 1, 1, 1)});
    c.send({}, 24000);
    same(look(), "3 1 2 @1, 1-1", "the second place loops");
    c.send({cmd(38, 0, 0, 0)});
    same(look(), "3 2 waits, - then 1", "the place that flickers is not the first");
}

static void places() {
    Core c;
    pi::PatternReader reader;
    pi::PatternPicture g;
    pi::PatternHand h;
    bool late = false;  // a place has been held a quarter of a second
    auto look = [&] {
        c.take();
        reader.read(c.view, 9, c.snap.data(), 9, g);
        h.follow(g, late);
    };
    auto sent = [&](const pi::PatternSent& s) {
        c.send(std::vector<pi_cmd>(s.c, s.c + s.n));
        std::string out = said(s);
        look();
        return out;
    };
    auto down = [&](int i) {
        look();
        return sent(h.press(pi::PatternTarget{pi::PATTERN_PLACE, uint8_t(i), 0}, g));
    };
    auto drag = [&](int i) { h.drag(15.57f + 5.08f * i + 2.29f, g); };
    auto up = [&] {
        late = false;
        return sent(h.release(g));
    };
    auto go = [&](pi::PatternKind k) { return sent(h.press(pi::PatternTarget{k, 0, 0}, g)); };
    auto key = [&](int n) { return sent(h.key(n, g)); };
    auto shows = [&] {
        std::string out;
        for (int i = 0; i < g.lineLen; i++) out += pi::patternPlace(g, h, i, true).dark ? "-" : "x";
        return out;
    };
    three(c);
    look();
    // A click: LOOP n, n, 1 when the button comes up, and the same again; the engine toggles.
    same(down(1), "", "a place pressed: nothing yet");
    same(shows(), "xxx", "and nothing goes dark for a click");
    same(up(), "37 1 1 1", "let go: it loops");
    same(shows(), "-x-", "the others go dark");
    down(1);
    same(up(), "37 1 1 1", "again: the same command");
    same(shows(), "xxx", "and the whole chain is back");
    same(up(), "", "a button let go with no place under it");
    // A drag, either way, once, when the button comes up.
    down(2);
    drag(1);
    same(shows(), "-xx", "under the drag, what it would loop");
    drag(0);
    drag(1);
    same(up(), "37 1 2 1", "a drag from right to left");
    same(loop(g), "1-2", "the range");
    down(1);
    drag(9);
    same(up(), "37 1 2 1", "a drag past the end stops at the last place: the same range, let go");
    same(loop(g), "-", "let go");
    down(1);
    hold(h.back(), "esc lets a drag go");
    same(up(), "", "and it sends nothing");
    hold(!h.back(), "esc is then not the pattern's");

    // remove: the places looped, or the last; REMOVE says neither.
    down(1);
    up();
    same(go(pi::PATTERN_REMOVE), "38 0 0 0", "remove");
    same(line(g), "1 3", "the looped place is gone");
    same(go(pi::PATTERN_REMOVE), "38 0 0 0", "remove with none looped");
    same(line(g), "1", "the last is gone");
    go(pi::PATTERN_REMOVE);
    same(line(g), "1", "one place always stays");

    // copy from the picked place: COPY_FROM is 39. The chain 1 2 3 plays 1, and 3 is asked for.
    c.send({cmd(28, 0, 0, 1), cmd(28, 0, 0, 2), cmd(5, 0, 0, 1)}, 6100);
    look();
    down(2);
    up();
    hold(g.active == 0 && g.moving, "3 waits while 1 plays");
    go(pi::PATTERN_COPY);
    hold(h.source(g) == 2 && h.taking(g).free == 3, "copy is of 3, and 4 is the next free");
    same(key(2), "", "3 onto itself: nothing");
    same(key(3), "39 2 0 3", "3 to 4, though 1 plays");
    go(pi::PATTERN_COPY);
    same(key(0), "", "onto the one that plays: used, so it asks");
    same(key(0), "39 2 0 0", "and copies");
    go(pi::PATTERN_COPY);
    same(key(1), "", "2 asks");
    down(2);
    up();  // the loop let go: the copy would now be of 1
    hold(h.copying && h.again == -1 && h.source(g) == 0, "another place picked: ask afresh");
    go(pi::PATTERN_COPY);
    // A dragged range: its first place's.
    down(2);
    drag(1);
    up();
    hold(h.source(g) == 1, "of a range, the first place's pattern");
    down(2);
    drag(1);
    up();

    // A place held, then a key: that place's pattern, no loop when it is let go.
    down(1);
    hold(h.taking(g).mode == pi::TAKING_NOTHING, "a click does not take Rhythm's keys");
    late = true;
    look();
    pi::Taking t = h.taking(g);
    hold(t.mode == pi::TAKING_COPY && t.free == 4, "held a quarter second: 5 is the next free");
    same(key(4), "39 1 0 4", "2 to 5");
    same(up(), "", "and the place does not loop");
    hold(h.taking(g).mode == pi::TAKING_NOTHING, "the keys are Rhythm's again");
    down(1);
    late = true;
    look();
    same(key(4), "", "a used one asks");
    hold(h.taking(g).again == 4, "for 5 again");
    same(key(4), "39 1 0 4", "and copies");
    up();
    down(1);
    late = true;
    look();
    key(4);
    same(up(), "", "asked, and let go: nothing");
    hold(h.again == -1, "and nothing waits");
    down(1);
    late = true;
    look();
    same(up(), "37 1 1 1", "held long with no key: a click");
    down(1);
    up();
    down(1);
    late = true;
    drag(2);
    look();
    hold(h.taking(g).mode == pi::TAKING_NOTHING, "a drag is not a hold");
    up();
    down(1);
    up();
    down(0);
    up();
    // While + waits, a click on a place loops it and + waits on.
    c.send({cmd(37, 0, 0, 0)});
    look();
    down(g.lineLen);
    hold(h.adding, "+");
    down(0);
    same(up(), "37 0 0 1", "a place while + waits");
    hold(h.adding, "+ waits on");
}

static void press() {
    Core c;
    pi::PatternReader reader;
    pi::PatternPicture g;
    pi::PatternHand h;
    auto look = [&] {
        c.take();
        reader.read(c.view, 9, c.snap.data(), 9, g);
        h.follow(g);
    };
    auto sent = [&](const pi::PatternSent& s) {
        c.send(std::vector<pi_cmd>(s.c, s.c + s.n));
        std::string out = said(s);
        look();
        return out;
    };
    auto go = [&](pi::PatternKind k, int a = 0, int b = 0) {
        look();
        return sent(h.press(pi::PatternTarget{k, uint8_t(a), uint8_t(b)}, g));
    };
    auto key = [&](int n) {  // key n + 1 on Rhythm, taken for the module
        look();
        return sent(h.key(n, g));
    };
    auto hand = [&] {
        return std::string(h.adding ? "adding " : "") + (h.copying ? "copying " : "") +
               std::to_string(h.again);
    };
    c.send({cmd(16, 0, 0, 1)});  // pattern 1 used
    // CELL is 36: its row, its step, the pattern playing (D198).
    same(go(pi::PATTERN_CELL, 9, 2), "36 9 2 0", "a cell");
    same(go(pi::PATTERN_CELL, 2, 9), "36 2 9 0", "a cell, row and step the other way");
    // A row's number: sound (16) down, the key down and up, sound up.
    same(go(pi::PATTERN_SOUND, 11), "32 16 0 0 | 32 11 0 0 | 33 11 0 0 | 33 16 0 0", "a number");
    hold(g.chosen == 11, "the number chose sound 12");
    c.send({cmd(32, 16, 0, 0)});
    same(go(pi::PATTERN_SOUND, 4), "32 4 0 0 | 33 4 0 0", "sound already held: it stays held");
    c.send({cmd(33, 16, 0, 0), cmd(32, 18, 0, 0)});
    same(go(pi::PATTERN_SOUND, 5), "", "bpm held: key 6 would be a volume, so nothing");
    c.send({cmd(33, 18, 0, 0), cmd(32, 5, 0, 0)});
    same(go(pi::PATTERN_SOUND, 5), "", "a key already down is not pressed again");
    c.send({cmd(33, 5, 0, 0)});
    same(go(pi::PATTERN_NOTHING), "", "nothing");

    // The chain is 1: place 1 is a pattern, 2 is `+`, the rest are empty and answer nothing.
    auto answers = [&](int i) {
        return h.answers(pi::PatternTarget{pi::PATTERN_PLACE, uint8_t(i), 0}, g);
    };
    hold(answers(0) && answers(1) && !answers(2) && !answers(15), "a place, + and an empty one");
    same(key(4), "", "a key with nothing waiting for one");
    same(go(pi::PATTERN_PLACE, 1), "", "+ sends nothing");
    same(hand(), "adding -1", "+ waits for keys");
    // CHAIN is 28.
    same(key(4), "28 0 0 4", "+ then key 5");
    same(key(4), "28 0 0 4", "and again: repeats are allowed");
    same(line(g), "1 5 5", "at the end of the chain");
    same(hand(), "adding -1", "+ still waits");
    same(go(pi::PATTERN_CELL, 1, 1), "36 1 1 0", "a cell meanwhile");
    same(hand(), "adding -1", "leaves it waiting");
    same(go(pi::PATTERN_PLACE, 3), "", "+ again");
    same(hand(), "-1", "finishes");
    same(key(4), "", "and a key is no longer the module's");
    // Up to sixteen: thirteen more. The last finishes it.
    go(pi::PATTERN_PLACE, 3);
    for (int i = 3; i < 16; i++) {
        same(hand(), "adding -1", "+ waits up to the sixteenth");
        same(key(i), "28 0 0 " + std::to_string(i), "up to sixteen places");
    }
    hold(g.lineLen == 16 && answers(15), "sixteen places, and no + after them");
    same(hand(), "-1", "the sixteenth finishes +");

    // copy: COPY_FROM is 39, the source the pattern playing while no place is looped. Pattern 1 plays and is the only one used.
    c.send({cmd(27, 0, 0, 0)});
    same(go(pi::PATTERN_COPY), "", "copy sends nothing");
    same(hand(), "copying -1", "copy waits for a key");
    hold(h.taking(g).free == 1, "the next free is 2");
    same(key(0), "", "onto itself: nothing");
    same(hand(), "copying -1", "and it waits on");
    same(key(1), "39 0 0 1", "a free one at once");
    same(hand(), "-1", "done");
    hold(g.used == 3 && g.active == 0 && pi::patternFree(g, 0) == 2,
         "1 and 2 used, 1 still playing, 3 free next");
    go(pi::PATTERN_COPY);
    same(key(1), "", "a used one asks");
    same(hand(), "copying 1", "for key 2 again");
    same(key(1), "39 0 0 1", "the second press copies");
    go(pi::PATTERN_COPY);
    key(1);
    same(key(7), "39 0 0 7", "asked, and another free one is chosen instead");
    go(pi::PATTERN_COPY);
    key(1);
    same(key(7), "", "asked, and another used one: it asks for that");
    same(hand(), "copying 7", "for key 8 again");
    // What plays moved on: the copy would be of another pattern, so a used key asks afresh.
    c.send({cmd(27, 0, 0, 1)});
    look();
    same(hand(), "copying -1", "another pattern plays: ask afresh");
    same(key(7), "", "and it does");
    same(go(pi::PATTERN_COPY), "", "copy again");
    same(hand(), "-1", "lets go");
    // One waits at a time.
    go(pi::PATTERN_COPY);
    go(pi::PATTERN_PLACE, 1);
    same(hand(), "adding -1", "+ takes copy's place");
    go(pi::PATTERN_COPY);
    same(hand(), "copying -1", "copy takes +'s place");
    // esc: a step back, then not ours.
    hold(h.back() && !h.copying, "esc lets copy go");
    go(pi::PATTERN_PLACE, 1);
    hold(h.back() && !h.adding, "esc lets + go");
    hold(!h.back(), "esc is then not the pattern's");
}

// Rhythm's side: which key presses are the module's (audio thread), and what the keys show.
static void taking() {
    pi::KeyTaker t;
    const uint32_t PLAY = 1u << PI_KEY_PLAY, WRITE = 1u << PI_KEY_WRITE;
    hold(!t.takes(4, true, 0) && !t.takes(4, false, 0) && t.next() == -1,
         "nothing armed: Rhythm's own");
    t.arm(pi::Taking{pi::TAKING_ADD, -1, -1});
    hold(t.takes(4, true, 0) && t.next() == 4 && t.next() == -1, "armed: key 5 is the module's");
    hold(t.takes(4, false, 0) && t.next() == -1, "its release too, and it says nothing");
    hold(!t.takes(int(PI_KEY_PLAY), true, 0), "a function key never is");
    for (uint32_t k : {PI_KEY_SOUND, PI_KEY_PATTERN, PI_KEY_BPM, PI_KEY_FUNCTION, PI_KEY_FX})
        hold(!t.takes(4, true, 1u << k) && !t.takes(4, false, 0) && t.next() == -1,
             "a function key held: Rhythm's own");
    hold(t.takes(4, true, PLAY | WRITE), "play and write held change nothing");
    t.arm(pi::Taking{pi::TAKING_NOTHING, -1, -1});
    hold(t.takes(4, false, 0), "let go before the key: its release is still not Rhythm's");
    hold(!t.takes(4, true, 0), "and the next press is");
    // A key pressed as Rhythm's own comes up as Rhythm's own, whatever was armed between.
    t.arm(pi::Taking{pi::TAKING_COPY, 6, 2});
    hold(!t.takes(4, false, 0), "a key Rhythm had comes up in Rhythm");
    pi::Taking now = t.armed();
    hold(now.mode == pi::TAKING_COPY && now.free == 6 && now.again == 2, "the drawing sees it");
    t.arm(pi::Taking{pi::TAKING_COPY, -1, -1});
    now = t.armed();
    hold(now.free == -1 && now.again == -1, "none free, none asked");
    // The word on each of Rhythm's keys: the page's and the terminal's (D216 item 5; Kenny,
    // 2026-12-30).
    auto word = [](pi::Taking x, int k) {
        const char* w = pi::takingWord(x, k);
        return std::string(w ? w : "");
    };
    const pi::Taking asked = {pi::TAKING_COPY, 4, 1};
    same(word(asked, 1), "again", "a used key that asks for a second press");
    same(word(asked, 4), "free", "the next free one");
    same(word(asked, 0) + word(asked, 5), "", "any other key");
    same(word(pi::Taking{pi::TAKING_NOTHING, 4, 1}, 1), "", "nothing waits");

    // The lights are the core's own under a held pattern (ENGINE.md section 21), with nothing held.
    Core a, b;
    for (Core* c : {&a, &b})
        c->send({cmd(16, 0, 0, 1), cmd(29, 0, 0, 3), cmd(29, 0, 0, 8), cmd(28, 0, 0, 3),
                 cmd(28, 0, 0, 12)});
    b.send({cmd(32, uint8_t(PI_KEY_PATTERN), 0, 0)});
    for (int waits = 0; waits < 2; waits++) {
        for (int n = 0; n < 16; n++)
            for (bool lit : {false, true}) {
                pi::Lights x = pi::takingLights(a.view, n, lit),
                           y = pi::keyLights(b.view, n, true, false, pi::Routes{}, false, lit);
                hold(x.field == y.field && x.stitch == y.stitch && x.bar == y.bar && !x.frame &&
                         !x.twill && !x.core && !x.fern && x.mark == pi::MARK_NONE,
                     "key " + std::to_string(n + 1) + " as under a held pattern");
            }
        for (Core* c : {&a, &b})  // and with a chain that waits
            c->send({cmd(5, 0, 0, 1), cmd(27, 0, 0, 5), cmd(28, 0, 0, 8)}, 10);
    }
    hold(b.view[PI_VIEW_NEXT_LEN] == 2, "the second time round a chain waited");
}

static void sides() {
    pi::KeyTaker t;
    pi::KeySides s;
    const pi::Taking none{}, add = {pi::TAKING_ADD, -1, -1}, copy = {pi::TAKING_COPY, 4, -1};
    const int L = 0, R = 1;
    hold(s.ask(L, none, t) && s.ask(R, none, t) && t.armed().mode == pi::TAKING_NOTHING, "neither");
    hold(s.ask(L, copy, t) && s.ask(R, none, t) && t.armed().mode == pi::TAKING_COPY,
         "the left waits, and the right saying nothing does not end it");
    hold(s.mine(L) && !s.mine(R), "a key is the left's");
    t.takes(4, true, 0);  // key 5, pressed for the left and not yet read
    hold(s.ask(R, add, t) && t.armed().mode == pi::TAKING_ADD, "+ on the right takes over");
    hold(t.next() == -1, "and the left's key is not the right's");
    hold(s.mine(R) && !s.mine(L), "a key is now the right's");
    hold(!s.ask(L, copy, t) && t.armed().mode == pi::TAKING_ADD, "the left is told to let go");
    hold(s.ask(L, none, t) && t.armed().mode == pi::TAKING_ADD, "and has; the right waits on");
    hold(s.ask(L, copy, t) && t.armed().mode == pi::TAKING_COPY, "the left again");
    hold(!s.ask(R, add, t) && s.ask(R, add, t), "let go once, the right may begin again at once");
    hold(s.ask(R, none, t) && t.armed().mode == pi::TAKING_NOTHING, "finished");
    hold(s.mine(L) && s.mine(R), "a key left over is anyone's to throw away");
}

static void jacks() {
    // A trigger is a rise at 2 V, low again at 0.1 V. A millisecond is 48 frames.
    pi::DriveIn in;
    auto frame = [&](float bar, float now, float reset) {
        pi::DriveMessage m = in.frame(bar, now, reset, 48);
        return std::to_string(m.bar) + std::to_string(m.now) + std::to_string(m.reset);
    };
    same(frame(10.f, 10.f, 10.f), "000", "high as the patch opens: no trigger");
    same(frame(0.f, 0.f, 0.f), "000", "low");
    same(frame(1.9f, 0.f, 0.f), "000", "1.9 V is not high");
    same(frame(2.f, 0.f, 0.f), "100", "2 V is: NEXT BAR");
    same(frame(10.f, 2.f, 0.f), "010", "once a rise; NEXT NOW is its own");
    frame(0.2f, 0.f, 0.f);
    same(frame(10.f, 0.f, 0.f), "000", "0.2 V is not low");
    frame(0.1f, 0.f, 0.f);
    same(frame(10.f, 0.f, 0.f), "100", "0.1 V is");
    frame(0.f, 0.f, 0.f);
    same(frame(10.f, 10.f, 10.f), "001", "all at once: RESET alone");
    for (int i = 1; i < 47; i++) frame(0.f, 0.f, 0.f);  // frames 1 to 46 after it
    same(frame(10.f, 10.f, 0.f), "000", "47 frames after RESET, still not read");
    frame(0.f, 0.f, 0.f);
    same(frame(10.f, 10.f, 0.f), "110", "a millisecond after it, read again");
}

// What each trigger asks of the engine, from its own view: RESET is 2, LOOP 37.
static void drive() {
    Core c;
    auto go = [&](Core& on, uint8_t bar, uint8_t now, uint8_t reset) {
        pi::PatternSent s = {};
        s.n = pi::driveChain(on.view, pi::DriveMessage{bar, now, reset}, s.c);
        on.send(std::vector<pi_cmd>(s.c, s.c + s.n));
        return said(s);
    };
    auto ask = [&](Core& on, int a, int b) { on.send({cmd(37, uint8_t(a), uint8_t(b), 1)}); };
    // The place, and the step it is on, or "-" before the first step.
    auto at = [](const Core& on) {
        return std::to_string(on.view[PI_VIEW_POS]) + " " +
               (on.view[PI_VIEW_FLAGS] & PI_VIEW_FLAG_STEP ? std::to_string(on.view[PI_VIEW_STEP])
                                                           : std::string("-"));
    };
    same(go(c, 1, 0, 0), "", "a chain of one place: NEXT BAR does nothing");
    same(go(c, 0, 1, 0), "2 0 0 0", "NEXT NOW starts it again");
    same(go(c, 0, 0, 1), "2 0 0 0", "and so does RESET");
    three(c);
    c.send({cmd(28, 0, 0, 0)});  // the chain 1 2 3 1
    same(go(c, 0, 0, 0), "", "no trigger");
    same(go(c, 1, 0, 0), "37 1 1 1", "stopped, nothing looped: from the first place to the second");
    same(at(c), "1 -", "at once");
    same(go(c, 1, 0, 0), "37 2 2 1", "on");
    same(go(c, 1, 0, 0), "37 3 3 1", "and on");
    same(go(c, 1, 0, 0), "37 0 0 1", "after the last, the first");
    same(go(c, 0, 0, 1), "2 0 0 0", "RESET, the first already looped: LOOP would let it go");
    same(go(c, 4, 0, 0), "", "four on, round to where it is: nothing");
    same(go(c, 2, 0, 0), "37 2 2 1", "two in one frame, one from each side");
    same(go(c, 1, 0, 1), "2 0 0 0 | 37 1 1 1", "RESET and a next in one frame: the first, then on");
    same(go(c, 0, 0, 1), "2 0 0 0 | 37 0 0 1", "RESET: the loop goes to the first place");
    ask(c, 1, 2);
    same(go(c, 1, 0, 0), "37 3 3 1", "after a range: the place after its last");
    ask(c, 3, 3);  // let go
    hold(c.view[PI_VIEW_ASK_LEN] == 0, "none");
    same(go(c, 0, 0, 1), "2 0 0 0", "RESET with nothing looped loops nothing");

    // Playing, on the engine's own tempo: a step is 6000 frames and each pattern four of them.
    c.send({cmd(5, 0, 0, 0), cmd(2, 0, 0, 0), cmd(5, 0, 0, 1)}, 100);
    same(at(c), "0 0", "it plays from the first place");
    same(go(c, 1, 0, 0), "37 1 1 1", "NEXT BAR: the place after the one that plays");
    same(go(c, 1, 0, 0), "37 2 2 1", "again in the same bar: one more");
    same(at(c), "0 0", "and what plays has not changed");
    c.send({}, 24000);
    same(at(c), "2 0", "the last asked for lands at the end of the bar");
    ask(c, 0, 0);
    same(go(c, 1, 0, 0), "37 1 1 1", "from the player's own click");
    c.send({cmd(27, 0, 0, 2), cmd(28, 0, 0, 1), cmd(28, 0, 0, 0)});  // a new chain, 3 2 1, waits
    same(go(c, 1, 0, 0), "37 0 0 1", "a chain that waits: the place that plays next");
    same(go(c, 1, 0, 0), "37 1 1 1", "and on from there");
    same(go(c, 1, 0, 0), "37 2 2 1", "to its third and last");
    same(go(c, 1, 0, 0), "37 0 0 1", "and round: its own length, not that of the four that play");
    same(go(c, 1, 0, 0), "37 1 1 1", "and on");
    c.send({}, 24000);
    same(at(c), "1 0", "landed on its second place");

    // Stopped on the second place with nothing looped, play would begin at the first: next is the second.
    Core h;
    three(h);
    h.send({cmd(2, 0, 0, 0), cmd(5, 0, 0, 1)}, 24010);
    same(at(h), "1 0", "the second place plays");
    h.send({cmd(5, 0, 0, 0)});
    same(go(h, 1, 0, 0), "37 1 1 1", "stopped there: next is after where play begins");

    // At once, on its own tempo: LOOP and RESET in one frame play the new first step in that frame.
    Core d;
    three(d);
    d.send({cmd(2, 0, 0, 0), cmd(5, 0, 0, 1)}, 13000);
    same(at(d), "0 2", "the third step of the first place");
    uint8_t fired = d.view[PI_VIEW_FIRES + 1];
    same(go(d, 0, 1, 0), "2 0 0 0 | 37 1 1 1", "NEXT NOW");
    same(at(d), "1 0", "the second place's first step, in that frame");
    hold(d.view[PI_VIEW_FIRES + 1] == uint8_t(fired + 1), "and it sounds in that frame");
    d.send({}, 5999);
    same(at(d), "1 0", "its first step is a whole one");
    d.send({}, 1);
    same(at(d), "1 1", "and the second follows a step after the trigger");
    d.send({}, 24000);
    same(at(d), "1 1", "it loops");
    same(go(d, 0, 0, 1), "2 0 0 0 | 37 0 0 1", "RESET");
    same(at(d), "0 0", "the first place's first step, in that frame");
    // Rhythm's own RESET jack keeps the loop: it starts the loop again.
    ask(d, 0, 0);
    ask(d, 1, 2);
    d.send({}, 24000 + 6000);
    d.send({cmd(2, 0, 0, 0)});
    same(at(d) + " " + std::to_string(d.view[PI_VIEW_ASK]), "1 0 1",
         "RESET alone: the loop's first");
    same(go(d, 0, 0, 1), "2 0 0 0 | 37 0 0 1", "and the module's goes to the chain's first");
    same(at(d), "0 0", "which plays");

    // On clock edges (SOURCE is 3, CLOCK 1), sixteen steps a pattern, and NEXT NOW a frame after every
    // seventh edge: seven steps of each place, in turn.
    Core e;
    e.send({cmd(28, 0, 0, 1), cmd(28, 0, 0, 2), cmd(3, 0, 0, 1), cmd(5, 0, 0, 1)}, 10);
    std::string steps, want;
    for (int i = 0; i < 28; i++) {
        e.send({cmd(1, 0, 0, 0)}, 1);
        e.send({}, 1000);
        steps += at(e) + ",";
        want += std::to_string(i / 7 % 3) + " " + std::to_string(i % 7) + ",";
        if (i % 7 == 6) {
            go(e, 0, 1, 0);
            hold(at(e).back() == '-', "after the trigger it waits for the next edge");
        }
    }
    same(steps, want, "a clock divided by seven: seven steps of each place");
    go(e, 0, 0, 1);
    same(go(e, 1, 0, 0), "37 1 1 1", "before that edge, next is counted from where play begins");
    e.send({cmd(1, 0, 0, 0)}, 1);
    same(at(e), "1 0", "and that is where the edge begins");

    // How late: NEXT BAR given before the frame that ends the bar lands at its end.
    Core f;
    three(f);
    f.send({cmd(2, 0, 0, 0), cmd(5, 0, 0, 1)}, 23999);
    same(at(f), "0 3", "a frame before the bar's last");
    go(f, 2, 0, 0);
    f.send({}, 10);
    same(at(f), "2 0", "lands at its end");
}

static void lights() {
    pi::PatternPicture g{};
    g.length = 12;
    g.playing = true;
    g.step = 4;
    g.chosen = 2;
    g.rows[1] = g.rows[2] = 1 << 4 | 1 << 13;
    auto cell = [&](int t, int s, bool sounds) {
        pi::PatternCell l = pi::patternCell(g, t, s, sounds);
        return std::string(l.past ? "past " : "") + (l.frame ? "frame " : "") +
               (l.field ? "field " : "") + (l.core ? l.fern ? "fern " : "white " : "") +
               (l.bar ? "bar " : "");
    };
    same(cell(1, 3, true), "", "a step off, not under the playhead");
    same(cell(0, 4, true), "frame ", "the playhead's column, a step off, its sound tapped");
    same(cell(1, 4, false), "frame field ", "a step on under the playhead, its sound over");
    same(cell(1, 4, true), "frame field white ", "a step that fires: a white centre");
    same(cell(2, 4, true), "frame field white bar ", "the chosen sound's");
    same(cell(2, 5, true), "bar ", "the chosen row");
    same(cell(1, 13, true), "past field ", "a step kept past the end");
    g.heard = 7;
    g.through = 1 << 1;
    same(cell(1, 4, true), "frame field fern ", "through the effect heard: fern");
    same(cell(2, 4, true), "frame field white bar ", "a sound out of the effects stays white");
    g.heard = 0;
    same(cell(1, 4, true), "frame field white ", "through the effects, but none is heard: white");
    g.heard = 7;
    g.playing = false;
    g.step = -1;
    same(cell(1, 4, true), "field ", "stopped, a tap lights no step");

    auto number = [&](int t, bool sounds) {
        pi::PatternNumber l = pi::patternNumber(g, t, sounds);
        return std::string(l.lit ? "lit " : "") + (l.chosen ? "chosen " : "") +
               (l.twill ? "twill " : "");
    };
    same(number(0, false), "", "a number at rest");
    same(number(0, true), "lit ", "a sound that sounds, stopped or playing");
    same(number(2, false), "chosen ", "the chosen sound's");
    same(number(2, true), "lit chosen ", "the chosen sound's, sounding");
    same(number(6, false), "twill ", "effect 7 is heard: number 7 has the hatch");
    g.heard = 0;
    same(number(6, false), "", "nothing heard");

    // A place: the pattern's number, or +, or nothing.
    g.lineLen = 3;
    g.line[0] = g.line[1] = 0;
    g.line[2] = 15;
    g.place = 1;
    pi::PatternHand h;
    auto place = [&](int i, bool turn = true) {
        pi::PatternPlace l = pi::patternPlace(g, h, i, turn);
        return std::string(l.kind == pi::PLACE_PATTERN ? std::to_string(l.pattern + 1)
                           : l.kind == pi::PLACE_PLUS  ? "+"
                                                       : "empty") +
               (l.lit ? " lit" : "") + (l.dark ? " dark" : "") + (l.frame ? " frame" : "");
    };
    same(place(0), "1 lit", "a place");
    same(place(1), "1 lit frame", "the place playing");
    same(place(2), "16 lit", "the last");
    same(place(3), "+", "then +");
    same(place(4), "empty", "then nothing");
    h.adding = true;
    same(place(3), "+ lit", "+ waits for keys");
    h.adding = false;
    g.held = 1u << PI_KEY_PATTERN;
    same(place(3), "+ lit", "pattern held on Rhythm: the next key adds");
    g.held = 0;
    g.waiting = g.moving = true;
    g.place = -1;
    same(place(0, true) + ", " + place(0, false), "1 lit, 1", "a chain that waits: it flickers");
    same(place(1, false), "1 lit", "the place that plays next alone");
    // A loop asked for on place 3 while place 2 plays: the others dark, the place playing framed.
    g.waiting = false;
    g.place = 1;
    g.pick = g.then = 2;
    g.pickLen = 1;
    same(place(0) + ", " + place(1), "1 dark, 1 dark frame", "outside the loop: dark");
    same(place(2, true) + ", " + place(2, false), "16 lit, 16", "the loop's own place flickers");
    same(place(3) + ", " + place(4), "+, empty", "+ is no place");
    g.moving = false;
    g.place = 2;
    same(place(2, false), "16 lit frame", "landed: it is still");
    g.pickLen = 0;
    g.lineLen = 16;
    same(place(15), "1 lit", "sixteen places");
}

static void words() {
    pi::PatternPicture g{};
    g.active = 5;
    g.length = 16;
    pi::PatternHand h;
    char out[64];
    auto line = [&](const pi::PatternPicture* p) {
        pi::patternWords(p, h, out, sizeof out);
        hold(std::string(out).size() <= 46, std::string("too long for the head: ") + out);
        return std::string(out);
    };
    same(line(nullptr), "no Rhythm beside me", "alone");
    same(line(&g), "pattern 6 \xC2\xB7 16 steps", "the head");
    g.length = 1;
    same(line(&g), "pattern 6 \xC2\xB7 1 step", "one step");
    h.adding = true;
    same(line(&g), "add to the chain: press keys on Rhythm", "+");
    h.adding = false;
    h.copying = true;
    same(line(&g), "copy 6 to: press a key on Rhythm", "copy");
    h.again = 15;
    same(line(&g), "16 is used: press it again", "a used pattern");
    h.again = -1;
    g.lineLen = 3;
    g.line[2] = 8;
    g.pick = 2;
    g.pickLen = 1;
    same(line(&g), "copy 9 to: press a key on Rhythm", "copy with a place looped: that place's");
    h.copying = false;
    g.length = 16;
    same(line(&g), "pattern 6 \xC2\xB7 16 steps", "a loop alone: what plays");
    h.press(pi::PatternTarget{pi::PATTERN_PLACE, 1, 0}, g);
    h.follow(g, true);
    same(line(&g), "copy 1 to: press a key on Rhythm", "a place held: that one's");
}

static void room() {
    pi::Queue<int, 8> q;
    hold(q.room() == 8, "an empty queue of 8");
    for (int i = 0; i < 6; i++) q.push(i);
    hold(q.room() == 2, "two places left");
    int v;
    q.pop(v);
    hold(q.room() == 3, "and one more once read");
}

static void readers() {
    pi::Shared<int> s;
    int got = 0;
    auto take = [&](const int& v) { got = v; };
    hold(!s.read(take), "nothing published yet");
    s.write() = 4;
    s.publish();
    hold(s.read(take) && got == 4, "the first");
    got = 0;
    hold(s.read(take) && got == 4, "the same again: a second reader misses nothing");
    s.write() = 5;
    s.publish();
    s.write() = 6;
    s.publish();
    hold(s.read(take) && got == 6, "the newest");
}

int main() {
    if (pi_abi_version() != PI_ABI_VERSION) return 2;
    face();
    read();
    loops();
    press();
    places();
    taking();
    sides();
    jacks();
    drive();
    lights();
    words();
    room();
    readers();
    std::printf(
        "Pocket Instruments: the pattern module (pattern.hpp, taking.hpp): %d of %d checks.\n",
        checks - bad, checks);
    return bad ? 1 : 0;
}
