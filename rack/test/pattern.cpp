// The pattern module beside Rhythm in Rack (issue 5; D177, D187, D190), held where Rack is not
// needed: rack/src/pattern.hpp, on the native core. Every expected value was worked by hand from
// D177, D190, D198 and design/DESIGN.md's table before the code was written.
//
//   face     where each target answers: a cell, and the half millimetre to its neighbour; a row's
//            number; a slot; the two keys; nothing in the chain strips, nor at 116 mm or below,
//            where cables from Rhythm's jack row hang.
//   read     the rows, the length and the chain of the active pattern and of another, from the
//            core's own view and snapshot; the chosen row live from the view; a row just left
//            kept until a newer snapshot; while sound is held, the view's field is not steps.
//   press    what each press sends, in each state, and nothing more.
//   words    the head's line, in each state, and that each fits the 52 mm it has.
//   room     a gesture goes into Rhythm's queue whole or not at all.
//   readers  the locked snapshot reader gives the newest, again and again.
//
// SPDX-License-Identifier: MIT
#include "../src/pattern.hpp"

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
        same(at(17.86f + 5.08f * r, 112.45f), "3 " + std::to_string(r) + " 0", "a slot");
        same(at(17.86f + 5.08f * r, 102.29f), NOTHING, "the chain is for seeing");
        same(at(17.86f + 5.08f * r, 107.37f), NOTHING, "the next chain is for seeing");
        same(at(17.86f + 5.08f * r, 116.0f), NOTHING, "nothing at 116 mm: cables");
    }
    same(at(57.6f, 7.2f), "4 0 0", "duplicate");
    same(at(78.2f, 11.8f), "4 0 0", "duplicate");
    same(at(79.8f, 7.2f), "5 0 0", "copy to");
    same(at(96.4f, 11.8f), "5 0 0", "copy to");
    for (float x : {-1.f, 2.f, 30.f, 79.f, 98.5f, 102.f})
        same(at(x, 9.5f), NOTHING, "the head's words and the margins");
    same(at(98.f, 60.f), NOTHING, "the right margin");
    same(at(2.f, 60.f), NOTHING, "the left margin");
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
    reader.read(c.view, 1, c.snap.data(), 1, -1, g);
    hold(g.p == 0 && g.active == 0 && g.chosen == 0 && !g.playing && g.step == -1, "the start");
    hold(g.rows[0] == 0x0101 && g.rows[1] == 0x0002 && g.rows[3] == 0x8000 && g.rows[2] == 0,
         "pattern 1's rows");
    hold(g.length == 16, "pattern 1's length");
    hold(g.chainLen == 2 && g.chain[0] == 0 && g.chain[1] == 2 && g.nextLen == 0, "the chain 1 3");
    hold(g.used == 0x0005 && g.chained == 0x0005 && g.place == 0, "used and chained 1 3");
    hold(g.free == 1, "the lowest unused slot is 2");
    reader.read(c.view, 1, c.snap.data(), 1, 2, g);
    hold(g.p == 2 && g.active == 0 && g.length == 12, "pattern 3 shown, 12 steps");
    hold(g.rows[0] == 0x0101 && g.rows[1] == 0 && g.rows[3] == 0x8000, "pattern 3's rows");
    reader.read(c.view, 1, c.snap.data(), 1, 9, g);
    hold(g.length == 16 && g.rows[0] == 0, "an unwritten pattern is empty, 16 steps");

    // Live: a cell on sound 6, step 3. The view has it at once; the snapshot not yet.
    c.send({cmd(36, 5, 2, 0)});
    reader.read(c.view, 1, c.snap.data(), 1, -1, g);
    hold(g.chosen == 5 && g.rows[5] == 0x0004, "the chosen row is the view's, live");
    // Another row chosen before a snapshot came: sound 6's step stays.
    c.send({cmd(36, 0, 1, 0)});
    reader.read(c.view, 1, c.snap.data(), 1, -1, g);
    hold(g.rows[5] == 0x0004 && g.rows[0] == 0x0103, "a row just left stays until a snapshot");
    // Sound held: the field is the sounds in use, not steps.
    c.send({cmd(32, 16, 0, 0)});
    reader.read(c.view, 1, c.snap.data(), 1, -1, g);
    hold(g.rows[0] == 0x0103, "sound held: the field is not taken for the row");
    c.send({cmd(33, 16, 0, 0)});
    // A newer snapshot is the truth, whatever was seen before: here, the step taken off behind it.
    c.send({cmd(16, 5, 2, 0)});
    c.take();
    reader.read(c.view, 2, c.snap.data(), 2, -1, g);
    hold(g.rows[5] == 0, "a newer snapshot replaces the row remembered");
    // No snapshot yet: the chosen row alone.
    pi::PatternReader fresh;
    fresh.read(c.view, 0, nullptr, 0, -1, g);
    hold(g.rows[0] == 0x0103 && g.rows[1] == 0 && g.length == 16, "no snapshot: the view's row");

    // Playing, the playhead is a step of the pattern that plays, and of no other shown.
    // 120 bpm at 48 kHz: a step is 6000 frames, and play starts at the next boundary (the header's
    // PI_CMD_PLAY), 6000, since a few frames have run: steps 1, 2 and 3 at 6000, 12000 and 18000.
    c.send({cmd(5, 0, 0, 1)}, 6000 * 3 + 10);
    reader.read(c.view, 2, c.snap.data(), 2, -1, g);
    hold(g.playing && g.step == 2, "the playhead on step 3");
    reader.read(c.view, 2, c.snap.data(), 2, 2, g);
    hold(g.step == -1, "no playhead on a pattern shown that is not playing");
}

static void press() {
    Core c;
    pi::PatternReader reader;
    pi::PatternPicture g;
    pi::PatternHand h;
    auto look = [&] {
        c.take();
        reader.read(c.view, 9, c.snap.data(), 9, h.shown, g);
    };
    auto go = [&](pi::PatternKind k, int a = 0, int b = 0) {
        look();
        pi::PatternSent s = h.press(pi::PatternTarget{k, uint8_t(a), uint8_t(b)}, g);
        c.send(std::vector<pi_cmd>(s.c, s.c + s.n));
        return said(s);
    };
    auto hand = [&] {
        return std::to_string(h.shown) + " " + std::to_string(h.copying) + " " +
               std::to_string(h.again);
    };
    c.send({cmd(16, 0, 0, 1)});  // pattern 1 used
    // CELL is 36: its row, its step, the pattern looked at (D198).
    same(go(pi::PATTERN_CELL, 9, 2), "36 9 2 0", "a cell");
    same(go(pi::PATTERN_CELL, 2, 9), "36 2 9 0", "a cell, row and step the other way");
    // A row's number: sound (16) down, the key down and up, sound up.
    same(go(pi::PATTERN_SOUND, 11), "32 16 0 0 | 32 11 0 0 | 33 11 0 0 | 33 16 0 0", "a number");
    look();
    hold(g.chosen == 11, "the number chose sound 12");
    c.send({cmd(32, 16, 0, 0)});
    same(go(pi::PATTERN_SOUND, 4), "32 4 0 0 | 33 4 0 0", "sound already held: it stays held");
    c.send({cmd(33, 16, 0, 0), cmd(32, 18, 0, 0)});
    same(go(pi::PATTERN_SOUND, 5), "", "bpm held: key 6 would be a volume, so nothing");
    c.send({cmd(33, 18, 0, 0), cmd(32, 5, 0, 0)});
    same(go(pi::PATTERN_SOUND, 5), "", "a key already down is not pressed again");
    c.send({cmd(33, 5, 0, 0)});
    same(go(pi::PATTERN_NOTHING), "", "nothing");

    // Slots, stopped: that pattern at once. The active one: nothing.
    same(go(pi::PATTERN_SLOT, 3), "27 0 0 3", "a slot while stopped");
    same(go(pi::PATTERN_SLOT, 3), "", "the active slot");
    same(go(pi::PATTERN_SLOT, 0), "27 0 0 0", "back to pattern 1");
    // Playing: shown, and nothing sent. The same slot again, or the active one: back.
    c.send({cmd(5, 0, 0, 1)}, 100);
    same(go(pi::PATTERN_SLOT, 6), "", "a slot while playing sends nothing");
    same(hand(), "6 0 -1", "it is shown");
    same(go(pi::PATTERN_CELL, 1, 1), "36 1 1 6", "a cell carries the pattern looked at");
    same(go(pi::PATTERN_SLOT, 6), "", "the shown slot again");
    same(hand(), "-1 0 -1", "back to what plays");
    go(pi::PATTERN_SLOT, 6);
    same(go(pi::PATTERN_SLOT, 0), "", "the active slot");
    same(hand(), "-1 0 -1", "back to what plays");

    // duplicate: the lowest unused slot, and it is shown. Pattern 1 is used and active: slot 2.
    same(go(pi::PATTERN_DUPLICATE), "29 0 0 1", "duplicate");
    same(hand(), "1 0 -1", "the copy is shown");
    look();
    hold(g.used == 3, "slots 1 and 2 used");
    // copy to: armed and let go; its own slot nothing; unused at once; used on the second press.
    same(go(pi::PATTERN_COPY_TO), "", "copy to sends nothing");
    same(go(pi::PATTERN_COPY_TO), "", "and a second press lets it go");
    same(hand(), "1 0 -1", "let go");
    go(pi::PATTERN_COPY_TO);
    same(go(pi::PATTERN_SLOT, 0), "", "onto itself: nothing");
    same(go(pi::PATTERN_SLOT, 1), "", "a used slot asks");
    same(hand(), "1 1 1", "it asks for slot 2 again");
    same(go(pi::PATTERN_SLOT, 1), "29 0 0 1", "the second press copies");
    go(pi::PATTERN_COPY_TO);
    go(pi::PATTERN_SLOT, 1);
    same(go(pi::PATTERN_SLOT, 7), "29 0 0 7", "an unused slot copies at once");
    same(hand(), "7 0 -1", "done, and shown");
    // esc, a step at a time: copy to, then the pattern shown, then not ours.
    go(pi::PATTERN_COPY_TO);
    hold(h.back() && !h.copying && h.shown == 7, "esc lets copy to go");
    hold(h.back() && h.shown == -1, "esc goes back to what plays");
    hold(!h.back(), "esc is then not the pattern's");
    // Every slot used: duplicate says so.
    for (uint32_t p = 0; p < 16; p++) c.send({cmd(29, 0, 0, p)});
    look();
    hold(g.free == -1, "no slot is unused");
    same(go(pi::PATTERN_DUPLICATE), "", "all sixteen used: nothing");
    hold(h.full, "and the head says so");
    go(pi::PATTERN_NOTHING);
    hold(h.full, "a press on nothing changes nothing");
    go(pi::PATTERN_CELL, 0, 0);
    hold(!h.full, "until the next press");
}

static void words() {
    pi::PatternPicture g{};
    g.p = g.active = 5;
    g.length = 16;
    pi::PatternHand h;
    char out[64];
    auto line = [&](const pi::PatternPicture* p) {
        pi::patternWords(p, h, out, sizeof out);
        hold(std::string(out).size() <= 28, std::string("too long for the head: ") + out);
        return std::string(out);
    };
    same(line(nullptr), "no Rhythm beside me", "alone");
    same(line(&g), "pattern 6 \xC2\xB7 16 steps", "the head");
    g.length = 1;
    same(line(&g), "pattern 6 \xC2\xB7 1 step", "one step");
    g.p = 4;
    g.active = 1;
    g.playing = true;
    same(line(&g), "showing 5 \xC2\xB7 2 plays", "shown, not active");
    g.playing = false;
    same(line(&g), "showing 5 \xC2\xB7 2 is active", "shown, stopped");
    h.copying = true;
    g.active = 5;
    same(line(&g), "copy 6 to: choose a slot", "copy to");
    h.again = 15;
    same(line(&g), "16 is used: press it again", "a used slot");
    h = pi::PatternHand();
    h.full = true;
    same(line(&g), "all 16 slots are used", "all used");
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
    press();
    words();
    room();
    readers();
    std::printf("Pocket Instruments: the pattern module (rack/src/pattern.hpp): %d of %d checks.\n",
                checks - bad, checks);
    return bad ? 1 : 0;
}
