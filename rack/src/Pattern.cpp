// The pattern, every sound at once, beside Rhythm (issue 5; D176, D177, D187, D190, D213, D218, D220,
// D221): a 20 HP expander that touches Rhythm's left edge or its right. It has no engine and no sound: it draws
// Rhythm's own beat and sends Rhythm the edits and fingers it already takes (pattern.hpp says
// which). It reads and writes through beside.hpp, on Rack's drawing thread. Its three jacks are the audio
// thread's: a trigger goes to Rhythm by Rack's expander message, a frame later (drive.hpp; D221).
//
// It finds Rhythm by Rack's own pointers to the modules touching its edges, checked by their model, the
// right one first. Alone or beside anything else it says so, and a press does nothing.
//
// `+` and `copy` are begun here and completed by a number on our line or a key on Rhythm (D218 item 4,
// D222): look() tells Rhythm what waits, takes the keys it kept for us, and sends it what they come to.
// While they wait, or `pattern` is on there, the line is patterns 1 to 16. What to do next stands on
// Rhythm's display (Rhythm::wordsShown).
//
// The self-test (rack/selftest.sh): a headless Rack has no drawing thread, so a module whose data
// has "patternTest" starts a thread that does what the drawing and a mouse would, through the same
// look() and pressAt(), and Rhythm's keys by the function its mouse calls: "grid", beside a Rhythm on
// the bank's first beat; "both", one on each side of a Rhythm, and the jacks; "cells", the presses of a Rhythm playing cells-choose-and-write, held there to
// that fixture's trace and views; "alone".
//
// The look is the canvas's PatRack, as D218 has it.
// SPDX-License-Identifier: MIT
#include <rack.hpp>

#include <atomic>
#include <chrono>
#include <functional>
#include <thread>

#include "beside.hpp"
#include "drive.hpp"
#include "face.hpp"
#include "jacks.hpp"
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
    enum { NEXT_BAR_INPUT, NEXT_NOW_INPUT, RESET_INPUT, INPUTS_LEN };

    // ---- The drawing thread's own (or the self-test's, in a headless Rack). ----
    pi::PatternReader reader;
    pi::PatternHand hand;
    pi::PatternPicture g = {};
    bool have = false;  // Rhythm is beside us and has shown a view
    const Module* was = nullptr;
    std::vector<uint8_t> snap;
    uint32_t snapSeen = 0;
    double coreUntil[PI_TRACKS] = {};
    double waitSince =
        0;  // when something began to wait: the place that plays next flickers from lit
    std::atomic<uint32_t> sent{0};  // commands, for the self-test

    Pattern() {
        config(0, INPUTS_LEN, 0, 0);
        configInput(NEXT_BAR_INPUT, "Next place, at the end of the bar");
        configInput(NEXT_NOW_INPUT, "Next place, at once");
        configInput(RESET_INPUT, "First place, at once");
    }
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

    // The Rhythm that touches us, the right one if both edges do (D220 item 2), and which of its edges
    // that is. On any thread: Rack moves modules only while the engine stands still.
    Module* rhythm(int& side) {
        for (side = Beside::LEFT; side <= Beside::RIGHT; side++) {
            Module* m = getExpander(side == Beside::LEFT).module;
            if (m && m->model == modelRhythm) return m;
        }
        return nullptr;
    }
    int side = Beside::LEFT;  // the drawing thread's: which of Rhythm's edges we touch
    Beside* beside() {
        Module* m = rhythm(side);
        return m ? dynamic_cast<Beside*>(m) : nullptr;
    }

    // ---- The audio thread: the jacks (D221). ----
    pi::DriveIn driveIn;
    uint32_t msFrames = 48;
    float rateSeen = 0.f;
    void process(const ProcessArgs& args) override {
        if (args.sampleRate != rateSeen) {
            rateSeen = args.sampleRate;
            msFrames = uint32_t(std::max(1.f, rateSeen / 1000.f));
        }
        pi::DriveMessage d =
            driveIn.frame(inputs[NEXT_BAR_INPUT].getVoltage(), inputs[NEXT_NOW_INPUT].getVoltage(),
                          inputs[RESET_INPUT].getVoltage(), msFrames);
        if (!d.any()) return;
        int edge;
        if (Module* m = rhythm(edge)) {
            Expander& to = m->getExpander(edge == Beside::RIGHT);
            *(pi::DriveMessage*)to.producerMessage = d;
            to.requestMessageFlip();
        }
    }
    // What Rhythm has now, into `g`. The snapshot is copied only when there is a newer one.
    bool look() {
        Beside* b = beside();
        int edge;
        Module* now = rhythm(edge);
        if (now != was || !b) {  // another Rhythm, or none: nothing carried over
            was = now;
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
        bool moved = g.moving;
        reader.read(v.v, v.seen, snap.empty() ? nullptr : snap.data(), snapSeen, g);
        double t = system::getTime();
        if (g.moving && !moved) waitSince = t;
        std::copy(v.coreUntil, v.coreUntil + PI_TRACKS, coreUntil);
        g.gesture = b->besideGesture();
        send(b, hand.follow(g, b->besideNow()));
        for (int k; b->besideRoom(5) && (k = b->besideKey(side)) >= 0;)
            send(b, k == Beside::BESIDE_ESC ? hand.back(g) : hand.key(k, g));
        wait(b);
        return true;
    }
    // Rhythm told what we wait for and what our hand does; and if the module on its other side has its
    // keys since, we let go.
    void wait(Beside* b) {
        if (!b->besideTaking(side, hand.taking(g))) hand = pi::PatternHand();
        b->besideGrip(side, hand.grip());
    }
    void send(Beside* b, const pi::PatternSent& s) {
        if (s.finish) b->besideFinish();
        if (s.n && b->besideSend(s.c, s.n)) sent += s.n;
        if (s.clear || s.answer[0]) b->besideAnswer(s.answer);
    }
    // That sound's key has its centre lit (Rhythm.cpp, takeView).
    bool sounds(int t) const { return system::getTime() < coreUntil[t]; }
    // A press at a point of the face, in mm. False: nothing answers there, or nothing is beside us. Past
    // the line's `+` it is ours and does nothing, so that it does not move the module (D222).
    bool pressAt(float x, float y) {
        pi::PatternTarget t = pi::patternAt(x, y);
        if (t.kind == pi::PATTERN_NOTHING || !look()) return false;
        Beside* b = beside();
        if (!b->besideRoom(5)) return true;  // Rhythm is not running and its queue is full
        send(b, hand.press(t, g, b->besideNow()));
        wait(b);  // now, not at the next frame: a key may come first
        return true;
    }

    // The mouse, still down: at x mm of the face, wherever it is. And the button come up.
    void dragTo(float x) {
        if (look()) hand.drag(x, g);
    }
    void release() {
        if (!look()) return void(hand = pi::PatternHand());
        Beside* b = beside();
        pi::PatternSent s = hand.release(g);
        if (b->besideRoom(5)) send(b, s);
        wait(b);
    }
    // esc, with the pointer over us. False: nothing of ours, nor `pattern` on Rhythm, to let go.
    bool back() {
        if (!look()) return false;
        Beside* b = beside();
        pi::PatternSent s = hand.back(g);
        if (b->besideRoom(5)) send(b, s);
        wait(b);
        return s.ours;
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
    // Nothing here waits by the clock, but by what Rack's engine has done: its own count of frames. With no
    // audio device it runs in blocks with a sleep between, on a CI runner slower than the clock and in
    // bursts, so that a press of so many ms could begin and end with no frame run (docs/LEARNINGS.md,
    // 2026-12-30).
    engine::Engine* engine = nullptr;
    int64_t frames(int ms) { return int64_t(engine->getSampleRate() * ms / 1000.f); }
    // Turns until `ok`, for as many frames as `most` ms are.
    bool until(const std::function<bool()>& ok, int most = 5000) {
        bool done = false;
        int64_t from = engine->getFrame();
        while (!done && !stop.load() && engine->getFrame() - from < frames(most)) {
            turn([&] { done = ok(); });
            if (!done) std::this_thread::sleep_for(std::chrono::milliseconds(2));
        }
        return done;
    }
    // Until the engine has run `n` frames more, then one turn. By 64 Rhythm has read its keys and its
    // commands and told its view, each every 16th.
    void ran(int64_t n = 64) {
        int64_t from = engine->getFrame();
        while (!stop.load() && engine->getFrame() - from < n)
            std::this_thread::sleep_for(std::chrono::milliseconds(2));
        turn([] {});
    }
    void middle(pi::PatternKind k, int a, int b, float& x, float& y) {
        const float half = pi::PATTERN_CELL_MM / 2;
        x = pi::PATTERN_X + pi::PATTERN_PITCH * (k == pi::PATTERN_CELL ? b : a) + half;
        y = pi::PATTERN_Y + pi::PATTERN_PITCH * a + half;
        if (k == pi::PATTERN_SOUND) x = pi::PATTERN_NUMBER_X + 1.f;
        if (k == pi::PATTERN_PLACE) y = pi::PATTERN_LINE_Y + half;
        if (k == pi::PATTERN_COPY || k == pi::PATTERN_REMOVE) {
            x = (k == pi::PATTERN_COPY ? pi::PATTERN_COPY_X : pi::PATTERN_REMOVE_X) + 1.f;
            y = pi::PATTERN_KEYS_Y + 1.f;
        }
    }
    void push(pi::PatternKind k, int a = 0, int b = 0) {
        float x, y;
        middle(k, a, b, x, y);
        turn([&] { pressAt(x, y); });
    }
    void buttonUp() {
        turn([&] { release(); });
    }
    void click(pi::PatternKind k, int a = 0, int b = 0) {
        push(k, a, b);
        buttonUp();
    }
    // The loop asked for, `len` places from `first`; 0 for the whole chain.
    bool loops(int first, int len) const {
        return g.pickLen == len && (len == 0 || g.pick == first);
    }
    // A key on Rhythm held or let go, and the engine has read it.
    void finger(int key, bool on) {
        turn([&] { beside()->besideHold(key, on); });
        ran();
    }
    // Key n + 1 on Rhythm, down until `ok`, then up and read as up.
    bool rhythmKey(int n, const std::function<bool()>& ok) {
        finger(n, true);
        bool done = until(ok);
        finger(n, false);
        return done;
    }
    std::string head() {
        char out[64];
        pi::patternWords(have ? &g : nullptr, out, sizeof out);
        return out;
    }
    // What Rhythm's display says, "label/sentence".
    std::string says() {
        std::string out;
        turn([&] {
            pi::ChainWords w = beside()->wordsShown();
            out = std::string(w.label) + "/" + w.sentence;
        });
        return out;
    }
    // Rhythm's clock, stopped, so that no click is a hold however slow the machine is; and `dt` s on.
    double at = 1000;
    void later(double dt) {
        at += dt;
        turn([&] { beside()->besideClock(at); });
    }
    bool rowsAre(const uint16_t* w) const { return std::equal(w, w + PI_TRACKS, g.rows); }
    bool lineIs(const std::vector<int>& w) const {
        return g.lineLen == w.size() && std::equal(w.begin(), w.end(), g.line);
    }

    void testGrid() {
        auto play = [&](uint32_t on) {
            turn([&] {
                pi_cmd c = {0, uint8_t(PI_CMD_PLAY), 0, 0, 0, on};
                beside()->besideSend(&c, 1);
            });
        };
        hold(until([&] { return g.active == 0 && rowsAre(want[0]); }), "pattern 1's sixteen rows");
        if (notHeld) return;  // no Rhythm found: nothing below has one to ask
        hold(until([&] {
                 return lineIs({0, 1, 2, 3}) && !g.waiting && g.place == -1 && g.used == 15 &&
                        !g.playing && g.length == 16 && pi::patternFree(g, g.active) == 4;
             }),
             "the chain 1 2 3 4, stopped, 16 steps");
        hold(head() == "pattern 1 \xC2\xB7 16 steps" && says() == "/", "the head, and no words");
        later(0);

        // Playing: the place playing, and a step that fires lights as a key does (D213 h).
        play(1);
        hold(until([&] { return g.playing && g.step >= 0 && g.place == 0; }),
             "the playhead, and the first place plays");
        hold(until([&] {
                 for (int t = 0; t < 16; t++)
                     if (g.step >= 0 && pi::patternCell(g, t, g.step, sounds(t)).core &&
                         pi::patternNumber(g, t, sounds(t)).lit)
                         return true;
                 return false;
             }),
             "a step that fires: its centre and its sound's number lit");
        // A new chain, by Rhythm's own keys: it waits on the line, its first place flickering.
        finger(int(PI_KEY_PATTERN), true);
        hold(rhythmKey(2, [&] { return g.waiting && lineIs({2}); }), "pattern and key 3: 3 waits");
        hold(rhythmKey(1, [&] { return lineIs({2, 1}); }), "and key 2: 3 2 waits");
        hold(says() == "chain 3 2/press to add, then done" &&
                 pi::patternPlace(g, hand, 2, true).kind == pi::PLACE_NUMBER,
             "pattern held: the line is patterns 1 to 16");
        finger(int(PI_KEY_PATTERN), false);
        hold(g.waiting && g.place == -1 && g.active != 2 &&
                 pi::patternPlace(g, hand, 0, true).lit && !pi::patternPlace(g, hand, 0, false).lit,
             "what plays has not changed, and the first place flickers");
        hold(says() == "/Lands at the end of the bar", "and it says so");
        hold(until([&] { return !g.waiting && g.place == 0 && g.active == 2 && rowsAre(want[2]); },
                   15000),
             "it lands: pattern 3 plays, its rows");
        // A cell is the pattern playing's, whatever the chain does. Pattern 3's row 9 is empty.
        click(pi::PATTERN_CELL, 8, 1);
        hold(until([&] { return g.chosen == 8 && g.active == 2 && g.rows[8] == 0x0002; }),
             "a cell while it plays, in pattern 3");
        click(pi::PATTERN_CELL, 8, 1);
        play(0);
        hold(until([&] { return !g.playing; }), "stopped");
        // Pattern 1 alone, for the rest. Stopped, it lands at once.
        finger(int(PI_KEY_PATTERN), true);
        hold(rhythmKey(0, [&] { return lineIs({0}) && g.active == 0 && !g.waiting; }),
             "stopped, pattern and key 1: 1 alone, at once");
        finger(int(PI_KEY_PATTERN), false);
        hold(until([&] { return !(g.held >> PI_KEY_PATTERN & 1) && rowsAre(want[0]); }),
             "pattern let go, its rows");

        // Rows 9, 6 and 9: the first is saved at once, so the next save is a quarter second off, and
        // row 6 is edited and left before any snapshot can have it. It must not flicker off.
        uint32_t count = snapSeen;
        ran(frames(400));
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
        hold(until([&] { return g.chosen == 5 && rowsAre(want[0]); }),
             "both off: the beat as it was");
        click(pi::PATTERN_SOUND, 11);
        hold(until([&] { return g.chosen == 11 && rowsAre(want[0]); }),
             "a row's number chooses its sound and writes nothing");

        // D222's contract, on the module as a hand has it. `+`: a key on Rhythm, or a number on the line.
        uint32_t before = sent.load();
        auto mode = [&] {  // on a slow run Rhythm may have gone first
            Beside* b = beside();
            return b ? int(b->takingShown().mode) : -1;
        };
        auto place = [&](int i) { return pi::patternPlace(g, hand, i, true); };
        click(pi::PATTERN_PLACE, 9);
        hold(sent.load() == before && !hand.adding, "past +: nothing");
        click(pi::PATTERN_PLACE, 1);
        hold(says() == "chain 1/press to add, then done" && sent.load() == before,
             "+ waits, and says what to do");
        hold(rhythmKey(4, [&] { return lineIs({0, 4}); }), "+ then key 5: 1 5");
        click(pi::PATTERN_PLACE, 4);
        hold(until([&] { return lineIs({0, 4, 4}); }), "number 5 on the line: 1 5 5");
        hold(sent.load() == before + 2 && g.chosen == 11 && g.held == 0 && rowsAre(want[0]),
             "two commands, and the keys chose and wrote nothing");
        hold(mode() == pi::TAKING_ADD && place(4).in && place(4).kind == pi::PLACE_NUMBER,
             "Rhythm's keys and the line show the patterns");
        finger(int(PI_KEY_PATTERN), true);
        hold(until([&] { return mode() == pi::TAKING_NOTHING; }) && g.held == 0 && !g.gesture &&
                 sent.load() == before + 2,
             "pattern pressed finishes +, and holds nothing");
        finger(int(PI_KEY_PATTERN), false);
        hold(!g.gesture && lineIs({0, 4, 4}), "nor as it comes up");
        // Rhythm's key is its own again: with write off it plays sound 5 and chooses nothing here.
        hold(rhythmKey(4, [&] { return g.held >> 4 & 1; }) && lineIs({0, 4, 4}),
             "and a key on Rhythm is Rhythm's own");
        click(pi::PATTERN_PLACE, 3);
        finger(int(PI_KEY_SOUND), true);
        hold(until([&] { return !hand.adding; }), "sound finishes + too");
        finger(int(PI_KEY_SOUND), false);

        // `pattern`, tapped: it stays on, and plain presses add; `done` on the module finishes.
        finger(int(PI_KEY_PATTERN), true);
        finger(int(PI_KEY_PATTERN), false);
        hold(
            until([&] { return g.gesture == pi::GESTURE_NEW && g.held == 1u << PI_KEY_PATTERN; }) &&
                says() == "new chain/press patterns in order" && lineIs({0, 4, 4}),
            "a tap on pattern: New, and nothing changed yet");
        click(pi::PATTERN_PLACE, 0);
        hold(until([&] { return lineIs({0}) && g.gesture == pi::GESTURE_ADDING; }),
             "number 1 begins the chain");
        hold(rhythmKey(1, [&] { return lineIs({0, 1}); }) && g.gesture == pi::GESTURE_ADDING,
             "key 2 adds, and pattern stays on");
        hold(says() == "chain 1 2/press to add, then done", "and it says so");
        click(pi::PATTERN_COPY);
        hold(until([&] { return !g.gesture && g.held == 0; }) && lineIs({0, 1}) && says() == "/",
             "done: pattern comes up, the chain as it is");
        finger(int(PI_KEY_PATTERN), true);
        until([&] { return g.gesture == pi::GESTURE_NEW; });
        later(0.5);
        finger(int(PI_KEY_PATTERN), false);
        hold(until([&] { return !g.gesture && g.held == 0; }) && lineIs({0, 1}),
             "pattern held half a second: its coming up finishes");
        finger(int(PI_KEY_PATTERN), true);
        finger(int(PI_KEY_PATTERN), false);
        hold(until([&] { return g.gesture == pi::GESTURE_NEW; }), "tapped again");
        turn([&] { back(); });
        hold(until([&] { return !g.gesture && g.held == 0; }), "and esc over the module");

        // `copy`, then a pattern: the next free, which joins, then a used one, which asks.
        click(pi::PATTERN_REMOVE);
        hold(until([&] { return lineIs({0}); }) && says() == "/took out 2. Pattern 2 is kept",
             "remove, and what it did");
        before = sent.load();
        click(pi::PATTERN_COPY);
        hold(says() == "copy pattern 1 to/press where the copy goes" && hand.taking(g).free == 4 &&
                 place(4).free,
             "copy waits for a pattern");
        // The module taken away meanwhile: Rhythm lets go by itself, or its keys would be dead.
        // Rack's engine finds the neighbour again at its next block, so this may take a second try.
        bool letGo = false;
        for (int i = 0; i < 20 && !letGo; i++)
            turn([&] {
                Expander& left = rhythm(side)->getExpander(side == Beside::RIGHT);
                Module* us = left.module;
                left.module = nullptr;
                beside()->besideTake();
                letGo = beside()->takingShown().mode == pi::TAKING_NOTHING;
                left.module = us;
            });
        hold(letGo && until([&] { return beside()->takingShown().free == 4; }),
             "taken away, Rhythm lets go; back, its next free key is framed");
        hold(rhythmKey(4, [&] { return g.used == 0x001F && lineIs({0, 4}); }) && !hand.copying &&
                 g.active == 0 && sent.load() == before + 2,
             "copy then key 5: pattern 5 is used and in the chain, 1 still the one");
        hold(says() == "/copied 1 to 5 and added it", "and it says so");
        click(pi::PATTERN_COPY);
        hold(rhythmKey(4, [&] { return hand.again == 4; }) && sent.load() == before + 2 &&
                 says() == "copy pattern 1 to/5 is used. Press it again" && place(4).sure,
             "a used pattern asks");
        hold(rhythmKey(4, [&] { return !hand.copying; }) && sent.load() == before + 3 &&
                 lineIs({0, 4}) && says() == "/copied 1 to 5",
             "and copies on the second press");
        for (int i = 0; i < 2; i++) {
            finger(int(PI_KEY_PLAY), true);
            finger(int(PI_KEY_PLAY), false);
        }
        hold(until([&] { return !g.playing; }) && says() == "/", "play takes the answer away");
        finger(int(PI_KEY_PATTERN), true);
        hold(rhythmKey(4, [&] { return g.active == 4 && rowsAre(want[0]); }),
             "pattern 5 has pattern 1's rows");
        finger(int(PI_KEY_PATTERN), false);
        hold(until([&] { return !g.gesture; }), "pattern let go after a key under it: finished");

        // The chain's places (D214, D215). 1 2 3 stopped, where a loop lands at once.
        finger(int(PI_KEY_PATTERN), true);
        rhythmKey(0, [&] { return lineIs({0}); });
        rhythmKey(1, [&] { return lineIs({0, 1}); });
        rhythmKey(2, [&] { return lineIs({0, 1, 2}); });
        finger(int(PI_KEY_PATTERN), false);
        until([&] { return !g.gesture; });
        before = sent.load();
        click(pi::PATTERN_PLACE, 1);
        hold(until([&] { return loops(1, 1) && g.active == 1 && rowsAre(want[1]); }) &&
                 lineIs({0, 1, 2}) && sent.load() == before + 1 &&
                 says() == "/looping place 2. Again for all",
             "a click loops place 2, the chain kept whole");
        click(pi::PATTERN_PLACE, 1);
        hold(until([&] { return loops(0, 0) && g.active == 0; }), "and again: the whole chain");
        push(pi::PATTERN_PLACE, 2);
        turn([&] { dragTo(pi::PATTERN_X + pi::PATTERN_PITCH * 1 + 1.f); });
        hold(sent.load() == before + 2 && place(0).dark && !place(1).dark &&
                 says() == "/let go to loop places 2 to 3",
             "a drag from 3 to 2 shows and says what it would loop, and sends nothing");
        buttonUp();
        hold(until([&] { return loops(1, 2); }) && sent.load() == before + 3 &&
                 says() == "/looping 2 to 3. Again for all",
             "and loops both when the button comes up");
        // Across every place: no loop (D222, B5). And a place added ends one (B4).
        push(pi::PATTERN_PLACE, 0);
        turn([&] { dragTo(pi::PATTERN_X + pi::PATTERN_PITCH * 2 + 1.f); });
        hold(says() == "/let go for the whole chain", "a drag across every place says so");
        buttonUp();
        hold(until([&] { return loops(0, 0); }) && says() == "/", "and nothing loops");
        click(pi::PATTERN_PLACE, 1);
        until([&] { return loops(1, 1); });
        click(pi::PATTERN_PLACE, 3);
        ran();
        hold(loops(1, 1) && hand.adding, "+ alone ends no loop");
        click(pi::PATTERN_PLACE, 3);
        hold(until([&] { return lineIs({0, 1, 2, 3}) && loops(0, 0) && !g.moving; }),
             "a place added does, stopped at once");
        click(pi::PATTERN_REMOVE);
        click(pi::PATTERN_COPY);
        hold(until([&] { return lineIs({0, 1, 2}) && !hand.adding; }), "taken back, and done");
        push(pi::PATTERN_PLACE, 1);
        turn([&] { dragTo(pi::PATTERN_X + pi::PATTERN_PITCH * 2 + 1.f); });
        buttonUp();
        hold(until([&] { return loops(1, 2); }), "2 and 3 again");
        play(1);
        hold(until([&] { return g.place == 1 && g.step >= 0; }), "it plays from the range's first");
        click(pi::PATTERN_PLACE, 0);
        hold(until([&] { return loops(0, 1) && g.moving && g.place == 1 && g.then == 0; }) &&
                 says() == "/Lands at the end of the bar",
             "playing, a loop on place 1 waits, and flickers");
        hold(until([&] { return !g.moving && g.place == 0 && g.active == 0; }, 15000) &&
                 says() == "/looping place 1. Again for all",
             "and lands");
        // copy of a picked place that is not playing: 3 is asked for while 1 plays.
        click(pi::PATTERN_PLACE, 2);
        until([&] { return loops(2, 1); });
        click(pi::PATTERN_COPY);
        hold(says() == "copy pattern 3 to/press where the copy goes",
             "copy is of the place picked");
        click(pi::PATTERN_PLACE, 7);
        hold(until([&] { return g.used >> 7 & 1 && lineIs({0, 1, 2, 7}) && loops(0, 0); }),
             "number 8 on the line: copied, joined, and the loop ended");
        // remove takes a place out; what plays goes on.
        click(pi::PATTERN_PLACE, 1);
        until([&] { return loops(1, 1); });
        before = sent.load();
        click(pi::PATTERN_REMOVE);
        hold(until([&] { return lineIs({0, 2, 7}) && loops(0, 0); }) && sent.load() == before + 1 &&
                 says() == "/took out 2. Pattern 2 is kept",
             "remove takes the picked place out");
        // The last place taken out while it plays, and one added in its room: that one is next, not the
        // first (D222, B8 (a)). Looped, it plays until we press; and in one turn, so that no bar ends between.
        click(pi::PATTERN_PLACE, 2);
        hold(until([&] { return g.place == 2 && !g.moving && loops(2, 1); }, 15000),
             "the last place plays, looped");
        turn([&] {
            float x, y;
            const std::pair<pi::PatternKind, int> presses[] = {
                {pi::PATTERN_REMOVE, 0}, {pi::PATTERN_PLACE, 3}, {pi::PATTERN_PLACE, 4}};
            for (const auto& p : presses) {
                middle(p.first, p.second, 0, x, y);
                pressAt(x, y);
                release();
            }
        });
        bool start = false;
        hold(until(
                 [&] {
                     start = start || g.place == 0;
                     return lineIs({0, 2, 4}) && loops(0, 0) && g.place == 2 && g.active == 4;
                 },
                 15000) &&
                 !start,
             "taken out and 5 added: 5 plays next, never the first");
        click(pi::PATTERN_COPY);
        play(0);
        until([&] { return !g.playing; });
        click(pi::PATTERN_REMOVE);
        hold(until([&] { return lineIs({0, 2}) && !g.waiting; }), "with none picked, the last");
        // remove held: the warning, and the clear, by itself and once.
        before = sent.load();
        int plays = g.active;
        push(pi::PATTERN_REMOVE);
        later(0.3);
        hold(says() == "/keep holding to clear" && lineIs({0, 2}), "remove held warns");
        later(0.5);
        hold(until([&] { return lineIs({plays}); }) && sent.load() == before + 1 &&
                 says() == "/cleared to pattern " + std::to_string(plays + 1),
             "and clears to the pattern that would play");
        buttonUp();
        ran();
        hold(lineIs({plays}) && sent.load() == before + 1, "its lifting does nothing");
        finger(int(PI_KEY_PATTERN), true);
        rhythmKey(0, [&] { return lineIs({0}); });
        finger(int(PI_KEY_PATTERN), false);
        until([&] { return !g.gesture; });
        before = sent.load();
        click(pi::PATTERN_PLACE, 0);
        hold(sent.load() == before && says() == "/only one place. Press + to add",
             "the only place: nothing, and why");
        // A place held: Copying, and it stays so after the button comes up, with no loop.
        push(pi::PATTERN_PLACE, 0);
        later(0.4);
        hold(mode() == pi::TAKING_NOTHING, "0.4 s is not a hold");
        later(0.2);
        hold(until([&] { return mode() == pi::TAKING_COPY; }),
             "a place held takes the next pattern");
        buttonUp();
        ran();
        hold(loops(0, 0) && sent.load() == before && hand.copying, "after the button comes up too");
        hold(rhythmKey(8, [&] { return g.used >> 8 & 1 && lineIs({0, 8}); }),
             "and key 9 copies it there");
        finger(int(PI_KEY_PATTERN), true);
        hold(rhythmKey(7, [&] { return g.active == 7 && rowsAre(want[2]); }),
             "pattern 8 has pattern 3's rows");
        hold(rhythmKey(8, [&] { return lineIs({7, 8}); }), "and 9 after it");
        finger(int(PI_KEY_PATTERN), false);
        until([&] { return !g.gesture; });
        click(pi::PATTERN_PLACE, 1);
        hold(until([&] { return g.active == 8 && rowsAre(want[0]); }), "9 has pattern 1's rows");
    }
    // Two modules, on Rhythm's two sides: this thread is the drawing thread of both, and another Rhythm's
    // bass drum, by a cable from its TRIG, is the trigger into each jack (drivers: NEXT BAR's and NEXT
    // NOW's into this module, RESET's into the one on the right).
    int64_t driver[INPUTS_LEN] = {-1, -1, -1};
    void testBoth() {
        ran();  // the patch has loaded: only then does the engine run
        Beside* tap[INPUTS_LEN] = {};
        for (int i = 0; i < INPUTS_LEN; i++)
            if (Module* m = engine->getModule(driver[i])) tap[i] = dynamic_cast<Beside*>(m);
        Pattern* other = nullptr;
        turn([&] {
            Module* r = rhythm(side);
            Module* m = r ? r->rightExpander.module : nullptr;
            if (m && m->model == model) other = static_cast<Pattern*>(m);
        });
        hold(other && tap[0] && tap[1] && tap[2], "a module on each side, and three drivers");
        if (notHeld) return;
        // Both, drawn one after the other, as Rack does. Each look notes where the place that plays changed:
        // the step last seen on the old one and first seen on the new. A look late by a coarse sleep (15.6
        // ms on Windows) is then a step out at most, where a look after the trigger is many.
        int place = -1, step = -1, left = -1, came = -1;
        auto each = [&](const std::function<bool()>& ok, int most = 5000) {
            return until(
                [&] {
                    if (!other->look()) return false;
                    if (g.place != place) left = step, came = g.step;
                    place = g.place, step = g.step;
                    return ok();
                },
                most);
        };
        // A driver's bass drum, down until the engine is seen to have taken it, then up until that is seen
        // too; and each for longer than its TRIG's millisecond, so that every press is a rise of its own.
        auto trigger = [&](int jack) {
            for (bool on : {true, false}) {
                {
                    std::lock_guard<std::mutex> mine(besideTurn());
                    tap[jack]->besideHold(0, on);
                }
                int64_t from = engine->getFrame();
                bool taken = each([&] {
                    tap[jack]->besideTake();
                    return bool(tap[jack]->besideView().v[PI_VIEW_HELD] & 1) == on &&
                           engine->getFrame() - from >= frames(3);
                });
                if (!taken) hold(false, "a driver's key was never read");
            }
        };
        auto there = [&](pi::PatternKind k, int a, int b = 0) {
            float x, y;
            middle(k, a, b, x, y);
            turn([&] {
                other->pressAt(x, y);
                other->release();
            });
        };
        hold(each([&] { return rowsAre(want[0]) && other->rowsAre(want[0]); }) &&
                 side == Beside::LEFT && other->side == Beside::RIGHT,
             "the same rows on both, one on each side");
        hold(leftExpander.module && leftExpander.module->model == modelRhythm,
             "and a Rhythm on our left too, which we do not take");
        there(pi::PATTERN_CELL, 8, 1);
        hold(each([&] { return g.rows[8] == 0x0002 && other->g.rows[8] == 0x0002; }),
             "a cell on the right, on both");
        click(pi::PATTERN_CELL, 8, 1);
        hold(each([&] { return rowsAre(want[0]) && other->rowsAre(want[0]); }),
             "off again on the left, on both");
        // Rhythm's keys: one module's at a time.
        later(0);
        click(pi::PATTERN_COPY);
        hold(each([&] { return hand.copying && !other->hand.copying; }), "copy waits on the left");
        there(pi::PATTERN_PLACE, 4);
        hold(each([&] { return !hand.copying && other->hand.adding; }),
             "+ on the right: the left lets go");
        hold(
            says() == "chain 1 2 3 4/press to add, then done" &&
                pi::patternPlace(g, hand, 0, true).kind == pi::PLACE_PATTERN &&
                pi::patternPlace(other->g, other->hand, 0, true).kind == pi::PLACE_NUMBER,
            "the words are the right's, whose line is the patterns; the left's is still the chain");
        push(pi::PATTERN_PLACE, 0);
        turn([&] { dragTo(pi::PATTERN_X + pi::PATTERN_PITCH * 1 + 1.f); });
        hold(says() == "/let go to loop places 1 to 2", "a drag on the left began last: its words");
        turn([&] { back(); });
        hold(says() == "chain 1 2 3 4/press to add, then done", "dropped: the right's again");
        finger(4, true);
        hold(each([&] { return lineIs({0, 1, 2, 3, 4}) && other->g.lineLen == 5; }),
             "key 5: one place more, on both");
        finger(4, false);
        ran();
        there(pi::PATTERN_COPY, 0);
        there(pi::PATTERN_REMOVE, 0);
        hold(each([&] { return lineIs({0, 1, 2, 3}) && !other->hand.adding; }) &&
                 says() == "/took out 5. Pattern 5 is kept",
             "done, and removed again: one answer for both");
        finger(int(PI_KEY_PATTERN), true);
        finger(int(PI_KEY_PATTERN), false);
        hold(each([&] {
                 return g.gesture == pi::GESTURE_NEW && other->g.gesture == pi::GESTURE_NEW;
             }) &&
                 pi::patternPlace(g, hand, 0, true).kind == pi::PLACE_NUMBER &&
                 pi::patternPlace(other->g, other->hand, 0, true).kind == pi::PLACE_NUMBER,
             "pattern on Rhythm turns both lines");
        // A trigger acts in every state and ends none (D222).
        trigger(NEXT_BAR_INPUT);
        hold(each([&] { return loops(1, 1); }) && g.gesture == pi::GESTURE_NEW, "a jack while New");
        there(pi::PATTERN_COPY, 0);
        hold(each([&] { return !g.gesture && !other->g.gesture; }), "done, on the right");
        there(pi::PATTERN_PLACE, 4);
        trigger(NEXT_NOW_INPUT);
        hold(each([&] { return loops(2, 1); }) && other->hand.adding, "a jack while Adding");
        there(pi::PATTERN_COPY, 0);
        click(pi::PATTERN_COPY);
        trigger(RESET_INPUT);
        hold(each([&] { return loops(0, 1); }) && hand.copying && hand.of == 2,
             "a jack while Copying: the source is the one it began with");
        click(pi::PATTERN_COPY);
        there(pi::PATTERN_PLACE, 0);
        hold(each([&] { return loops(0, 0) && !hand.copying; }), "cancelled, and the loop let go");
        click(pi::PATTERN_COPY);
        finger(1, true);
        finger(1, false);
        finger(1, true);
        finger(1, false);
        hold(each([&] { return !hand.copying; }) && says() == "/copied 1 to 2", "an answer");

        // The jacks (D221). Stopped, everything lands at once.
        for (int i : {1, 2, 3, 0}) {
            trigger(NEXT_BAR_INPUT);
            hold(each([&] { return loops(i, 1) && g.active == i; }),
                 "stopped: NEXT BAR to each place, and round to the first");
        }
        hold(says() == "/copied 1 to 2", "and the answer stands");
        auto play = [&](uint32_t on) {
            turn([&] {
                pi_cmd c[2] = {{0, uint8_t(PI_CMD_RESET), 0, 0, 0, 0},
                               {0, uint8_t(PI_CMD_PLAY), 0, 0, 0, on}};
                beside()->besideSend(c, 2);
            });
        };
        play(1);
        hold(each([&] { return g.place == 0 && g.step == 1; }), "playing the first place");
        trigger(NEXT_BAR_INPUT);
        trigger(NEXT_BAR_INPUT);
        hold(each([&] { return loops(2, 1) && g.moving && g.place == 0 && g.step < 15; }),
             "two in one bar: the third place waits");
        bool second = false;
        hold(each(
                 [&] {
                     second = second || g.place == 1;
                     return g.place == 2 && !g.moving;
                 },
                 15000) &&
                 !second && left >= 14 && came <= 1,
             "and lands at the end of the bar, the second never played");
        hold(each([&] { return g.step == 6; }), "step 7");
        trigger(NEXT_NOW_INPUT);
        hold(each([&] { return g.place == 3; }) && left >= 6 && left < 12 && came <= 1 &&
                 loops(3, 1) && !g.moving,
             "NEXT NOW: the fourth place at once, from its first step");
        hold(each([&] { return g.step == 6; }), "step 7 again");
        trigger(RESET_INPUT);
        hold(each([&] { return g.place == 0; }) && left >= 6 && left < 12 && came <= 1 &&
                 loops(0, 1) && !g.moving,
             "RESET, on the right: the first place at once, from its first step");
        there(pi::PATTERN_PLACE, 2);
        trigger(NEXT_BAR_INPUT);
        hold(each([&] { return loops(3, 1); }), "the player's click, and a trigger on from it");
        there(pi::PATTERN_PLACE, 3);
        hold(each([&] { return loops(0, 0); }), "a click on that place lets it go");
        trigger(RESET_INPUT);
        hold(each([&] { return g.place == 0 && loops(0, 0) && !g.moving; }),
             "RESET with nothing looped: the whole chain again");
        play(0);
        finger(int(PI_KEY_PATTERN), true);
        finger(0, true);
        hold(each([&] { return lineIs({0}) && !g.playing; }), "one place, stopped");
        finger(0, false);
        finger(int(PI_KEY_PATTERN), false);
        each([&] { return !(g.held >> PI_KEY_PATTERN & 1); });
        trigger(NEXT_BAR_INPUT);
        hold(each([&] { return lineIs({0}) && loops(0, 0); }), "NEXT BAR with one place: nothing");
    }
    // Rhythm plays the fixture and holds it, but asks here for each cell (Rhythm.cpp, selfTest).
    void testCells() {
        uint32_t answered = 0;
        const uint32_t CELLS = 9, PASSES = 3;
        while (!stop.load() && answered < CELLS * PASSES) {
            BesideCell c;
            bool asked = false;
            turn([&] {
                if (!(asked = beside()->besideAsks(answered, c))) return;
                answered++;
                if (c.pattern != g.active) {  // no press here can say it (D218): sent, uncounted
                    pi_cmd other = {0, uint8_t(PI_CMD_CELL), c.row, c.step, 0, c.pattern};
                    beside()->besideSend(&other, 1);
                    return;
                }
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
        ran();  // the patch has loaded: only then does the engine run
        bool any = false;
        for (int round = 0; round < 3 && !stop.load(); round++) {
            for (int t = 0; t < 16; t++) {
                for (int s = 0; s < 16; s++) any = pressMiddle(pi::PATTERN_CELL, t, s) || any;
                any = pressMiddle(pi::PATTERN_SOUND, t, 0) || any;
                any = pressMiddle(pi::PATTERN_PLACE, t, 0) || any;
            }
            any = pressMiddle(pi::PATTERN_COPY, 0, 0) || any;
            any = pressMiddle(pi::PATTERN_REMOVE, 0, 0) || any;
        }
        hold(!any && sent.load() == 0 && !hand.copying && !hand.adding,
             "a press alone did something");
        hold(head() == "no Rhythm beside me", "the head does not say it is alone");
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
        engine = APP->engine;
        if (testKind == "grid") tester = std::thread([this] { testGrid(); });
        json_array_foreach(json_object_get(t, "drivers"), i, p) if (i < INPUTS_LEN) driver[i] =
            json_integer_value(p);
        if (testKind == "both") tester = std::thread([this] { testBoth(); });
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
    pi::PatternHand shotHand;
    bool haveShot = false;
    uint32_t shotSounds = 0;

    void onButton(const ButtonEvent& e) override {
        // Anywhere nothing answers, and alone, the press is Rack's: it moves the module.
        if (!m || e.button != GLFW_MOUSE_BUTTON_LEFT || e.action != GLFW_PRESS ||
            (e.mods & RACK_MOD_MASK))
            return;
        if (m->pressAt(e.pos.x / mm2px(1.f), e.pos.y / mm2px(1.f))) e.consume(this);
    }
    // Rack gives these to the widget the press was on, wherever the pointer has gone since. A drag's
    // own event has no position, so it is the rack's less the module's.
    void onDragMove(const DragMoveEvent& e) override {
        if (!m || !parent || e.button != GLFW_MOUSE_BUTTON_LEFT || m->hand.down < 0) return;
        m->dragTo((APP->scene->rack->getMousePos().x - parent->box.pos.x) / mm2px(1.f));
    }
    void onDragEnd(const DragEndEvent& e) override {
        if (m && e.button == GLFW_MOUSE_BUTTON_LEFT && (m->hand.down >= 0 || m->hand.removing))
            m->release();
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

    // A key's fern hatch, as a band `t` thick inside the rectangle (Rhythm.cpp, drawGrid's twill).
    static void hatch(NVGcontext* vg, float x, float y, float w, float h, float t) {
        x = mm2px(x), y = mm2px(y), w = mm2px(w), h = mm2px(h), t = mm2px(t);
        const float p = mm2px(1.2f);
        band(vg, x, y, w, h, t, FERN);
        nvgSave(vg);
        const float side[4][4] = {
            {x, y, w, t}, {x, y + h - t, w, t}, {x, y, t, h}, {x + w - t, y, t, h}};
        for (const float* a : side) {
            nvgScissor(vg, a[0], a[1], a[2], a[3]);
            nvgBeginPath(vg);
            for (float d = -h; d < w; d += p) {
                nvgMoveTo(vg, x + d, y + h);
                nvgLineTo(vg, x + d + p / 2, y + h);
                nvgLineTo(vg, x + d + p / 2 + h, y);
                nvgLineTo(vg, x + d + h, y);
                nvgClosePath(vg);
            }
            nvgFillColor(vg, GROUND);
            nvgFill(vg);
        }
        nvgRestore(vg);
    }

    void draw(const DrawArgs& args) override {
        NVGcontext* vg = args.vg;
        const pi::PatternPicture* g = m && m->have ? &m->g : haveShot ? &shot : nullptr;
        const pi::PatternHand& hand = m ? m->hand : shotHand;
        const float C = pi::PATTERN_CELL_MM, P = pi::PATTERN_PITCH, X = pi::PATTERN_X;
        const int LEFT = NVG_ALIGN_LEFT | NVG_ALIGN_MIDDLE,
                  MID = NVG_ALIGN_CENTER | NVG_ALIGN_MIDDLE;
        // The picture's sounds are set by hand; Rhythm's are inside their half step or not.
        auto sounds = [&](int t) {
            return m ? m->have && m->sounds(t) : bool(shotSounds >> t & 1);
        };

        // The head: the pattern playing. What to do next is on Rhythm's display (D222).
        char words[64];
        pi::patternWords(g, words, sizeof words);
        text(vg, mm2px(5.f), mm2px(pi::PATTERN_HEAD_Y + pi::PATTERN_HEAD_H / 2), 3.2f, ECRU, LEFT,
             words);

        // The ruler, as far as the pattern goes.
        int length = g ? g->length : 16;
        for (int s = 0; s < length; s++) {
            float x = X + P * s + C / 2;
            rect(vg, x - 0.25f, 16.f, 0.5f, s % 4 ? 0.8f : 1.1f, THREAD);
            if (s % 4 == 0) number(vg, x, 14.3f, s + 1, LILAC);
        }

        // The rows. A cell's lights, outside in: frame, field, core, bar; a number's, its sound's key's
        // (D218 item 7).
        for (int t = 0; t < 16; t++) {
            float y = pi::PATTERN_Y + P * t;
            const float NX = pi::PATTERN_NUMBER_X, NW = pi::PATTERN_NUMBER_W;
            bool on = sounds(t);
            pi::PatternNumber n = g ? pi::patternNumber(*g, t, on) : pi::PatternNumber{};
            if (n.lit || n.chosen) rect(vg, NX, y, NW, C, n.lit ? ECRU : MADDER);
            if (n.lit && n.chosen) rect(vg, NX, y + C - 1.f, NW, 1.f, MADDER);
            if (n.twill) hatch(vg, NX, y, NW, C, 0.6f);
            number(vg, NX + NW / 2, y + C / 2, t + 1,
                   n.lit || n.chosen ? GROUND
                   : g               ? ECRU
                                     : THREAD);
            for (int s = 0; s < 16; s++) {
                float x = X + P * s;
                pi::PatternCell l = {};
                if (g) l = pi::patternCell(*g, t, s, on);
                if (l.past) {  // past the end: hollow, with a mark where a step is kept
                    rect(vg, x, y, C, C, TABLE);
                    frame(vg, x, y, C, C, 0.35f, THREAD);
                    if (l.field) rect(vg, x + C / 2 - 0.7f, y + C / 2 - 0.7f, 1.4f, 1.4f, THREAD);
                    continue;
                }
                float in = l.frame ? 0.6f : 0.f;
                rect(vg, x, y, C, C, l.frame ? OCHRE : l.field ? ECRU : TILE);
                if (l.frame) {
                    rect(vg, x + in, y + in, C - 2 * in, C - 2 * in, l.field ? ECRU : TILE);
                    if (l.field) frame(vg, x + in, y + in, C - 2 * in, C - 2 * in, 0.25f, GROUND);
                }
                if (l.bar) rect(vg, x + in, y + C - in - 1.f, C - 2 * in, 1.f, MADDER);
                if (l.core) {
                    rect(vg, x + C / 2 - 1.2f, y + C / 2 - 1.2f, 2.4f, 2.4f, GROUND);
                    rect(vg, x + C / 2 - 0.8f, y + C / 2 - 0.8f, 1.6f, 1.6f, l.fern ? FERN : WHITE);
                }
            }
        }

        // The chain line, a place under each step (D218 items 1 to 3 and 10), and its keys.
        const float y = pi::PATTERN_LINE_Y;
        text(vg, mm2px(5.f), mm2px(y + C / 2), 3.2f, LILAC, LEFT, "chain");
        bool turn = !m || pi::patternFlicker(system::getTime() - m->waitSince);
        for (int i = 0; i < 16; i++) {
            float x = X + P * i;
            pi::PatternPlace l = {};
            if (g) l = pi::patternPlace(*g, hand, i, turn);
            if (l.kind == pi::PLACE_EMPTY) {
                frame(vg, x, y, C, C, 0.2f, TILE);
            } else if (l.kind == pi::PLACE_PLUS) {
                frame(vg, x, y, C, C, 0.35f, ECRU);
                text(vg, mm2px(x + C / 2), mm2px(y + C / 2), 3.4f, ECRU, MID, "+");
            } else if (l.kind == pi::PLACE_NUMBER) {
                // While choosing: a key's marks, too small for its words, which Rhythm's keys have (D222).
                NVGcolor face = l.sure ? MADDER : l.lit ? ECRU : EMPTY;
                NVGcolor ink = l.sure || l.lit ? GROUND : LILAC;
                rect(vg, x, y, C, C, face);
                if (l.frame) frame(vg, x, y, C, C, 0.6f, OCHRE);
                if (l.free) frame(vg, x, y, C, C, 0.45f, ECRU);
                number(vg, x + C / 2, y + C / 2 + 0.25f, i + 1, ink);
                if (l.in) rect(vg, x + C - 1.45f, y + 0.65f, 0.8f, 0.8f, ink);
            } else {
                rect(vg, x, y, C, C, l.lit ? ECRU : TILE);
                if (l.frame) {
                    frame(vg, x, y, C, C, 0.6f, OCHRE);
                    frame(vg, x + 0.6f, y + 0.6f, C - 1.2f, C - 1.2f, 0.25f, GROUND);
                }
                number(vg, x + C / 2, y + C / 2, l.pattern + 1,
                       l.lit    ? GROUND
                       : l.dark ? THREAD
                                : ECRU);
            }
        }
        auto key = [&](float x, NVGcolor face, NVGcolor ink, const char* s) {
            const float ky = pi::PATTERN_KEYS_Y, w = pi::PATTERN_KEYS_W, h = pi::PATTERN_KEYS_H;
            rect(vg, x, ky, w, h, face);
            text(vg, mm2px(x + w / 2), mm2px(ky + h / 2), 3.2f, ink, MID, s);
        };
        pi::PatternState now = g ? hand.state(*g) : pi::STATE_REST;
        bool copy = now == pi::STATE_COPYING, dim = !g || hand.dim(*g);
        key(pi::PATTERN_COPY_X, copy ? WHITE : TILE,
            !g     ? THREAD
            : copy ? GROUND
                   : ECRU,
            now == pi::STATE_NEW || now == pi::STATE_ADDING ? "done" : "copy");
        key(pi::PATTERN_REMOVE_X, hand.warns ? MADDER : TILE,
            hand.warns ? GROUND
            : dim      ? THREAD
                       : ECRU,
            "remove");

        // The jacks' words, over their sockets (D221 item 13): two lines, as FX over SEND.
        for (int i = 0; i < Pattern::INPUTS_LEN; i++) {
            const char* const words[Pattern::INPUTS_LEN][2] = {
                {"NEXT", "BAR"}, {"NEXT", "NOW"}, {"", "RESET"}};
            for (int l = 0; l < 2; l++)
                text(vg, mm2px(pi::PATTERN_JACK_X[i]), mm2px(pi::PATTERN_JACK_Y - 9.5f + 3.f * l),
                     2.6f, ECRU, MID, words[i][l]);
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
        for (int i = 0; i < Pattern::INPUTS_LEN; i++)
            addInput(createInputCentered<RhythmPort<false>>(
                mm2px(Vec(pi::PATTERN_JACK_X[i], pi::PATTERN_JACK_Y)), module, i));
#ifdef PI_FACE_SHOT
        if (!module) shoot(std::getenv("PI_SHOT_SCENE") ? std::getenv("PI_SHOT_SCENE") : "");
#endif
    }
#ifdef PI_FACE_SHOT
    // Rack's screenshot mode has no module, so a scratch build draws a picture of its own: the
    // bank's first beat, pattern 1 on step 3, sound 2 chosen, sounds 1 and 3 sounding, the first
    // place of the chain 1 2 3 4 playing; and in the scene "copy" a copy of 1 waiting, 2 asking. Never
    // shipped.
    void shoot(const std::string& scene) {
        pi::PatternPicture& g = face->shot;
        const uint16_t rows[4] = {0x0C05, 0x9290, 0x5555, 0x1111};
        std::copy(rows, rows + 4, g.rows);
        g.chosen = 1;
        g.length = 16;
        g.playing = true;
        g.step = 2;
        g.lineLen = 4;
        for (int i = 0; i < 4; i++) g.line[i] = uint8_t(i);
        g.used = 15;
        face->shotHand.copying = scene == "copy";
        face->shotHand.of = 0;
        face->shotHand.again = 1;
        face->shotSounds = 1 << 0 | 1 << 2;
        face->haveShot = true;
    }
#endif

    void step() override {
        if (Pattern* m = getModule<Pattern>()) m->look();
        ModuleWidget::step();
    }
    // esc, with the pointer over the module (D222): finished, cancelled, or a drag dropped.
    void onHoverKey(const HoverKeyEvent& e) override {
        Pattern* m = getModule<Pattern>();
        if (m && e.key == GLFW_KEY_ESCAPE && e.action == GLFW_PRESS && !(e.mods & RACK_MOD_MASK) &&
            m->back()) {
            e.consume(this);
            return;
        }
        ModuleWidget::onHoverKey(e);
    }
    void appendContextMenu(Menu* menu) override {
        menu->addChild(new MenuSeparator);
        menu->addChild(createMenuLabel(string::f("Build %s", pi_build)));
        menu->addChild(createMenuLabel("Place it touching Rhythm, on either side"));
    }
};

Model* modelPattern = createModel<Pattern, PatternWidget>("RhythmPattern");
