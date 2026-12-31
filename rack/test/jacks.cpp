// The Rhythm module's jacks, held to the core: rack/src/jacks.hpp, the volts in and volts out
// the module runs, on the native core, built with the Rack SDK's own maths flags (the Makefile
// says which), so what passes here is what ships.
//
// Until Session 18 jacks.hpp rebuilt AUDIO's mix itself when RETURN was patched, and this file
// held that rebuild to the core. The returns are in the core now (ENGINE.md §19), and those
// cases are core tests (core/src/tests/route.rs). What is held here is what is still the
// module's: the scaling each way, and that the whole path, volts to volts, is the core's.
//
//   unpatched      AUDIO is the core's mix bit for bit, at volume 16 and at volume 11, from
//                  PI_AUDIO_BOTH and from both loop layouts with nothing routed.
//   own-return     RETURN carrying a sound's own VOICES channel back gives the same mix: sound 1
//                  alone, and all sixteen at once. Not bit for bit, and it cannot be: VOICES is
//                  x times 5 and RETURN divides by 5, and in floats that does not always give x
//                  back. So the mix must be within OWN_RETURN_BOUND of the core's (about
//                  -120 dB), and the largest difference seen is printed.
//   silence        a return of silence on channel 1 removes the bass drum: AUDIO is bit for bit
//                  a second engine's that never had its steps, and VOICES and TRIGGERS are as
//                  they were.
//   punch          Kenny's patch: every sound returned from its own VOICES, and effect 2
//                  punched by fx and key 2. AUDIO is the core's own render of that punch, to
//                  the same bound through the distortion's gain, and is not the dry beat: the
//                  effect is heard on the returned drums (it was not, until Session 18).
//   fx-send        (ABI 11, D88 items 4 and 5) FX SEND's sixteen channels: channel n is 0 V, or
//                  5 V times the bus times a gain that moves 500 / rate a frame towards 1 while
//                  effect n is heard and towards 0 after; 2 ms at three rates; two gains cross
//                  without a step; a channel never heard is not visited; the gains and the
//                  core's ramp leave 0 on the same frame; a new engine's gains are all 0.
//   fx-loop        the three settings through the volts (D88 item 1): effect 4 Ours (the core
//                  has none), effect 2 Ours, beside the dry and in place of it, each with FX
//                  RETURN's two channels summed into AUDIO; and unpatched, every effect Ours.
//                  (Until ABI 11: AUDIO crossed over to FX RETURN's one channel.)
//   sliders        A OUT's volts, patched back into A IN, give the hit the value they said.
//   mask           which channels RETURN takes, by the cable and by the menu (D62 item 3);
//                  the two masks the sixteen settings give, and none with neither FX jack
//                  patched; an old patch's "fx"; FX RETURN as the sum of its cable's channels;
//                  which layout a frame needs.
//   scan           (D99, Session 33) the keys and sliders are read on the first frame and every
//                  16th after, on every frame in a fixture self-test, across the count's wrap;
//                  a press of 16 frames is always seen, one of 15 can fall between reads.
//   clock          (ABI 15, D100, Session 34) which source the module sends: the table
//                  unpatched, one edge a step patched, one edge a beat patched with the menu's
//                  "CLOCK: one edge a beat"; the display's label and number by ENGINE.md §14's
//                  rule (ext and ext / 10, or --, while the source is edges; bpm otherwise);
//                  the white's hold at ext's tempo while ext is not 0.
//   not-finite     a NaN returned is silence; nothing non-finite goes out.
//   triggers       (Session 39) TRIGGERS through the module's own outputs, patched and not: 10 V
//                  for 1 ms at 44.1, 48 and 96 kHz, then 0 V; a hit inside a pulse starts the
//                  millisecond again; a cable patched mid-pulse carries the rest of it, and one
//                  patched after a pulse ended unseen reads 0 V; the self-test's count of pulses.
//   voices         (Session 39) VOICES is 5 V times each track, a non-finite sample 0 V; an
//                  unpatched VOICES keeps what it last carried.
//   lights         (issue 101; D120, ENGINE.md §14 and §17, designed 2026-11-26) what a grid key
//                  shows, by pi::keyLights: the frame, the twill, the field, the core and its
//                  fern, the stitch, the bar and pressed from the view in every row, write on or
//                  off; and each case of the source marks' table, from held, the host's fx
//                  latch, sampled and the ROUTE masks.
//   pattern-lights (ABI 16; ENGINE.md §21, D133 item 5) while pattern is held, or latched by
//                  the host: no frame, twill or core; the used patterns steady, the active one
//                  lit and dark in turn a quarter of a second each, empty or not; the stitch, bar
//                  and pressed as the view says. And the display's words: "pattern 3", "2/4"
//                  while a chain of more than one runs, "→ 5" while a next chain waits.
//   saves          (§21, "Saving while playing"; D133 item 9) pi::SaveGate at three rates: a move
//                  every frame saves once at once and then once a quarter second; a drag's last
//                  move is saved within a quarter second; nothing is saved with nothing moved; a
//                  save the saving thread asks for is made on that frame, and the gap restarts.
//   play          (D138, issue 147) PLAY in, by pi::PlayIn: a gate starts a stopped module on
//                  its rise and stops it on its fall; a trigger (under 10 ms) toggles, acted on
//                  at its fall when it stops; a rise while playing and a fall while stopped press
//                  nothing; 0.1 V and 2 V; a finger on play wins; unpatched presses nothing and a
//                  cable high when patched is a rise; two modules on one button, one stopped
//                  and one playing, both end up following the button.
//
// Since Session 39 every check reads the outputs through Module, which drives jacks.hpp as
// Rhythm.cpp does: each output's own voltages, kept from frame to frame as Rack keeps them.
//
// Each check names itself when it fails. Exit 0 only if all pass.
// SPDX-License-Identifier: MIT
#include <cstdio>
#include <cstdlib>
#include <algorithm>
#include <cstring>
#include <limits>
#include <string>
#include <vector>

#include "../src/jacks.hpp"

static int failures = 0;
static void check(bool ok, const char* name, const std::string& why) {
    if (!ok) {
        std::printf("FAILED %s: %s\n", name, why.c_str());
        failures++;
    }
}
static uint32_t bits(float f) {
    uint32_t u;
    std::memcpy(&u, &f, 4);
    return u;
}

struct Engine {
    alignas(16) uint8_t mem
        [32768];  // every host's room for the engine since ABI 16 (ENGINE.md section 21; 4 KiB until then)
    pi_engine* e;
    explicit Engine(uint32_t rate) : e(pi_init(mem, sizeof mem, rate, 1)) {
        if (!e || pi_size() > sizeof mem) {
            std::printf("FAILED setup: no engine\n");
            std::exit(1);
        }
    }
    uint32_t run(const pi_cmd* cmds, uint32_t n, float* audio, uint32_t channels, pi_event* ev) {
        return pi_process(e, 1, cmds, n, ev, PI_EVENTS_MIN, audio, channels);
    }
    uint32_t view(uint32_t at) const {
        uint8_t v[PI_VIEW_SIZE];
        pi_view(e, v, sizeof v);
        return at == PI_VIEW_HIT_A ? uint32_t(v[at] | v[at + 1] << 8) : v[at];
    }
};

// The module's side of VOICES, TRIGGERS and AUDIO, as Rhythm.cpp drives jacks.hpp on each frame:
// each output's own voltages, which start at 0 and keep what was last written whether a cable is
// in or not (as a Rack output's do), whether VOICES and TRIGGERS are patched (a fixture self-test
// counts as TRIGGERS patched: it writes it anyway), and the self-test's count of pulses that left
// on TRIGGERS. `mix` and `audio` are AUDIO's, before and after the 5 V and the tanh.
struct Module : pi::Jacks {
    float trig[PI_TRACKS] = {}, voices[PI_TRACKS] = {}, mix = 0.f, audio = 0.f;
    uint32_t pulses = 0;
    // (Until Session 39's change this drove the old jacks.frame, which worked out all sixteen
    // channels every frame, and copied them as Rhythm.cpp did while each was patched.)
    void out(const float* f, const pi_event* ev, uint32_t n, uint32_t trigFrames,
             bool trigPatched = true, bool voicesPatched = true) {
        pulses += frame(f, ev, n, trigFrames, trig, trigPatched, voicesPatched ? voices : nullptr);
        mix = f[PI_LOOP_MIX];
        audio = audioOut(mix);
    }
};

static pi_cmd cmd(uint8_t type, uint8_t a = 0, uint8_t b = 0, uint32_t value = 0) {
    return pi_cmd{0, type, a, b, 0, value};
}

// A beat that sounds every kind of voice the mix can hold: four drums on the sixteenths, a tone,
// a sample (track 6, so the sum carries one), the bass drum on every beat; and a volume.
// A list of commands as a vector of its own, to move into another. In place of `v = {...}`:
// g++ 13 at -O3 reads a braced list copied into an empty vector as a memmove to null (-Wnonnull,
// a false alarm), and warnings are errors here.
static std::vector<pi_cmd> list(std::initializer_list<pi_cmd> l) { return std::vector<pi_cmd>(l); }

static std::vector<pi_cmd> beat(bool bassDrum, uint32_t volume) {
    std::vector<pi_cmd> c;
    c.push_back(cmd(PI_CMD_TEMPO, 0, 0, 132000));
    for (uint8_t s = 0; s < 16; s++) {
        if (bassDrum && s % 4 == 0) c.push_back(cmd(PI_CMD_STEP, 0, s, 1));
        if (s % 8 == 4) c.push_back(cmd(PI_CMD_STEP, 1, s, 1));
        c.push_back(cmd(PI_CMD_STEP, 2, s, 1));
        if (s % 4 == 2) c.push_back(cmd(PI_CMD_STEP, 3, s, 1));
        if (s % 3 == 0) c.push_back(cmd(PI_CMD_STEP, 14, s, 1));
        if (s % 5 == 1) c.push_back(cmd(PI_CMD_STEP, 6, s, 1));
    }
    c.push_back(cmd(PI_CMD_VOICE, 6, 0, 1));
    // The bpm key and grid key volume - 1 set it (ENGINE.md §13), 16 as well: pi_init gives 12
    // since D168 (16 until then, when 16 needed no key).
    c.push_back(cmd(PI_CMD_KEY_DOWN, PI_KEY_BPM));
    c.push_back(cmd(PI_CMD_KEY_DOWN, uint8_t(volume - 1)));
    c.push_back(cmd(PI_CMD_KEY_UP, uint8_t(volume - 1)));
    c.push_back(cmd(PI_CMD_KEY_UP, PI_KEY_BPM));
    c.push_back(cmd(PI_CMD_PLAY, 0, 0, 1));
    return c;
}

static std::vector<int16_t> sample() {  // a short ramp: any data, so long as both engines have it
    std::vector<int16_t> s(2000);
    for (size_t i = 0; i < s.size(); i++) s[i] = int16_t((int(i) * 37) % 20000 - 10000);
    return s;
}

static const float OWN_RETURN_BOUND = 1e-6f;  // in the mix's units, where 1.0 is 5 V
static const float PUNCH_BOUND = 1e-5f;  // the same through effect 2, which drives the bus by 6
static float worstOwnReturn = 0.f, worstPunch = 0.f;
static const uint32_t RATE = 48000, FRAMES = RATE * 2;  // two seconds: past a bar at 132 bpm

// Unpatched, and a sound's own channel returned through the volts: the core's mix.
static void sameMix(uint32_t volume) {
    std::vector<int16_t> smp = sample();
    Engine both(RATE), mixOnly(RATE), loop(RATE), sliders(RATE), one(RATE), all(RATE);
    for (Engine* e : {&both, &mixOnly, &loop, &sliders, &one, &all})
        pi_set_sample(e->e, 6, smp.data(), uint32_t(smp.size()));
    std::vector<pi_cmd> setup = beat(true, volume), setupOne = setup, setupAll = setup;
    setupOne.insert(setupOne.begin(), cmd(PI_CMD_ROUTE, PI_ROUTE_SOUNDS, 0, pi::returnMask(-1, 1)));
    setupAll.insert(setupAll.begin(),
                    cmd(PI_CMD_ROUTE, PI_ROUTE_SOUNDS, 0, pi::returnMask(-1, 16)));
    Module plain, jl, js, j1, jAll;
    uint32_t sounding = 0, firstBad[5] = {}, shapeAt = 0;
    bool shapeBad = false;
    bool bad[5] = {};
    for (uint32_t f = 0; f < FRAMES; f++) {
        float a[PI_AUDIO_BOTH], m, l[PI_AUDIO_LOOP], s[PI_AUDIO_LOOP_SLIDERS], x1[PI_AUDIO_LOOP],
            xa[PI_AUDIO_LOOP];
        pi_event ev[PI_EVENTS_MIN], ev2[PI_EVENTS_MIN];
        uint32_t n = f ? 0 : uint32_t(setup.size());
        uint32_t ne = both.run(setup.data(), n, a, PI_AUDIO_BOTH, ev);
        mixOnly.run(setup.data(), n, &m, PI_AUDIO_MIX, ev2);
        // With nothing routed nothing is read: what is in the frame beforehand does not matter.
        for (float& x : l) x = std::numeric_limits<float>::quiet_NaN();
        for (float& x : s) x = 3.f;
        s[PI_LOOP_FX] =
            0.f;  // but FX RETURN, read on every frame since ABI 11: unpatched it carries 0 V
        loop.run(setup.data(), n, l, PI_AUDIO_LOOP, ev2);
        sliders.run(setup.data(), n, s, PI_AUDIO_LOOP_SLIDERS, ev2);
        plain.out(a, ev, ne, 48);
        jl.out(l, ev, ne, 48);
        js.out(s, ev, ne, 48);
        // VOICES, as a cable carries it back, into RETURN: sound 1 alone, then all sixteen.
        std::memset(x1, 0, sizeof x1);
        std::memset(xa, 0, sizeof xa);
        pi::returnIn(x1, plain.voices, pi::returnMask(-1, 1));
        pi::returnIn(xa, plain.voices, pi::returnMask(-1, 16));
        one.run(setupOne.data(), f ? 0 : uint32_t(setupOne.size()), x1, PI_AUDIO_LOOP, ev2);
        all.run(setupAll.data(), f ? 0 : uint32_t(setupAll.size()), xa, PI_AUDIO_LOOP, ev2);
        j1.out(x1, ev, ne, 48);
        jAll.out(xa, ev, ne, 48);
        if (m != 0.f) sounding++;
        const float got[5] = {plain.mix, jl.mix, js.mix, j1.mix, jAll.mix};
        for (int i = 0; i < 5; i++) {
            float d = std::fabs(got[i] - m);
            if (i >= 3) worstOwnReturn = std::max(worstOwnReturn, d);
            if (!bad[i] && (i >= 3 ? !(d <= OWN_RETURN_BOUND) : bits(got[i]) != bits(m))) {
                bad[i] = true;
                firstBad[i] = f;
            }
        }
        if (!shapeBad && bits(plain.audio) != bits(10.f * std::tanh(5.f * plain.mix / 10.f))) {
            shapeBad = true;  // the 5 V and tanh, applied to the mix it was given
            shapeAt = f;
        }
    }
    char why[200];
    check(sounding > FRAMES / 4, "setup", "the beat barely sounds");
    const char* layouts[3] = {"PI_AUDIO_BOTH", "PI_AUDIO_LOOP", "PI_AUDIO_LOOP_SLIDERS"};
    for (int i = 0; i < 3; i++) {
        std::snprintf(why, sizeof why,
                      "volume %u: the mix from %s differs from the core's at frame %u", volume,
                      layouts[i], firstBad[i]);
        check(!bad[i], "unpatched", why);
    }
    std::snprintf(why, sizeof why,
                  "volume %u: AUDIO is not 10 tanh(5 mix / 10) at frame %u (this test and "
                  "jacks.hpp built with different maths?)",
                  volume, shapeAt);
    check(!shapeBad, "shaping", why);
    std::snprintf(why, sizeof why,
                  "volume %u: sound 1 returned from VOICES is off the core's mix at frame %u",
                  volume, firstBad[3]);
    check(!bad[3], "own-return", why);
    std::snprintf(why, sizeof why,
                  "volume %u: all sixteen returned from VOICES are off the core's mix at frame %u",
                  volume, firstBad[4]);
    check(!bad[4], "own-return", why);
}

// A return of silence on channel 1: the bass drum leaves AUDIO and nothing else changes.
static void silence() {
    std::vector<int16_t> smp = sample();
    Engine plainE(RATE), with(RATE), without(RATE);
    for (Engine* e : {&plainE, &with, &without})
        pi_set_sample(e->e, 6, smp.data(), uint32_t(smp.size()));
    std::vector<pi_cmd> a = beat(true, 13), b = beat(false, 13), ar = a;
    ar.insert(ar.begin(), cmd(PI_CMD_ROUTE, PI_ROUTE_SOUNDS, 0, pi::returnMask(-1, 1)));
    Module plain, silenced, other;
    uint32_t drum = 0, trigs = 0;
    bool audioBad = false, voicesBad = false, triggersBad = false, removedNothing = true;
    for (uint32_t f = 0; f < FRAMES; f++) {
        float x[PI_AUDIO_BOTH], xs[PI_AUDIO_LOOP], y[PI_AUDIO_BOTH];
        pi_event ev[PI_EVENTS_MIN], evs[PI_EVENTS_MIN], ev2[PI_EVENTS_MIN];
        uint32_t ne = plainE.run(a.data(), f ? 0 : uint32_t(a.size()), x, PI_AUDIO_BOTH, ev);
        std::memset(xs, 0, sizeof xs);
        const float zeroVolts[PI_TRACKS] = {};  // channel 1 carries 0 V; the cable carries only it
        pi::returnIn(xs, zeroVolts, pi::returnMask(-1, 1));
        uint32_t nes = with.run(ar.data(), f ? 0 : uint32_t(ar.size()), xs, PI_AUDIO_LOOP, evs);
        uint32_t ne2 = without.run(b.data(), f ? 0 : uint32_t(b.size()), y, PI_AUDIO_BOTH, ev2);
        plain.out(x, ev, ne, 48);
        silenced.out(xs, evs, nes, 48);
        other.out(y, ev2, ne2, 48);
        if (x[0] != 0.f) drum++;
        if (plain.trig[0] != 0.f) trigs++;
        if (bits(silenced.mix) != bits(other.mix) || bits(silenced.audio) != bits(other.audio))
            audioBad = true;
        if (bits(silenced.mix) != bits(plain.mix)) removedNothing = false;
        if (std::memcmp(silenced.voices, plain.voices, sizeof plain.voices)) voicesBad = true;
        if (std::memcmp(silenced.trig, plain.trig, sizeof plain.trig)) triggersBad = true;
    }
    check(drum > 0 && trigs > 0, "setup", "the bass drum never sounded or never triggered");
    check(!removedNothing, "silence",
          "AUDIO did not change when the bass drum was returned silent");
    check(!audioBad, "silence", "AUDIO is not the mix of the same beat without the bass drum");
    check(!voicesBad, "silence", "VOICES changed when RETURN was patched");
    check(!triggersBad, "silence", "TRIGGERS changed when RETURN was patched");
}

// Kenny's patch (docs/history/PLAN-HISTORY.md, Session 18): TRIGGERS out to drums, the drums back into RETURN,
// and a punch must be heard on them. Here the drums are the module's own VOICES.
static void punch() {
    std::vector<int16_t> smp = sample();
    Engine want(RATE), dry(RATE), voices(RATE), looped(RATE);
    for (Engine* e : {&want, &dry, &voices, &looped})
        pi_set_sample(e->e, 6, smp.data(), uint32_t(smp.size()));
    std::vector<pi_cmd> setup = beat(true, 16), setupLoop = setup;
    setupLoop.insert(setupLoop.begin(),
                     cmd(PI_CMD_ROUTE, PI_ROUTE_SOUNDS, 0, pi::returnMask(-1, 16)));
    const uint32_t from = RATE / 2, to = RATE * 3 / 2;  // fx and key 2 down for a second
    Module jv, jl;
    bool bad = false;
    uint32_t firstBad = 0, heardFrames = 0;
    float most = 0.f;
    for (uint32_t f = 0; f < FRAMES; f++) {
        std::vector<pi_cmd> c, cl, cd;
        if (!f) c = setup, cl = setupLoop, cd = setup;
        std::vector<pi_cmd> keys;
        if (f == from) keys = list({cmd(PI_CMD_KEY_DOWN, PI_KEY_FX), cmd(PI_CMD_KEY_DOWN, 1)});
        if (f == to) keys = list({cmd(PI_CMD_KEY_UP, 1), cmd(PI_CMD_KEY_UP, PI_KEY_FX)});
        c.insert(c.end(), keys.begin(), keys.end());
        cl.insert(cl.end(), keys.begin(), keys.end());
        float m, d, v[PI_AUDIO_BOTH], io[PI_AUDIO_LOOP] = {};
        pi_event ev[PI_EVENTS_MIN], ev2[PI_EVENTS_MIN];
        want.run(c.data(), uint32_t(c.size()), &m, PI_AUDIO_MIX, ev2);
        dry.run(cd.data(), uint32_t(cd.size()), &d, PI_AUDIO_MIX, ev2);
        uint32_t ne = voices.run(c.data(), uint32_t(c.size()), v, PI_AUDIO_BOTH, ev);
        jv.out(v, ev, ne, 48);
        pi::returnIn(io, jv.voices, pi::returnMask(-1, 16));
        uint32_t nl = looped.run(cl.data(), uint32_t(cl.size()), io, PI_AUDIO_LOOP, ev2);
        jl.out(io, ev2, nl, 48);
        float off = std::fabs(jl.mix - m);
        worstPunch = std::max(worstPunch, off);
        if (!bad && !(off <= PUNCH_BOUND)) {
            bad = true;
            firstBad = f;
        }
        if (looped.view(PI_VIEW_HEARD) == 2) {
            heardFrames++;
            most = std::max(most, std::fabs(jl.mix - d));
        }
    }
    char why[200];
    check(heardFrames > RATE / 2, "setup", "effect 2 was not heard for the second it was held");
    std::snprintf(
        why, sizeof why,
        "AUDIO with every sound returned is off the core's own punched render at frame %u",
        firstBad);
    check(!bad, "punch", why);
    std::snprintf(why, sizeof why,
                  "the punch changed AUDIO by %.4f at most: it is not heard on the returned sounds",
                  double(most));
    check(most > 0.05f, "punch", why);
}

// FX SEND's sixteen channels (D88 items 4 and 5), against the rule written plainly here: a
// gain a channel, up 500 / rate a frame while its effect is heard, down after, held to 0 and 1.
static void fxSend() {
    for (uint32_t rate : {44100u, 48000u, 96000u}) {
        const float step = pi::rampStep(rate);
        const uint32_t full = rate / 500;
        pi::Jacks j;
        float volts[PI_TRACKS], loop[PI_AUDIO_LOOP] = {}, g[PI_TRACKS] = {};
        for (float& v : volts) v = 7.f;  // a channel never heard must never be written
        uint32_t upAt = 0;
        bool bad = false, jumped = false, touched = false;
        char why[200] = "";
        // Nothing heard for ten frames; effect 2 for 3 * full; effect 5 straight after for 3 * full;
        // then nothing, until both are back at 0.
        const uint32_t a = 10, b = a + 3 * full, c = b + 3 * full, end = c + 2 * full + 4;
        for (uint32_t f = 0; f < end; f++) {
            uint32_t heard = f >= a && f < b ? 2 : f >= b && f < c ? 5 : 0;
            loop[PI_LOOP_FX] = float(int(f % 97) - 48) / 97.f;
            float before[PI_TRACKS];
            std::memcpy(before, g, sizeof g);
            for (uint32_t t = 0; t < PI_TRACKS; t++) {
                if (t + 1 == heard)
                    g[t] = g[t] + step > 1.f ? 1.f : g[t] + step;
                else
                    g[t] = g[t] - step <= 0.f ? 0.f : g[t] - step;
                if (std::fabs(g[t] - before[t]) > step * 1.0001f) jumped = true;
            }
            j.fxSend(loop, heard, step, volts);
            if (heard == 2 && g[1] == 1.f && !upAt) upAt = f - a + 1;
            for (uint32_t t = 0; t < PI_TRACKS; t++) {
                // A channel is visited from the frame its effect is first heard; before, it is untouched.
                bool visited = (t == 1 && f >= a) || (t == 4 && f >= b);
                float want = visited ? (g[t] == 0.f ? 0.f : 5.f * loop[PI_LOOP_FX] * g[t]) : 7.f;
                if (bits(volts[t]) != bits(want) || j.fxGain[t] != g[t]) {
                    if (!bad)
                        std::snprintf(why, sizeof why,
                                      "rate %u, frame %u, channel %u: %g V, the rule gives %g V",
                                      rate, f, t + 1, double(volts[t]), double(want));
                    bad = true;
                }
            }
            if (f >= b && f < b + full && g[1] > 0.f && g[4] > 0.f)
                touched = true;  // both on: they cross
        }
        check(!bad, "fx-send", why);
        check(!jumped, "fx-send",
              "a gain moved by more than 500 / rate in a frame: two gains do not cross without a "
              "step");
        check(touched, "fx-send", "from effect 2 straight to 5 the two gains did not cross");
        std::snprintf(why, sizeof why, "rate %u: full after %u frames, not 2 ms (%u)", rate, upAt,
                      full);
        check(upAt == full || upAt == full + 1, "fx-send", why);
        check(j.fxLive == 0 && volts[1] == 0.f && volts[4] == 0.f, "fx-send",
              "after the effects the channels are not back at exactly 0 V and unvisited");
        j.fxSend(loop, 9, step, volts);
        j.clearSend();
        bool zero = j.fxLive == 0;
        for (float x : j.fxGain) zero = zero && x == 0.f;
        check(zero, "fx-send", "a new engine's send gains are not all 0");
    }
    // The send's ramp and the core's leave 0 on the same frame (ENGINE.md, §19 designed
    // 2026-11-24, "The ramps start together"): sound 1 returned at a steady 0.25, effect 2
    // punched on frame 300 of one engine and not of its twin. The first frame the mixes differ
    // is the first frame FX SEND's channel 2 is not 0 V.
    Engine punched(RATE), twin(RATE);
    pi::Jacks j;
    float volts[PI_TRACKS] = {};
    int32_t mixFrom = -1, sendFrom = -1;
    for (uint32_t f = 0; f < 600; f++) {
        const pi_cmd start[2] = {cmd(PI_CMD_ROUTE, PI_ROUTE_SOUNDS, 0, 1),
                                 cmd(PI_CMD_PLAY, 0, 0, 1)};
        const pi_cmd punch[2] = {cmd(PI_CMD_KEY_DOWN, PI_KEY_FX), cmd(PI_CMD_KEY_DOWN, 1)};
        const pi_cmd *c = !f ? start : f == 300 ? punch : nullptr, *ct = !f ? start : nullptr;
        float io[PI_AUDIO_LOOP] = {}, it[PI_AUDIO_LOOP] = {};
        io[0] = it[0] = 0.25f;
        pi_event ev[PI_EVENTS_MIN];
        punched.run(c, c ? 2 : 0, io, PI_AUDIO_LOOP, ev);
        twin.run(ct, ct ? 2 : 0, it, PI_AUDIO_LOOP, ev);
        j.fxSend(io, punched.view(PI_VIEW_HEARD), pi::rampStep(RATE), volts);
        if (mixFrom < 0 && bits(io[PI_LOOP_MIX]) != bits(it[PI_LOOP_MIX])) mixFrom = int32_t(f);
        if (sendFrom < 0 && volts[1] != 0.f) sendFrom = int32_t(f);
    }
    char why[160];
    std::snprintf(why, sizeof why, "the core's ramp left 0 on frame %d and FX SEND's on frame %d",
                  mixFrom, sendFrom);
    check(mixFrom == 300 && sendFrom == 300, "fx-send", why);
}

// The three settings through the volts: sound 1 returned at 1.25 V (0.25, in the bus), FX
// RETURN carrying 1 V and 1.5 V on two channels (0.5 summed), the effect held for 400 frames.
static void fxLoop() {
    // Effect 2 on a bus of 0.25: three times it (ABI 12; until then SoftLimit(6 x 0.25) x 0.7).
    const float clip = 3.f * 0.25f;
    struct Case {
        const char* what;
        int effect;
        pi::FxSetting setting;
        bool patched;
        float mix;
    } cases[] = {
        {"effect 4 Ours (no sound of ours): the dry and the return", 4, pi::FX_OURS, true,
         (0.25f + 0.5f) * 1.f},
        {"effect 2 Ours: our distortion, and the return", 2, pi::FX_OURS, true,
         ((0.f + 0.25f + 1.f * (clip - 0.25f)) + 0.5f) * 1.f},
        {"effect 2 Rack's beside the dry: the dry and the return", 2, pi::FX_BESIDE, true,
         (0.25f + 0.5f) * 1.f},
        {"effect 2 Rack's in place of the dry: the return alone", 2, pi::FX_IN_PLACE, true,
         ((0.f + 0.25f + 1.f * (0.f - 0.25f)) + 0.5f) * 1.f},
        {"effect 2 in place of the dry, neither jack patched: Ours, nothing back", 2,
         pi::FX_IN_PLACE, false, (0.f + 0.25f + 1.f * (clip - 0.25f)) * 1.f},
    };
    for (const Case& k : cases) {
        pi::FxSettings fx;
        fx.set(k.effect, k.setting);
        Engine e(RATE);
        Module j;
        float volts[PI_TRACKS] = {};
        for (uint32_t f = 0; f < 400; f++) {
            std::vector<pi_cmd> c;
            if (!f)
                c = list({cmd(PI_CMD_ROUTE, PI_ROUTE_SOUNDS, 0, 1),
                          cmd(PI_CMD_ROUTE, PI_ROUTE_FX, 0, fx.route(k.patched)),
                          cmd(PI_CMD_ROUTE, PI_ROUTE_FX_INSERT, 0, fx.insert(k.patched)),
                          // Volume 16, × 1, as the cases were worked: pi_init gives 12 since D168.
                          cmd(PI_CMD_KEY_DOWN, PI_KEY_BPM), cmd(PI_CMD_KEY_DOWN, 15),
                          cmd(PI_CMD_KEY_UP, 15), cmd(PI_CMD_KEY_UP, PI_KEY_BPM),
                          cmd(PI_CMD_PLAY, 0, 0, 1), cmd(PI_CMD_KEY_DOWN, PI_KEY_FX),
                          cmd(PI_CMD_KEY_DOWN, uint8_t(k.effect - 1))});
            float io[PI_AUDIO_LOOP] = {};
            const float ret[PI_TRACKS] = {1.25f};
            pi::returnIn(io, ret, 1);
            const float back[2] = {1.f, 1.5f};
            pi::fxReturnIn(io, back, k.patched ? 2 : 0);
            pi_event ev[PI_EVENTS_MIN];
            uint32_t ne = e.run(c.data(), uint32_t(c.size()), io, PI_AUDIO_LOOP, ev);
            j.out(io, ev, ne, 48);
            j.fxSend(io, e.view(PI_VIEW_HEARD), pi::rampStep(RATE), volts);
        }
        char why[220];
        std::snprintf(why, sizeof why, "%s: AUDIO's mix is %.7g, not %.7g", k.what, double(j.mix),
                      double(k.mix));
        check(bits(j.mix) == bits(k.mix), "fx-loop", why);
        std::snprintf(why, sizeof why, "%s: FX SEND channel %d is %g V, not the bus (1.25 V)",
                      k.what, k.effect, double(volts[k.effect - 1]));
        check(volts[k.effect - 1] == 1.25f, "fx-loop", why);
    }
    check(pi::gate(0, 0) == 0.f && pi::gate(4, 3) == 10.f && pi::gate(4, 4) == 0.f &&
              pi::gate(16, 15) == 10.f,
          "fx-loop", "FX GATES is not 10 V on the heard effect's channel alone");
}

// D227 item 10: A IN held to a scale, by fixtures/snap.txt's positions, on the two tones alone.
static void scaleIn() {
    const struct {
        uint32_t t, sampled, kind, root;
        float in;
        uint32_t want;
    } ROWS[] = {
        {14, 0, PI_SCALE_MINOR, 4, 35000 / 65535.f, 32768},
        {14, 0, PI_SCALE_MINOR, 4, 35499 / 65535.f, 38229},
        {15, 0, PI_SCALE_MINOR, 4, 35499 / 65535.f, 38229},
        {14, 0, PI_SCALE_MINOR, 0, 1.2f, 62805},  // past 10 V, and no A in C minor
        {14, 0, PI_SCALE_MINOR, 0, -0.5f, 2731},
        {14, 0, PI_SCALE_MINOR, 0, NAN, 2731},
        {15, 0, PI_SCALE_MAJOR, 0, 10923 / 65535.f, 8192},  // C# on the code voice, between C and D
        {15, 0x8000, PI_SCALE_MAJOR, 0, 10923 / 65535.f, 10923},  // E on the sample
        {14, 0x8000, PI_SCALE_MAJOR, 0, 10923 / 65535.f, 8192},   // 16's switch is not 15's
        {0, 0, PI_SCALE_MINOR, 4, 35000 / 65535.f, 35000},
        {13, 0, PI_SCALE_MINOR, 4, 35000 / 65535.f, 35000},
        {14, 0, PI_SCALE_OFF, 4, 35000 / 65535.f, 35000},
    };
    pi::ScaleIn kept;  // one for them all, so that what it remembers must not outlive a change
    for (int again = 0; again < 2; again++)
        for (const auto& r : ROWS) {
            float io[PI_AUDIO_LOOP_SLIDERS] = {};
            io[PI_LOOP_A + r.t] = r.in;
            uint32_t scale = pi::scaleOf(r.kind, r.root);
            kept.hold(io, 1u << r.t, r.sampled, scale);
            uint32_t got = uint32_t(io[PI_LOOP_A + r.t] * 65535.f + 0.5f);
            char why[120];
            std::snprintf(why, sizeof why, "sound %u, %g of the travel: %u, not %u", r.t + 1,
                          double(r.in), got, r.want);
            check(got == r.want, "scale-in", why);
            for (uint32_t c = 0; c < PI_AUDIO_LOOP_SLIDERS; c++)
                check(c == PI_LOOP_A + r.t || io[c] == 0.f, "scale-in", "another channel moved");
            io[PI_LOOP_A + r.t] = 0.123f;
            kept.hold(io, 0, r.sampled, scale);
            check(io[PI_LOOP_A + r.t] == 0.123f, "scale-in", "a channel not taken was moved");
        }
    // Every value up and down the travel is the core's own answer, whatever was remembered.
    uint32_t bad = 0;
    for (uint32_t kind = 1; kind < PI_SCALES; kind++)
        for (uint32_t root = 0; root < 12; root++)
            for (uint32_t i = 0; i <= 2 * 65535; i += (kind == 4 ? 1 : 7)) {
                uint32_t v = i <= 65535 ? i : 2 * 65535 - i;
                float io[PI_AUDIO_LOOP_SLIDERS] = {};
                io[PI_LOOP_A + 14] = float(v) / 65535.f;
                kept.hold(io, 1u << 14, 0, pi::scaleOf(kind, root));
                bad += uint32_t(io[PI_LOOP_A + 14] * 65535.f + 0.5f) !=
                       pi_snap(14, 0, v, root, kind, PI_SNAP_NEAREST);
            }
    check(!bad, "scale-in",
          "a voltage swept over the travel did not go to the core's nearest note");
}

// A OUT's volts back into A IN: the hit takes the value the output said, for values across
// the slider's travel. (The core rounds to the nearest for this: D80.)
static void sliders() {
    uint32_t bad = 0, firstBad = 0;
    for (uint32_t v = 0; v <= 65535; v += (v < 65000 ? 97 : 1)) {
        Engine out(RATE), in(RATE);
        float o[PI_AUDIO_LOOP_SLIDERS] = {}, io[PI_AUDIO_LOOP_SLIDERS] = {}, volts[PI_TRACKS];
        pi_event ev[PI_EVENTS_MIN];
        const pi_cmd say[2] = {cmd(PI_CMD_SOUND, 9, 0, v), cmd(PI_CMD_FIRE, 9)};
        out.run(say, 2, o, PI_AUDIO_LOOP_SLIDERS, ev);
        pi::Jacks j;
        j.sliderOut(o, PI_LOOP_A, volts);
        pi::sliderIn(io, PI_LOOP_A, volts, pi::returnMask(-1, 16));
        const pi_cmd take[4] = {cmd(PI_CMD_ROUTE, PI_ROUTE_A, 0, 0xffff),
                                cmd(PI_CMD_KEY_DOWN, PI_KEY_SOUND), cmd(PI_CMD_KEY_DOWN, 9),
                                cmd(PI_CMD_KEY_UP, 9)};
        in.run(take, 4, io, PI_AUDIO_LOOP_SLIDERS,
               ev);  // choosing sound 10 plays it: a hit, with A from the input
        if (in.view(PI_VIEW_HIT_A) != v && !bad++) firstBad = v;
        if (v == 65535) break;
    }
    char why[160];
    std::snprintf(why, sizeof why,
                  "A OUT's volts into A IN gave another value for %u values, first at %u", bad,
                  firstBad);
    check(!bad, "sliders", why);
    float volts[PI_TRACKS], loop[PI_AUDIO_LOOP_SLIDERS] = {};
    loop[PI_LOOP_B + 15] = 1.f;
    pi::Jacks j;
    j.sliderOut(loop, PI_LOOP_B, volts);
    check(volts[15] == 10.f && volts[0] == 0.f, "sliders", "a slider's travel is not 0 to 10 V");
}

static void masks() {
    check(pi::returnMask(-1, 0) == 0, "mask", "an unpatched RETURN takes a channel");
    check(pi::returnMask(-1, 1) == 0x1, "mask", "a mono cable does not take sound 1 alone");
    check(pi::returnMask(-1, 5) == 0x1f, "mask",
          "a five-channel cable does not take sounds 1 to 5");
    check(pi::returnMask(-1, 16) == 0xffff, "mask",
          "a sixteen-channel cable does not take all sixteen");
    check(pi::returnMask(0x10, 5) == 0x10, "mask", "the menu's tick on sound 5 alone is not kept");
    check(pi::returnMask(0x10, 0) == 0, "mask", "ticks with no cable take a channel");
    // ABI 11 (D88): the sixteen settings, as two masks. All Ours at first.
    pi::FxSettings fx;
    check(fx.route(true) == 0 && fx.insert(true) == 0, "mask",
          "a new module's effects are not all Ours");
    for (int n = 1; n <= 16; n++)
        for (pi::FxSetting st : {pi::FX_BESIDE, pi::FX_IN_PLACE, pi::FX_OURS}) {
            pi::FxSettings one;
            one.set(n, st);
            uint32_t bit = 1u << (n - 1);
            bool ok = one.of(n) == st && one.route(true) == (st == pi::FX_OURS ? 0 : bit) &&
                      one.insert(true) == (st == pi::FX_IN_PLACE ? bit : 0);
            for (int k = 1; k <= 16; k++) ok = ok && (k == n || one.of(k) == pi::FX_OURS);
            check(ok, "mask", "a setting does not give its masks, or reads back as another");
        }
    fx.set(2, pi::FX_BESIDE);
    fx.set(4, pi::FX_IN_PLACE);
    fx.set(11, pi::FX_IN_PLACE);
    fx.set(4, pi::FX_BESIDE);  // changed again: in place of the dry no more
    check(fx.route(true) == (1u << 1 | 1u << 3 | 1u << 10) && fx.insert(true) == 1u << 10, "mask",
          "three settings do not give ROUTE 1 and ROUTE 4");
    check(fx.route(false) == 0 && fx.insert(false) == 0, "mask",
          "with neither FX jack patched an effect is not Ours");
    pi::FxSettings
        stray;  // a patch's two keys are read in as they are: in place without Rack's is nothing
    stray.inPlace = 0xffffu;
    check(stray.insert(true) == 0 && stray.of(3) == pi::FX_OURS, "mask",
          "an effect in place of the dry but not Rack's makes an insert");
    bool offers = true;
    for (int n = 1; n <= 16; n++) offers = offers && pi::offersBeside(n) == (n < 9 || n > 12);
    check(offers, "mask",
          "the repeats (9 to 12) offer beside the dry, or another effect does not (D88 item 3)");
    pi::FxSettings old = pi::FxSettings::fromOld(-1), ticked = pi::FxSettings::fromOld(0x1f008);
    check(old.route(true) == 0 && old.insert(true) == 0, "mask",
          "an old patch's default ticks (-1) are not all Ours");
    check(ticked.route(true) == 0xf008 && ticked.insert(true) == 0xf008, "mask",
          "an old patch's ticks are not in place of the dry for those effects");
    float io[PI_AUDIO_LOOP] = {};
    const float three[3] = {1.f, 2.f, -0.5f},
                sixteen[16] = {0.3125f, 0.3125f, 0.3125f, 0.3125f, 0.3125f, 0.3125f,
                               0.3125f, 0.3125f, 0.3125f, 0.3125f, 0.3125f, 0.3125f,
                               0.3125f, 0.3125f, 0.3125f, 0.3125f};
    pi::fxReturnIn(io, three, 3);
    bool sum = io[PI_LOOP_FX] == 2.5f / 5.f;
    pi::fxReturnIn(io, sixteen, 16);
    sum = sum && io[PI_LOOP_FX] == 1.f;
    io[PI_LOOP_FX] = 7.f;
    pi::fxReturnIn(io, three, 0);
    sum = sum && bits(io[PI_LOOP_FX]) == bits(0.f);
    check(sum, "mask",
          "FX RETURN is not the sum of its cable's channels at 5 V to 1.0, or unpatched is not 0");
    check(pi::layout(false, false) == PI_AUDIO_BOTH && pi::layout(false, true) == PI_AUDIO_LOOP &&
              pi::layout(true, false) == PI_AUDIO_LOOP_SLIDERS &&
              pi::layout(true, true) == PI_AUDIO_LOOP_SLIDERS,
          "mask", "the layout is not the smallest that carries what is patched");
}

// Which frames read the keys and sliders (D99, Session 33), against the rule written plainly
// here: frame 0 and every 16th after it, every frame in a fixture self-test.
static void scan() {
    check(pi::scans(0, false), "scan", "the first frame does not read the keys and sliders");
    uint32_t count = 0, gap = 0, longest = 0;
    bool plain = true;
    for (uint32_t f = 0; f < 4800; f++) {
        bool s = pi::scans(f, false);
        plain = plain && s == (f % 16 == 0);
        count += s;
        gap = s ? 0 : gap + 1;
        longest = std::max(longest, gap);
    }
    check(plain && count == 300, "scan",
          "not every 16th frame, and only those, reads the keys and sliders");
    check(longest == 15, "scan", "more than 15 frames pass between two reads, or fewer");
    bool every = true;
    for (uint32_t f = 0; f < 4800; f++) every = every && pi::scans(f, true);
    every = every && pi::scans(0xffffffffu, true);
    check(every, "scan", "a fixture self-test does not read the keys and sliders on every frame");
    // The count wraps after 2^32 frames (a day at 48 kHz): the gap stays 16 across it.
    check(pi::scans(0xfffffff0u, false) && !pi::scans(0xffffffffu, false) &&
              pi::scans(uint32_t(0xffffffffu + 1u), false),
          "scan", "the frame count wrapping moves the reads off every 16th frame");
    // A press held for 16 frames is seen wherever it starts; one of 15 can fall between reads.
    bool held16 = true, missed15 = false;
    for (uint32_t start = 0; start < 32; start++) {
        bool seen16 = false, seen15 = false;
        for (uint32_t f = start; f < start + 16; f++) seen16 = seen16 || pi::scans(f, false);
        for (uint32_t f = start; f < start + 15; f++) seen15 = seen15 || pi::scans(f, false);
        held16 = held16 && seen16;
        missed15 = missed15 || !seen15;
    }
    check(held16, "scan", "a press held for 16 frames can go unseen");
    check(missed15, "scan",
          "a press of 15 frames is always seen: the reads are closer than 16 frames apart");
}

// A view with only the fields the tempo reads: the flags, the stored tempo, ext.
static void tempoView(uint8_t* v, bool edges, uint32_t mbpm, uint16_t ext) {
    std::memset(v, 0, PI_VIEW_SIZE);
    v[PI_VIEW_FLAGS] = edges ? PI_VIEW_FLAG_EDGES : 0;
    for (int i = 0; i < 4; i++) v[PI_VIEW_TEMPO + i] = uint8_t(mbpm >> (8 * i));
    v[PI_VIEW_EXT] = uint8_t(ext);
    v[PI_VIEW_EXT + 1] = uint8_t(ext >> 8);
}

static void clock() {
    check(pi::source(false, false) == PI_SOURCE_TABLE && pi::source(false, true) == PI_SOURCE_TABLE,
          "clock", "CLOCK unpatched is not the table, with the menu's beat on or off");
    check(pi::source(true, false) == PI_SOURCE_EDGES, "clock",
          "CLOCK patched is not one edge a step");
    check(pi::source(true, true) == PI_SOURCE_BEATS, "clock",
          "CLOCK patched with \"one edge a beat\" is not SOURCE 2");
    struct Case {
        bool edges;
        uint32_t mbpm;
        uint16_t ext;
        const char *label, *number;
        uint32_t white;
    };
    const Case cases[] = {
        {false, 120000, 0, "bpm", "120", 120000},  // the table
        {false, 97500, 0, "bpm", "97", 97500},     // whole bpm, rounded down (§14)
        {true, 116000, 1230, "ext", "123",
         123000},  // Kenny's Clocked at 123 with 116 stored (D64 item 3)
        {true, 120000, 1239, "ext", "123", 123900},  // ext / 10 rounded down
        {true, 120000, 0, "ext", "--", 120000},      // before the second edge, or a stopped clock
        {true, 120000, 65535, "ext", "6553", 6553500},
        {false, 120000, 1230, "bpm", "120",
         123000},  // flag 2 clear: the label is bpm; the white follows ext
    };
    for (const Case& c : cases) {
        uint8_t v[PI_VIEW_SIZE];
        tempoView(v, c.edges, c.mbpm, c.ext);
        char num[16];
        const char* label = pi::tempoShown(v, num, sizeof num);
        std::string why = std::string("edges ") + (c.edges ? "1" : "0") + ", tempo " +
                          std::to_string(c.mbpm) + ", ext " + std::to_string(c.ext) + ": shows " +
                          num + " " + label + ", white at " + std::to_string(pi::whiteMbpm(v)) +
                          "; wants " + c.number + " " + c.label + ", " + std::to_string(c.white);
        check(std::string(label) == c.label && std::string(num) == c.number, "clock", why);
        check(pi::whiteMbpm(v) == c.white, "clock", why);
    }
}

static void notFinite() {
    // A NaN on channel 1 and an infinity on channel 2: those two sounds are silent, the rest
    // play on. Held to the same frame with silence returned on both, bit for bit.
    Engine e(RATE), ze(RATE);
    std::vector<pi_cmd> setup = beat(true, 16);
    setup.insert(setup.begin(), cmd(PI_CMD_ROUTE, PI_ROUTE_SOUNDS, 0, 0x3u));
    Module j, z;
    float ret[PI_TRACKS] = {}, zero[PI_TRACKS] = {};
    ret[0] = std::numeric_limits<float>::quiet_NaN();
    ret[1] = std::numeric_limits<float>::infinity();
    bool bad = false;
    uint32_t sounding = 0;
    for (uint32_t f = 0; f < RATE / 4; f++) {
        float a[PI_AUDIO_LOOP] = {}, b[PI_AUDIO_LOOP] = {};
        pi_event ev[PI_EVENTS_MIN], ev2[PI_EVENTS_MIN];
        pi::returnIn(a, ret, 0x3u);
        pi::returnIn(b, zero, 0x3u);
        pi::fxReturnIn(a, ret, 1);
        uint32_t ne = e.run(setup.data(), f ? 0 : uint32_t(setup.size()), a, PI_AUDIO_LOOP, ev);
        uint32_t nz = ze.run(setup.data(), f ? 0 : uint32_t(setup.size()), b, PI_AUDIO_LOOP, ev2);
        j.out(a, ev, ne, 48);
        z.out(b, ev2, nz, 48);
        if (!std::isfinite(j.audio) || bits(j.mix) != bits(z.mix) || bits(j.audio) != bits(z.audio))
            bad = true;
        for (uint32_t t = 0; t < PI_TRACKS; t++)
            if (!std::isfinite(j.voices[t]) || !std::isfinite(j.trig[t])) bad = true;
        float send[PI_TRACKS] = {};
        j.fxSend(a, 1, pi::rampStep(RATE), send);
        if (!std::isfinite(send[0])) bad = true;
        if (j.audio != 0.f) sounding++;
    }
    check(sounding > 0, "setup", "nothing but the two returned sounds was playing");
    check(!bad, "not-finite", "a NaN or infinity returned was not silence for its own sound alone");
    check(j.notFinite == 0, "not-finite",
          "something not finite reached an output and had to be cleaned there");
    float nan[PI_AUDIO_LOOP] = {}, send[PI_TRACKS] = {};
    nan[PI_LOOP_FX] = std::numeric_limits<float>::infinity();
    j.fxSend(nan, 1, pi::rampStep(RATE), send);
    check(send[0] == 0.f && j.notFinite == 1, "not-finite",
          "a send that is not finite is not 0 V, counted");
}

// TRIGGERS (RACK-RULES.md): 10 V for 1 ms from each firing, then 0 V, worked by hand for each case
// below, at three rates, through Module (jacks.hpp as Rhythm.cpp drives it). Each case says, frame
// by frame, which channels are high: [from, to) for at most two tracks, every other channel 0 V.
// The volts are read only on frames TRIGGERS is patched, which is all a cable can see. (Session 39,
// written to the volts before the change that works the channels out only when read.)
static pi_event anEvent(uint8_t type, uint8_t track) {
    pi_event e = {};
    e.type = type;
    e.track = track;
    return e;
}
static void triggers() {
    for (uint32_t rate : {44100u, 48000u, 96000u}) {
        const uint32_t ms = rate / 1000, h = 10, end = h + 4 * ms,
                       never = 0xffffffffu;  // 1 ms: 44, 48, 96 frames
        struct Hit {
            uint32_t at;
            uint8_t type, track;
        };
        struct High {
            uint8_t track;
            uint32_t from, to;
        };
        struct Case {
            const char* what;
            std::vector<Hit> hits;
            uint32_t on, off, back;  // patched on [on, off) and again from `back`
            std::vector<High> high;
            uint32_t pulses;  // what the self-test counts: pulses that left while patched
        };
        const Case cases[] = {
            {"one hit: 10 V for 1 ms, then 0 V",
             {{h, PI_EV_TRIG, 5}},
             0,
             never,
             never,
             {{5, h, h + ms}},
             1},
            {"a hit again inside the pulse starts the millisecond again",
             {{h, PI_EV_TRIG, 5}, {h + ms / 2, PI_EV_TRIG, 5}},
             0,
             never,
             never,
             {{5, h, h + ms / 2 + ms}},
             1},
            {"a hit on the frame a pulse ends: high on, a second pulse",
             {{h, PI_EV_TRIG, 5}, {h + ms, PI_EV_TRIG, 5}},
             0,
             never,
             never,
             {{5, h, h + 2 * ms}},
             2},
            {"TRIGGERS patched in the middle of a pulse carries the rest of it",
             {{h, PI_EV_TRIG, 5}},
             h + ms / 3,
             never,
             never,
             {{5, h, h + ms}},
             0},
            {"unpatched in a pulse, patched again after it: every channel 0 V",
             {{h, PI_EV_TRIG, 5}},
             0,
             h + ms / 3,
             h + 2 * ms,
             {{5, h, h + ms}},
             1},
            {"two tracks overlapping; a step event and a track past 15 move nothing",
             {{h, PI_EV_TRIG, 0},
              {h + 2, PI_EV_STEP, 3},
              {h + 3, PI_EV_TRIG, 16},
              {h + ms / 2, PI_EV_TRIG, 15}},
             0,
             never,
             never,
             {{0, h, h + ms}, {15, h + ms / 2, h + ms / 2 + ms}},
             2},
        };
        for (const Case& k : cases) {
            Module m;
            const float silent[PI_AUDIO_BOTH] = {};
            bool bad = false;
            char why[240] = "";
            for (uint32_t f = 0; f < end; f++) {
                pi_event e[4];
                uint32_t n = 0;
                for (const Hit& x : k.hits)
                    if (x.at == f) e[n++] = anEvent(x.type, x.track);
                bool patched = (f >= k.on && f < k.off) || f >= k.back;
                m.out(silent, e, n, ms, patched);
                if (!patched) continue;
                for (uint32_t t = 0; t < PI_TRACKS; t++) {
                    float want = 0.f;
                    for (const High& x : k.high)
                        if (x.track == t && f >= x.from && f < x.to) want = 10.f;
                    if (bits(m.trig[t]) != bits(want) && !bad) {
                        bad = true;
                        std::snprintf(why, sizeof why,
                                      "rate %u, %s: frame %u, channel %u is %g V, not %g V", rate,
                                      k.what, f, t + 1, double(m.trig[t]), double(want));
                    }
                }
            }
            check(!bad, "triggers", why);
            std::snprintf(why, sizeof why, "rate %u, %s: %u pulses counted, not %u", rate, k.what,
                          m.pulses, k.pulses);
            check(m.pulses == k.pulses, "triggers", why);
        }
    }
    // A cost guard, written after the change (the old code wrote all sixteen every frame, so it
    // fails there): a channel no firing reached is never visited, and a pulse leaves no channel
    // live once it has ended. 7 V marks what must not be written.
    Module g;
    for (float& v : g.trig) v = 7.f;
    g.trig[5] = 0.f;
    const float silent[PI_AUDIO_BOTH] = {};
    const pi_event hit = anEvent(PI_EV_TRIG, 5);
    for (uint32_t f = 0; f < 200; f++) g.out(silent, &hit, f == 10 ? 1 : 0, 48, f % 2 == 0);
    bool untouched = g.trig[5] == 0.f && g.trigLive == 0;
    for (uint32_t t = 0; t < PI_TRACKS; t++) untouched = untouched && (t == 5 || g.trig[t] == 7.f);
    check(untouched, "triggers",
          "a channel no firing reached was written, or an ended pulse left its channel live");
}

// VOICES: each track times 5, a non-finite sample 0 V and counted; unpatched, the output keeps
// what it last carried; and over a real beat, every channel on every frame. (Session 39.)
static void voices() {
    const float nan = std::numeric_limits<float>::quiet_NaN(),
                inf = std::numeric_limits<float>::infinity();
    const float in[PI_TRACKS] = {0.f, -0.f, 0.25f, -1.f,   2.f,    1e-30f,  -3.5f, 1.f / 3.f,
                                 nan, inf,  -inf,  0.125f, -0.75f, 1.9999f, 0.6f,  -2.f};
    float f[PI_AUDIO_BOTH] = {}, g[PI_AUDIO_BOTH] = {};
    std::memcpy(f, in, sizeof in);
    for (uint32_t t = 0; t < PI_TRACKS; t++) g[t] = 1.f;
    Module m;
    m.out(f, nullptr, 0, 48, false, true);
    bool ok = m.notFinite == 3;
    for (uint32_t t = 0; t < PI_TRACKS; t++)
        ok = ok && bits(m.voices[t]) == bits(std::isfinite(in[t]) ? 5.f * in[t] : 0.f);
    check(ok, "voices",
          "VOICES is not 5 V times each track, with a non-finite sample 0 V and counted");
    m.out(g, nullptr, 0, 48, false, false);
    ok = true;
    for (uint32_t t = 0; t < PI_TRACKS; t++)
        ok = ok && bits(m.voices[t]) == bits(std::isfinite(in[t]) ? 5.f * in[t] : 0.f);
    check(ok, "voices", "VOICES unpatched did not keep what it last carried");
    m.out(g, nullptr, 0, 48, false, true);
    ok = true;
    for (uint32_t t = 0; t < PI_TRACKS; t++) ok = ok && m.voices[t] == 5.f;
    check(ok, "voices", "VOICES patched again does not carry the frame");
    std::vector<int16_t> smp = sample();
    Engine e(RATE);
    pi_set_sample(e.e, 6, smp.data(), uint32_t(smp.size()));
    std::vector<pi_cmd> setup = beat(true, 16);
    Module b;
    uint32_t badAt = 0, sounding = 0;
    bool bad = false;
    for (uint32_t i = 0; i < RATE; i++) {
        float a[PI_AUDIO_BOTH];
        pi_event evs[PI_EVENTS_MIN];
        uint32_t ne = e.run(setup.data(), i ? 0 : uint32_t(setup.size()), a, PI_AUDIO_BOTH, evs);
        b.out(a, evs, ne, 48);
        for (uint32_t t = 0; t < PI_TRACKS; t++) {
            if (a[t] != 0.f) sounding++;
            if (bits(b.voices[t]) != bits(5.f * a[t]) && !bad) {
                bad = true;
                badAt = i;
            }
        }
    }
    char why[160];
    std::snprintf(why, sizeof why, "over a beat VOICES is not 5 V times the track from frame %u",
                  badAt);
    check(sounding > 0 && !bad, "voices", why);
}

// A view by hand: only the bytes keyLights reads.
struct V {
    uint8_t b[PI_VIEW_SIZE] = {};
    V& u16(uint32_t at, uint32_t x) {
        b[at] = uint8_t(x);
        b[at + 1] = uint8_t(x >> 8);
        return *this;
    }
    V& held(uint32_t x) {
        for (int i = 0; i < 4; i++) b[PI_VIEW_HELD + i] = uint8_t(x >> 8 * i);
        return *this;
    }
};
static void lights() {
    using pi::keyLights;
    const pi::Routes none{};
    std::string why;
    auto expect = [&](bool ok, const char* what) {
        if (!ok) why += std::string(what) + "; ";
    };
    // Nothing set: nothing lit.
    V v;
    pi::Lights l = keyLights(v.b, 3, false, false, none);
    expect(!l.frame && !l.twill && !l.field && !l.core && !l.fern && !l.stitch && !l.bar &&
               !l.pressed && l.mark == pi::MARK_NONE,
           "a bare view lights nothing");
    // The frame: the playhead, while playing and a step has played.
    v.b[PI_VIEW_STEP] = 3;
    v.b[PI_VIEW_FLAGS] = PI_VIEW_FLAG_PLAYING;
    expect(!keyLights(v.b, 3, false, false, none).frame, "no frame before a step has played");
    v.b[PI_VIEW_FLAGS] = PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
    expect(
        keyLights(v.b, 3, false, false, none).frame && !keyLights(v.b, 4, false, false, none).frame,
        "the frame on the playhead alone");
    // Field, stitch, bar, pressed: their bits, in every row.
    v.u16(PI_VIEW_FIELD, 1 << 3).u16(PI_VIEW_STITCH, 1 << 4).u16(PI_VIEW_BAR, 1 << 5).held(1u << 6);
    expect(
        keyLights(v.b, 3, false, false, none).field && !keyLights(v.b, 4, false, false, none).field,
        "field");
    expect(keyLights(v.b, 4, false, false, none).stitch &&
               !keyLights(v.b, 3, false, false, none).stitch,
           "stitch");
    expect(keyLights(v.b, 5, false, false, none).bar, "bar");
    expect(keyLights(v.b, 6, false, false, none).pressed &&
               !keyLights(v.b, 3, false, false, none).pressed,
           "pressed");
    // The core: the host's half step, write on or off, the grid sounds or not (D120: flag 4
    // gates nothing). White, or fern while an effect is heard and fx sounds names the sound.
    for (uint8_t flags :
         {uint8_t(PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP | PI_VIEW_FLAG_WRITE),
          uint8_t(PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP | PI_VIEW_FLAG_SOUNDS)}) {
        v.b[PI_VIEW_FLAGS] = flags;
        expect(keyLights(v.b, 7, true, false, none).core &&
                   !keyLights(v.b, 7, false, false, none).core,
               "the core is the host's half step, in either mode");
        v.b[PI_VIEW_HEARD] = 0;
        v.u16(PI_VIEW_FX_SOUNDS, 0xffff);
        expect(!keyLights(v.b, 7, true, false, none).fern, "nothing heard: a white core");
        v.b[PI_VIEW_HEARD] = 2;
        expect(keyLights(v.b, 7, true, false, none).fern, "heard and through: fern");
        expect(!keyLights(v.b, 7, false, false, none).fern, "no core, no fern");
        v.u16(PI_VIEW_FX_SOUNDS, 0xffff & ~(1 << 7));
        expect(
            !keyLights(v.b, 7, true, false, none).fern && keyLights(v.b, 8, true, false, none).fern,
            "a sound out of the effects stays white");
        // The twill: key heard - 1 alone.
        expect(keyLights(v.b, 1, false, false, none).twill &&
                   !keyLights(v.b, 2, false, false, none).twill &&
                   !keyLights(v.b, 0, false, false, none).twill,
               "the twill on key heard - 1");
        v.b[PI_VIEW_HEARD] = 0;
        bool any = false;
        for (int n = 0; n < 16; n++) any |= keyLights(v.b, n, true, false, none).twill;
        expect(!any, "nothing heard: no twill");
    }
    // The source marks (D112 item 4), ENGINE.md's table. Nothing down: none, whatever is routed.
    V m;
    m.u16(PI_VIEW_SAMPLED, 1 << 2 | 1 << 3);
    pi::Routes rt{1u << 3 | 1u << 9, 1u << 4 | 1u << 5, 1u << 5 | 1u << 6};
    bool any = false;
    for (int n = 0; n < 16; n++) any |= keyLights(m.b, n, false, false, rt).mark != pi::MARK_NONE;
    expect(!any, "no mark unless sound or fx is down");
    // Sound held: a ring where RETURN takes the sound (it wins over a sample), a dash on a sample.
    m.held(1u << PI_KEY_SOUND);
    expect(keyLights(m.b, 2, false, false, rt).mark == pi::MARK_DASH,
           "sound held: a sample is a dash");
    expect(keyLights(m.b, 3, false, false, rt).mark == pi::MARK_RING,
           "sound held: back by a cable is a ring, over its sample");
    expect(keyLights(m.b, 9, false, false, rt).mark == pi::MARK_RING,
           "sound held: back by a cable is a ring");
    expect(keyLights(m.b, 0, false, false, rt).mark == pi::MARK_NONE,
           "sound held: built in code, no mark");
    // Sound and fx both: sound's marks.
    m.held(1u << PI_KEY_SOUND | 1u << PI_KEY_FX);
    expect(keyLights(m.b, 4, false, false, rt).mark == pi::MARK_NONE &&
               keyLights(m.b, 2, false, false, rt).mark == pi::MARK_DASH,
           "sound and fx: sound's marks");
    // fx held, or latched (D78: a latched fx is in held only while a grid key is down).
    for (int how = 0; how < 2; how++) {
        m.held(how ? 0 : 1u << PI_KEY_FX);
        bool latched = how == 1;
        expect(keyLights(m.b, 4, false, latched, rt).mark == pi::MARK_RING,
               "fx: Rack's beside ours is a ring");
        expect(keyLights(m.b, 5, false, latched, rt).mark == pi::MARK_DISC,
               "fx: Rack's in its place is a disc");
        expect(keyLights(m.b, 6, false, latched, rt).mark == pi::MARK_NONE,
               "fx: ROUTE 4 alone is nothing (ours)");
        expect(keyLights(m.b, 2, false, latched, rt).mark == pi::MARK_NONE,
               "fx: a sample is no effect mark");
        expect(keyLights(m.b, 0, false, latched, rt).mark == pi::MARK_NONE, "fx: ours, no mark");
    }
    check(why.empty(), "lights", why);
}

// ABI 16 (ENGINE.md §21, "The view"; D133 item 5): the lights while pattern is held or latched,
// and the display's patterns. Worked by hand from §21 before the code: a view playing on step 4
// (key 3) with effect 4 heard (key 3's twill) and key 3 sounding, pattern held, the patterns used
// 1 and 3 (field), the chain 3 and 6 (stitch), the active pattern 3 (bar, byte 64 = 2).
static void patternLights() {
    using pi::keyLights;
    const pi::Routes none{};
    std::string why;
    auto expect = [&](bool ok, const char* what) {
        if (!ok) why += std::string(what) + "; ";
    };
    V v;
    v.b[PI_VIEW_FLAGS] = PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
    v.b[PI_VIEW_STEP] = 3;
    v.b[PI_VIEW_HEARD] = 4;
    v.b[PI_VIEW_PATTERN] = 2;
    v.u16(PI_VIEW_FIELD, 1 << 0 | 1 << 2)
        .u16(PI_VIEW_STITCH, 1 << 2 | 1 << 5)
        .u16(PI_VIEW_BAR, 1 << 2)
        .u16(PI_VIEW_FX_SOUNDS, 0xffff);
    // Not held: the playing views, as before.
    pi::Lights l = keyLights(v.b, 3, true, false, none);
    expect(l.frame && l.twill && l.core && l.fern,
           "pattern not held: frame, twill and core on key 3");
    expect(keyLights(v.b, 2, false, false, none, false, false).field,
           "pattern not held: no flicker, the field is the view's");
    for (int how = 0; how < 2;
         how++) {  // held (bit 17), or latched by the host with the bit not yet in the view
        v.held(how ? 0 : 1u << PI_KEY_PATTERN | 1u << 9);
        bool latched = how == 1;
        l = keyLights(v.b, 3, true, false, none, latched, true);
        expect(!l.frame && !l.twill && !l.core && !l.fern, "pattern held: no frame, twill or core");
        expect(keyLights(v.b, 0, false, false, none, latched, false).field &&
                   keyLights(v.b, 0, false, false, none, latched, true).field,
               "pattern held: a used pattern glows steadily");
        expect(!keyLights(v.b, 1, false, false, none, latched, true).field,
               "pattern held: an unused pattern is dark");
        expect(keyLights(v.b, 2, false, false, none, latched, true).field &&
                   !keyLights(v.b, 2, false, false, none, latched, false).field,
               "pattern held: the active pattern flickers, lit then dark");
        expect(keyLights(v.b, 2, false, false, none, latched, false).stitch &&
                   keyLights(v.b, 5, false, false, none, latched, false).stitch &&
                   keyLights(v.b, 2, false, false, none, latched, false).bar &&
                   !keyLights(v.b, 0, false, false, none, latched, false).bar,
               "pattern held: the stitch and the bar are the view's");
        if (!latched)
            expect(keyLights(v.b, 9, false, false, none).pressed,
                   "pattern held: a key pressed is still drawn");
    }
    // An empty chosen pattern flickers too (§21's ⚠ open (empty flicker), its default).
    v.held(1u << PI_KEY_PATTERN);
    v.b[PI_VIEW_PATTERN] = 7;
    expect(keyLights(v.b, 7, false, false, none, false, true).field &&
               !keyLights(v.b, 7, false, false, none, false, false).field,
           "pattern held: an empty chosen pattern flickers");
    // The turn: a quarter of a second lit, a quarter dark.
    expect(pi::patternFlicker(0.0) && pi::patternFlicker(0.24) && !pi::patternFlicker(0.25) &&
               !pi::patternFlicker(0.49) && pi::patternFlicker(0.5) && pi::patternFlicker(1.1) &&
               !pi::patternFlicker(1.3),
           "the flicker: lit for a quarter second, dark for the next");
    // The display's text (§21, "The display"), the terminal's words.
    V d;
    d.b[PI_VIEW_PATTERN] = 2;
    d.b[PI_VIEW_CHAIN_LEN] = 1;
    pi::PatternText t = pi::patternText(d.b);
    expect(!std::strcmp(t.pattern, "pattern 3") && !t.place[0] && !t.next[0],
           "display: pattern 3 alone");
    d.b[PI_VIEW_CHAIN_LEN] = 4;
    d.b[PI_VIEW_POS] = 1;
    t = pi::patternText(d.b);
    expect(!std::strcmp(t.place, "2/4") && !t.next[0],
           "display: a chain of four at its second place, 2/4");
    d.b[PI_VIEW_NEXT_LEN] = 2;
    d.b[PI_VIEW_NEXT] = 0x34;  // the next chain 5 then 4
    t = pi::patternText(d.b);
    expect(!std::strcmp(t.next, "\xe2\x86\x92 5"),
           "display: a next chain waiting that begins with pattern 5");
    d.b[PI_VIEW_PATTERN] = 15;
    d.b[PI_VIEW_CHAIN_LEN] = 16;
    d.b[PI_VIEW_POS] = 15;
    t = pi::patternText(d.b);
    expect(!std::strcmp(t.pattern, "pattern 16") && !std::strcmp(t.place, "16/16"),
           "display: pattern 16, 16/16");
    check(why.empty(), "pattern-lights", why);
}

// Saving while playing (ENGINE.md §21; D133 item 9), by pi::SaveGate as Rhythm.cpp runs it, at
// three rates. The engine is modelled as a count of moves; a save holds the count it was made at.
static void saves() {
    std::string why;
    auto expect = [&](bool ok, const char* what) {
        if (!ok && why.empty()) why = what;
    };
    for (uint32_t rate : {44100u, 48000u, 96000u}) {
        const uint32_t gap = rate / 4;
        {  // A move on every frame for ten seconds: the first save at once, then one each quarter second.
            pi::SaveGate g;
            uint32_t saves = 0, last = 0, closest = 0xffffffffu;
            for (uint32_t f = 0; f < 10 * rate; f++)
                if (g.frame(true, 0, gap)) {
                    if (saves) closest = std::min(closest, f - last);
                    last = f;
                    saves++;
                }
            expect(saves == 40 && closest == gap,
                   "a move every frame: not one save at once and then one every quarter second (40 "
                   "in ten seconds)");
        }
        {  // A drag: a move every 16th frame for 1.3 s, then still. The last move is saved, within a
            // quarter second, and nothing is saved with nothing to save.
            pi::SaveGate g;
            uint32_t moves = 0, savedAt = 0, saves = 0, lastMove = 0, lastSave = 0;
            bool idleSave = false;
            const uint32_t dragEnd = rate * 13 / 10;
            for (uint32_t f = 0; f < dragEnd + rate; f++) {
                if (f < dragEnd && f % 16 == 0) {
                    moves++;
                    lastMove = f;
                }
                bool moved = moves != savedAt;
                if (g.frame(moved, 0, gap)) {
                    if (!moved) idleSave = true;
                    savedAt = moves;
                    lastSave = f;
                    saves++;
                }
            }
            expect(savedAt == moves, "a drag: the last move was never saved");
            expect(lastSave >= lastMove && lastSave <= lastMove + gap,
                   "a drag: the last move was not saved within a quarter second");
            expect(!idleSave, "a drag: a save with nothing moved");
            expect(saves <= 1 + dragEnd / gap + 1, "a drag: more than four saves a second");
        }
        {  // The saving thread asks (Rhythm::dataToJson): saved on that frame whatever the gap, and
            // the gap starts again from it; asked with nothing to save, nothing is saved.
            pi::SaveGate g;
            expect(g.frame(true, 0, gap), "asked: the first move is not saved at once");
            expect(!g.frame(true, 0, gap),
                   "asked: a move a frame after a save is saved at once without being asked");
            expect(g.frame(true, 1, gap) && g.answered == 1,
                   "asked: a move is not saved on the frame it is asked for");
            expect(!g.frame(true, 1, gap), "asked: the same ask saved twice");
            expect(!g.frame(false, 2, gap) && g.answered == 2,
                   "asked: a save with nothing to save, or the ask not answered");
            uint32_t f = 2;  // frames since the asked save, so far
            do f++;
            while (!g.frame(true, 2, gap));
            expect(f == gap, "asked: the gap did not start again from the asked save");
        }
    }
    check(why.empty(), "saves", why);
}

// D138: PLAY in. A module is modelled as its playing flag, flipped by a press on the frame it
// is sent (as the core does with play: ENGINE.md §13).
static void play() {
    std::string why;
    auto expect = [&](bool ok, const char* what) {
        if (!ok && why.empty()) why = what;
    };
    const uint32_t G = 480;  // 10 ms at 48 kHz
    {                        // a gate: rise starts, fall stops; and the echoes of it press nothing
        pi::PlayIn p;
        expect(!p.frame(true, 0.f, false, false, G), "gate: low presses nothing");
        expect(p.frame(true, 10.f, false, false, G), "gate: a rise while stopped presses play");
        int pressed = 0;
        for (int f = 0; f < 1000; f++) pressed += p.frame(true, 10.f, true, false, G);
        expect(pressed == 0, "gate: held high presses nothing more");
        expect(p.frame(true, 0.f, true, false, G), "gate: a fall while playing presses play");
        expect(!p.frame(true, 0.f, false, false, G), "gate: low again presses nothing");
        pi::PlayIn q;
        expect(!q.frame(true, 10.f, true, false, G), "gate: a rise while playing presses nothing");
        for (int f = 0; f < 1000; f++) q.frame(true, 10.f, false, false, G);
        expect(!q.frame(true, 0.f, false, false, G), "gate: a fall while stopped presses nothing");
    }
    {  // a trigger of 1 ms toggles: a start at its rise, a stop at its fall
        pi::PlayIn p;
        bool playing = false;
        for (int round = 0; round < 4; round++) {
            for (int f = 0; f < 48; f++)
                if (p.frame(true, 10.f, playing, false, G)) playing = !playing;
            bool afterRise = playing;
            for (int f = 0; f < 2000; f++)
                if (p.frame(true, 0.f, playing, false, G)) playing = !playing;
            expect(playing == (round % 2 == 0), "trigger: each trigger toggles play");
            if (round % 2 == 0) expect(afterRise, "trigger: a start is pressed at the rise");
        }
        pi::PlayIn q;  // its rise finds it playing; something else stops it before the fall
        expect(!q.frame(true, 10.f, true, false, G),
               "trigger: a rise while playing waits for the fall");
        expect(!q.frame(true, 0.f, false, false, G),
               "trigger: stopped by then, the fall presses nothing");
    }
    {  // the thresholds: 0.1 V and 2 V
        pi::PlayIn p;
        expect(!p.frame(true, 1.99f, false, false, G), "thresholds: 1.99 V is not high");
        expect(p.frame(true, 2.f, false, false, G), "thresholds: 2 V is high");
        for (int f = 0; f < 600; f++) p.frame(true, 0.11f, true, false, G);
        expect(p.frame(true, 0.1f, true, false, G),
               "thresholds: 0.11 V is still high, 0.1 V is low");
    }
    {  // a finger wins; unpatched presses nothing; a high cable patched in is a rise
        pi::PlayIn p;
        expect(!p.frame(true, 10.f, false, true, G), "held: a rise under a finger presses nothing");
        pi::PlayIn q;
        expect(q.frame(true, 10.f, false, false, G),
               "patched: high from the first frame is a rise");
        for (int f = 0; f < 1000; f++) q.frame(true, 10.f, true, false, G);
        expect(!q.frame(false, 0.f, true, false, G), "unpatched: pulling the cable is not a stop");
        expect(q.frame(true, 10.f, false, false, G), "patched again while high: a rise");
    }
    {  // one button (a gate) into two modules, B already started by a finger: the rise starts A
        // and leaves B; the fall stops both; from then on the button moves both on one frame.
        pi::PlayIn ina, inb;
        bool pa = false, pb = true;
        int apartAfter = 0;
        for (int f = 0; f < 100000; f++) {
            float v = (f / 5000) % 2 ? 10.f : 0.f;  // low for 5 000 frames, high for 5 000
            if (ina.frame(true, v, pa, false, G)) pa = !pa;
            if (inb.frame(true, v, pb, false, G)) pb = !pb;
            if (f >= 10000 && pa != pb) apartAfter++;
            if (f == 5000)
                expect(pa && pb, "one button: the first rise starts A and leaves B playing");
            if (f == 10000) expect(!pa && !pb, "one button: the first fall stops both");
        }
        expect(apartAfter == 0, "one button: after the first fall both follow it on every frame");
    }
    check(why.empty(), "play", why);
}

int main() {
    if (pi_abi_version() != PI_ABI_VERSION) {
        std::printf("FAILED setup: the core is ABI %u, this test ABI %u\n", pi_abi_version(),
                    PI_ABI_VERSION);
        return 1;
    }
    sameMix(16);
    sameMix(11);
    silence();
    punch();
    fxSend();
    fxLoop();
    sliders();
    scaleIn();
    masks();
    scan();
    clock();
    notFinite();
    triggers();
    voices();
    lights();
    patternLights();
    saves();
    play();
    if (failures) {
        std::printf("rack/test/jacks: %d checks FAILED\n", failures);
        return 1;
    }
    std::printf(
        "rack/test/jacks: the jacks hold. Unpatched: the core's mix bit for bit at volumes 16 and "
        "11, in three layouts. Own sound "
        "returned: within %.1e of it (largest %.1e). Silence on channel 1: the mix without the "
        "bass drum, bit for bit, VOICES and "
        "TRIGGERS as they were. Every sound returned and effect 2 punched: the core's own punched "
        "render within %.1e (largest "
        "%.1e), and heard. FX SEND's sixteen ramps at three rates; the three settings through FX "
        "SEND and FX RETURN; A OUT into "
        "A IN; A IN held to a scale on the two tones (D227); masks; the keys and sliders read "
        "every 16th frame (every frame in a fixture "
        "self-test); the clock's source, the display's "
        "tempo and the white's hold (ABI 15); not-finite; TRIGGERS' 1 ms pulses at three rates, "
        "patched and not, and VOICES; a key's lights and the source marks (D120); "
        "the lights while pattern is held and the display's patterns (ABI 16); saves at most four "
        "a second, the last move always (§21); PLAY in (D138).\n",
        double(OWN_RETURN_BOUND), double(worstOwnReturn), double(PUNCH_BOUND), double(worstPunch));
    return 0;
}
