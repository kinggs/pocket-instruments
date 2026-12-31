// The pattern module beside Rhythm in Rack (issue 5; D177, D187, D190, D218), held where Rack is not
// needed: rack/src/pattern.hpp, choosing.hpp and taking.hpp, on the native core. Every expected value was
// worked by hand from D177, D190, D198, D213 to D215, D218 and D222 before the code was written.
//
//   face     where each target answers: a cell, and the half millimetre to its neighbour; a row's
//            number; a place of the chain line, and a drag's; copy and remove; nothing in the head, nor from
//            112.46 mm down, where cables from Rhythm's jack row hang.
//   read     the rows, the length and the chain line of the pattern playing, from the core's own view
//            and snapshot; the chosen row live from the view; a row just left kept until a newer
//            snapshot; while sound is held, the view's field is not steps.
//   loops    the loop asked for, what waits and the place that plays next, from the core's own view.
//   press    what a cell and a sound's number send.
//   rest, copying, adding   D222's contract: every press in every state, what it sends, the state after
//            it and what is said.
//   gesture  `pattern` as the engine is told of it: New, Adding, or a chord that begins neither.
//   taking   which of Rhythm's keys go to the module, on the audio thread, and what Rhythm's keys show.
//   sides    a module on each side of Rhythm: whose its keys are (D220 item 6).
//   jacks    NEXT BAR, NEXT NOW and RESET: what is a trigger, what each asks of the engine, and when
//            it lands, on the engine's own tempo and on clock edges (D221).
//   lights   a step, a sound's number and a place of the line, each light by itself.
//   words    the module's head, and every sentence and label for Rhythm's display (D222), and that each
//            fits.
//   room     a gesture goes into Rhythm's queue whole or not at all.
//   readers  the locked snapshot reader gives the newest, again and again.
//
// SPDX-License-Identifier: MIT
#include "../src/choosing.hpp"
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
// One after the other: a braced list is evaluated from left to right, the two sides of a + are not.
static std::string cat(std::initializer_list<std::string> parts) {
    std::string out;
    for (const std::string& p : parts) out += p;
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
    hold(pi::patternFree(g, 15) == 1, "of 16 it is 2: round past the last");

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

// The chain line as a hand has it (D222), on the native core: every press in every state, what it
// sends, what is said and what stands after it, worked by hand from D222's three tables and, for a
// drag's sentences, from the design session's correction of 2026-12-31. Time is a number here.
// CELL is 36, LOOP 37, REMOVE 38, COPY_FROM 39, PATTERN 27, CHAIN 28, KEY_DOWN 32, KEY_UP 33; key 17 is
// `pattern`.
struct Stand {
    Core c;
    pi::PatternReader reader;
    pi::PatternPicture g;
    pi::PatternHand h;
    pi::PatternGesture p;
    double t;
    std::string answer;
    Stand() : g{}, t(100) {}

    void run(std::vector<pi_cmd> v, uint32_t frames = 1) {
        for (const pi_cmd& x : v)
            if (x.type == PI_CMD_KEY_DOWN || x.type == PI_CMD_KEY_UP)
                p.key(x.a, x.type == PI_CMD_KEY_DOWN);
        c.send(v, frames);
        see();
    }
    void see() {
        c.take();
        reader.read(c.view, 9, c.snap.data(), 9, g);
        g.gesture = p.now();
    }
    std::string act(const pi::PatternSent& s) {
        run(std::vector<pi_cmd>(s.c, s.c + s.n));
        if (s.clear) answer.clear();
        if (s.answer[0]) answer = s.answer;
        return said(s);
    }
    // A frame drawn, `dt` seconds on.
    std::string wait(double dt = 0) {
        t += dt;
        see();
        return act(h.follow(g, t));
    }
    std::string push(pi::PatternKind k, int a = 0, int b = 0) {
        wait();
        return act(h.press(pi::PatternTarget{k, uint8_t(a), uint8_t(b)}, g, t));
    }
    std::string up(double after = 0.1) {
        std::string held = wait(after);
        return held + act(h.release(g));
    }
    std::string click(pi::PatternKind k, int a = 0, int b = 0) {
        std::string down = push(k, a, b);
        return down + up();
    }
    std::string place(int i) { return click(pi::PATTERN_PLACE, i); }
    void drag(int i) { h.drag(15.57f + 5.08f * i + 2.29f, g); }
    std::string key(int n) {  // key n + 1 on Rhythm, taken for the module
        wait();
        return act(h.key(n, g));
    }
    std::string esc() {
        wait();
        return act(h.back(g));
    }
    std::string state() {
        wait();
        const char* const NAMES[] = {"rest", "new", "adding", "copying"};
        return NAMES[h.state(g)];
    }
    std::string words() {
        wait();
        pi::ChainWords w = pi::chainWords(g, g.gesture, h.taking(g), h.grip(), answer.c_str());
        return std::string(w.label) + "/" + w.sentence;
    }
};

static void press() {
    Stand s;
    s.run({cmd(16, 0, 0, 1)});  // pattern 1 used
    same(s.click(pi::PATTERN_CELL, 9, 2), "36 9 2 0", "a cell");
    same(s.click(pi::PATTERN_CELL, 2, 9), "36 2 9 0", "a cell, row and step the other way");
    // A row's number: sound (16) down, the key down and up, sound up.
    same(s.click(pi::PATTERN_SOUND, 11), "32 16 0 0 | 32 11 0 0 | 33 11 0 0 | 33 16 0 0",
         "a number");
    hold(s.g.chosen == 11, "the number chose sound 12");
    s.run({cmd(32, 16, 0, 0)});
    same(s.click(pi::PATTERN_SOUND, 4), "32 4 0 0 | 33 4 0 0", "sound already held: it stays held");
    s.run({cmd(33, 16, 0, 0), cmd(32, 18, 0, 0)});
    same(s.click(pi::PATTERN_SOUND, 5), "", "bpm held: key 6 would be a volume, so nothing");
    s.run({cmd(33, 18, 0, 0), cmd(32, 5, 0, 0)});
    same(s.click(pi::PATTERN_SOUND, 5), "", "a key already down is not pressed again");
    s.run({cmd(33, 5, 0, 0)});
    same(s.click(pi::PATTERN_NOTHING), "", "nothing");
    same(s.key(4), "", "a key with nothing waiting for one");
}

// Rest: a place tapped, dragged from and held; + ; past + ; copy ; remove by how long.
static void rest() {
    Stand s;
    const pi::PatternKind PLACE = pi::PATTERN_PLACE, COPY = pi::PATTERN_COPY,
                          REMOVE = pi::PATTERN_REMOVE;
    three(s.c);
    same(s.words(), "/", "nothing to say");
    // A tap.
    same(s.push(PLACE, 1), "", "a place down: nothing yet");
    same(s.words(), "/", "and nothing said");
    same(s.up(), "37 1 1 1", "up: it loops");
    same(s.words(), "/looping place 2. Again for all", "one place loops");
    same(s.place(1), "37 1 1 1", "again: the same command");
    same(s.words(), "/", "and the whole chain is back");
    // A drag, either way, once.
    s.push(PLACE, 2);
    s.drag(1);
    same(s.words(), "/let go to loop places 2 to 3", "a drag from 3 to 2");
    same(s.wait(3), "", "however long it takes");
    same(s.state(), "rest", "a drag is not a hold");
    same(s.up(), "37 1 2 1", "the range");
    same(s.words(), "/looping 2 to 3. Again for all", "a range loops");
    s.push(PLACE, 1);
    s.drag(9);
    same(s.words(), "/let go for the whole chain",
         "the range that loops: past the last is the last");
    same(s.up(), "37 1 2 1", "the same command, and the engine lets it go");
    same(loop(s.g), "-", "as the sentence said");
    s.push(PLACE, 0);
    s.drag(2);
    same(s.words(), "/let go for the whole chain", "every place");
    same(s.up(), "37 0 2 1", "sent as any other");
    same(cat({loop(s.g), s.words()}), "-/", "and the engine makes it none");
    s.place(1);
    s.push(PLACE, 0);
    s.drag(2);
    s.up();
    same(loop(s.g), "-", "with a place looped too: the whole chain, as the sentence said");
    // Out and back.
    s.push(PLACE, 1);
    s.drag(2);
    s.drag(1);
    same(s.words(), "/let go to loop place 2", "out and back: one place");
    same(cat({s.wait(3), s.state()}), "rest", "and moved, so not a hold");
    same(s.up(), "37 1 1 1", "a tap");
    s.push(PLACE, 1);
    s.drag(0);
    same(s.words(), "/let go to loop places 1 to 2", "a loop on, and another range");
    s.drag(1);
    same(s.words(), "/let go for the whole chain", "out and back on the place that loops");
    same(s.up(), "37 1 1 1", "the same command");
    same(loop(s.g), "-", "as the sentence said");
    // esc with a place down or a drag.
    s.push(PLACE, 1);
    same(s.esc(), "", "esc drops a place");
    same(s.up(), "", "and it sends nothing");
    s.push(PLACE, 1);
    s.drag(2);
    s.esc();
    same(cat({s.up(), s.words()}), "/", "nor a drag");
    hold(!s.h.back(s.g).ours, "esc is then not the pattern's");

    // Held half a second: Copying of its pattern; lifting does nothing.
    s.push(PLACE, 1);
    s.wait(0.49);
    same(s.state(), "rest", "0.49 s is not a hold");
    s.wait(0.01);
    same(s.state(), "copying", "0.5 s is");
    same(s.words(), "copy pattern 2 to/press where the copy goes", "of the place held");
    same(cat({s.up(5), s.state()}), "copying", "lifting changes nothing, and nothing times out");
    same(s.key(3), "39 1 0 3 | 28 0 0 3", "the copy, and it joins, on one frame");
    same(cat({line(s.g), ", ", s.state()}), "1 2 3 4, rest", "at the end, and finished");
    same(s.words(), "/copied 2 to 4 and added it", "its answer");
    // No frame was drawn between: the release sees the half second by itself.
    s.push(PLACE, 1);
    same(cat({s.up(0.6), s.state()}), "copying", "held 0.6 s, seen only as it lifts");
    same(s.words(), "copy pattern 2 to/press where the copy goes", "the answer has gone");
    same(cat({s.push(COPY), s.state()}), "rest", "copy cancels");
    same(s.words(), "/", "with no answer");

    // An answer stands until a press that takes it away.
    auto answered = [&] {
        s.push(COPY);
        s.key(3);  // used: asks
        s.key(3);
        same(s.words(), "/copied 1 to 4", "onto one that is in the chain");
    };
    answered();
    s.click(pi::PATTERN_CELL, 1, 1);
    s.click(pi::PATTERN_CELL, 1, 1);
    s.click(pi::PATTERN_SOUND, 1);
    s.wait(1000);
    same(s.words(), "/copied 1 to 4", "a cell, a number and time leave it");
    s.esc();
    same(s.words(), "/copied 1 to 4", "and esc");
    s.push(PLACE, 9);
    same(cat({s.up(), s.words()}), "/", "past +: nothing sent, and it goes");
    answered();
    s.push(PLACE, 1);
    same(s.words(), "/", "a place, as it goes down");
    s.esc();
    answered();
    s.push(PLACE, 4);
    s.push(COPY);
    same(s.words(), "/", "+ and done");

    // remove: the looped place, a range, the last; and what is said names the pattern.
    s.place(1);
    same(s.click(REMOVE), "38 0 0 0", "remove");
    same(cat({line(s.g), s.words()}), "1 3 4/took out 2. Pattern 2 is kept", "the looped place");
    s.push(PLACE, 1);
    s.drag(2);
    s.up();
    same(s.click(REMOVE), "38 0 0 0", "a range");
    same(cat({line(s.g), s.words()}), "1/took them out. Patterns kept", "both");
    s.run({cmd(28, 0, 0, 4), cmd(28, 0, 0, 2)});
    same(s.click(REMOVE), "38 0 0 0", "with none looped");
    same(cat({line(s.g), s.words()}), "1 5/took out 3. Pattern 3 is kept", "the last");
    // It names the pattern, not the place: 1 5 9, and place 2 looped.
    s.run({cmd(28, 0, 0, 8)});
    s.place(1);
    s.click(REMOVE);
    same(cat({line(s.g), s.words()}), "1 9/took out 5. Pattern 5 is kept",
         "place 2 held pattern 5");
    s.click(REMOVE);
    same(s.words(), "/took out 9. Pattern 9 is kept", "and the last, place 2 now");
    s.run({cmd(28, 0, 0, 4)});
    // Held.
    s.push(REMOVE);
    s.wait(0.24);
    same(s.words(), "/", "0.24 s: no warning, and the answer went as it went down");
    s.wait(0.01);
    same(s.words(), "/keep holding to clear", "0.25 s: the warning");
    same(cat({s.wait(0.49), s.up(0)}), "", "let go at 0.74 s: nothing");
    same(cat({line(s.g), s.words()}), "1 5/", "and nothing went");
    s.push(REMOVE);
    s.t += 0.75;
    s.see();
    pi::PatternSent once = s.h.follow(s.g, s.t);
    same(said(once), "27 0 0 0", "0.75 s: PATTERN, the one playing");
    same(said(s.h.follow(s.g, s.t)), "", "once, before the view shows it too");
    s.act(once);
    same(cat({line(s.g), s.words()}), "1/cleared to pattern 1", "one place");
    same(cat({s.wait(3), s.up()}), "", "once, and lifting does nothing");
    same(s.words(), "/cleared to pattern 1", "the answer stands");
    // One place: remove is dim, a tap says so, a hold still copies.
    same(cat({s.click(REMOVE), s.push(REMOVE), s.wait(2), s.up()}), "", "dim: no tap, no hold");
    same(s.words(), "/cleared to pattern 1", "no words, and the answer stays");
    same(s.place(0), "", "the only place: nothing sent");
    same(s.words(), "/only one place. Press + to add", "and it says why");
    s.push(PLACE, 0);
    s.wait(0.5);
    s.up();
    same(s.key(8), "39 0 0 8 | 28 0 0 8", "held, it copies: 1 to 9");
}

// Copying: who cancels, who asks, what joins.
static void copying() {
    Stand s;
    const pi::PatternKind PLACE = pi::PATTERN_PLACE, COPY = pi::PATTERN_COPY,
                          REMOVE = pi::PATTERN_REMOVE;
    three(s.c);
    same(s.push(COPY), "", "copy sends nothing");
    same(s.words(), "copy pattern 1 to/press where the copy goes", "of the one playing");
    hold(s.h.taking(s.g).free == 3 && s.h.taking(s.g).of == 0, "4 is the next free, 1 the source");
    same(cat({s.key(0), s.state()}), "rest", "the source's own key cancels");
    s.push(COPY);
    same(cat({s.place(0), s.state()}), "rest", "and its number on the line");
    same(s.words(), "/", "with no answer");
    s.push(COPY);
    same(s.place(1), "", "a used one asks");
    same(s.words(), "copy pattern 1 to/2 is used. Press it again", "and says so");
    same(s.key(2), "", "another used one");
    same(s.words(), "copy pattern 1 to/3 is used. Press it again", "asks in its place");
    same(cat({s.click(REMOVE), s.wait(2), s.state()}), "copying", "remove is dim");
    s.click(pi::PATTERN_CELL, 1, 1);
    s.click(pi::PATTERN_CELL, 1, 1);
    hold(s.h.taking(s.g).again == 2, "a step leaves it asking");
    same(s.place(2), "39 0 0 2", "the same one again: no CHAIN, it is in the chain");
    same(cat({line(s.g), s.words()}), "1 2 3/copied 1 to 3", "and it says no more than that");
    // Asked, and a free one chosen instead.
    s.push(COPY);
    s.key(1);
    same(s.key(15), "39 0 0 15 | 28 0 0 15", "a free one at once");
    same(s.words(), "/copied 1 to 16 and added it", "two digits");
    s.push(COPY);
    same(cat({s.esc(), s.state()}), "rest", "esc cancels");
    // The looped place's, a range's first; fixed when Copying begins.
    s.push(PLACE, 1);
    s.drag(2);
    s.up();
    s.push(COPY);
    same(s.words(), "copy pattern 2 to/press where the copy goes", "a range's first");
    s.run({cmd(37, 0, 0, 0)});
    same(s.key(4), "39 1 0 4 | 28 0 0 4", "the loop gone since: still of 2");
    s.run({cmd(5, 0, 0, 1)}, 6100);
    s.push(COPY);
    hold(s.g.active == 0, "pattern 1 plays");
    s.run({}, 24000);
    hold(s.g.active == 1, "the bar ends: 2 plays");
    same(s.words(), "copy pattern 1 to/press where the copy goes", "still of 1");
    same(s.key(6), "39 0 0 6 | 28 0 0 6", "1 to 7");
    // Sixteen places: made, and not added.
    std::vector<pi_cmd> more(10, cmd(28, 0, 0, 0));
    s.run(more);
    hold(s.g.lineLen == 16, "sixteen places");
    s.push(COPY);
    same(s.key(9), "39 1 0 9", "of 2, which plays: the copy alone");
    same(s.words(), "/copied 2 to 10. Chain is full", "and it says why");
    // Free: the first unused after the source, round past 16. Used here: 1 2 3 5 7 10 16.
    s.h = pi::PatternHand();
    hold(pi::patternFree(s.g, 0) == 3 && pi::patternFree(s.g, 3) == 5 &&
             pi::patternFree(s.g, 9) == 10 && pi::patternFree(s.g, 15) == 3,
         "free of 1, 4, 10 and 16: 4, 6, 11 and 4");
    s.g.used = 0xFFFF;
    hold(pi::patternFree(s.g, 0) == -1, "none free");
}

// Adding by +, and New and Adding by `pattern` on Rhythm: the numbers on the line do as its keys.
// The engine's half of D222: a place added ends a loop, by `+` or by a copy that joins (B4), and one added
// after the last place was removed while it played is the one that plays next (B8 (a)).
static void added() {
    Stand s;
    const pi::PatternKind PLACE = pi::PATTERN_PLACE, COPY = pi::PATTERN_COPY,
                          REMOVE = pi::PATTERN_REMOVE;
    three(s.c);
    s.place(1);
    s.push(PLACE, 3);
    same(loop(s.g), "1-1", "+ alone ends no loop");
    same(cat({s.key(4), ", ", line(s.g), ", ", loop(s.g)}), "28 0 0 4, 1 2 3 5, -", "a place does");
    s.push(COPY);
    s.place(1);
    s.push(COPY);
    s.key(2);
    same(cat({s.key(2), ", ", loop(s.g)}), "39 1 0 2, 1-1", "a copy that does not join ends none");
    s.push(COPY);
    same(cat({s.key(6), ", ", line(s.g), ", ", loop(s.g)}), "39 1 0 6 | 28 0 0 6, 1 2 3 5 7, -",
         "one that joins does");
    same(s.words(), "/copied 2 to 7 and added it", "the answer is the copy's");
    // Playing, 24000 frames a pattern: place 3 of 1 2 3, taken out, then 5 added.
    Stand p;
    three(p.c);
    p.run({cmd(5, 0, 0, 1)}, 6100);
    p.run({}, 48000);
    same(line(p.g), "1 2 3 @2", "the last place plays");
    p.click(REMOVE);
    same(cat({line(p.g), ", ", loop(p.g)}), "1 2 waits, - then 0", "taken out: the first is next");
    p.push(PLACE, 2);
    p.key(4);
    same(cat({line(p.g), ", ", loop(p.g)}), "1 2 5 waits, - then 2", "5 added: it is next");
    same(cat({p.push(COPY), p.words()}), "/Lands at the end of the bar", "done, and it waits");
    p.run({}, 24000);
    same(line(p.g), "1 2 5 @2", "and it plays");
}

static void adding() {
    Stand s;
    const pi::PatternKind PLACE = pi::PATTERN_PLACE, COPY = pi::PATTERN_COPY,
                          REMOVE = pi::PATTERN_REMOVE;
    three(s.c);
    s.place(0);
    same(s.push(PLACE, 3), "", "+ sends nothing");
    same(cat({s.up(), s.state()}), "adding", "and waits");
    same(loop(s.g), "0-0", "the loop stays until a pattern is added");
    same(s.words(), "chain 1 2 3/press to add, then done", "the chain so far");
    same(s.key(4), "28 0 0 4", "a key");
    s.run({cmd(37, 0, 0, 0)});
    same(s.place(4), "28 0 0 4", "a number on the line, as it goes down");
    same(s.place(15), "28 0 0 15", "an empty one");
    same(cat({line(s.g), ", ", s.words()}),
         "1 2 3 5 5 16, chain 1 2 3 5 5 16/press to add, then done", "in order, twice allowed");
    same(s.push(PLACE, 0), "28 0 0 0", "a number has no hold");
    same(cat({s.wait(2), s.up(), s.state()}), "adding", "nor anything as it lifts");
    s.click(pi::PATTERN_CELL, 1, 1);
    s.click(pi::PATTERN_CELL, 1, 1);
    same(s.state(), "adding", "a step leaves it");
    same(s.click(REMOVE), "38 0 0 0", "remove takes the last");
    hold(s.answer.empty(), "and leaves no answer behind the words");
    same(cat({line(s.g), ", ", s.words()}),
         "1 2 3 5 5 16, chain 1 2 3 5 5 16/press to add, then done", "and says nothing of its own");
    s.run({cmd(37, 1, 1, 1)});
    same(s.click(REMOVE), "37 0 0 0 | 38 0 0 0", "a loop asked for goes first");
    same(cat({line(s.g), ", ", loop(s.g), ", ", s.state()}), "1 2 3 5 5, -, adding",
         "the last place, not the looped one");
    s.push(REMOVE);
    s.wait(0.3);
    same(s.words(), "chain 1 2 3 5 5/keep holding to clear", "the label stays");
    same(cat({s.up(), s.state()}), "adding", "let go: nothing");
    for (int i = 0; i < 11; i++) s.key(0);
    same(s.words(), "chain 1 2 3 5 5 1 1 1 1 1 1 1 1 1 1 1/the chain is full. Press done",
         "sixteen do not finish it");
    same(s.key(6), "28 0 0 6", "one more is sent");
    same(cat({line(s.g), ", ", s.state()}), "1 2 3 5 5 1 1 1 1 1 1 1 1 1 1 1, adding",
         "and nothing comes of it");
    same(cat({s.push(COPY), s.state()}), "rest", "done");
    same(s.words(), "/", "no answer");
    s.click(REMOVE);
    s.push(PLACE, 15);
    same(s.state(), "adding", "+ again");
    s.push(REMOVE);
    same(s.wait(0.75), "27 0 0 0", "remove held: finished, and PATTERN");
    same(cat({s.up(), s.state(), s.words()}), "rest/cleared to pattern 1", "one place");
    s.push(PLACE, 1);
    same(cat({s.esc(), s.state()}), "rest", "esc finishes");

    // `pattern`, down on Rhythm.
    s.run({cmd(28, 0, 0, 1)});
    s.run({cmd(32, 17, 0, 0)});
    same(cat({s.state(), ", ", s.words()}), "new, new chain/press patterns in order", "New");
    same(cat({s.click(REMOVE), s.wait(2), s.words()}), "new chain/press patterns in order",
         "remove is dim");
    same(s.push(COPY), "33 17 0 0", "done: pattern comes up");
    same(cat({s.state(), ", ", line(s.g)}), "rest, 1 2", "nothing changed");
    s.run({cmd(32, 17, 0, 0)});
    same(cat({s.esc(), ", ", s.state()}), "33 17 0 0, rest", "esc too");
    s.run({cmd(32, 17, 0, 0)});
    same(s.place(2), "32 2 0 0 | 33 2 0 0", "a number is a finger on that key");
    same(cat({s.state(), ", ", s.words()}), "adding, chain 3/press to add, then done",
         "a new chain");
    same(s.click(REMOVE), "", "one place: dim");
    same(cat({s.place(2), ", ", s.words()}),
         "32 2 0 0 | 33 2 0 0, chain 3 3/press to add, then done", "and it adds");
    hold(s.h.taking(s.g).mode == pi::TAKING_NOTHING, "the keys are Rhythm's own");
    s.run({cmd(32, 4, 0, 0), cmd(33, 4, 0, 0)});
    same(s.words(), "chain 3 3 5/press to add, then done", "a key, by the core itself");
    s.push(REMOVE);
    same(s.wait(0.75), "33 17 0 0 | 27 0 0 2", "remove held: finished first, then PATTERN");
    same(cat({s.up(), s.state(), ", ", line(s.g)}), "rest, 3", "cleared to the one playing");

    // What ends what. `pattern` drops a copy; sound, bpm, function and fx finish or cancel; play and
    // write do not.
    s.push(COPY);
    s.run({cmd(32, 17, 0, 0)});
    same(s.state(), "new", "pattern from Copying");
    hold(!s.h.copying, "the copy is dropped");
    s.run({cmd(33, 17, 0, 0)});
    same(s.state(), "rest", "and does not come back");
    for (uint8_t k : {16, 18, 19, 20}) {
        s.push(PLACE, 1);
        s.run({cmd(32, k, 0, 0)});
        same(s.state(), "rest", "a key that gives the grid a meaning finishes +");
        s.push(COPY);
        same(s.state(), "copying", "already down, it does not end what begins under it");
        s.run({cmd(33, k, 0, 0)});
        s.wait();
        s.run({cmd(32, k, 0, 0)});
        same(s.state(), "rest", "and cancels copy");
        s.run({cmd(33, k, 0, 0)});
    }
    for (uint8_t k : {21, 22}) {
        s.push(PLACE, 1);
        s.run({cmd(32, k, 0, 0), cmd(33, k, 0, 0)});
        same(s.state(), "adding", "play and write do not");
        s.push(COPY);
    }
    s.push(PLACE, 0);
    s.run({cmd(32, 17, 0, 0)});
    same(cat({s.up(), s.state()}), "new", "pattern while a place is down drops the place");
}

// `pattern` as the engine is told of it: the audio thread's half (choosing.hpp).
static void gesture() {
    pi::PatternGesture p;
    const int SOUND = PI_KEY_SOUND, PAT = PI_KEY_PATTERN, BPM = PI_KEY_BPM,
              FUNCTION = PI_KEY_FUNCTION, FX = PI_KEY_FX, WRITE = PI_KEY_WRITE;
    auto tap = [&](int k) {
        p.key(k, true);
        p.key(k, false);
    };
    tap(3);
    hold(p.now() == pi::GESTURE_NONE, "a key alone");
    p.key(PAT, true);
    hold(p.now() == pi::GESTURE_NEW, "pattern down: New");
    for (int k : {SOUND, BPM, FX}) {
        p.key(k, true);
        tap(4);
        p.key(k, false);
        hold(p.now() == pi::GESTURE_NEW, "a key that is a sound, a volume or an effect is none");
    }
    p.key(WRITE, true);
    tap(4);
    p.key(WRITE, false);
    hold(p.now() == pi::GESTURE_NEW, "with write down it is a copy, no chain key");
    tap(4);
    hold(p.now() == pi::GESTURE_ADDING, "a pattern: Adding");
    p.key(PAT, false);
    hold(p.now() == pi::GESTURE_NONE, "up: Rest");
    for (int k : {FUNCTION, WRITE}) {
        p.key(k, true);
        p.key(PAT, true);
        tap(4);
        hold(p.now() == pi::GESTURE_NONE, "function or write first is the chord: no state");
        p.key(k, false);
        p.key(PAT, false);
    }
}

// Rhythm's side: which key presses are the module's (audio thread), and what the keys show.
static void taking() {
    pi::KeyTaker t;
    const uint32_t PLAY = 1u << PI_KEY_PLAY, WRITE = 1u << PI_KEY_WRITE;
    hold(!t.takes(4, true, 0) && !t.takes(4, false, 0) && t.next() == -1,
         "nothing armed: Rhythm's own");
    t.arm(pi::Taking{pi::TAKING_ADD, -1, -1, -1});
    hold(t.takes(4, true, 0) && t.next() == 4 && t.next() == -1, "armed: key 5 is the module's");
    hold(t.takes(4, false, 0) && t.next() == -1, "its release too, and it says nothing");
    hold(!t.takes(int(PI_KEY_PLAY), true, 0), "a function key never is");
    for (uint32_t k : {PI_KEY_SOUND, PI_KEY_PATTERN, PI_KEY_BPM, PI_KEY_FUNCTION, PI_KEY_FX})
        hold(!t.takes(4, true, 1u << k) && !t.takes(4, false, 0) && t.next() == -1,
             "a function key held: Rhythm's own");
    hold(t.takes(4, true, PLAY | WRITE), "play and write held change nothing");
    t.arm(pi::Taking{pi::TAKING_NOTHING, -1, -1, -1});
    hold(t.takes(4, false, 0), "let go before the key: its release is still not Rhythm's");
    hold(!t.takes(4, true, 0), "and the next press is");
    // A key pressed as Rhythm's own comes up as Rhythm's own, whatever was armed between.
    t.arm(pi::Taking{pi::TAKING_COPY, 6, 2, 9});
    hold(!t.takes(4, false, 0), "a key Rhythm had comes up in Rhythm");
    pi::Taking now = t.armed();
    hold(now.mode == pi::TAKING_COPY && now.free == 6 && now.again == 2 && now.of == 9,
         "the drawing sees it");
    t.arm(pi::Taking{pi::TAKING_COPY, -1, -1, 0});
    now = t.armed();
    hold(now.free == -1 && now.again == -1, "none free, none asked");
    // The word on each of Rhythm's keys: the page's and the terminal's (D216 item 5; Kenny,
    // 2026-12-30).
    auto word = [](pi::Taking x, int k) {
        const char* w = pi::takingWord(x, k);
        return std::string(w ? w : "");
    };
    const pi::Taking asked = {pi::TAKING_COPY, 4, 1, 0};
    same(word(asked, 1), "again", "a used key that asks for a second press");
    same(word(asked, 4), "free", "the next free one");
    same(word(asked, 0), "copy", "the source (D222)");
    same(word(asked, 5), "", "any other key");
    same(word(pi::Taking{pi::TAKING_NOTHING, 4, 1, 0}, 1), "", "nothing waits");

    // The lights are the core's own under a held pattern (ENGINE.md section 21), with nothing held.
    Core a, b;
    for (Core* c : {&a, &b})
        c->send({cmd(16, 0, 0, 1), cmd(29, 0, 0, 3), cmd(29, 0, 0, 8), cmd(28, 0, 0, 3),
                 cmd(28, 0, 0, 12)});
    b.send({cmd(32, uint8_t(PI_KEY_PATTERN), 0, 0)});
    for (int waits = 0; waits < 2; waits++) {
        for (int n = 0; n < 16; n++)
            for (bool lit : {false, true}) {
                pi::Lights x = pi::takingLights(a.view, n, lit, false),
                           y = pi::keyLights(b.view, n, true, false, pi::Routes{}, false, lit);
                hold(x.field == y.field && x.stitch == y.stitch && x.bar == y.bar && !x.frame &&
                         !x.twill && !x.core && !x.fern && x.mark == pi::MARK_NONE,
                     "key " + std::to_string(n + 1) + " as under a held pattern");
                // While a copy waits: used and in the chain alone, no ochre and no flicker (D222).
                pi::Lights z = pi::takingLights(a.view, n, lit, true);
                hold(z.field == bool(a.view[PI_VIEW_USED + n / 8] >> n % 8 & 1) &&
                         z.stitch == y.stitch && !z.bar,
                     "key " + std::to_string(n + 1) + " while a copy waits");
            }
        for (Core* c : {&a, &b})  // and with a chain that waits
            c->send({cmd(5, 0, 0, 1), cmd(27, 0, 0, 5), cmd(28, 0, 0, 8)}, 10);
    }
    hold(b.view[PI_VIEW_NEXT_LEN] == 2, "the second time round a chain waited");
}

static void sides() {
    pi::KeyTaker t;
    pi::KeySides s;
    const pi::Taking none{}, add = {pi::TAKING_ADD, -1, -1, -1}, copy = {pi::TAKING_COPY, 4, -1, 0};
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
    g.gesture = pi::GESTURE_NONE;
    pi::PatternHand h;
    auto place = [&](int i, bool turn = true) {
        pi::PatternPlace l = pi::patternPlace(g, h, i, turn);
        return std::string(l.kind == pi::PLACE_PATTERN  ? std::to_string(l.pattern + 1)
                           : l.kind == pi::PLACE_NUMBER ? "#" + std::to_string(l.pattern + 1)
                           : l.kind == pi::PLACE_PLUS   ? "+"
                                                        : "empty") +
               (l.lit ? " lit" : "") + (l.dark ? " dark" : "") + (l.frame ? " frame" : "") +
               (l.in ? " in" : "") + (l.free ? " free" : "") + (l.sure ? " sure" : "");
    };
    same(place(0), "1 lit", "a place");
    same(place(1), "1 lit frame", "the place playing");
    same(place(2), "16 lit", "the last");
    same(place(3), "+", "then +");
    same(place(4), "empty", "then nothing");
    // While choosing it is the patterns (D222): used 1, 2 and 16, 1 and 16 in the chain, 2 playing.
    g.used = 0x8003;
    g.active = 1;
    auto sixteen = [&] {
        std::string out = place(0) + ", " + place(1) + ", " + place(2) + ", " + place(15);
        for (int i = 3; i < 15; i++) hold(place(i).substr(0, 1) == "#", "no + and no place");
        return out;
    };
    h.adding = true;
    same(sixteen(), "#1 lit in, #2 lit frame, #3, #16 lit in", "+ waits");
    hold(place(1, false) == "#2 lit frame", "the pattern playing does not flicker");
    h.adding = false;
    for (uint8_t p : {pi::GESTURE_NEW, pi::GESTURE_ADDING}) {
        g.gesture = p;
        same(sixteen(), "#1 lit in, #2 lit frame, #3, #16 lit in", "pattern on Rhythm");
    }
    g.gesture = pi::GESTURE_NONE;
    h.copying = true;
    h.of = 0;
    h.again = 15;
    same(sixteen(), "#1 lit in, #2 lit, #3 free, #16 lit in sure", "copy waits, and 16 asks");
    h.copying = false;
    h.again = -1;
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
    char out[64];
    auto head = [&](const pi::PatternPicture* p) {
        pi::patternWords(p, out, sizeof out);
        hold(std::string(out).size() <= 46, std::string("too long for the head: ") + out);
        return std::string(out);
    };
    same(head(nullptr), "no Rhythm beside me", "alone");
    same(head(&g), "pattern 6 \xC2\xB7 16 steps", "the module's head keeps the pattern's name");
    g.length = 1;
    same(head(&g), "pattern 6 \xC2\xB7 1 step", "one step");

    // Rhythm's display (D222, "The words"): the first row that holds, each with the numbers that make it
    // longest. A sentence is 33 characters or fewer, a label 57.
    pi::ChainShown c{};
    pi::Grip none = {-1, -1, false}, grip = none;
    pi::Taking taking = {pi::TAKING_NOTHING, -1, -1, -1};
    uint8_t p = pi::GESTURE_NONE;
    std::string answer;
    auto said = [&] {
        pi::ChainWords w = pi::chainWords(c, p, taking, grip, answer.c_str());
        hold(std::string(w.sentence).size() <= 33, std::string("too long: ") + w.sentence);
        hold(std::string(w.label).size() <= 57, std::string("too long: ") + w.label);
        return std::string(w.label) + "/" + w.sentence;
    };
    c.lineLen = 16;
    for (int i = 0; i < 16; i++) c.line[i] = uint8_t(15 - i % 2);
    const std::string CHAIN = "chain 16 15 16 15 16 15 16 15 16 15 16 15 16 15 16 15";
    same(said(), "/", "Rest");
    c.moving = true;
    same(said(), "/", "stopped, a chain that waits says nothing");
    c.pick = 15;
    c.pickLen = 1;
    same(said(), "/looping place 16. Again for all", "stopped, the loop asked for");
    c.playing = true;
    same(said(), "/Lands at the end of the bar", "playing, something waits: before the loop");
    c.moving = false;
    same(said(), "/looping place 16. Again for all", "landed");
    c.pick = 9;
    c.pickLen = 7;
    same(said(), "/looping 10 to 16. Again for all", "a range");
    c.moving = true;
    answer = "copied 10 to 16 and added it";
    same(said(), "/copied 10 to 16 and added it", "an answer stands alone, over all of those");
    p = pi::GESTURE_NEW;
    same(said(), "new chain/press patterns in order", "New");
    p = pi::GESTURE_ADDING;
    same(said(), CHAIN + "/the chain is full. Press done", "sixteen");
    p = pi::GESTURE_NONE;
    taking.mode = pi::TAKING_ADD;
    same(said(), CHAIN + "/the chain is full. Press done", "by + the same");
    c.lineLen = 2;
    same(said(), "chain 16 15/press to add, then done", "Adding");
    taking = {pi::TAKING_COPY, 3, -1, 15};
    same(said(), "copy pattern 16 to/press where the copy goes", "Copying");
    taking.again = 9;
    same(said(), "copy pattern 16 to/10 is used. Press it again", "one asks");
    grip = {-1, -1, true};
    same(said(), "copy pattern 16 to/keep holding to clear",
         "remove held on the other side: before all, the label as it was");
    // A drag on one side while the other waits: the side that began last (D220 item 6).
    c.lineLen = 16;
    grip = {9, 15, false};
    same(said(), "/let go for the whole chain", "over the range that loops");
    grip = {9, 14, false};
    same(said(), "/let go to loop places 10 to 15", "another range");
    grip = {0, 15, false};
    same(said(), "/let go for the whole chain", "every place");
    grip = {15, 15, false};
    same(said(), "/let go to loop place 16", "one place");
}

static void room() {
    pi::Queue<int, 8> q;
    hold(q.room() == 8, "an empty queue of 8");
    for (int i = 0; i < 6; i++) q.push(i);
    hold(q.room() == 2, "two places left");
    int v;
    q.pop(v);
    hold(q.room() == 3, "and one more once read");
    // Several at once: seen together, or not at all (D222: a copy and its CHAIN land on one frame).
    const int four[4] = {10, 11, 12, 13};
    hold(!q.push(four, 4) && q.room() == 3, "four do not go into three places");
    hold(q.push(four, 3) && q.room() == 0, "three do");
    int last = 0;
    while (q.pop(v)) last = v;
    hold(last == 12, "in order");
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
    rest();
    copying();
    added();
    adding();
    gesture();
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
