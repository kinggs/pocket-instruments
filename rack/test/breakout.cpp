// The voice breakout in Rack (issue 13; D178, D229), held where Rack is not needed:
// rack/src/breakout.hpp, and its REST through the native core. Every expected value was worked by
// hand from D178's three notes and D229's table before the code was written.
//
//   outputs  output n carries channel n of the cable, bit for bit; a mono cable reaches output 1
//            alone; what the cable does not carry is 0 V, and with no cable all sixteen are.
//   rest     the same cable with every patched output's channel at 0 V: as many channels as the
//            cable, and one, silent, with no cable.
//   finite   NaN and infinity are 0 V on both; 12 V and -12 V pass as they are.
//   face     the sockets' places: DESIGN.md's table, level with Rhythm's key rows.
//   returns  REST into SOUNDS IN, on the core's own voices, at no delay: with nothing patched
//            AUDIO is the mix it was, whichever effect is heard; with outputs 1 and 3 patched it
//            is the mix of the same beat without sounds 1 and 3. Not bit for bit: 5 V to 1.0 and back is a
//            rounding (jacks.cpp, own-return). So within BOUND, but for two effects that make
//            more of a rounding: 3 rounds to a level, so a frame in a thousand may be one level
//            off; 14 feeds back on itself, and has FEEDBACK_BOUND. Effect 13 plays each hit as another
//            sound (ENGINE.md section 17), and a channel carries what is heard as its sound: so what
//            leaves then is what plays as 1 and 3, and the beat to match is the whole one with
//            the core's own silence on those two. (Corrected after the first run, by that rule:
//            it was held to the beat without their steps, as the others are.)
//
// SPDX-License-Identifier: MIT
#include "../src/breakout.hpp"
#include "../src/jacks.hpp"

#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <limits>
#include <string>
#include <vector>

static int checks = 0, bad = 0;
static void hold(bool ok, const std::string& what) {
    checks++;
    if (!ok) {
        bad++;
        std::printf("breakout: FAILED: %s\n", what.c_str());
    }
}
static uint32_t bits(float f) {
    uint32_t u;
    std::memcpy(&u, &f, 4);
    return u;
}

// The cable: channel n carries these volts. All different, so that a channel in another's place shows.
static const float VOLTS[16] = {5.f,   -4.5f, 0.125f, 10.f, -10.f, 3.3f, -2.2f, 1.f,
                                -0.7f, 6.f,   7.5f,   -8.f, 0.01f, 9.f,  -5.f,  2.5f};

struct Case {
    const char* what;
    int channels;      // the cable in IN; 0: none
    uint32_t patched;  // bit n - 1: output n has a cable
    // Which channel's volts each output carries, 1 to 16; 0 for 0 V.
    int out[16];
    int restChannels;
    int rest[16];
};
static const Case CASES[] = {
    {"SOUNDS OUT, sixteen channels, nothing patched",
     16,
     0,
     {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16},
     16,
     {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16}},
    {"outputs 1, 3, 6 and 9 patched, as the board draws it",
     16,
     0x0125,
     {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16},
     16,
     {0, 2, 0, 4, 5, 0, 7, 8, 0, 10, 11, 12, 13, 14, 15, 16}},
    {"output 16 patched",
     16,
     0x8000,
     {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16},
     16,
     {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0}},
    {"all sixteen patched",
     16,
     0xffff,
     {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16},
     16,
     {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}},
    {"four channels, outputs 2 and 5 patched",
     4,
     0x0012,
     {1, 2, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0},
     4,
     {1, 0, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}},
    {"a mono cable, nothing patched",
     1,
     0,
     {1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0},
     1,
     {1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}},
    {"a mono cable, output 1 patched",
     1,
     0x0001,
     {1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0},
     1,
     {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}},
    {"a mono cable, output 2 patched",
     1,
     0x0002,
     {1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0},
     1,
     {1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}},
    {"nothing in IN, output 1 patched",
     0,
     0x0001,
     {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0},
     1,
     {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0}},
};

static void outputsAndRest() {
    for (const Case& c : CASES) {
        // Past its channels an input's voltages are not the cable's: whatever is there must not show.
        float in[16], rest[16];
        for (int i = 0; i < 16; i++) in[i] = i < c.channels ? VOLTS[i] : 11.f;
        for (float& r : rest) r = 11.f;  // the frame before's, which must not stay
        for (int i = 0; i < 16; i++) {
            float want = c.out[i] ? VOLTS[c.out[i] - 1] : 0.f;
            hold(bits(pi::breakoutOut(in, c.channels, i)) == bits(want),
                 std::string("outputs: ") + c.what + ": output " + std::to_string(i + 1));
        }
        int n = pi::breakoutRest(in, c.channels, c.patched, rest);
        hold(n == c.restChannels, std::string("rest: ") + c.what + ": its channels");
        for (int i = 0; i < c.restChannels; i++) {
            float want = c.rest[i] ? VOLTS[c.rest[i] - 1] : 0.f;
            hold(bits(rest[i]) == bits(want),
                 std::string("rest: ") + c.what + ": channel " + std::to_string(i + 1));
        }
    }
}

static void finite() {
    const float INF = std::numeric_limits<float>::infinity(),
                NOT = std::numeric_limits<float>::quiet_NaN();
    float in[16] = {NOT, INF, -INF, 12.f, -12.f}, rest[16];
    const float want[5] = {0.f, 0.f, 0.f, 12.f, -12.f};
    pi::breakoutRest(in, 16, 0, rest);
    for (int i = 0; i < 5; i++) {
        hold(bits(pi::breakoutOut(in, 16, i)) == bits(want[i]),
             "finite: output " + std::to_string(i + 1));
        hold(bits(rest[i]) == bits(want[i]), "finite: REST's channel " + std::to_string(i + 1));
    }
}

static void face() {
    // DESIGN.md, "The voice breakout": columns 11.14, 22.34, 33.54, 44.74; rows 51, 65, 79, 93.
    const float X[4] = {11.14f, 22.34f, 33.54f, 44.74f}, Y[4] = {51.f, 65.f, 79.f, 93.f};
    for (int i = 0; i < 16; i++) {
        pi::BreakoutAt at = pi::breakoutSocket(i);
        hold(std::fabs(at.x - X[i % 4]) < 1e-3f && std::fabs(at.y - Y[i / 4]) < 1e-3f,
             "face: output " + std::to_string(i + 1));
    }
    hold(std::fabs(pi::BREAKOUT_IN.x - 22.29f) < 1e-3f &&
             std::fabs(pi::BREAKOUT_REST.x - 33.59f) < 1e-3f && pi::BREAKOUT_IN.y == 116.3f &&
             pi::BREAKOUT_REST.y == 116.3f,
         "face: IN and REST, on Rhythm's jack row");
}

// ---- REST into SOUNDS IN, on the core. ----

static const float BOUND = 1e-5f, FEEDBACK_BOUND = 1e-3f;  // in the mix's units: 1.0 is 5 V
static const uint32_t RATE = 48000, FRAMES = RATE * 2;
static float worst = 0.f, worstFeedback = 0.f;
static uint32_t mostLevels = 0;

static pi_cmd cmd(uint8_t type, uint8_t a, uint8_t b, uint32_t value) {
    return pi_cmd{0, type, a, b, 0, value};
}
struct Engine {
    std::vector<uint64_t> mem;
    pi_engine* e;
    Engine() : mem((pi_size() + 7) / 8), e(pi_init(mem.data(), uint32_t(mem.size() * 8), RATE, 1)) {
        if (!e) {
            std::printf("breakout: FAILED: no engine\n");
            std::exit(1);
        }
    }
    void run(const std::vector<pi_cmd>& c, float* audio, uint32_t channels) {
        pi_event ev[PI_EVENTS_MIN];
        pi_process(e, 1, c.data(), uint32_t(c.size()), ev, PI_EVENTS_MIN, audio, channels);
    }
};
// Sounds 1, 2, 3 and 15 on their steps, but those in `without`; and all of them returned, if so.
static std::vector<pi_cmd> beat(uint32_t without, bool returned) {
    std::vector<pi_cmd> c;
    if (returned) c.push_back(cmd(PI_CMD_ROUTE, PI_ROUTE_SOUNDS, 0, 0xffffu));
    auto step = [&](uint8_t t, uint8_t s) {
        if (!(without >> t & 1)) c.push_back(cmd(PI_CMD_STEP, t, s, 1));
    };
    for (uint8_t s = 0; s < 16; s++) {
        if (s % 4 == 0) step(0, s);
        if (s % 8 == 4) step(1, s);
        if (s % 2 == 0) step(2, s);
        if (s % 3 == 0) step(14, s);
    }
    c.push_back(cmd(PI_CMD_PLAY, 0, 0, 1));
    return c;
}
static void returns(uint8_t effect, uint32_t patched) {
    // `voices` is Rhythm's own SOUNDS OUT, always all sixteen; `want` the beat without the patched
    // sounds, nothing returned; `got` the whole beat with SOUNDS IN from REST.
    Engine voices, want, got;
    std::vector<pi_cmd> whole = beat(0, false), less = beat(patched, false), back = beat(0, true);
    const bool shuffled = effect == 13;
    if (shuffled) {
        less = whole;
        less.insert(less.begin(), cmd(PI_CMD_ROUTE, PI_ROUTE_SOUNDS, 0, patched));
    }
    const uint32_t from = RATE / 2, to = RATE * 3 / 2;
    uint32_t over = 0, sounding = 0, moved = 0;
    float most = 0.f;
    for (uint32_t f = 0; f < FRAMES; f++) {
        std::vector<pi_cmd> a, b, c;
        if (!f) a = whole, b = less, c = back;
        if (effect && (f == from || f == to)) {
            uint8_t type = f == from ? PI_CMD_KEY_DOWN : PI_CMD_KEY_UP;
            for (std::vector<pi_cmd>* v : {&a, &b, &c}) {
                v->push_back(cmd(type, f == from ? uint8_t(PI_KEY_FX) : uint8_t(effect - 1), 0, 0));
                v->push_back(cmd(type, f == from ? uint8_t(effect - 1) : uint8_t(PI_KEY_FX), 0, 0));
            }
        }
        float v[PI_AUDIO_BOTH], w = 0.f, silent[PI_AUDIO_LOOP] = {}, io[PI_AUDIO_LOOP] = {},
                                cable[16], rest[16];
        voices.run(a, v, PI_AUDIO_BOTH);
        if (shuffled) {
            want.run(b, silent, PI_AUDIO_LOOP);
            w = silent[PI_LOOP_MIX];
        } else
            want.run(b, &w, PI_AUDIO_MIX);
        for (int t = 0; t < 16; t++) cable[t] = 5.f * v[t];
        int n = pi::breakoutRest(cable, 16, patched, rest);
        pi::returnIn(io, rest, pi::returnMask(-1, n));
        got.run(c, io, PI_AUDIO_LOOP);
        float d = std::fabs(io[PI_LOOP_MIX] - w);
        most = std::max(most, d);
        if (!(d <= BOUND)) over++;
        if (w != 0.f) sounding++;
        if (std::fabs(v[PI_LOOP_MIX] - w) > 1e-3f) moved++;
    }
    std::string what = "returns: effect " + std::to_string(effect) +
                       (patched ? ", outputs 1 and 3 patched" : ", nothing patched");
    hold(sounding > FRAMES / 8, what + ": the beat barely sounds");
    hold((moved > 0) == (patched != 0), what + ": what should have left the mix");
    char why[100];
    std::snprintf(why, sizeof why, ": largest %.2e, %u frames over", double(most), over);
    if (effect == 3) {
        mostLevels = std::max(mostLevels, over);
        hold(over <= FRAMES / 1000, what + why);
    } else if (effect == 14) {
        worstFeedback = std::max(worstFeedback, most);
        hold(most <= FEEDBACK_BOUND, what + why);
    } else {
        worst = std::max(worst, most);
        hold(over == 0, what + why);
    }
}

int main() {
    outputsAndRest();
    finite();
    face();
    for (uint8_t effect = 0; effect <= 16; effect++)
        for (uint32_t patched : {0x0000u, 0x0005u}) returns(effect, patched);
    if (bad) {
        std::printf("rack/test/breakout: %d of %d checks FAILED\n", bad, checks);
        return 1;
    }
    std::printf(
        "rack/test/breakout: %d checks hold: the sixteen outputs and REST for a cable of 16, 4, 1 "
        "and no channels; not a number is 0 V; the sockets' places; and REST into SOUNDS IN "
        "through "
        "the core, every effect in turn, with nothing patched and with outputs 1 and 3: the mix "
        "without what is patched, within %.0e (largest %.1e; effect 14 %.1e; effect 3 a level off "
        "on %u frames of %u at most).\n",
        checks, double(BOUND), double(worst), double(worstFeedback), mostLevels, FRAMES);
    return 0;
}
