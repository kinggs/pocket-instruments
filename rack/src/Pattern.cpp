// The pattern, every sound at once, beside Rhythm (issue 5; D176, D177, D187, D190): a 20 HP
// expander that touches Rhythm's left edge. It has no engine, no jacks and no sound: it draws
// Rhythm's own beat and sends Rhythm the edits and fingers it already takes (pattern.hpp says
// which). It reads and writes through beside.hpp, on Rack's drawing thread, and uses none of Rack's
// expander messages. Its process() is Rack's empty one.
//
// It finds Rhythm by Rack's own pointer to the module touching its right edge, checked by its model.
// Alone, on Rhythm's wrong side or beside anything else it says so and a press does nothing.
//
// The self-test (rack/selftest.sh): a headless Rack has no drawing thread, so a module whose data
// has "patternTest" starts a thread that does what the drawing and a mouse would, through the same
// look() and pressAt(): "grid", beside a Rhythm on the bank's first beat; "cells", the presses of a
// Rhythm playing cells-choose-and-write, held there to that fixture's trace and views; "alone".
//
// ⚠ The look is a stand-in until Kenny rules it: the canvas's EdRack, as design/DESIGN.md has it.
// SPDX-License-Identifier: MIT
#include <rack.hpp>

#include <atomic>
#include <chrono>
#include <functional>
#include <thread>

#include "beside.hpp"
#include "face.hpp"
#include "pattern.hpp"

using namespace rack;
using namespace face;
extern Model* modelRhythm;
extern const char* const pi_build;

std::mutex& besideTurn() {
    static std::mutex turn;
    return turn;
}

struct Pattern : Module {
    // ---- The drawing thread's own (or the self-test's, in a headless Rack). ----
    pi::PatternReader reader;
    pi::PatternHand hand;
    pi::PatternPicture g = {};
    bool have = false;  // Rhythm is beside us and has shown a view
    const Module* was = nullptr;
    std::vector<uint8_t> snap;
    uint32_t snapSeen = 0;
    double coreUntil[PI_TRACKS] = {};
    std::atomic<uint32_t> sent{0};  // commands, for the self-test

    Pattern() { config(0, 0, 0, 0); }
    ~Pattern() {
        stop = true;
        if (tester.joinable()) tester.join();
        if (!testKind.empty())
            INFO(
                "Pocket Instruments pattern (removed): module %lld: %s: %u checks held, %u "
                "not%s%s; "
                "%u commands sent",
                (long long)id, testKind.c_str(), held, notHeld, notHeld ? ": first " : "",
                firstNot.c_str(), sent.load());
    }

    Beside* beside() {
        Module* m = rightExpander.module;
        return m && m->model == modelRhythm ? dynamic_cast<Beside*>(m) : nullptr;
    }
    // What Rhythm has now, into `g`. The snapshot is copied only when there is a newer one.
    bool look() {
        Beside* b = beside();
        if (rightExpander.module != was ||
            !b) {  // another neighbour, or none: nothing carried over
            was = rightExpander.module;
            reader = pi::PatternReader();
            hand = pi::PatternHand();
            snap.clear();
        }
        have = b && b->besideView().have;
        if (!have) return false;
        uint32_t count = b->besideCount();  // before the copy: it is at least that new
        if (snap.empty() || count != snapSeen) {
            snap = b->besideSnapshot();
            snapSeen = count;
        }
        const BesideView& v = b->besideView();
        reader.read(v.v, v.seen, snap.empty() ? nullptr : snap.data(), snapSeen, hand.shown, g);
        std::copy(v.coreUntil, v.coreUntil + PI_TRACKS, coreUntil);
        return true;
    }
    // A press at a point of the face, in mm. False: nothing answers there, or nothing is beside us.
    bool pressAt(float x, float y) {
        pi::PatternTarget t = pi::patternAt(x, y);
        if (t.kind == pi::PATTERN_NOTHING || !look()) return false;
        Beside* b = beside();
        if (!b->besideRoom(4)) return true;  // Rhythm is not running and its queue is full
        pi::PatternSent s = hand.press(t, g);
        if (s.n && b->besideSend(s.c, s.n)) sent += s.n;
        return true;
    }

    // ---- The self-test. ----
    std::string testKind;
    uint16_t want[4][PI_TRACKS] =
        {};  // "grid": the bank's first beat, worked by hand (selftest.sh)
    std::thread tester;
    std::atomic<bool> stop{false};
    uint32_t held = 0, notHeld = 0;  // written by the tester, read once it has stopped
    std::string firstNot;

    void hold(bool ok, const char* what) {
        (ok ? held : notHeld)++;
        if (!ok && firstNot.empty()) firstNot = what;
    }
    // One turn as the drawing thread: Rhythm's view taken, ours drawn from it, then `act`.
    // False once the neighbour has gone, or never came.
    bool turn(const std::function<void()>& act) {
        std::lock_guard<std::mutex> mine(besideTurn());
        Beside* b = beside();
        if (!b) return false;
        b->besideTake();
        if (look()) act();
        return true;
    }
    // Turns until `ok`, for five seconds at most: Rack's engine may run slower than the clock.
    bool until(const std::function<bool()>& ok) {
        bool done = false;
        for (int ms = 0; ms < 5000 && !done && !stop.load(); ms += 2) {
            turn([&] { done = ok(); });
            if (!done) std::this_thread::sleep_for(std::chrono::milliseconds(2));
        }
        return done;
    }
    void middle(pi::PatternKind k, int a, int b, float& x, float& y) {
        const float half = pi::PATTERN_CELL_MM / 2;
        x = pi::PATTERN_X + pi::PATTERN_PITCH * (k == pi::PATTERN_CELL ? b : a) + half;
        y = pi::PATTERN_Y + pi::PATTERN_PITCH * a + half;
        if (k == pi::PATTERN_SOUND) x = pi::PATTERN_NUMBER_X + 1.f;
        if (k == pi::PATTERN_SLOT) y = pi::PATTERN_SLOT_Y + half;
        if (k == pi::PATTERN_DUPLICATE || k == pi::PATTERN_COPY_TO) {
            x = (k == pi::PATTERN_DUPLICATE ? pi::PATTERN_DUP_X : pi::PATTERN_COPY_X) + 1.f;
            y = pi::PATTERN_HEAD_Y + 1.f;
        }
    }
    void click(pi::PatternKind k, int a = 0, int b = 0) {
        float x, y;
        middle(k, a, b, x, y);
        turn([&] { pressAt(x, y); });
    }
    std::string says() {
        char out[64];
        pi::patternWords(have ? &g : nullptr, hand, out, sizeof out);
        return out;
    }
    bool rowsAre(const uint16_t* w) const { return std::equal(w, w + PI_TRACKS, g.rows); }

    void testGrid() {
        const uint8_t PLAY = PI_CMD_PLAY;
        hold(until([&] { return g.p == 0 && rowsAre(want[0]); }), "pattern 1's sixteen rows");
        hold(until([&] {
                 return g.chainLen == 4 && g.chain[0] == 0 && g.chain[1] == 1 && g.chain[2] == 2 &&
                        g.chain[3] == 3 && g.used == 15 && !g.playing && g.length == 16;
             }),
             "the chain 1 2 3 4, stopped, 16 steps");
        hold(says() == "pattern 1 \xC2\xB7 16 steps", "the head");
        // Playing: the playhead, another pattern shown, and a cell of it that does nothing.
        auto play = [&](uint32_t on) {
            turn([&] {
                pi_cmd c = {0, PLAY, 0, 0, 0, on};
                beside()->besideSend(&c, 1);
            });
        };
        play(1);
        hold(until([&] { return g.playing && g.step >= 0; }), "the playhead");
        uint32_t before = sent.load();
        click(pi::PATTERN_SLOT, 2);
        hold(until([&] { return g.p == 2 && rowsAre(want[2]); }), "slot 3 shows its rows");
        hold(sent.load() == before, "a slot while playing sends nothing");
        uint8_t chosen = g.chosen;
        click(pi::PATTERN_CELL, 6, 6);
        std::this_thread::sleep_for(std::chrono::milliseconds(600));
        hold(until([&] { return g.chosen == chosen && rowsAre(want[2]); }),
             "a cell of a pattern not playing does nothing");
        hold(hand.back() && hand.shown == -1, "esc: back to what plays");
        play(0);
        hold(until([&] { return !g.playing; }), "stopped");
        turn([] {});
        const uint16_t* now = want[g.active & 3];
        // Rows 9, 6 and 9: the first is saved at once, so the next save is a quarter second off, and
        // row 6 is edited and left before any snapshot can have it. It must not flicker off.
        uint32_t count = snapSeen;
        click(pi::PATTERN_CELL, 8, 1);
        hold(until([&] { return g.chosen == 8 && g.rows[8] == 0x0002 && snapSeen != count; }),
             "a cell of row 9, step 2");
        click(pi::PATTERN_CELL, 5, 4);
        hold(until([&] { return g.chosen == 5 && g.rows[5] == 0x0010; }),
             "a cell of row 6, step 5");
        count = snapSeen;
        click(pi::PATTERN_CELL, 8, 2);
        bool stayed = true;
        hold(until([&] {
                 stayed = stayed && g.rows[5] == 0x0010;
                 return g.rows[8] == 0x0006 && snapSeen != count;
             }) &&
                 stayed,
             "a row just left stays lit until the snapshot has it, and after");
        click(pi::PATTERN_CELL, 8, 2);
        click(pi::PATTERN_CELL, 8, 1);
        click(pi::PATTERN_CELL, 5, 4);
        hold(until([&] { return g.chosen == 5 && rowsAre(now); }), "both off: the beat as it was");
        click(pi::PATTERN_SOUND, 11);
        hold(until([&] { return g.chosen == 11 && rowsAre(now); }),
             "a row's number chooses its sound and writes nothing");
        // The copies.
        int from = g.active;
        click(pi::PATTERN_DUPLICATE);
        hold(until([&] { return g.used == 0x001F && g.p == 4 && rowsAre(now); }),
             "duplicate: into slot 5, shown");
        before = sent.load();
        click(pi::PATTERN_COPY_TO);
        click(pi::PATTERN_SLOT, from);
        click(pi::PATTERN_SLOT, 4);
        hold(sent.load() == before && says() == "5 is used: press it again", "a used slot asks");
        click(pi::PATTERN_SLOT, 4);
        hold(sent.load() == before + 1, "and copies on the second press");
        click(pi::PATTERN_COPY_TO);
        click(pi::PATTERN_SLOT, 9);
        hold(until([&] { return g.used == 0x021F && g.p == 9 && rowsAre(now); }),
             "copy to slot 10, shown");
        hold(hand.back() && !hand.back(), "esc: back, and then not ours");
        click(pi::PATTERN_SLOT, 4);
        hold(until([&] { return g.active == 4 && rowsAre(now); }), "stopped, a slot is chosen");
    }
    // Rhythm plays the fixture and holds it, but asks here for each cell (Rhythm.cpp, selfTest).
    void testCells() {
        uint32_t answered = 0;
        const uint32_t CELLS = 9, PASSES = 3;
        for (int ms = 0; ms < 60000 && !stop.load() && answered < CELLS * PASSES; ms++) {
            BesideCell c;
            bool asked = false;
            turn([&] {
                if (!(asked = beside()->besideAsks(answered, c))) return;
                answered++;
                hand.shown = c.pattern == g.active ? -1 : int(c.pattern);
                float x, y;
                middle(pi::PATTERN_CELL, c.row, c.step, x, y);
                pressAt(x, y);
            });
            if (!asked) std::this_thread::sleep_for(std::chrono::milliseconds(1));
        }
        hold(answered >= CELLS, "a whole pass's cells asked for and pressed");
    }
    // Every target pressed, for two seconds of them: nothing is sent, and the head says why.
    void testAlone() {
        std::this_thread::sleep_for(std::chrono::milliseconds(1000));  // the patch has loaded
        bool any = false;
        for (int round = 0; round < 3 && !stop.load(); round++) {
            for (int t = 0; t < 16; t++) {
                for (int s = 0; s < 16; s++) any = pressMiddle(pi::PATTERN_CELL, t, s) || any;
                any = pressMiddle(pi::PATTERN_SOUND, t, 0) || any;
                any = pressMiddle(pi::PATTERN_SLOT, t, 0) || any;
            }
            any = pressMiddle(pi::PATTERN_DUPLICATE, 0, 0) || any;
            any = pressMiddle(pi::PATTERN_COPY_TO, 0, 0) || any;
        }
        hold(!any && sent.load() == 0 && !hand.copying, "a press alone did something");
        hold(says() == "no Rhythm beside me", "the head does not say it is alone");
    }
    bool pressMiddle(pi::PatternKind k, int a, int b) {
        float x, y;
        middle(k, a, b, x, y);
        std::lock_guard<std::mutex> mine(besideTurn());
        return pressAt(x, y);
    }

    void dataFromJson(json_t* root) override {
        json_t* t = json_object_get(root, "patternTest");
        if (!t || tester.joinable()) return;
        const char* kind = json_string_value(json_object_get(t, "kind"));
        testKind = kind ? kind : "";
        size_t i;
        json_t* p;
        json_array_foreach(json_object_get(t, "rows"), i, p) {
            size_t j;
            json_t* r;
            json_array_foreach(p, j, r) if (i < 4 && j < PI_TRACKS) want[i][j] =
                uint16_t(json_integer_value(r));
        }
        if (testKind == "grid") tester = std::thread([this] { testGrid(); });
        if (testKind == "cells") tester = std::thread([this] { testCells(); });
        if (testKind == "alone") tester = std::thread([this] { testAlone(); });
    }
};

// ---- The face, on Rack's drawing thread. ----

// Everything on the panel but its ground: one widget, so that what is drawn and what answers are the
// same numbers (pattern.hpp).
struct PatternFace : widget::Widget {
    Pattern* m = nullptr;
    pi::PatternPicture shot = {};  // a scratch build's picture (PI_FACE_SHOT)
    bool haveShot = false;

    void onButton(const ButtonEvent& e) override {
        // Anywhere nothing answers, and alone, the press is Rack's: it moves the module.
        if (!m || e.button != GLFW_MOUSE_BUTTON_LEFT || e.action != GLFW_PRESS ||
            (e.mods & RACK_MOD_MASK))
            return;
        if (m->pressAt(e.pos.x / mm2px(1.f), e.pos.y / mm2px(1.f))) e.consume(this);
    }

    static void number(NVGcontext* vg, float x, float y, int n, NVGcolor c) {
        char s[4];
        std::snprintf(s, sizeof s, "%d", n);
        text(vg, mm2px(x), mm2px(y), 3.2f, c, NVG_ALIGN_CENTER | NVG_ALIGN_MIDDLE, s);
    }
    static void rect(NVGcontext* vg, float x, float y, float w, float h, NVGcolor c) {
        fillRect(vg, mm2px(x), mm2px(y), mm2px(w), mm2px(h), c);
    }
    static void frame(NVGcontext* vg, float x, float y, float w, float h, float t, NVGcolor c) {
        band(vg, mm2px(x), mm2px(y), mm2px(w), mm2px(h), mm2px(t), c);
    }

    void draw(const DrawArgs& args) override {
        NVGcontext* vg = args.vg;
        const pi::PatternPicture* g = m && m->have ? &m->g : haveShot ? &shot : nullptr;
        pi::PatternHand none;
        const pi::PatternHand& hand = m ? m->hand : none;
        const float C = pi::PATTERN_CELL_MM, P = pi::PATTERN_PITCH, X = pi::PATTERN_X;
        double now = system::getTime();
        const int LEFT = NVG_ALIGN_LEFT | NVG_ALIGN_MIDDLE,
                  MID = NVG_ALIGN_CENTER | NVG_ALIGN_MIDDLE;

        // The head: what is shown, and the two keys.
        char words[64];
        pi::patternWords(g, hand, words, sizeof words);
        const float headY = pi::PATTERN_HEAD_Y + pi::PATTERN_HEAD_H / 2;
        text(vg, mm2px(5.f), mm2px(headY), 3.2f, ECRU, LEFT, words);
        auto key = [&](float x, float w, bool on, const char* s) {
            rect(vg, x, pi::PATTERN_HEAD_Y, w, pi::PATTERN_HEAD_H, on ? ECRU : TILE);
            text(vg, mm2px(x + w / 2), mm2px(headY), 3.2f,
                 !g   ? THREAD
                 : on ? GROUND
                      : ECRU,
                 MID, s);
        };
        key(pi::PATTERN_DUP_X, pi::PATTERN_DUP_W, false, "duplicate");
        key(pi::PATTERN_COPY_X, pi::PATTERN_COPY_W, hand.copying, "copy to");

        // The ruler, as far as the pattern goes.
        int length = g ? g->length : 16;
        for (int s = 0; s < length; s++) {
            float x = X + P * s + C / 2;
            rect(vg, x - 0.25f, 16.f, 0.5f, s % 4 ? 0.8f : 1.1f, THREAD);
            if (s % 4 == 0) number(vg, x, 14.3f, s + 1, LILAC);
        }

        // The rows. A cell's lights, outside in: frame, field, core, bar (DESIGN.md).
        for (int t = 0; t < 16; t++) {
            float y = pi::PATTERN_Y + P * t;
            bool chosen = g && g->chosen == t;
            if (chosen) rect(vg, pi::PATTERN_NUMBER_X, y, pi::PATTERN_NUMBER_W, C, MADDER);
            number(vg, pi::PATTERN_NUMBER_X + pi::PATTERN_NUMBER_W / 2, y + C / 2, t + 1,
                   chosen ? GROUND
                   : g    ? ECRU
                          : THREAD);
            for (int s = 0; s < 16; s++) {
                float x = X + P * s;
                bool set = g && (g->rows[t] >> s & 1);
                if (s >= length) {  // past the end: hollow, with a mark where a step is kept
                    rect(vg, x, y, C, C, TABLE);
                    frame(vg, x, y, C, C, 0.35f, THREAD);
                    if (set) rect(vg, x + C / 2 - 0.7f, y + C / 2 - 0.7f, 1.4f, 1.4f, THREAD);
                    continue;
                }
                bool head = g && g->step == s;
                float in = head ? 0.6f : 0.f;
                rect(vg, x, y, C, C, head ? OCHRE : set ? ECRU : TILE);
                if (head) {
                    rect(vg, x + in, y + in, C - 2 * in, C - 2 * in, set ? ECRU : TILE);
                    if (set) frame(vg, x + in, y + in, C - 2 * in, C - 2 * in, 0.25f, GROUND);
                }
                if (chosen) rect(vg, x + in, y + C - in - 1.f, C - 2 * in, 1.f, MADDER);
                if (head && set && (haveShot || (m && now < m->coreUntil[t]))) {
                    rect(vg, x + C / 2 - 0.95f, y + C / 2 - 0.95f, 1.9f, 1.9f, GROUND);
                    rect(vg, x + C / 2 - 0.65f, y + C / 2 - 0.65f, 1.3f, 1.3f, WHITE);
                }
            }
        }
        if (g && g->p != g->active) {  // looked at, not playing: a dashed frame round the rows
            float x0 = X - 0.25f, y0 = pi::PATTERN_Y - 0.25f, w = 16 * P;
            for (float d = 0; d < w; d += 2 * 1.27f) {
                rect(vg, x0 + d, y0 - 0.3f, 1.27f, 0.3f, ECRU);
                rect(vg, x0 + d, y0 + w, 1.27f, 0.3f, ECRU);
                rect(vg, x0 - 0.3f, y0 + d, 0.3f, 1.27f, ECRU);
                rect(vg, x0 + w, y0 + d, 0.3f, 1.27f, ECRU);
            }
        }

        // The chain and the next one: for seeing.
        auto strip = [&](float y, const char* word, const uint8_t* n, int len, bool next) {
            text(vg, mm2px(5.f), mm2px(y + C / 2), 3.2f, LILAC, LEFT, word);
            for (int i = 0; i < 16; i++) {
                float x = X + P * i;
                if (i >= len) {
                    rect(vg, x + C / 2 - 0.3f, y + C / 2 - 0.3f, 0.6f, 0.6f, THREAD);
                    continue;
                }
                rect(vg, x, y, C, C, next ? TABLE : TILE);
                if (next)
                    frame(vg, x, y, C, C, 0.3f, ECRU);
                else if (g->playing && g->place == i)
                    frame(vg, x, y, C, C, 0.6f, OCHRE);
                number(vg, x + C / 2, y + C / 2, n[i] + 1, ECRU);
            }
        };
        strip(pi::PATTERN_CHAIN_Y, "chain", g ? g->chain : nullptr, g ? g->chainLen : 0, false);
        strip(pi::PATTERN_NEXT_Y, "next", g ? g->next : nullptr, g ? g->nextLen : 0, true);

        // The slots: a pattern key's lights (D121), and `shown` and `copy to`'s target.
        const float y = pi::PATTERN_SLOT_Y;
        text(vg, mm2px(5.f), mm2px(y + C / 2), 3.2f, LILAC, LEFT, "slots");
        for (int n = 0; n < 16; n++) {
            float x = X + P * n;
            bool used = g && (g->used >> n & 1), active = g && g->active == n;
            NVGcolor on = used ? GROUND : ECRU;
            rect(vg, x, y, C, C, used ? ECRU : TILE);
            if (g && g->p == n && !active) {
                frame(vg, x, y, C, C, 0.45f, ECRU);
                if (used) frame(vg, x + 0.45f, y + 0.45f, C - 0.9f, C - 0.9f, 0.35f, GROUND);
            }
            if (active) {
                rect(vg, x, y + C - 1.2f, C, 1.2f, GROUND);
                rect(vg, x, y + C - 0.9f, C, 0.9f, OCHRE);
            }
            number(vg, x + C / 2, y + C / 2 - 0.3f, n + 1, g ? on : THREAD);
            if (g && (g->chained >> n & 1)) rect(vg, x + C - 1.15f, y + 0.2f, 0.95f, 0.95f, on);
            if (hand.copying && !active)
                frame(vg, x + 0.2f, y + 0.2f, 1.2f, 1.2f, 0.3f, hand.again == n ? MADDER : on);
        }
    }
};

struct PatternWidget : ModuleWidget {
    PatternFace* face = nullptr;

    PatternWidget(Pattern* module) {
        setModule(module);
        setPanel(createPanel(asset::plugin(pluginInstance, "res/panel-pattern.svg")));
        for (int i = 0; i < 4; i++)
            addChild(createWidget<ThemedScrew>(
                Vec(i & 1 ? box.size.x - 2 * RACK_GRID_WIDTH : RACK_GRID_WIDTH,
                    i & 2 ? RACK_GRID_HEIGHT - RACK_GRID_WIDTH : 0)));
        face = createWidget<PatternFace>(Vec(0, 0));
        face->box.size = box.size;
        face->m = module;
        addChild(face);
#ifdef PI_FACE_SHOT
        if (!module) shoot();
#endif
    }
#ifdef PI_FACE_SHOT
    // Rack's screenshot mode has no module, so a scratch build draws a picture of its own: the
    // bank's first beat, pattern 1 on step 3, sound 2 chosen, the chain 1 2 3 4. Never shipped.
    void shoot() {
        pi::PatternPicture& g = face->shot;
        const uint16_t rows[4] = {0x0C05, 0x9290, 0x5555, 0x1111};
        std::copy(rows, rows + 4, g.rows);
        g.chosen = 1;
        g.length = 16;
        g.playing = true;
        g.step = 2;
        g.chainLen = 4;
        for (int i = 0; i < 4; i++) g.chain[i] = uint8_t(i);
        g.used = g.chained = 15;
        g.free = 4;
        face->haveShot = true;
    }
#endif

    void step() override {
        if (Pattern* m = getModule<Pattern>()) m->look();
        ModuleWidget::step();
    }
    // esc, with the pointer over the module: `copy to` lets go, then the pattern that plays is back.
    void onHoverKey(const HoverKeyEvent& e) override {
        Pattern* m = getModule<Pattern>();
        if (m && e.key == GLFW_KEY_ESCAPE && e.action == GLFW_PRESS && !(e.mods & RACK_MOD_MASK) &&
            m->hand.back(m->have ? m->g.active : -1)) {
            e.consume(this);
            return;
        }
        ModuleWidget::onHoverKey(e);
    }
    void appendContextMenu(Menu* menu) override {
        menu->addChild(new MenuSeparator);
        menu->addChild(createMenuLabel(string::f("Build %s", pi_build)));
        menu->addChild(createMenuLabel("Place it touching Rhythm's left edge"));
    }
};

Model* modelPattern = createModel<Pattern, PatternWidget>("RhythmPattern");
