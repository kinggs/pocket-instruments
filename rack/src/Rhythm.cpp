// The tiny rhythm machine in Rack (Session 13): the Probe's plumbing and a face in the Loom look,
// 27 HP (24 HP until layout B, D114), on design/panel.svg at design/DESIGN.md's positions.
//
// The module keeps no copy of the workflow. Every key and both sliders are Rack parameters;
// process() turns a parameter's change into KEY_DOWN, KEY_UP or PARAM on that frame (ENGINE.md
// §13; since Session 33, D99: on the frame it reads it, every 16th frame), and everything on the face is drawn from the core's view (§14), handed to the drawing
// thread through pi::Latest. The page (web/rhythm.html) does the same with messages.
//
//   CLOCK     patched: the core follows its edges, one edge a step, or one edge a beat with the
//             menu's "CLOCK: one edge a beat" (ABI 15, D100: SOURCE 2, saved as "clockBeat").
//             Unpatched: the table clock. On edges the display shows the tempo the edges play,
//             "ext" where "bpm" was (ENGINE.md §14, designed 2026-11-25).
//   RESET     starts from step 1. CLOCK is ignored for 1 ms after it (RACK-RULES.md).
//   PLAY in   presses play (D138; ENGINE.md §19, designed 2026-11-27): a gate plays while high
//             and stops when it goes low, a trigger (under 10 ms) toggles (pi::PlayIn). One
//             button (Fundamental's Push) into several modules' PLAY starts them as one.
//   TRIGGERS  sixteen channels, 10 V for 1 ms a firing. VOICES: sixteen channels, 5 V to 1.0.
//   RETURN    sixteen channels; channel n takes sound n's place in the mix, and in the effects'
//             bus if that sound is switched into them (D62, D68 item 3).
//   A OUT, B OUT  sixteen channels, 0 to 10 V: the slider each sound was last hit with.
//   A IN, B IN    sixteen channels: channel n's voltage at sound n's hit is that slider (D76).
//   FX GATES  sixteen channels: 10 V on channel n while effect n is heard (D68).
//   FX SEND   sixteen channels, a channel an effect (ABI 11; D87, D88): the sounds switched
//             into the effects, before any effect, ramped in over 2 ms on channel n while
//             effect n is heard and out after, whatever its setting.
//   FX RETURN every channel its cable carries, summed into AUDIO before the volume, playing
//             or stopped. Each effect is Ours, Rack's beside the dry, or Rack's in place of
//             the dry (the menu; all Ours at first), and the settings count only while FX
//             SEND or FX RETURN is patched (D88 item 9).
//   AUDIO     the mix, 5 V to 1.0, bent by tanh towards 10 V.
//
// Since Session 18 the mix is the core's whatever is patched (ENGINE.md §19): the module
// hands it the inputs and scales what comes out (jacks.hpp), and asks for the loop's
// eighteen or fifty channels only while a jack that needs them is in use.
//
// A mouse holds a key while the button is down; Shift+click or Shift+key (Ctrl+click until
// D113) latches sound, pattern, bpm or function until the next press of any key ends, or a
// second Shift (D60, D61, D113). Shift on fx latches it until it is Shifted again, and while
// latched fx is down only while a grid key is (D78). esc lets every latch go.
//
// Patterns (ABI 16; ENGINE.md §21, D133, D135; WORKFLOW.md, "Patterns, on every way of
// playing"): the core keeps the sixteen and decides what each key does (D51); the module only
// sends keys. With one finger: Shift on a grid key keeps a latched pattern latched, so Shift+
// pattern, Shift+a, Shift+b, then c chains a b c (D135 item 1); Shift latches write too, as a
// modifier for copy: Shift+write, Shift+pattern, then a key copies (item 2). While pattern is
// held or latched the grid shows the patterns, with no frame, core or twill, and the active
// pattern's key flickers (pi::keyLights). The display says the pattern, the chain's place and
// the pattern waiting (pi::patternText). RESET restarts the chain (the core's). A snapshot is
// saved at most four times a second, the last move always, and at once when Rack saves the
// patch (pi::SaveGate; §21, "Saving while playing"). The one-key
// shortcuts (D119 item 3) and the keys helper, opened by ? or the ? in the display's corner
// (D116, D119 item 6), play while the pointer is over the module. A key's lights are D120's
// (ENGINE.md §14 and §17, designed 2026-11-26; pi::keyLights). Right-click keeps Rack's own parameter menu (R47). The computer keys of D57 item 5
// play while the pointer is over the module. A double-click on a slider puts it back where it
// started, from the view (D63). The sliders are the hand's (ENGINE.md §20, D75): a cap moves
// by itself only while bpm is held or after a load, and a thin second mark on each slider
// shows what the chosen sound was last hit with (the view's bytes 60 to 63).
//
// The self-test (docs/history/PLAN-HISTORY.md, Session 13): a patch whose module data names a format 2, 3 or 4 fixture
// makes the module press its own parameters and send the fixture's edits, and hold its events,
// its views and (Session 18) its FX GATES to the fixture, pass after pass, as the Probe does
// with format 1. A patch whose data names a loop ("return", "fx", "sliders") plays a short
// performance through the module's own cables and holds every frame to a second engine given
// what those cables should carry ("fx" in whichever of the three settings the patch gives);
// "latch" plays D78's gestures; "patterns" D135's, with a mouse and the keys; "reset" holds
// RESET restarting a chain, from the module's own TRIGGERS; "save" drags a slider over sixteen
// patterns and holds the saves to four a second, and each patch save to the last move; "drag"
// drags a slider twice under one latched write, as a mouse does (§20, D193). rack/selftest.sh.
//
// Nothing on the audio thread allocates, locks or logs.
// SPDX-License-Identifier: MIT
#include <rack.hpp>

#include <algorithm>
#include <atomic>
#include <cctype>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <iterator>
#include <string>
#include <thread>
#include <vector>

#include "beside.hpp"
#include "drive.hpp"
#include "face.hpp"
#include "handoff.hpp"
#include "jacks.hpp"
#include "pi_beat.h"
#include "pi_engine.h"
#include <osdialog.h>

using namespace rack;
extern Plugin* pluginInstance;
extern Model* modelPattern;
extern const char* const pi_build;  // plugin.cpp: the commit this plugin was built from

namespace {

// ---- The self-test's fixtures, made from ../fixtures/*.json by rhythm.jq. Never retyped. ----

struct FixCmd {
    uint32_t at;
    uint8_t type, a, b;
    uint32_t value;
};
struct FixView {
    uint32_t at;
    const char* text;  // ENGINE.md §14's text, written for the table run (edges=0)
};
struct RhythmFixture {
    const char* name;
    uint32_t format, seed, mbpm, steps;
    std::vector<FixCmd> cmds;
    std::vector<pi_event> expect;
    std::vector<FixView> views;
    const char*
        beat;  // a fixture that starts from a beat file (issue 140): that file's name, else ""
};
const std::vector<RhythmFixture> FIXTURES = {
#include "rhythm-fixtures.inc"
};
// The beat files the fixtures name, as text (../fixtures/*.beat, copied in by the Makefile).
struct BeatText {
    const char *name, *text;
};
const BeatText BEATS[] = {
#include "rhythm-beats.inc"
    {nullptr, nullptr}};
const char* beatText(const char* name) {
    for (const BeatText* b = BEATS; b->name; b++)
        if (!std::strcmp(b->name, name)) return b->text;
    return nullptr;
}

// ---- The bank (docs/BANK.md; D141, D142, proposed for Kenny to rule; issue 164). ----
// res/beats/ in the plugin, copied from ../beats at build as res/samples/ is from ../samples, in
// bank.txt's order; bank.txt's first line is the beat a new module opens on. Nothing here names
// which beat that is. A beat is read with pib_read when it is wanted, and loaded by the module's
// ordinary load (queueLoad), as the menu's Open does; no snapshot is made at build time. Rack's
// other threads only: never process().
// PI_RHYTHM_BANK names another folder: a test aid for selftest.sh's broken bank, not an option.
std::string bankFolder() {
    const char* env = std::getenv("PI_RHYTHM_BANK");
    return env && *env ? std::string(env) : asset::plugin(pluginInstance, "res/beats");
}
bool readAll(const std::string& path, std::vector<uint8_t>& out) {
    std::ifstream f(path, std::ios::binary);
    if (!f.good()) return false;
    out.assign(std::istreambuf_iterator<char>(f), std::istreambuf_iterator<char>());
    return !f.bad();
}
std::vector<std::string> bankOrder(const std::string& dir) {
    std::vector<std::string> order;
    std::ifstream list(dir + "/bank.txt");
    for (std::string l; std::getline(list, l);) {
        while (!l.empty() && std::isspace((unsigned char)l.back())) l.pop_back();
        while (!l.empty() && std::isspace((unsigned char)l.front())) l.erase(0, 1);
        if (!l.empty()) order.push_back(l);
    }
    return order;
}
// A snapshot's name (version 5's bytes 112 to 143, zero-padded).
std::string snapName(const std::vector<uint8_t>& s) {
    if (s.size() < 144) return "";
    const char* p = (const char*)s.data() + 112;
    return std::string(p, strnlen(p, 32));
}
// The bank's n-th beat (from 1, as the menu numbers them): its file, its text, and what pib_read
// makes of it (its name, for the menu); or, in `why`, why not, and then `text` is empty. Reading
// it loads nothing: a load goes through Rhythm::openBeat, as the menu's Open does.
struct BankBeat {
    std::string file, name, why;
    std::vector<uint8_t> text, snap;
};
BankBeat bankBeat(const std::string& dir, int n) {
    BankBeat b;
    std::vector<std::string> order = bankOrder(dir);
    if (order.empty()) return b.why = "the bank lists no beat (" + dir + "/bank.txt)", b;
    if (n < 1 || n > int(order.size()))
        return b.why = string::f("the bank has beats 1 to %d, not %d", int(order.size()), n), b;
    b.file = order[n - 1];
    std::vector<uint8_t> text;
    if (!readAll(dir + "/" + b.file, text)) return b.why = b.file + " could not be read", b;
    if (text.size() > PIB_TEXT_MAX) return b.why = b.file + " is too long to be a beat", b;
    std::vector<uint8_t> snap(PIB_SNAPSHOT_MAX);
    char msg[PIB_MSG_MAX] = {};
    int32_t r = pib_read(text.data(), uint32_t(text.size()), snap.data(), uint32_t(snap.size()),
                         nullptr, (uint8_t*)msg, sizeof msg);
    if (r < 0)
        return b.why = b.file + ": " +
                       (msg[0] ? std::string(msg) : string::f("not a beat file (%d)", int(r))),
               b;
    snap.resize(size_t(r));
    b.snap = snap;
    b.text = text;
    b.name = snapName(snap);
    return b;
}

// ---- The beat link (docs/LINK.md, "Sharing"; D145 item 2, D147; issue 7). The beat crate's
// pib_link_write and pib_link_read make and read every link, the calls the page runs in
// pi_beat.wasm, so a beat gives the same link here as there. Rack's other threads only, never
// process(): pib_link_write uses about 96 KiB of stack, and the buffers are on the heap. ----

// The instrument's published page, in front of every link Rack writes (docs/LINK.md, "The form").
const char* const PUBLISHED = "https://kinggs.github.io/pocket-instruments/web/rhythm.html";
// Over this many characters a link is still given, with the length warning (docs/LINK.md).
const size_t LINK_LONG = 2000;
// D147's words for how much of a beat a link carries, as the page says them: "all 4 patterns",
// "its one pattern", and the page's "no pattern written" for none.
std::string allPatterns(const std::vector<uint8_t>& s) {
    int n = s.size() >= 94 ? __builtin_popcount(unsigned(s[92] | s[93] << 8)) : 0;
    return n == 0   ? "no pattern written"
           : n == 1 ? "its one pattern"
                    : string::f("all %d patterns", n);
}
// "the whole beat, Amen Break, all 4 patterns" (docs/LINK.md, "The whole beat, in words").
std::string wholeBeat(const std::vector<uint8_t>& s) {
    std::string name = snapName(s);
    return "the whole beat, " + (name.empty() ? std::string("a beat with no name") : name) + ", " +
           allPatterns(s);
}
// What Copy beat link says once the link is on the clipboard: nothing for a link of 2 000
// characters or fewer (Rack shows nothing on success, as for Save); over that, the warning.
// The first sentence is the page's after a copy ("Link copied: the whole beat, ..."), ⚠ a
// stand-in, as every word here.
std::string copyWords(const std::string& link, const std::string& whole) {
    if (link.size() <= LINK_LONG) return "";
    return string::f(
        "Link copied: %s. This link is long (%zu characters). Some messengers cut long links: if "
        "it does not open, save the beat as a file and send that.",
        whole.c_str(), link.size());
}
// What Paste beat link says of a refusal (Open's dialog): pib_link_read's message, and for a
// newer form or beat, "Update the plugin" (docs/LINK.md, "Versions").
std::string refusedWords(const std::string& why, int32_t code) {
    return "Not opened, and nothing changed: " + why +
           (code == PIB_ERR_NEWER ? ". Update the plugin." : "");
}
// The keys in `own`, as Open names them (D34).
std::string ownWords(uint32_t own) {
    std::string keys;
    for (int k = 0; k < 16; k++)
        if (own >> k & 1)
            keys += string::f("Key %d used its writer's own sample; playing the starter pack's.\n",
                              k + 1);
    return keys;
}

const char* const SOUND_NAMES[PI_TRACKS] = {
    "Bass drum", "Snare", "Closed hat", "Open hat", "Synth snare", "Sticks", "Cymbal", "Noise",
    "Clap",      "Click", "Low tom",    "High tom", "Cow bell",    "Blip",   "Tone",   "Bass tone"};
const char* const FN_NAMES[7] = {"sound", "pattern", "bpm", "function", "fx", "play", "write"};
// What each effect key is, in our words (ENGINE.md §17 and §18; R48's roles). 4 and 14 sound once
// a line is lent, 13 since ABI 13, 15 and 16 since ABI 19 (D172).
const char* const FX_NAMES[PI_TRACKS] = {
    "low sample rate",  "distortion",       "bit crush",        "delay",
    "lowpass",          "lowpass sweep",    "hipass",           "hipass sweep",
    "repeat, 4 a beat", "repeat, 3 a beat", "repeat, 8 a beat", "repeat, 6 a beat",
    "note shuffle",     "feedback",         "parameter lfo",    "vibrato"};
// The loop self-tests (selftest.sh): which of the module's own cables a patch has looped.
const char* const LOOP_NAMES[11] = {"none",  "return", "fx",      "sliders", "latch", "patterns",
                                    "reset", "save",   "written", "drag",    "scale"};
enum Loop {
    LOOP_NONE,
    LOOP_RETURN,
    LOOP_FX,
    LOOP_SLIDERS,
    LOOP_LATCH,
    LOOP_PATTERNS,
    LOOP_RESET,
    LOOP_SAVE,
    LOOP_WRITTEN,
    LOOP_DRAG,
    LOOP_SCALE,
    LOOP_LAST = LOOP_SCALE
};
// D227: the menu's words for a scale, in the order of the core's PI_SCALE_*.
const char* const SCALE_NAMES[PI_SCALES] = {
    "Off", "Major", "Minor", "Major pentatonic", "Minor pentatonic", "Semitones"};
const char* const ROOT_NAMES[12] = {"C",  "C#", "D",  "D#", "E",  "F",
                                    "F#", "G",  "G#", "A",  "A#", "B"};
std::string scaleSaid(uint32_t scale) {
    uint32_t kind = pi::scaleKind(scale);
    std::string name = SCALE_NAMES[kind];
    if (kind == PI_SCALE_OFF || kind == PI_SCALE_SEMITONES) return name;
    name[0] = char(name[0] - 'A' + 'a');
    return std::string(ROOT_NAMES[pi::scaleRoot(scale)]) + " " + name;
}
// The keys Shift latches (D61, D113); write since D135 item 2, as a modifier for copy.
const uint32_t LATCHING = 1u << PI_KEY_SOUND | 1u << PI_KEY_PATTERN | 1u << PI_KEY_BPM |
                          1u << PI_KEY_FUNCTION | 1u << PI_KEY_FX | 1u << PI_KEY_WRITE;
const uint32_t SEED = 1;  // keys cannot set a probability, so no draw depends on it (as the page)

// D57 item 5, by the key's place on a US keyboard (GLFW's key codes are positions).
const int KEYS[23] = {GLFW_KEY_1, GLFW_KEY_2, GLFW_KEY_3, GLFW_KEY_4, GLFW_KEY_Q, GLFW_KEY_W,
                      GLFW_KEY_E, GLFW_KEY_R, GLFW_KEY_A, GLFW_KEY_S, GLFW_KEY_D, GLFW_KEY_F,
                      GLFW_KEY_Z, GLFW_KEY_X, GLFW_KEY_C, GLFW_KEY_V, GLFW_KEY_7, GLFW_KEY_8,
                      GLFW_KEY_9, GLFW_KEY_U, GLFW_KEY_I, GLFW_KEY_O, GLFW_KEY_P};

uint32_t u16(const uint8_t* v, unsigned i) { return uint32_t(v[i] | v[i + 1] << 8); }
uint32_t u32(const uint8_t* v, unsigned i) {
    return uint32_t(v[i]) | uint32_t(v[i + 1]) << 8 | uint32_t(v[i + 2]) << 16 |
           uint32_t(v[i + 3]) << 24;
}

// ENGINE.md §14's text line for a view, the edges flag written as 0 (the fixtures' table text);
// the caller checks the flag itself. The same line as harness/fixture.hpp's view_text: for a
// format 3 fixture with §17's three fields on its end, and for format 4 (§20) two more; format
// 5 the patterns, format 7 the weave's cloth (ABI 18; format 6, ABI 17's colour, is retired).
void viewText(const uint8_t* b, char* out, size_t cap, uint32_t format = 2) {
    if (format == 8) format = 4;  // format 8 is one more command, not one more field
    if (format == 9) format = 5;  // and format 9 two
    bool loop = format == 10;     // format 5 with the loop (ABI 22)
    if (loop) format = 5;
    unsigned flags = b[PI_VIEW_FLAGS];
    char step[4] = "-";
    if (flags & PI_VIEW_FLAG_STEP)
        std::snprintf(step, sizeof step, "%u", unsigned(b[PI_VIEW_STEP]));
    int n = std::snprintf(out, cap,
                          "view play=%d write=%d edges=0 sounds=%d step=%s sel=%u vol=%u tempo=%u "
                          "len=%u swing=%u held=%06x "
                          "field=%04x stitch=%04x bar=%04x sampled=%04x a=%u b=%u fires=",
                          flags & PI_VIEW_FLAG_PLAYING ? 1 : 0, flags & PI_VIEW_FLAG_WRITE ? 1 : 0,
                          flags & PI_VIEW_FLAG_SOUNDS ? 1 : 0, step, unsigned(b[PI_VIEW_SEL]),
                          unsigned(b[PI_VIEW_VOLUME]), unsigned(u32(b, PI_VIEW_TEMPO)),
                          unsigned(b[PI_VIEW_LENGTH]), unsigned(b[PI_VIEW_SWING]),
                          unsigned(u32(b, PI_VIEW_HELD)), unsigned(u16(b, PI_VIEW_FIELD)),
                          unsigned(u16(b, PI_VIEW_STITCH)), unsigned(u16(b, PI_VIEW_BAR)),
                          unsigned(u16(b, PI_VIEW_SAMPLED)), unsigned(u16(b, PI_VIEW_A)),
                          unsigned(u16(b, PI_VIEW_B)));
    for (unsigned t = 0; t < PI_TRACKS && n > 0 && size_t(n) < cap; t++)
        n += std::snprintf(out + n, cap - size_t(n), t ? ",%u" : "%u",
                           unsigned(b[PI_VIEW_FIRES + t]));
    if (format >= 3 && n > 0 && size_t(n) < cap)
        n += std::snprintf(out + n, cap - size_t(n), " fx=%u fxsteps=%04x fxsounds=%04x",
                           unsigned(b[PI_VIEW_HEARD]), unsigned(u16(b, PI_VIEW_FX_STEPS)),
                           unsigned(u16(b, PI_VIEW_FX_SOUNDS)));
    if (format >= 4 && n > 0 && size_t(n) < cap)
        n += std::snprintf(out + n, cap - size_t(n), " ea=%u eb=%u",
                           unsigned(u16(b, PI_VIEW_HIT_A)), unsigned(u16(b, PI_VIEW_HIT_B)));
    // Format 5 (ENGINE.md §21, ABI 16): the patterns, the chain and the next chain a hex digit an entry.
    if (format >= 5 && n > 0 && size_t(n) < cap) {
        char chain[17] = {}, next[17] = "-";
        for (unsigned i = 0; i < b[PI_VIEW_CHAIN_LEN] && i < 16; i++)
            chain[i] = "0123456789abcdef"[b[PI_VIEW_CHAIN + i / 2] >> (4 * (i & 1)) & 15];
        for (unsigned i = 0; i < b[PI_VIEW_NEXT_LEN] && i < 16; i++)
            next[i] = "0123456789abcdef"[b[PI_VIEW_NEXT + i / 2] >> (4 * (i & 1)) & 15];
        if (b[PI_VIEW_NEXT_LEN]) next[std::min<unsigned>(b[PI_VIEW_NEXT_LEN], 16)] = 0;
        n += std::snprintf(out + n, cap - size_t(n), " pat=%u pos=%u chain=%s next=%s used=%04x",
                           unsigned(b[PI_VIEW_PATTERN]), unsigned(b[PI_VIEW_POS]), chain, next,
                           unsigned(u16(b, PI_VIEW_USED)));
    }
    // Format 10 (ENGINE.md §21, D214): the loop playing and the loop asked for, each its first and last
    // place, or "-"; then the place that plays next.
    if (loop && n > 0 && size_t(n) < cap) {
        const char* hex = "0123456789abcdef";
        char range[2][3] = {"-", "-"};
        for (int i = 0; i < 2; i++) {
            unsigned at = i ? PI_VIEW_ASK : PI_VIEW_LOOP, first = b[at], len = b[at + 1];
            if (!len) continue;
            range[i][0] = hex[first & 15];
            range[i][1] = hex[(first + len - 1) & 15];
        }
        n += std::snprintf(out + n, cap - size_t(n), " loop=%s ask=%s then=%c", range[0], range[1],
                           hex[b[PI_VIEW_THEN] & 15]);
    }
    // Format 7 (ENGINE.md §16, ABI 18; D167): the shed, then the cloth newest first, each
    // entry <fired>.<effect>.<density>; "-" before any step is woven.
    if (format >= 7 && n > 0 && size_t(n) < cap) {
        n += std::snprintf(out + n, cap - size_t(n),
                           " shed=%04x cloth=", unsigned(u16(b, PI_VIEW_SHED)));
        uint32_t woven = u32(b, PI_VIEW_WOVEN);
        uint32_t steps = woven < PI_VIEW_CLOTH_STEPS ? woven : PI_VIEW_CLOTH_STEPS;
        if (steps == 0 && n > 0 && size_t(n) < cap)
            n += std::snprintf(out + n, cap - size_t(n), "-");
        for (uint32_t a = 0; a < steps && n > 0 && size_t(n) < cap; a++) {
            unsigned at = PI_VIEW_CLOTH + PI_VIEW_CLOTH_ENTRY * a;
            n += std::snprintf(out + n, cap - size_t(n), "%s%04x.%u.%u", a ? "," : "",
                               unsigned(u16(b, at)), unsigned(b[at + 2]), unsigned(b[at + 3]));
        }
    }
}

// A snapshot, how many of its bytes are real, and how many loads the audio thread had taken
// when it was saved (so a save can tell whether it holds the last load asked for).
struct Snap {
    uint8_t b[PI_SNAPSHOT_SIZE];
    uint32_t len = 0, loads = 0;
};
struct View {
    uint8_t b[PI_VIEW_SIZE];
};

}  // namespace

struct Rhythm : Module, Beside {
    enum ParamId { KEY_PARAMS = 0, SLIDER_A = 23, SLIDER_B = 24, PARAMS_LEN };
    // Rack ties a cable to a port's number: new ports go after the old ones, always (D76 item 2).
    // D138: PLAY in, input 6, at the end.
    enum InputId {
        CLOCK_INPUT,
        RESET_INPUT,
        RETURN_INPUT,
        FX_RETURN_INPUT,
        A_INPUT,
        B_INPUT,
        PLAY_INPUT,
        INPUTS_LEN
    };
    enum OutputId {
        TRIGGERS_OUTPUT,
        VOICES_OUTPUT,
        AUDIO_OUTPUT,
        FX_GATES_OUTPUT,
        FX_SEND_OUTPUT,
        A_OUTPUT,
        B_OUTPUT,
        OUTPUTS_LEN
    };
    enum LightId { LIGHTS_LEN };
    enum Holder : uint8_t {
        MOUSE = 1,
        KEYBOARD = 2,
        LATCH = 4,
        SPACE = 8
    };  // SPACE: play held by the space bar

    // ---- Shared between threads: atomics, and the handoff.hpp schemes. ----
    std::atomic<int> fixtureWanted{-1};     // -1: the instrument; otherwise the self-test's fixture
    std::atomic<int32_t> returnChosen{-1};  // D62 item 3: -1 "As the cable carries", else a mask
    // §16 (D84): the menu's "Reduced motion" for the display's weave: the shuttle jumps and
    // nothing flashes. Rack has no setting of its own to follow, as a browser has. In the patch.
    std::atomic<bool> stillWeave{false};
    // D227: the menu's scale for slider A of the two tones (pi::scaleOf), kept with the patch; and the
    // note slider A's cap stands on, or -1 where it stands at the parameter, which keeps what the
    // hand gave it.
    std::atomic<uint32_t> scale{0};
    std::atomic<int32_t> capNote{-1};
    // ABI 15 (D64 item 2, D100 item 6): the menu's "CLOCK: one edge a beat": a patched CLOCK is
    // SOURCE 2, as a clock module's x1 output pulses. In the patch as "clockBeat"; Initialize
    // clears it.
    std::atomic<bool> clockBeat{false};
    std::atomic<int32_t> aChosen{-1}, bChosen{-1};  // the same for A IN and B IN (D76 item 4)
    // D88 item 1: each effect's setting, as pi::FxSettings's two masks (the effects that are
    // Rack's; of those, the ones in place of the dry). All Ours at first. In the patch.
    std::atomic<uint32_t> fxRack{0}, fxInPlace{0};
    std::atomic<int> loopWanted{LOOP_NONE};  // a loop self-test (selftest.sh), or none
    // D120: the ROUTE masks last sent (sounds, effects, A, B, inserts), for the source marks the
    // drawing thread draws. Written only when one changes.
    std::atomic<uint32_t> routeShown[5];
    std::atomic<bool> sliderHeld[2];  // a pointer is on the slider: its cap does not follow
    // §20 (D193): how many drags of the slider have ended. A count, not a flag, so that a drag
    // shorter than the audio thread's scan is not missed; that thread reads it before the value.
    std::atomic<uint32_t> sliderEnds[2];
    std::atomic<bool> freshWanted{false};  // Rack's Initialize: an empty beat
    std::atomic<uint32_t> passed{0}, failed{0}, aborted{0}, viewsHeld{0}, viewsNot{0}, dropped{0},
        published{0}, loadsOk{0}, loadsRefused{0}, lastRate{0}, peakMillivolts{0}, notFinite{0},
        pulses{0}, returnFrames{0}, loadsTaken{0}, gatesHeld{0}, gatesNot{0}, loopPassed{0},
        loopFailed{0}, loopHeld{0}, loopNot{0}, loopActed{0};
    std::atomic<int> testedFixture{-1}, testedEdges{0};
    char firstMismatch[900] = {};  // written once by the audio thread, read when the module goes
    std::atomic<bool> haveMismatch{false};
    pi::Shared<Snap> saved;    // audio thread writes; the saving and drawing threads read, in turn
    pi::Latest<Snap> inbox;    // Rack's loading thread writes; audio thread reads
    pi::Latest<View> viewOut;  // audio thread writes; the drawing thread reads
    pi::Queue<pi_cmd, 64> menu;  // the menu's edits (VOICE, FIRE), in order, to the audio thread
    // Saving while playing (ENGINE.md §21; pi::SaveGate): the audio thread saves at most four
    // times a second. So that a patch saved between two of those saves still holds the last move,
    // dataToJson, when the engine holds a move not yet saved (`unsaved`), steps `saveAsk` and waits
    // (50 ms at most) until the audio thread hands that count back in `saveDone`, which it does on
    // its next frame, after saving.
    std::atomic<uint32_t> saveAsk{0}, saveDone{0}, savesAsked{0};
    std::atomic<uint32_t> asksAnswered{0},
        asksLate{0};  // for the log: asks answered in time, and not
    std::atomic<bool> unsaved{false};
    std::atomic<uint32_t> patternShown{
        0};  // the view's pattern, chain and used, for the log (report)

    // ---- Rack's other threads only. ----
    uint8_t holders[23] = {};  // who holds each key down (Holder bits)
    uint32_t latched = 0;  // keys latched by Shift (D61, D113); fx stays until the next one (D78)
    // `pattern` (D222): when it went down, whether a pattern has been pressed since, and whether function
    // or write was down first, which is the chord and as it was before D222.
    double patternAt = 0;
    bool patternUsed = false, patternChord = false;
    std::atomic<double> stoppedAt{-1};  // a self-test's clock
    std::vector<uint8_t> pendingLoad;   // the last snapshot a patch gave, until a save holds it
    uint32_t loadsAsked = 0;
    // The bank (docs/BANK.md; D142, proposed): the beat a new module opens on, read in the
    // constructor beside the starter pack and queued in onAdd, unless dataFromJson came first, as
    // it does for a module from a patch, a duplicate, a paste or a preset: those keep their own.
    std::vector<uint8_t> defaultText,
        defaultBeat;  // the file's text, and pib_read's snapshot (for the report)
    std::string defaultFile, defaultWhy;
    bool defaultWanted = true;
    std::atomic<int> openedNew{
        0};  // 0: not new; 1: new, the bank's first beat queued; 2: new, and it did not open

    // ---- The audio thread's own. ----
    // Every host's room for the engine is 32 KiB since ABI 16 (ENGINE.md §21, D133 item 1: sixteen
    // patterns, about 24 KB); it was 4 KiB, for 3 696 bytes, until then.
    alignas(16) uint8_t mem[32768];
    std::vector<int16_t>
        pack[PI_TRACKS];  // read once, before any audio; never changed (pi_set_sample)
    int packLoaded = 0;
    pi_engine* e = nullptr;
    pi::Jacks jacks;
    uint32_t routeSent[5] =
        {};  // the masks ROUTE last gave the core (§19): sounds, effects, A, B, inserts
    float sendStep = 500.f / 48000.f;  // FX SEND's ramp a frame: pi::rampStep at the rate
    // ABI 12 (ENGINE.md §18, designed 2026-11-24): effect 4's line for each engine, the
    // module's own and the self-test's second. Sized in onSampleRateChange, which Rack calls
    // with the engine locked when the rate changes and when the module is added (the SDK's
    // Module.hpp says both), so never in process(); only ever grown, so a rate change back
    // down allocates nothing. Lent after every pi_init and every rate change (lend()).
    std::vector<float> line, line2;
    // The loop self-tests: a second engine, given what the module's own cables should carry.
    alignas(16) uint8_t mem2[32768];
    pi_engine* shadow = nullptr;
    int loop = LOOP_NONE;
    bool loopRunning = false, loopBad = false;
    uint64_t loopFrame = 0;
    uint32_t loopStep = 0, loopActedPass = 0, fires1 = 0;
    uint32_t writtenPulses = 0;  // "written": pulses on TRIGGERS this pass
    bool writtenHigh = false;
    float prevVoices[PI_TRACKS] = {}, prevSend[PI_TRACKS] = {}, prevA[PI_TRACKS] = {},
          prevB[PI_TRACKS] = {};
    float shadowIo[PI_AUDIO_LOOP_SLIDERS] =
        {};                 // the shadow's frame, kept until the outputs are written
    pi::Jacks shadowJacks;  // FX SEND as jacks.hpp makes it from the shadow's frame
    float shadowSend[PI_TRACKS] = {};
    dsp::SchmittTrigger clockTrig, resetTrig;
    pi::PlayIn playIn;          // D138: PLAY in's rule (jacks.hpp)
    uint32_t gateFrames = 480;  // 10 ms at the rate: a PLAY in high this long or longer is a gate
    // The play self-test (selftest.sh, D138): every module with PLAY patched counts its starts
    // and steps, and a sum of each step's engine frame and number, so modules run from one
    // signal can be compared. Logged when the module goes.
    std::atomic<bool> playTested{false};
    std::atomic<uint32_t> playStarts{0}, playSteps{0};
    std::atomic<uint64_t> playSum{0};
    bool wasPlaying = false;
    // The pattern self-tests ("reset", "save"; patternLoop). The save test's second thread plays
    // Rack's saving thread (saveTester), started only by a patch that names the loop "save".
    uint64_t resetArmed = 0, saveLast = 0, saveClosest = ~uint64_t(0),
             saveClosestSent = ~uint64_t(0);
    uint32_t savePubSeen = 0, saveAskedSeen = 0, saveWait = 0, truthLen = 0;
    uint8_t truth[PI_SNAPSHOT_SIZE];
    std::atomic<int> saveTest{0};
    std::atomic<uint32_t> saveThrottled{0}, saveFramesRun{0}, saveClosestShown{0xffffffffu},
        saveHeld{0}, saveNot{0};
    std::atomic<bool> testerStop{false};
    pi::ScaleIn scaleIn;                  // A IN's two tones, held to the scale
    uint32_t scaleGiven = 0;              // "scale": the patch's, put back at each pass
    std::atomic<bool> scaleKeeps{false};  // "scale": it went into a patch's data and came back
    std::thread tester;
    // A beat file fixture's self-test (issue 142; beatTester): the audio thread asks for the beat,
    // the second thread opens it as the menu would.
    int beatStage = 0;
    uint32_t beatLoadsSeen = 0, beatSnapLen = 0;
    uint8_t beatSnap[PI_SNAPSHOT_SIZE];
    std::atomic<uint32_t> beatAsk{0}, beatOpened{0}, beatOpenNot{0}, beatRefusedHeld{0},
        beatRefusedNot{0}, beatSavedSame{0}, beatSavedNot{0};
    char beatWhy[400] =
        {};  // the refusals' words, for the log; written by beatTester, read when it has stopped
    uint32_t rate = 0, sinceReset = 0xffffffffu, generation = 0, sincePublish = 0;
    int sourceSent = -1;  // the clock source last sent (pi::source); -1 sends it on the next frame
    bool keyDown[23] = {};                    // what the core was last told of each key
    uint32_t sliderSent[2] = {32768, 32768};  // the value each slider parameter last had
    uint32_t endsSeen[2] = {0, 0};            // the drags' ends the core was told of (D193)
    float sliderSeen[2] = {32768.f,
                           32768.f};  // the same, as the float last read: rounded only on a change
    uint32_t hand[2] = {32768,
                        32768};  // §20: where the hand left each slider; the cap unless bpm is held
    bool reseat = true;  // after a load or a fresh engine: the hand is what the next view shows
    uint8_t handOf = 0;  // §20 (D194): the sound `hand` is about; another chosen reseats it
    uint32_t capAt[2] = {32768, 32768};  // where a cap was last put, by a hand or the module
    // §20 (D194), for Rack's MIDI-Map, which writes its controller's value again every 32 frames
    // whether it moved or not (R182): what the slider was at when the module moved it, or -1 when
    // the last to move it was a hand. That value again is not a move.
    float before[2] = {-1.f, -1.f};
    // §20 (D199): a slider moved by nothing that holds it, while write mode records and write is not
    // down, is let go once a step has arrived since. -1: none; -2: moved; else the step it was in.
    int64_t loose[2] = {-1, -1};
    bool looseEnd[2] = {false, false};
    float rateSeen = 0.f;
    uint32_t msFrames = 48;  // 1 ms at the rate: a trigger's length, and RESET's mask on CLOCK
    uint32_t viewFrames =
        800;  // a sixtieth of a second at the rate: the view's longest gap while playing
    uint32_t scanFrame = 0;  // D99: the module's own frame count, stepped every frame (pi::scans)
    uint32_t frames = 0, droppedSeen = 0, notFiniteSeen = 0, returnFramesSeen = 0;
    bool viewNow = true;  // something may have moved the view: read it this frame
    bool firstFrame = true, mustPublish = true;
    pi::SaveGate saveGate;        // §21: at most four saves a second, the last move always
    uint32_t saveFrames = 12000;  // a quarter of a second at the rate
    uint32_t saveDoneSent = 0;    // the last ask handed back
    bool unsavedSent = false;     // what `unsaved` was last set to
    uint8_t view[PI_VIEW_SIZE] = {}, shownView[PI_VIEW_SIZE] = {};
    bool viewEverShown = false;
    // The self-test's place in its fixture (the Probe's scheme; fixtures/README.md).
    int fixture = -1;
    bool running = false, edgesRun = false, mismatch = false;
    uint32_t m = 0, got = 0, viewAt = 0;
    uint64_t frameInRun = 0, nextStep = 0, anchor = 0, anchorStep = 0, stepStart = 0;
    struct Press {
        uint32_t param;
        float value;
        bool end;            // not a value: the slider `param` let go (format 8)
        const FixCmd* cell;  // nor a parameter: a cell (format 9), or format 10's three
    };
    Press presses[64];
    uint32_t npresses = 0, pressed = 0;
    // Issue 59: when a self-test's module stops being judged (testOver, below). The ports that
    // have carried a cable, a bit each (inputs, then outputs); the frame a cable went, and the
    // frames the engine ran the module after it, for the log.
    uint32_t portsSeen = 0;
    bool testEnded = false;
    std::atomic<int64_t> endedAt{-1};
    std::atomic<uint32_t> endedFrames{0};

    Rhythm() {
        config(PARAMS_LEN, INPUTS_LEN, OUTPUTS_LEN, LIGHTS_LEN);
        leftExpander.producerMessage = &driven[0][0];
        leftExpander.consumerMessage = &driven[0][1];
        rightExpander.producerMessage = &driven[1][0];
        rightExpander.consumerMessage = &driven[1][1];
        for (int k = 0; k < 16; k++) configButton(KEY_PARAMS + k, string::f("Key %d", k + 1));
        for (int k = 0; k < 7; k++) configButton(KEY_PARAMS + 16 + k, FN_NAMES[k]);
        // 0 to 65535, the core's own units, so a value goes in and comes back exactly; shown in %.
        for (int s = 0; s < 2; s++) {
            ParamQuantity* q = configParam(SLIDER_A + s, 0.f, 65535.f, 32768.f,
                                           s ? "Slider B" : "Slider A", "%", 0.f, 100.f / 65535.f);
            q->snapEnabled = true;
            q->randomizeEnabled =
                false;  // the core decides what a slider sets; a random one would edit the beat
            q->smoothEnabled = false;
            sliderHeld[s] = false;
            sliderEnds[s] = 0;
        }
        for (std::atomic<uint32_t>& r : routeShown) r = 0;
        configInput(CLOCK_INPUT, "Clock");
        configInput(RESET_INPUT, "Reset");
        configInput(RETURN_INPUT,
                    "Return (sixteen channels: each takes its sound's place in the mix)");
        configInput(FX_RETURN_INPUT,
                    "FX return (every channel summed into the mix, before the volume: send it "
                    "fully wet, or set the effect to in place of the dry)");
        configInput(A_INPUT, "Slider A (sixteen channels, 0 to 10 V: read as each sound is hit)");
        configInput(B_INPUT, "Slider B (sixteen channels, 0 to 10 V: read as each sound is hit)");
        configOutput(TRIGGERS_OUTPUT, "Triggers (sixteen channels, one a sound)");
        configOutput(VOICES_OUTPUT, "Voices (sixteen channels, one a sound, before the volume)");
        configOutput(AUDIO_OUTPUT, "Audio");
        configOutput(FX_GATES_OUTPUT,
                     "FX gates (sixteen channels: 10 V while that effect is heard)");
        configOutput(FX_SEND_OUTPUT,
                     "FX send (sixteen channels, one an effect: the sounds through the effects "
                     "while that effect is heard)");
        configOutput(A_OUTPUT,
                     "Slider A (sixteen channels, 0 to 10 V: what each sound was last hit with)");
        configOutput(B_OUTPUT,
                     "Slider B (sixteen channels, 0 to 10 V: what each sound was last hit with)");
        configInput(PLAY_INPUT,
                    "Play (presses play: a gate plays while high and stops when it goes low; a "
                    "trigger toggles)");
        if (pi_abi_version() != PI_ABI_VERSION || pi_size() > sizeof mem) {
            WARN("Pocket Instruments: the core is not the one this plugin was built for");
            return;
        }
        loadPack();
        e = pi_init(mem, sizeof mem, 48000, SEED);
        givePack();
        // D142: two small files read here, on the thread that builds the module, as the pack is
        // above; nothing is queued until onAdd. Every module reads it; only a new one uses it.
        BankBeat b = bankBeat(bankFolder(), 1);
        defaultText = b.text;
        defaultBeat = b.snap;
        defaultFile = b.file;
        defaultWhy = b.why;
    }

    // D142 (proposed): a module added with no data at all, as Rack's module browser adds one,
    // opens on the bank's first beat. The SDK's Module.hpp: dataFromJson is "Not called if 'data'
    // property is not present", and onAdd is "Called after adding the module to the Engine". A
    // patch, a duplicate, a paste and a preset carry data, so dataFromJson clears defaultWanted
    // before this; and should Rack ever call them in the other order, the saved snapshot is
    // queued after the default and the last load wins. The text read in the constructor goes
    // through openBeat, the menu's Open: pib_read (microseconds, no file: onAdd runs with the
    // engine locked) and the ordinary queued load, which the audio thread takes between frames.
    void onAdd(const AddEvent& ev) override {
        Module::onAdd(ev);
        if (!defaultWanted) return;
        defaultWanted = false;
        uint32_t own = 0;
        std::string why = defaultWhy.empty() ? openBeat(defaultText, own) : defaultWhy;
        openedNew = why.empty() ? 1 : 2;
        if (!why.empty()) {
            defaultWhy = why;
            WARN(
                "Pocket Instruments: a new Rhythm module starts empty: the bank's first beat did "
                "not open: %s",
                why.c_str());
        }
    }

    ~Rhythm() {
        testerStop = true;
        if (tester.joinable()) tester.join();
        std::lock_guard<std::mutex> nobody(besideTurn());  // a self-test beside us has let go
        report("removed");
    }

    // "save", Rack's saving thread's half (patternLoop): every 370 ms, once the drag has run a
    // second, stop it, take the patch's snapshot from dataToJson as Rack would, and hold it to the
    // one the audio thread saves a tenth of a second later, with nothing moved between.
    void saveTester() {
        auto waitFor = [&](int phase) {
            for (int ms = 0; ms < 2000 && !testerStop.load(); ms++) {
                if (saveTest.load(std::memory_order_acquire) == phase) return true;
                std::this_thread::sleep_for(std::chrono::milliseconds(1));
            }
            return false;
        };
        while (!testerStop.load()) {
            std::this_thread::sleep_for(std::chrono::milliseconds(370));
            if (testerStop.load() ||
                saveFramesRun.load(std::memory_order_relaxed) < lastRate.load())
                continue;
            saveTest.store(1, std::memory_order_release);
            if (!waitFor(2)) break;
            std::vector<uint8_t> got;
            json_t* root = dataToJson();
            if (json_t* j = json_object_get(root, "snapshot")) {
                try {
                    got = string::fromBase64(json_string_value(j) ? json_string_value(j) : "");
                } catch (const std::exception&) {
                }
            }
            json_decref(root);
            saveTest.store(3, std::memory_order_release);
            if (!waitFor(4)) break;
            bool same =
                got.size() == truthLen && truthLen && !std::memcmp(got.data(), truth, truthLen);
            (same ? saveHeld : saveNot)++;
            saveTest.store(0, std::memory_order_release);
        }
    }

    // A beat file fixture, Rack's other thread's half (issue 142): each time the audio thread asks,
    // open two refused files, which must change nothing (no load asked), then the fixture's beat
    // file; and once the pass plays from it, save the beat again through saveBeat, which must give
    // the file's canonical text (pib_write of pib_read: docs/BEAT.md, "Canonical form").
    void beatTester(int fx) {
        const char* t = beatText(FIXTURES[fx].beat);
        std::vector<uint8_t> text =
            t ? std::vector<uint8_t>(t, t + std::strlen(t)) : std::vector<uint8_t>();
        // Issue 164: a fixture whose beat is the bank's own file (../beats/<file>, beat-amen-break)
        // is read from the bank as this plugin carries it (res/beats/), as the Beat menu reads it.
        if (!std::strncmp(FIXTURES[fx].beat, "../beats/", 9))
            readAll(bankFolder() + "/" + (FIXTURES[fx].beat + 9), text);
        std::string newer(text.begin(), text.end()), broken = newer;
        size_t v = newer.find("beat 1");
        if (v != std::string::npos) newer[v + 5] = '2';  // a newer beat: refused by name
        broken += "\nwobble 3\n";                        // an unknown word: refused with its line
        std::vector<uint8_t> canon(PIB_TEXT_MAX), snap(PIB_SNAPSHOT_MAX);
        int32_t ns = pib_read(text.data(), uint32_t(text.size()), snap.data(),
                              uint32_t(snap.size()), nullptr, nullptr, 0);
        int32_t nc =
            ns > 0 ? pib_write(snap.data(), uint32_t(ns), 0, canon.data(), uint32_t(canon.size()))
                   : -1;
        canon.resize(nc > 0 ? size_t(nc) : 0);
        uint32_t seen = 0;
        while (!testerStop.load()) {
            std::this_thread::sleep_for(std::chrono::milliseconds(2));
            uint32_t a = beatAsk.load(std::memory_order_acquire);
            if (a == seen) continue;
            seen = a;
            uint32_t own = 0, before = loadsAsked;
            std::string w1 = openBeat(std::vector<uint8_t>(newer.begin(), newer.end()), own);
            std::string w2 = openBeat(std::vector<uint8_t>(broken.begin(), broken.end()), own);
            bool refused = !w1.empty() && !w2.empty() && loadsAsked == before;
            (refused ? beatRefusedHeld : beatRefusedNot)++;
            if (!beatWhy[0])
                std::snprintf(beatWhy, sizeof beatWhy, "\"%s\" and \"%s\"", w1.c_str(), w2.c_str());
            std::string w = openBeat(text, own);
            (w.empty() && own == 0 ? beatOpened : beatOpenNot)++;
            if (!w.empty()) continue;
            std::this_thread::sleep_for(std::chrono::milliseconds(300));  // the pass plays from it
            std::vector<uint8_t> again;
            std::string ws = saveBeat(again);
            (ws.empty() && !canon.empty() && again == canon ? beatSavedSame : beatSavedNot)++;
        }
    }

    // The bank's self-test (selftest.sh, a module whose data says "bankTest"; issue 164), doing
    // what Rack's UI thread does: each of the bank's beats loaded through loadFromBank, as the Beat
    // menu loads it, must become the module's beat, pib_read of its file byte for byte; then what
    // Edit, Undo does (the module's data from before the load, through dataFromJson) must bring
    // the beat before back. A broken bank changes nothing and says why. Initialize (onReset's own
    // part, initialize()) gives the empty beat, the one this module began with.
    std::atomic<uint32_t> bankSame{0}, bankNot{0}, bankUndone{0}, bankUndoNot{0}, bankBrokenHeld{0},
        bankBrokenNot{0}, bankEmptied{0}, bankEmptyNot{0};
    char bankWhy[300] = {};
    std::vector<uint8_t>
    settled() {  // the module's saved beat once the last load asked for is in it
        for (int ms = 0; ms < 3000 && !testerStop.load(); ms++) {
            uint32_t loads = 0;
            if (!newest(&loads).empty() && loads >= loadsAsked && loadsTaken.load() >= loadsAsked) {
                std::this_thread::sleep_for(
                    std::chrono::milliseconds(300));  // a save made after the load
                return newest();
            }
            std::this_thread::sleep_for(std::chrono::milliseconds(1));
        }
        return {};
    }
    void bankTester() {
        for (int ms = 0; ms < 5000 && !testerStop.load() && !(lastRate.load() && published.load());
             ms++)
            std::this_thread::sleep_for(std::chrono::milliseconds(1));
        std::vector<uint8_t> empty = settled();
        std::string dir = bankFolder();
        int count = int(bankOrder(dir).size());
        for (int n = 1; n <= count && !testerStop.load(); n++) {
            std::vector<uint8_t> before = settled();
            // The module's data as the menu's ModuleChange keeps it (its oldModuleJ's "data", which
            // loadFromBank takes). Undo gives that JSON to the widget's fromJson, which gives its
            // "data" to dataFromJson; the whole Module::toJson and fromJson need Rack's UI thread (a
            // ParamQuantity reads APP), so this thread takes the data part, the only part a beat is in.
            json_t* oldJ = nullptr;
            std::string said, why = loadFromBank(dir, n, said, &oldJ);
            (why.empty() && settled() == bankBeat(dir, n).snap ? bankSame : bankNot)++;
            if (oldJ) {
                dataFromJson(oldJ);
                json_decref(oldJ);
            }
            (settled() == before ? bankUndone : bankUndoNot)++;
            if (why.empty()) loadFromBank(dir, n, said);  // and Redo: the next one replaces it
        }
        // A broken bank: a file the reader refuses, and a folder with no bank.txt.
        std::string broken = asset::user("pi-rhythm-broken-bank");
        system::createDirectories(broken);
        std::ofstream(broken + "/bank.txt") << "broken.beat\n";
        std::ofstream(broken + "/broken.beat") << "pocket-instruments beat 1\ntempo 999\n";
        std::vector<uint8_t> before = settled();
        uint32_t asked = loadsAsked;
        std::string said, w1 = loadFromBank(broken, 1, said),
                          w2 = loadFromBank(broken + "/none", 1, said);
        (!w1.empty() && !w2.empty() && loadsAsked == asked && settled() == before
             ? bankBrokenHeld
             : bankBrokenNot)++;
        std::snprintf(bankWhy, sizeof bankWhy, "\"%s\" and \"%s\"", w1.c_str(), w2.c_str());
        // Initialize, after a bank beat: empty again.
        loadFromBank(dir, 1, said);
        std::vector<uint8_t> loaded = settled();
        // Initialize (D142 item 4): onReset's own part, which empties the beat; Module::onReset,
        // which sets the parameters back, needs Rack's UI thread, and holds no beat.
        initialize();
        // The empty beat is in the module's save once the audio thread has made one after the new
        // engine, and it saves at most once in a quarter second of the engine's own frames (§21).
        // So this waits for that save and not for the clock: until 2026-12-04 it slept 400 ms and
        // looked once, and a headless Rack with no audio device, at four tenths of the clock on a
        // macOS runner, had not yet saved (0.25 s of frames less the 0.3 s settled() slept is
        // 325 ms there at 40% and over 400 ms under 36%: "Initialize emptied it 0 times, 1 not",
        // one run in twelve on mac-x64). Five seconds is a ceiling for an engine that never saves,
        // not a pace. The beat before must be the bank's, so an empty save is Initialize's doing.
        bool emptied = false;
        for (int ms = 0; ms < 5000 && !emptied && !testerStop.load(); ms++) {
            emptied = !freshWanted.load() && newest() == empty;
            if (!emptied) std::this_thread::sleep_for(std::chrono::milliseconds(1));
        }
        (!empty.empty() && loaded != empty && emptied ? bankEmptied : bankEmptyNot)++;
    }

    // The link's self-test (selftest.sh, a module whose data has "linkTest"; issue 7, D145 item 2),
    // doing what Copy and Paste beat link do but for the clipboard and the dialogs, which need
    // Rack's UI (a self-test thread has no APP). Its links come from selftest.sh, made by
    // harness/links.mjs: the fixture's Amen link (Node's zlib) and the page's (web/pi_beat.wasm).
    // Each pasted through openLink must become the bank's Amen, pib_read of its file byte for byte;
    // what Edit, Undo does (the data kept, through dataFromJson) must bring the beat before back;
    // pasted again and copied through linkBeat, the link must be the page's byte for byte. Every
    // designed refusal must change nothing, keep nothing and say the crate's words; a key in `own`
    // is named; over 2 000 characters the copy warns.
    struct LinkCase {
        std::string name, link, msg;
        int32_t code;
    };
    std::string linkPage, linkFixture, linkOwn;
    std::vector<LinkCase> linkRefusals;
    std::atomic<uint32_t> linkPasted{0}, linkPasteNot{0}, linkUndone{0}, linkUndoNot{0},
        linkCopied{0}, linkCopyNot{0}, linkRefusedHeld{0}, linkRefusedNot{0};
    std::atomic<bool> linkOwnNamed{false}, linkLongWarned{false}, linkTested{false};
    std::string linkCopiedText, linkSaid, linkWhy;
    void linkTester() {
        for (int ms = 0; ms < 5000 && !testerStop.load() && !(lastRate.load() && published.load());
             ms++)
            std::this_thread::sleep_for(std::chrono::milliseconds(1));
        std::string dir = bankFolder();
        std::vector<uint8_t> want;
        std::vector<std::string> order = bankOrder(dir);
        for (size_t i = 0; i < order.size(); i++)
            if (order[i] == "amen-break.beat") want = bankBeat(dir, int(i) + 1).snap;
        for (const std::string& l : {linkFixture, linkPage}) {
            std::vector<uint8_t> before = settled();
            json_t* oldJ = nullptr;
            uint32_t own = 0;
            int32_t code = 0;
            std::string said, why = openLink(l, own, said, code, &oldJ);
            (why.empty() && !want.empty() && settled() == want ? linkPasted : linkPasteNot)++;
            if (why.empty())
                linkSaid = said;
            else
                linkWhy = why;
            if (oldJ) {  // Edit, Undo: the module's data from before, as the menu's ModuleChange keeps it
                dataFromJson(oldJ);
                json_decref(oldJ);
            }
            (settled() == before ? linkUndone : linkUndoNot)++;
            openLink(l, own, said, code);  // and Redo
            settled();
            std::string copied, whole;
            std::string w = linkBeat(copied, whole);
            (w.empty() && copied == linkPage ? linkCopied : linkCopyNot)++;
            linkCopiedText = copied;
        }
        std::string said, refusedSaid;
        for (const LinkCase& c : linkRefusals) {
            std::vector<uint8_t> before = settled();
            uint32_t asked = loadsAsked, own = 7;
            int32_t code = 0;
            json_t* kept = nullptr;
            std::string why = openLink(c.link, own, said, code, &kept);
            std::string words = refusedWords(why, code);
            bool newerWords =
                (code == PIB_ERR_NEWER) == (words.find("Update the plugin.") != std::string::npos);
            bool held = why == c.msg && code == c.code && !kept && loadsAsked == asked &&
                        settled() == before && newerWords;
            (held ? linkRefusedHeld : linkRefusedNot)++;
            if (!held) refusedSaid += c.name + ": \"" + why + "\" (" + std::to_string(code) + "); ";
            if (kept) json_decref(kept);
        }
        if (!refusedSaid.empty()) linkWhy += refusedSaid;
        uint32_t own = 0;
        int32_t code = 0;
        openLink(linkOwn, own, said, code);
        linkOwnNamed =
            own == 1u << 8 &&
            ownWords(own) == "Key 9 used its writer's own sample; playing the starter pack's.\n";
        linkLongWarned = copyWords(std::string(LINK_LONG, 'x'), "w").empty() &&
                         copyWords(std::string(LINK_LONG + 1, 'x'), "w")
                                 .find("This link is long (2001 characters).") != std::string::npos;
        linkTested = true;
    }

    // As the Probe: res/samples/ in the plugin, in tracks.txt's order (D50).
    void loadPack() {
        std::ifstream list(asset::plugin(pluginInstance, "res/samples/tracks.txt"));
        std::string name;
        for (uint32_t t = 0; t < PI_TRACKS && std::getline(list, name); t++) {
            std::ifstream f(asset::plugin(pluginInstance, "res/samples/" + name + ".s16"),
                            std::ios::binary);
            std::vector<char> bytes((std::istreambuf_iterator<char>(f)),
                                    std::istreambuf_iterator<char>());
            pack[t].resize(bytes.size() / 2);
            std::memcpy(pack[t].data(), bytes.data(), pack[t].size() * 2);
            if (!pack[t].empty()) packLoaded++;
        }
        if (packLoaded != int(PI_TRACKS))
            WARN("Pocket Instruments: %d of 16 samples found; the rest play their code voices",
                 packLoaded);
    }
    void givePack() { givePack(e); }

    // ABI 12: lend `to` its line, if the vector is already long enough for `at` (it is, once
    // Rack has told the module its rate). A line too short is never lent: effect 4 then has
    // no sound of the core's, as before ABI 12.
    void lend(pi_engine* to, std::vector<float>& l, uint32_t at) {
        if (to && at && l.size() >= pi_delay_frames(at))
            pi_set_delay(to, l.data(), uint32_t(l.size()));
    }

    void onSampleRateChange(const SampleRateChangeEvent& ev) override {
        Module::onSampleRateChange(ev);
        size_t need = pi_delay_frames(uint32_t(std::lround(ev.sampleRate)));
        // Growing moves the floats: process() lends again before its next pi_process, because
        // the same event changes the rate it reads (or the engine was never lent the old ones).
        if (line.size() < need) line.assign(need, 0.f);
        if (line2.size() < need) line2.assign(need, 0.f);
    }
    void givePack(pi_engine* to) {
        for (uint32_t t = 0; t < PI_TRACKS; t++)
            if (!pack[t].empty()) pi_set_sample(to, t, pack[t].data(), uint32_t(pack[t].size()));
    }

    void report(const char* when) {
        int fx = testedFixture.load();
        INFO(
            "Pocket Instruments rhythm (%s): fixture %s%s: %u passes matched, %u did not, %u cut "
            "short, %u views held, %u not; "
            "rate %u Hz, %u events dropped, %u snapshots published, %u loaded, %u refused; audio "
            "peak %.2f V, %u samples not finite, "
            "%u trigger pulses, %u frames with RETURN; %u gates held, %u not; loop %s%s%s: %u "
            "passes held to the core, %u not, %u frames "
            "the same, %u not, %u where the loop was heard; %d of 16 samples found",
            when, fx >= 0 ? FIXTURES[fx].name : "none",
            fx >= 0 ? (testedEdges.load() ? " on edges" : " on the table") : "", passed.load(),
            failed.load(), aborted.load(), viewsHeld.load(), viewsNot.load(), lastRate.load(),
            dropped.load(), published.load(), loadsOk.load(), loadsRefused.load(),
            peakMillivolts.load() / 1000.0, notFinite.load(), pulses.load(), returnFrames.load(),
            gatesHeld.load(), gatesNot.load(),
            LOOP_NAMES[clamp(loopWanted.load(), 0, int(LOOP_LAST))],
            loopWanted.load() == LOOP_FX ? string::f(" effect %d ", fxLoopEffect()).c_str() : "",
            loopWanted.load() == LOOP_FX ? fxLoopCase() : "", loopPassed.load(), loopFailed.load(),
            loopHeld.load(), loopNot.load(), loopActed.load(), packLoaded);
        if (haveMismatch.load())
            INFO("Pocket Instruments rhythm: first mismatch: %s", firstMismatch);
        // ABI 16 (§21): the patterns the view last showed, and the saves.
        uint32_t ps = patternShown.load();
        INFO(
            "Pocket Instruments rhythm patterns (%s): module %lld: pattern %u, chain length %u, "
            "used %04x; %u saves, %u asked by a "
            "patch save (%u answered in time, %u not); save loop: %u saves not asked in %u frames, "
            "closest %u frames apart; %u patch saves held the last move, %u not",
            when, (long long)id, (ps & 0xff) + 1, ps >> 8 & 0xff, ps >> 16, published.load(),
            savesAsked.load(), asksAnswered.load(), asksLate.load(), saveThrottled.load(),
            saveFramesRun.load(), saveClosestShown.load(), saveHeld.load(), saveNot.load());
        if (fx >= 0 &&
            FIXTURES[fx].beat[0])  // issue 142: the beat file opened through the module's own path
            INFO(
                "Pocket Instruments rhythm beat (%s): %s%s: %s opened %u times, %u not; %u pairs "
                "of refused files changed "
                "nothing, %u did; saved again %u times as its canonical text, %u not; refused with "
                "%s",
                when, FIXTURES[fx].name, testedEdges.load() ? " on edges" : " on the table",
                FIXTURES[fx].beat, beatOpened.load(), beatOpenNot.load(), beatRefusedHeld.load(),
                beatRefusedNot.load(), beatSavedSame.load(), beatSavedNot.load(),
                beatWhy[0] ? beatWhy : "nothing");
        // Issue 164 (D142, proposed): a new module, and whether its beat is the bank's first now.
        if (int o = openedNew.load()) {
            std::vector<uint8_t> s = newest();
            bool same = !defaultBeat.empty() && s == defaultBeat;
            INFO("Pocket Instruments rhythm bank (%s): module %lld: new: %s", when, (long long)id,
                 o == 1 ? string::f("opened on the bank's first beat, %s, %zu bytes; the module's "
                                    "beat is it: %s",
                                    defaultFile.c_str(), defaultBeat.size(), same ? "yes" : "no")
                              .c_str()
                        : string::f("started empty: the bank's first beat did not open: %s; the "
                                    "module's beat is empty: %s",
                                    defaultWhy.c_str(),
                                    !s.empty() && u16(s.data(), 92) == 0 ? "yes" : "no")
                              .c_str());
        }
        if (bankSame.load() + bankNot.load())
            INFO(
                "Pocket Instruments rhythm bank test (%s): module %lld: %u beats loaded as their "
                "files, %u not; %u undone to the beat before, %u not; "
                "a broken bank changed nothing %u times, %u did (%s); Initialize emptied it %u "
                "times, %u not",
                when, (long long)id, bankSame.load(), bankNot.load(), bankUndone.load(),
                bankUndoNot.load(), bankBrokenHeld.load(), bankBrokenNot.load(), bankWhy,
                bankEmptied.load(), bankEmptyNot.load());
        if (linkTested.load()) {  // issue 7: the link through the module's own two calls
            INFO(
                "Pocket Instruments rhythm link test (%s): module %lld: %u links pasted as the "
                "bank's file, %u not; %u undone to the beat before, %u not; "
                "%u copied as the page's link, %u not; %u refused links changed nothing, %u did; "
                "own named key 9: %s; the long warning over 2000 "
                "characters: %s; said \"%s\"%s%s",
                when, (long long)id, linkPasted.load(), linkPasteNot.load(), linkUndone.load(),
                linkUndoNot.load(), linkCopied.load(), linkCopyNot.load(), linkRefusedHeld.load(),
                linkRefusedNot.load(), linkOwnNamed.load() ? "yes" : "no",
                linkLongWarned.load() ? "yes" : "no", linkSaid.c_str(),
                linkWhy.empty() ? "" : "; not as wanted: ", linkWhy.c_str());
            INFO("Pocket Instruments rhythm link (%s): module %lld: copied %s", when, (long long)id,
                 linkCopiedText.c_str());
        }
        if (playTested
                .load())  // D138: selftest.sh compares these between modules run from one signal
            INFO(
                "Pocket Instruments rhythm play (%s): module %lld: rate %u Hz, %u starts, %u "
                "steps, sum %016llx",
                when, (long long)id, lastRate.load(), playStarts.load(), playSteps.load(),
                (unsigned long long)playSum.load());
        // Issue 59: said in a line of its own, so the lines selftest.sh reads keep their form.
        if (endedAt.load() >= 0)
            INFO(
                "Pocket Instruments self-test (%s): Rhythm module %lld was judged until engine "
                "frame %lld, where a cable of its own was removed; the engine ran it %u frames "
                "more, not judged",
                when, (long long)id, (long long)endedAt.load(), endedFrames.load());
    }

    // Issue 59: a module under self-test is judged until one of its cables is removed. A
    // headless Rack has nobody to pull a cable, so one that goes is Rack closing the patch: it
    // removes the cables, then the modules one by one, and its engine runs blocks in between
    // (found 2026-11-27). A module judged on through that started a pass on its table clock and
    // was logged "on the table, 1 cut short", or was held to a loop its cables no longer made.
    // With a window a cable pulled by hand changes the test as it always did. True once over:
    // process() then does nothing more, so the tallies stay what they were with the cables in.
    // A module whose cable never came is not helped: it has no cable to lose, and says so.
    bool testOver(int64_t frame) {
        if (!testEnded) {
            uint32_t now = 0;
            for (int i = 0; i < INPUTS_LEN; i++) now |= uint32_t(inputs[i].isConnected()) << i;
            for (int o = 0; o < OUTPUTS_LEN; o++)
                now |= uint32_t(outputs[o].isConnected()) << (INPUTS_LEN + o);
            bool gone = (portsSeen & ~now) != 0;
            portsSeen |= now;
            if (!gone || !settings::headless) return false;
            testEnded = true;
            endedAt.store(frame, std::memory_order_relaxed);
        }
        endedFrames.store(endedFrames.load(std::memory_order_relaxed) + 1,
                          std::memory_order_relaxed);
        return true;
    }

    void noteMismatch(const char* fmt, const char* a, const char* b) {
        if (haveMismatch.load(std::memory_order_relaxed)) return;
        std::snprintf(firstMismatch, sizeof firstMismatch, fmt, a, b);
        haveMismatch = true;
    }

    // ---- Holding keys: Rack's other threads. A key is down while anything holds it. ----
    bool gridHeld() const {
        for (int j = 0; j < 16; j++)
            if (holders[j]) return true;
        return false;
    }
    void set(int k, uint8_t who, bool on) {
        holders[k] = on ? uint8_t(holders[k] | who) : uint8_t(holders[k] & ~who);
        params[KEY_PARAMS + k].setValue(holders[k] ? 1.f : 0.f);
    }
    double clock() const {
        double at = stoppedAt.load(std::memory_order_relaxed);
        return at < 0 ? system::getTime() : at;
    }
    bool chordDown() const { return holders[PI_KEY_FUNCTION] || holders[PI_KEY_WRITE]; }
    // `pattern` is on: down, and no chord's. Down by MIDI-Map too, which holds nothing here.
    bool patternOn() const {
        return (holders[PI_KEY_PATTERN] && !patternChord) ||
               gestured.load(std::memory_order_relaxed) != pi::GESTURE_NONE;
    }
    // D222, "finish": whoever holds `pattern`, it comes up.
    void finishPattern() {
        latched &= ~(1u << PI_KEY_PATTERN);
        holders[PI_KEY_PATTERN] = 0;
        params[KEY_PARAMS + PI_KEY_PATTERN].setValue(0.f);
    }
    void askBack() { escaped[LEFT] = escaped[RIGHT] = true; }
    bool choosing() const { return patternOn() || taker.armed().mode != pi::TAKING_NOTHING; }
    // sound, bpm, function or fx goes down: what is being chosen is finished, or a copy cancelled.
    void endChoosing(int k) {
        const uint32_t ENDS = pi::KeyTaker::OWN & ~(1u << PI_KEY_PATTERN);
        if (!(ENDS >> k & 1)) return;
        if (taker.armed().mode != pi::TAKING_NOTHING) askBack();
        if (patternOn()) finishPattern();
    }
    // D222, "pattern, held or tapped". True: this press finished something and holds nothing.
    bool patternDown() {
        const int P = int(PI_KEY_PATTERN);
        bool plus = taker.armed().mode == pi::TAKING_ADD;
        if (plus) askBack();
        if ((latched >> P & 1) && !patternChord)
            finishPattern();
        else if (!plus) {
            if (!holders[P]) {
                patternAt = clock();
                patternUsed = false;
                patternChord = chordDown();
            }
            return false;
        }
        return true;
    }
    void hold(int k, uint8_t who, bool on) {
        const int P = int(PI_KEY_PATTERN);
        uint8_t before = holders[k];
        bool fxLatched = latched >> PI_KEY_FX & 1;
        if (on) {
            if (!before) endChoosing(k);
            if (k == P && patternDown()) return;
            if (k == int(PI_KEY_PLAY)) besideAnswer("");
            if (k < 16) patternUsed = true;
        } else if (k == P && (before & who) && !patternChord && !patternUsed &&
                   gestured.load(std::memory_order_relaxed) != pi::GESTURE_ADDING &&
                   clock() - patternAt < pi::PLACE_HELD) {
            latched |= 1u << P;  // a tap: it stays on until it is finished
            set(P, LATCH, true);
        }
        // D78: while fx is latched it is down only while a grid key is. It goes down before the
        // first grid key and comes up after the last, so each click punches for as long as it
        // is held and, between clicks, no arriving step is emptied. (process() sends a frame's
        // changes in that order too, should both land on one frame.) Not while patterns are chosen
        // (D222): there a grid key is a pattern.
        if (on && k < 16 && fxLatched && !choosing()) set(PI_KEY_FX, LATCH, true);
        set(k, who, on);
        if (!on && k < 16 && fxLatched && !gridHeld()) set(PI_KEY_FX, LATCH, false);
        // D60: a press that ends finishes the gesture, and every latched key lets go. But fx:
        // its latch stays until it is Shifted again (D78, D113). And pattern, but in a chord (D222).
        if (!on && (before & who) && who != LATCH && (latched & ~(1u << PI_KEY_FX))) {
            uint32_t keep = 1u << PI_KEY_FX;
            if (!patternChord) keep |= 1u << P;
            // D199: choosing a sound keeps write's latch, so that the new sound can be recorded.
            if (k == int(PI_KEY_SOUND) || (k < 16 && holders[PI_KEY_SOUND]))
                keep |= 1u << PI_KEY_WRITE;
            for (int j = 0; j < 23; j++)
                if ((latched >> j & 1) && !(keep >> j & 1)) unlatch(j);
        }
    }
    void unlatch(int k) {
        latched &= ~(1u << k);
        set(k, LATCH, false);
    }
    // esc: what is being chosen is finished, a copy cancelled or a drag dropped (D222); with none of
    // those every latch lets go, fx's too (D119 item 3).
    void letGo() {
        bool theirs = taker.armed().mode != pi::TAKING_NOTHING;
        for (const pi::Grip& g : grips) theirs = theirs || g.first >= 0 || g.removing;
        if (theirs) askBack();
        bool ours = patternOn();
        if (ours) finishPattern();
        for (int j = 0; j < 23 && !theirs && !ours; j++)
            if (latched >> j & 1) unlatch(j);
    }
    // Whether Shift latches key k now. `pattern` stays on without it, so only in a chord (D222).
    bool latches(int k) const {
        return (LATCHING >> k & 1) && (k != int(PI_KEY_PATTERN) || (chordDown() && !patternOn()));
    }
    void toggleLatch(int k) {
        if (latched >> k & 1)
            unlatch(k);
        else {
            endChoosing(k);
            if (k == int(PI_KEY_PATTERN)) patternDown();
            latched |= 1u << k;
            // D78: fx latched holds nothing by itself; a grid key already down brings it down.
            if (k != int(PI_KEY_FX) || gridHeld()) set(k, LATCH, true);
        }
    }

    // The audio thread: the engine is told that key k went down or came up. Only here does `pattern` begin
    // something or end it (choosing.hpp), so a frame with no key costs nothing.
    pi::PatternGesture gesture;
    std::atomic<uint8_t> gestured{pi::GESTURE_NONE};  // gesture.now(), for the drawing thread
    void told(int k, bool on) {
        if (k > int(PI_KEY_WRITE)) return;
        gesture.key(k, on);
        if (gesture.now() != gestured.load(std::memory_order_relaxed))
            gestured.store(gesture.now(), std::memory_order_relaxed);
    }

    // Where the scale puts slider A of the sound `v` shows chosen (D227), or PI_SNAP_NONE: off, a sound that
    // is no tone, or bpm held, when the slider is the swing.
    uint32_t noteFor(const uint8_t* v, uint32_t value, uint32_t way) const {
        uint32_t sc = scale.load(std::memory_order_relaxed), t = v[PI_VIEW_SEL];
        if (!sc || (u32(v, PI_VIEW_HELD) >> PI_KEY_BPM & 1)) return PI_SNAP_NONE;
        return pi_snap(t, u16(v, PI_VIEW_SAMPLED) >> t & 1, value, pi::scaleRoot(sc),
                       pi::scaleKind(sc), way);
    }
    // Where a computer key moves slider `s`: by `d`, or with a scale chosen to the next note that way
    // from where the cap stands (D227 item 5). `v` is a view, or null before the first.
    float keyTo(int s, int d, const uint8_t* v) {
        float at = params[SLIDER_A + s].getValue();
        if (!s && v) {
            int32_t cap = capNote.load();
            uint32_t from = cap >= 0 ? uint32_t(cap) : uint32_t(clamp(at, 0.f, 65535.f));
            uint32_t to = noteFor(v, from, d > 0 ? PI_SNAP_UP : PI_SNAP_DOWN);
            // The parameter there already, under a cap that is not (the scale changed since): a
            // value beside it is the same note, and is heard as a move.
            if (to != PI_SNAP_NONE)
                return float(to != at || cap == int32_t(to) ? to : to ? to - 1 : 1);
        }
        return clamp(at + float(d), 0.f, 65535.f);
    }
    void scaleToJson(json_t* root) const {
        uint32_t sc = scale.load();
        if (!sc) return;  // off, as a patch from before D227
        json_object_set_new(root, "scale", json_integer(pi::scaleKind(sc)));
        json_object_set_new(root, "scaleRoot", json_integer(pi::scaleRoot(sc)));
    }
    void scaleFromJson(json_t* root) {
        json_int_t kind = json_integer_value(json_object_get(root, "scale")),
                   at = json_integer_value(json_object_get(root, "scaleRoot"));
        bool ok = kind >= 0 && kind < json_int_t(PI_SCALES) && at >= 0 && at < 12;
        scale = ok ? pi::scaleOf(uint32_t(kind), uint32_t(at)) : 0;
    }
    // The pointer has let slider `s` go, the parameter already at the drag's last value.
    void dragEnded(int s) {
        sliderHeld[s] = false;
        sliderEnds[s].fetch_add(1, std::memory_order_release);
    }

    // ---- The audio thread. ----

    // A fresh engine: Initialize, or a self-test pass. Every key up, the sliders at pi_init's.
    void fresh(uint32_t seed) {
        e = pi_init(mem, sizeof mem, rate ? rate : 48000, seed);
        givePack();
        lend(e, line, rate ? rate : 48000);
        gesture = pi::PatternGesture();
        gestured.store(pi::GESTURE_NONE, std::memory_order_relaxed);
        for (int k = 0; k < 23; k++) {
            params[KEY_PARAMS + k].setValue(0.f);
            keyDown[k] = false;
        }
        for (int s = 0; s < 2; s++) {
            params[SLIDER_A + s].setValue(32768.f);
            sliderSent[s] = 32768;
            sliderSeen[s] = 32768.f;
            hand[s] = capAt[s] = 32768;
            before[s] = -1.f;
            loose[s] = -1;
            looseEnd[s] = sliderHeld[s] = false;
        }
        reseat = true;
        sourceSent = -1;
        viewNow = true;
        mustPublish = true;
        for (uint32_t& r : routeSent) r = 0;  // a new engine routes nothing (§19): say it again
        for (std::atomic<uint32_t>& r : routeShown) r.store(0, std::memory_order_relaxed);
        jacks.clearSend();  // and FX SEND's gains are all 0 (ABI 11)
        for (uint32_t t = 0; t < PI_TRACKS; t++) outputs[FX_SEND_OUTPUT].setVoltage(0.f, t);
    }

    static uint64_t stepFrame(uint64_t n, uint32_t rate, uint32_t mbpm) {
        return (n * rate * 15000 + mbpm - 1) / mbpm;  // F(n), fixtures/README.md
    }

    void checkView(const RhythmFixture& fx, uint32_t at) {
        for (; viewAt < fx.views.size() && fx.views[viewAt].at <= at; viewAt++) {
            if (fx.views[viewAt].at != at) continue;
            uint8_t v[PI_VIEW_SIZE];
            char text[1400];  // a format 7 line with 65 steps of cloth
            pi_view(e, v, sizeof v);
            viewText(v, text, sizeof text, fx.format);
            bool edgesOk = ((v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_EDGES) != 0) == edgesRun;
            // The slider parameters, which are the caps, show what the view says: since §20 the
            // chosen sound's own (D194), or swing and tempo with bpm held.
            bool capsOk = params[SLIDER_A].getValue() == float(u16(v, PI_VIEW_A)) &&
                          params[SLIDER_B].getValue() == float(u16(v, PI_VIEW_B));
            if (!capsOk) {
                char caps[64];
                std::snprintf(caps, sizeof caps, "caps at %.0f and %.0f",
                              double(params[SLIDER_A].getValue()),
                              double(params[SLIDER_B].getValue()));
                std::strncat(text, ", but ", sizeof text - std::strlen(text) - 1);
                std::strncat(text, caps, sizeof text - std::strlen(text) - 1);
            }
            // Session 18: FX GATES, as the jack carries it, held to the fixture's own `fx=`: 10 V on
            // that effect's channel and 0 V on the other fifteen.
            if (const char* want = std::strstr(fx.views[viewAt].text, " fx=")) {
                uint32_t heard = uint32_t(std::atoi(want + 4));
                bool ok =
                    true;  // (an unpatched output keeps no channel count in Rack: the volts are what is held)
                for (uint32_t t = 0; t < PI_TRACKS; t++)
                    ok = ok &&
                         outputs[FX_GATES_OUTPUT].getVoltage(t) == (heard == t + 1 ? 10.f : 0.f);
                if (ok)
                    gatesHeld++;
                else {
                    gatesNot++;
                    mismatch = true;
                    noteMismatch(
                        "FX GATES is not 10 V on the heard effect's channel alone, at the view "
                        "\"%s\"%s",
                        fx.views[viewAt].text, "");
                }
            }
            if (edgesOk && capsOk && std::strcmp(text, fx.views[viewAt].text) == 0)
                viewsHeld++;
            else {
                viewsNot++;
                mismatch = true;
                noteMismatch("view, expected \"%s\", got \"%s\"", fx.views[viewAt].text, text);
            }
        }
    }

    void verdict() {
        const RhythmFixture& fx = FIXTURES[fixture];
        checkView(fx, fx.steps - 1);
        if (mismatch || got != fx.expect.size() || pressed != npresses) {
            if (!mismatch)
                noteMismatch("%s%s", "a pass ended short of its trace or its presses", "");
            failed++;
        } else
            passed++;
    }

    // The self-test's frame: the fixture's edits at each step's boundary, its keys and sliders
    // pressed on the module's own parameters from the frame after, one a frame (a key and its
    // release in one `at` are two changes of one parameter, so they cannot share a frame).
    void selfTest(pi_cmd* cmds, uint32_t& n, bool clockIn) {
        bool boundary = edgesRun ? clockIn : (!running || frameInRun == nextStep);
        if (boundary) {
            if (running && pressed != npresses) {
                mismatch =
                    true;  // a step too short for its presses: the clock is too fast for the test
                noteMismatch("%s%s", "the next step came before the last step's presses were made",
                             "");
            }
            if (running) checkView(FIXTURES[fixture], m - 1);
            if (running && m == FIXTURES[fixture].steps) {
                verdict();
                running = false;
            }
            if (!running) {
                fixture = clamp(fixtureWanted.load(std::memory_order_relaxed), 0,
                                int(FIXTURES.size()) - 1);
                testedFixture = fixture;
                testedEdges = edgesRun ? 1 : 0;
                const RhythmFixture& fx = FIXTURES[fixture];
                if (fx.beat[0]) {
                    // Issue 142: a fixture that starts from a beat file (fixtures/README.md: the
                    // engine from the fixture's seed plus 12 345, no tempo sent) has it opened by a
                    // second thread through openBeat, as the menu's Open does (beatTester), and the
                    // pass waits for the audio thread to load it.
                    if (beatStage == 0) {
                        fresh(fx.seed + 12345);
                        beatLoadsSeen = loadsTaken.load(std::memory_order_relaxed);
                        beatAsk.store(beatAsk.load(std::memory_order_relaxed) + 1,
                                      std::memory_order_release);
                        beatStage = 1;
                        return;
                    }
                    if (loadsTaken.load(std::memory_order_relaxed) == beatLoadsSeen) return;
                    beatStage = 0;
                    // The engine has run since it was made: make it again and load those same
                    // bytes, so the pass starts from frame 0 as the harnesses' engines do.
                    fresh(fx.seed + 12345);
                    if (pi_load(e, beatSnap, beatSnapLen) != PI_OK) {
                        mismatch = true;
                        noteMismatch("%s%s",
                                     "the beat the module's own path delivered did not load again",
                                     "");
                    }
                } else {
                    fresh(fx.seed);
                    cmds[n++] = pi_cmd{0, PI_CMD_TEMPO, 0, 0, 0, fx.mbpm};
                }
                cmds[n++] =
                    pi_cmd{0, PI_CMD_SOURCE, 0, 0, 0, edgesRun ? PI_SOURCE_EDGES : PI_SOURCE_TABLE};
                sourceSent = edgesRun ? 1 : 0;
                running = true;
                mismatch = false;
                m = got = viewAt = 0;
                frameInRun = anchor = anchorStep = 0;
            }
            const RhythmFixture& fx = FIXTURES[fixture];
            npresses = pressed = 0;
            stepStart = frameInRun;
            for (const FixCmd& c : fx.cmds) {
                if (c.at != m) continue;
                if (c.type == PI_CMD_KEY_DOWN || c.type == PI_CMD_KEY_UP) {
                    if (npresses < 64)
                        presses[npresses++] =
                            Press{uint32_t(KEY_PARAMS + c.a), c.type == PI_CMD_KEY_DOWN ? 1.f : 0.f,
                                  false, nullptr};
                } else if (c.type == PI_CMD_CELL || c.type == PI_CMD_LOOP ||
                           c.type == PI_CMD_REMOVE || c.type == PI_CMD_COPY_FROM) {
                    if (npresses < 64) presses[npresses++] = Press{0, 0.f, false, &c};
                } else if (c.type == PI_CMD_PARAM_END) {
                    if (npresses < 64) presses[npresses++] = Press{c.a, 0.f, true, nullptr};
                } else if (c.type == PI_CMD_PARAM) {
                    if (npresses < 64)
                        presses[npresses++] =
                            Press{uint32_t(SLIDER_A + c.a), float(c.value), false, nullptr};
                } else if (n < 60) {
                    cmds[n++] = pi_cmd{0, c.type, c.a, c.b, 0, c.value};
                    if (c.type == PI_CMD_RESET) {
                        anchor = frameInRun;
                        anchorStep = m;
                    }
                }
            }
            if (edgesRun) cmds[n++] = pi_cmd{0, PI_CMD_CLOCK, 0, 0, 0, 0};
            m++;
            nextStep = anchor + stepFrame(m - anchorStep, rate, fx.mbpm);
        }
        // fixtures/README.md: a key lands a frame after its step's boundary. Then one a frame.
        if (pressed < npresses && frameInRun == stepStart + 1 + pressed) {
            const Press& p = presses[pressed];
            if (p.cell && p.cell->type == PI_CMD_CELL &&
                cellsBeside) {  // the pattern module beside us presses it
                if (!asking) {
                    askedCell = BesideCell{p.cell->a, p.cell->b, uint8_t(p.cell->value)};
                    cellAsks.fetch_add(1, std::memory_order_release);
                    asking = true;
                }
                if (!menu.pop(cmds[n])) return;  // this frame waits, uncounted (process)
                n++;
                asking = false;
            } else if (p.cell)  // the module has no cells: the command the pattern module sends
                cmds[n++] = pi_cmd{0, p.cell->type, p.cell->a, p.cell->b, 0, p.cell->value};
            else if (p.end)
                dragEnded(int(p.param));
            else
                params[p.param].setValue(p.value);
            // A slider the fixture lets go later is a drag: a pointer is on it until then.
            if (!p.end && !p.cell && p.param >= SLIDER_A)
                for (const FixCmd& c : FIXTURES[fixture].cmds)
                    if (c.type == PI_CMD_PARAM_END && c.a == p.param - SLIDER_A && c.at >= m)
                        sliderHeld[c.a] = true;
            pressed++;
        }
    }

    // ---- The loop self-tests (Session 18; rack/selftest.sh patches the cables). ----
    //
    // "return", "fx" and "sliders": the minimum beat at 120 bpm on the table clock, sixteen
    // steps a pass, with fx and a grid key pressed on the module's own parameters at step 5
    // and let go at step 9 ("return": effect 2, the distortion, on drums that come back through
    // RETURN from the module's own VOICES, which is Kenny's patch with the module's own
    // voices for the drums; "fx": FX SEND's sixteen channels patched into FX RETURN, with
    // effect 4 Ours, or the effect the patch's settings make Rack's, beside or in place of the
    // dry (ABI 11), and FX SEND held to jacks.hpp given the shadow's frame;
    // "sliders": no effect, the bass drum's steps keeping four pairs of values, A OUT into A IN
    // and B OUT into B IN). Every frame, a second engine (`shadow`) is given the same commands
    // and, for its inputs, what the module wrote to its own outputs the frame before, which is
    // what a Rack cable carries; its layout and its routes are what the patch should give, not
    // what process() worked out. The module's frame and view must be the shadow's, bit for bit.
    // A pass also needs the loop to have been heard: frames where an effect changed a mix made
    // of returned sound, or a hit that took its slider from the input.
    //
    // "latch": D78's gestures, by the same functions a mouse calls (no widget exists in a
    // headless Rack, so the audio thread calls them here and nothing else does), each checked
    // against the core's view at a step's boundary; and (Session 33) slider A moved on the
    // module's parameter, which a player's module reads on its 16-frame scan.
    static bool loopHasShadow(int kind) {
        return kind == LOOP_RETURN || kind == LOOP_FX || kind == LOOP_SLIDERS;
    }
    // "fx" punches the lowest effect the patch makes Rack's, or effect 4 with every effect Ours,
    // and says which of the three settings it played (selftest.sh gives three such modules).
    pi::FxSettings fxSettings() const {
        pi::FxSettings f;
        f.rack = fxRack.load(std::memory_order_relaxed);
        f.inPlace = fxInPlace.load(std::memory_order_relaxed);
        return f;
    }
    int fxLoopEffect() const {
        uint32_t r = fxSettings().rack & 0xffffu;
        return r ? __builtin_ctz(r) + 1 : 4;
    }
    const char* fxLoopCase() const {
        static const char* const NAMES[3] = {"ours", "beside the dry", "in place of the dry"};
        return NAMES[fxSettings().of(fxLoopEffect())];
    }

    void loopFail(const char* what) {
        loopBad = true;
        loopNot++;
        noteMismatch("loop: %s%s", what, "");
    }
    void loopExpect(bool ok, const char* what) {
        if (ok) {
            loopHeld++;
            loopActedPass++;
        } else
            loopFail(what);
    }

    // ---- The pattern self-tests (ABI 16; ENGINE.md §21; issue 142). Each check worked by hand
    // from §21 and D135 before the code ran. ----
    //
    // "patterns": D135's gestures, by the functions a mouse and the computer keys call (as
    // "latch" does), on the table clock at 120 bpm, stopped, so every choice lands at once (§21).
    // Patterns 1, 2 and 3 are given a step each by edits. A gesture is made a frame after a step's
    // boundary; the view is held at the next boundaries:
    // Since D222 `pattern` stays on after a plain press of under half a second, and a pattern pressed no
    // longer lets it go. The time is the test's own (stoppedAt), a number that moves when a step says so:
    //   1-3  click pattern (no time passes), click key 2. At 2 pattern is on: the grid is the patterns
    //        (field 1 2 3 used, stitch and bar on pattern 1). At 4 it is still on; pattern 2 chosen.
    //   4-6  click key 3, plain: the chain 2 3, pattern still on.
    //   7    click pattern again: off, the chain 2 3 as it was.
    //   9-10 hold pattern half a second with nothing pressed: its coming up lets go; the chain is the same.
    //  11-14 Shift+click write (write mode on), Shift+click pattern, click key 6: the chord, as it was before
    //        D222: pattern 2, the one that would play, copied to 6, write mode back off, both latches let go.
    //  15-17 Shift+click function, click pattern: pattern 2 cleared, 6 kept; used 1 3 6.
    //  18-19 click pattern, esc: every latch let go.
    //  20-23 hold 8 (pattern) by the keys, press and let go q (key 5), let 8 go a tenth of a second after it
    //        went down: a pattern was pressed under it, so it lets go; pattern 5 chosen.
    //  24-26 Shift+click fx; click pattern; key 1 down: fx is not brought down while patterns are chosen
    //        (held: pattern and key 1 alone), the chain 1.
    //  26-27 key 1 up; function and key 5 down together: pattern comes up before both, so key 5 is no pattern
    //        (held: function and key 5; the chain still 1; fx's latch stays).
    // "reset": RESET restarts the chain (§21, "A reset restarts the chain"). The module's own
    // TRIGGERS go into its own RESET (selftest.sh), so its bass drum is the reset. Pattern 2 (four
    // steps, a snare) then pattern 3 (four steps, the bass drum on step 3) in a chain, playing on
    // the table clock: the bass drum on pattern 3's step 3 resets, and the chain starts again from
    // pattern 2's step 1, two frames later (one for the cable). Pattern 3's step 4 never plays.
    // "save": §21's saves. Sixteen patterns written (a snapshot of 22 100 bytes) and slider A
    // dragged, a new value every 16th frame. Every save that was not asked for is a quarter of a
    // second or more after the one before. And a second thread plays Rack's saving thread: now
    // and then it stops the drag, calls dataToJson, and holds the snapshot it got to one the audio
    // thread saves a tenth of a second later: the patch must hold the last move.
    // "drag": two drags of slider A under one latched write, by the functions a mouse calls (§20,
    // D193), playing at 120 bpm. Sound 1 is on all sixteen steps, each keeping (10000, 20000). What
    // a gesture does is made a frame after a step arrives and is read at the module's next scan, as
    // a player's is; what each step was hit with is read half a step in:
    //   1     Shift+click write.  2  A dragged to 30000: steps 3 and 4 take it.
    //   4     A to 40000 and let go on one frame: the value and the end are both waiting for one
    //         scan, so step 5 is as it was only if the value is sent first.
    //   7     A dragged to 50000, write not touched: steps 8 and 9.  9  let go.
    //   10 on write still latched: nothing taken, through the second pass (16 to 27) too.
    //   26    Shift+click write.
    // Then D194, each sound its own slider positions, with no pointer on the slider:
    //   28    sound + key 2: A goes from sound 1's 50000 to sound 2's 32768, by the module.
    //   29    A back to 50000, as MIDI-Map writes a still controller's value: sound 2 stays.
    //   30    A to 41000, as a controller that moved: sound 2 takes it.
    //   31    sound + key 1: A goes to 50000, where sound 1 was left.
    // And D199:
    //   33    Shift+click write.  34, 35  sound + key 2, let go: write is latched still.
    //   36    Shift+click write: it comes up, and write mode is on. sound + key 1.
    //   37    A to 20000 with no pointer on it: step 7 takes it and step 8, the next, does not.
    // And D231, a beat opened through the inbox every load of the module's comes by, undo's among them:
    //   40    the beat as it is, saved. Shift+click write.
    //   41    A to 45000, no pointer on it: with write down every step takes it, 11 and 12.
    //   43    that beat opened, write still down: 13 and 14 play the 10000 they keep.
    void patternLoopStart(pi_cmd* cmds, uint32_t& n) {
        cmds[n++] = pi_cmd{0, PI_CMD_TEMPO, 0, 0, 0, 120000};
        cmds[n++] = pi_cmd{0, PI_CMD_SOURCE, 0, 0, 0, PI_SOURCE_TABLE};
        sourceSent = 0;
        if (loop == LOOP_PATTERNS) {
            for (uint8_t p = 0; p < 3; p++) {
                cmds[n++] = pi_cmd{0, PI_CMD_PATTERN, 0, 0, 0, p};
                cmds[n++] = pi_cmd{0, PI_CMD_STEP, uint8_t(2 + p), p, 0, 1};
            }
            cmds[n++] = pi_cmd{0, PI_CMD_PATTERN, 0, 0, 0, 0};
        } else if (loop == LOOP_RESET) {
            cmds[n++] = pi_cmd{0, PI_CMD_PATTERN, 0, 0, 0, 1};
            cmds[n++] = pi_cmd{0, PI_CMD_LENGTH, 0, 0, 0, 4};
            cmds[n++] = pi_cmd{0, PI_CMD_STEP, 1, 0, 0, 1};
            cmds[n++] = pi_cmd{0, PI_CMD_PATTERN, 0, 0, 0, 2};
            cmds[n++] = pi_cmd{0, PI_CMD_LENGTH, 0, 0, 0, 4};
            cmds[n++] = pi_cmd{0, PI_CMD_STEP, 0, 2, 0, 1};
            cmds[n++] = pi_cmd{0, PI_CMD_PATTERN, 0, 0, 0, 1};
            cmds[n++] = pi_cmd{0, PI_CMD_CHAIN, 0, 0, 0, 2};
            cmds[n++] = pi_cmd{0, PI_CMD_RESET, 0, 0, 0, 0};  // on the table: step 1 on this frame
            cmds[n++] = pi_cmd{0, PI_CMD_PLAY, 0, 0, 0, 1};
        } else if (loop == LOOP_DRAG) {
            for (uint8_t s = 0; s < 16; s++) {
                cmds[n++] = pi_cmd{0, PI_CMD_STEP, 0, s, 0, 1};
                cmds[n++] = pi_cmd{0, PI_CMD_KEEP, 0, s, 0, 10000u << 16 | 20000u};
            }
            cmds[n++] = pi_cmd{0, PI_CMD_PLAY, 0, 0, 0, 1};
        } else {  // LOOP_SAVE: every pattern written, so a save is the largest there is
            for (uint8_t p = 0; p < 16; p++) {
                cmds[n++] = pi_cmd{0, PI_CMD_PATTERN, 0, 0, 0, p};
                cmds[n++] = pi_cmd{0, PI_CMD_STEP, 0, p, 0, 1};
            }
            cmds[n++] = pi_cmd{0, PI_CMD_PATTERN, 0, 0, 0, 0};
        }
    }
    void patternLoop(pi_cmd* cmds, uint32_t& n) {
        const uint32_t STEPS = loop == LOOP_DRAG ? 46 : 28;
        if (!loopRunning) {
            if (!rate || (loop == LOOP_RESET && !inputs[RESET_INPUT].isConnected())) return;
            fresh(SEED);
            for (int k = 0; k < 23; k++) holders[k] = 0;
            latched = 0;
            patternLoopStart(cmds, n);
            loopRunning = true;
            loopBad = false;
            loopFrame = 0;
            loopStep = 0;
            loopActedPass = 0;
            resetArmed = 0;
            return;
        }
        loopFrame++;
        bool boundary = loopFrame == stepFrame(loopStep + 1, rate, 120000);
        if (boundary) loopStep++;
        bool after = loopFrame == stepFrame(loopStep, rate, 120000) + 1;
        if (loop == LOOP_PATTERNS) {
            uint8_t v[PI_VIEW_SIZE];
            if (boundary) pi_view(e, v, sizeof v);
            const uint32_t P = 1u << PI_KEY_PATTERN;
            uint32_t held = boundary ? u32(v, PI_VIEW_HELD) : 0;
            // The view's chain, as fixture format 5 writes it.
            char chain[17] = {};
            if (boundary)
                for (unsigned i = 0; i < v[PI_VIEW_CHAIN_LEN] && i < 16; i++)
                    chain[i] = "0123456789abcdef"[v[PI_VIEW_CHAIN + i / 2] >> (4 * (i & 1)) & 15];
            const int PAT = int(PI_KEY_PATTERN), FUNCTION = int(PI_KEY_FUNCTION);
            auto click = [&](int k, uint8_t who) {
                hold(k, who, true);
                hold(k, who, false);
            };
            if (after) switch (loopStep) {
                    case 1:
                        stoppedAt = 1000;
                        click(PAT, MOUSE);
                        break;
                    case 2:
                    case 3:
                        hold(1, MOUSE, loopStep == 2);  // key 2
                        break;
                    case 4:
                    case 5:
                        hold(2, MOUSE, loopStep == 4);  // key 3
                        break;
                    case 7:
                        click(PAT, MOUSE);  // again: off
                        break;
                    case 9:
                        hold(PAT, MOUSE, true);
                        break;
                    case 10:
                        stoppedAt = 1000.5;
                        hold(PAT, MOUSE, false);
                        break;
                    case 11:
                        toggleLatch(PI_KEY_WRITE);  // Shift+click write
                        break;
                    case 12:
                        toggleLatch(PAT);  // Shift+click pattern
                        break;
                    case 13:
                    case 14:
                        hold(5, MOUSE, loopStep == 13);  // key 6: copy
                        break;
                    case 15:
                        toggleLatch(PI_KEY_FUNCTION);  // Shift+click function
                        break;
                    case 16:
                    case 17:
                        hold(PAT, MOUSE, loopStep == 16);  // pattern: clear
                        break;
                    case 18:
                        click(PAT, MOUSE);
                        break;
                    case 19:
                        letGo();  // esc
                        break;
                    case 20:
                        hold(PAT, KEYBOARD, true);  // hold 8
                        break;
                    case 21:
                    case 22:
                        hold(4, KEYBOARD, loopStep == 21);  // q: key 5
                        break;
                    case 23:
                        stoppedAt = 1000.6;
                        hold(PAT, KEYBOARD, false);
                        break;
                    case 24:
                        toggleLatch(PI_KEY_FX);  // Shift+click fx
                        break;
                    case 25:
                        click(PAT, MOUSE);
                        hold(0, MOUSE, true);  // key 1
                        break;
                    case 26:
                        hold(0, MOUSE, false);
                        hold(FUNCTION, MOUSE, true);
                        hold(4, MOUSE, true);
                        break;
                    case 27:
                        hold(4, MOUSE, false);
                        hold(FUNCTION, MOUSE, false);
                        toggleLatch(PI_KEY_FX);
                        break;
                }
            const uint32_t FX = 1u << PI_KEY_FX;
            if (boundary) switch (loopStep) {
                    case 2:
                        loopExpect(
                            latched == P && held == P &&
                                !(v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_SOUNDS) &&
                                u16(v, PI_VIEW_FIELD) == 0x0007 &&
                                u16(v, PI_VIEW_STITCH) == 0x0001 && u16(v, PI_VIEW_BAR) == 0x0001 &&
                                u16(v, PI_VIEW_USED) == 0x0007 && gestured == pi::GESTURE_NEW,
                            "a click on pattern: not on, or the grid is not the patterns (field 1 "
                            "2 "
                            "3 used, stitch and bar on 1)");
                        break;
                    case 4:
                        loopExpect(latched == P && held == P && v[PI_VIEW_PATTERN] == 1 &&
                                       !std::strcmp(chain, "1") && gestured == pi::GESTURE_ADDING,
                                   "key 2, plain, did not choose pattern 2 with pattern still on");
                        break;
                    case 7:
                        loopExpect(latched == P && !std::strcmp(chain, "12"),
                                   "key 3, plain: not the chain 2 3 with pattern still on");
                        break;
                    case 9:
                        loopExpect(!latched && !held && !std::strcmp(chain, "12") && !gestured,
                                   "pattern clicked again did not finish, or moved the chain");
                        break;
                    case 10:
                        loopExpect(held == P && gestured == pi::GESTURE_NEW, "pattern is not held");
                        break;
                    case 11:
                        loopExpect(!latched && !held && !std::strcmp(chain, "12") && !gestured,
                                   "pattern held half a second did not finish as it came up");
                        break;
                    case 12:
                        loopExpect((latched >> PI_KEY_WRITE & 1) &&
                                       (v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_WRITE),
                                   "Shift+click write: not latched, or write mode not flipped on "
                                   "(D135 item 2)");
                        break;
                    case 15:
                        loopExpect(!latched && !held && u16(v, PI_VIEW_USED) == 0x0027 &&
                                       !(v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_WRITE) &&
                                       !std::strcmp(chain, "12") && v[PI_VIEW_PATTERN] == 1,
                                   "Shift+write, Shift+pattern, key 6: pattern 2 not copied to 6, "
                                   "write mode not back off, or a latch kept");
                        break;
                    case 18:
                        loopExpect(!latched && !held && u16(v, PI_VIEW_USED) == 0x0025 &&
                                       !std::strcmp(chain, "12"),
                                   "Shift+function, pattern: the active pattern (2) not cleared "
                                   "alone");
                        break;
                    case 20:
                        loopExpect(!latched && !held && !std::strcmp(chain, "12"),
                                   "esc did not let pattern go");
                        break;
                    case 24:
                        loopExpect(v[PI_VIEW_PATTERN] == 4 && !std::strcmp(chain, "4") && !held &&
                                       !latched,
                                   "pattern held by the keys and q: pattern 5 not chosen, or "
                                   "pattern stayed on");
                        break;
                    case 26:
                        loopExpect(
                            held == (P | 1u) && latched == (P | FX) && !std::strcmp(chain, "0"),
                            "a latched fx was brought down by a pattern's key (D222)");
                        break;
                    case 27:
                        loopExpect(held == (1u << FUNCTION | 1u << 4) && latched == FX &&
                                       !gestured && !std::strcmp(chain, "0"),
                                   "function did not finish pattern first (D222)");
                        break;
                }
        } else if (loop == LOOP_DRAG) {
            if (after) switch (loopStep) {
                    case 1:
                    case 26:
                        toggleLatch(PI_KEY_WRITE);
                        break;
                    case 2:
                    case 7:
                        sliderHeld[0] = true;
                        params[SLIDER_A].setValue(loopStep == 2 ? 30000.f : 50000.f);
                        break;
                    case 4:
                        params[SLIDER_A].setValue(40000.f);
                        dragEnded(0);
                        break;
                    case 9:
                        dragEnded(0);
                        break;
                    case 28:
                    case 31:
                        hold(PI_KEY_SOUND, KEYBOARD, true);
                        hold(loopStep == 28 ? 1 : 0, KEYBOARD, true);
                        break;
                    case 29:
                        hold(1, KEYBOARD, false);
                        hold(PI_KEY_SOUND, KEYBOARD, false);
                        params[SLIDER_A].setValue(50000.f);
                        break;
                    case 30:
                        params[SLIDER_A].setValue(41000.f);
                        break;
                    case 32:
                    case 37:
                        hold(0, KEYBOARD, false);
                        hold(PI_KEY_SOUND, KEYBOARD, false);
                        if (loopStep == 37) params[SLIDER_A].setValue(20000.f);
                        break;
                    case 33:
                        toggleLatch(PI_KEY_WRITE);
                        break;
                    case 34:
                        hold(PI_KEY_SOUND, KEYBOARD, true);
                        hold(1, KEYBOARD, true);
                        break;
                    case 35:
                        hold(1, KEYBOARD, false);
                        hold(PI_KEY_SOUND, KEYBOARD, false);
                        break;
                    case 36:
                        toggleLatch(PI_KEY_WRITE);
                        hold(PI_KEY_SOUND, KEYBOARD, true);
                        hold(0, KEYBOARD, true);
                        break;
                    case 40:
                        beatSnapLen = pi_save(e, beatSnap, sizeof beatSnap);
                        toggleLatch(PI_KEY_WRITE);
                        break;
                    case 41:
                        params[SLIDER_A].setValue(45000.f);
                        break;
                    case 43: {
                        Snap& in = inbox.write();
                        in.len = beatSnapLen;
                        std::memcpy(in.b, beatSnap, beatSnapLen);
                        inbox.publish();
                        break;
                    }
                }
            if (loopStep >= 28 && loopFrame == stepFrame(loopStep, rate, 120000) + rate / 16) {
                uint8_t v[PI_VIEW_SIZE];
                pi_view(e, v, sizeof v);
                const unsigned own[4] = {32768, 32768, 41000, 50000};
                const float cap[4] = {32768.f, 50000.f, 41000.f, 50000.f};
                uint32_t i = loopStep - 28;
                if (i < 4)
                    loopExpect(v[PI_VIEW_SEL] == (i < 3 ? 1 : 0) && u16(v, PI_VIEW_A) == own[i] &&
                                   params[SLIDER_A].getValue() == cap[i],
                               "a sound chosen did not have its own slider position, or a value "
                               "put back as MIDI-Map does was taken for a move (D194)");
                bool mode = v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_WRITE;
                uint32_t held = u32(v, PI_VIEW_HELD);
                if (loopStep == 35)
                    loopExpect(v[PI_VIEW_SEL] == 1 && held == 1u << PI_KEY_WRITE,
                               "choosing a sound let a latched write go (D199)");
                if (loopStep == 37)
                    loopExpect(
                        v[PI_VIEW_SEL] == 0 && held == 0 && mode && u16(v, PI_VIEW_A) == 20000,
                        "write mode was not on with nothing held (D199)");
                if (loopStep == 38 || loopStep == 39)
                    loopExpect(u16(v, PI_VIEW_HIT_A) == (loopStep == 38 ? 20000 : 10000),
                               "in write mode a move that nothing holds was not recorded into the "
                               "next step alone (D199)");
                if (loopStep >= 42)
                    loopExpect(
                        held == 1u << PI_KEY_WRITE &&
                            u16(v, PI_VIEW_HIT_A) == (loopStep < 44 ? 45000 : 10000) &&
                            params[SLIDER_A].getValue() == (loopStep < 43 ? 45000.f : 20000.f),
                        "a beat opened under a recording was written into, or write came up with "
                        "it, "
                        "or the cap did not go to the beat's (D231)");
            } else if (loopFrame == stepFrame(loopStep, rate, 120000) + rate / 16) {
                uint8_t v[PI_VIEW_SIZE];
                pi_view(e, v, sizeof v);
                uint32_t s = loopStep % 16;
                unsigned want = s == 3 || s == 4 ? 30000 : s == 8 || s == 9 ? 50000 : 10000;
                loopExpect(v[PI_VIEW_STEP] == s && u16(v, PI_VIEW_HIT_A) == want &&
                               u16(v, PI_VIEW_HIT_A + 2) == 20000,
                           "a step was not hit with what two drags under one write left there: a "
                           "recording that outlived its drag, or did not begin (D193)");
                bool writeDown = u32(v, PI_VIEW_HELD) == 1u << PI_KEY_WRITE;
                bool writeMode = v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_WRITE;
                loopExpect(
                    writeDown == (loopStep >= 1 && loopStep < 26) && writeMode == (loopStep == 1),
                    "a drag's end moved write or write mode (D193)");
            }
        } else if (loop == LOOP_RESET) {
            // `view` is the last frame's. Armed when pattern 3's bass drum step (its step 3, at
            // the chain's second place) shows; the restart must show within four frames.
            const uint8_t* v = view;
            bool stepped = v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_STEP;
            if (stepped && v[PI_VIEW_PATTERN] == 2 && v[PI_VIEW_STEP] == 3)
                loopFail(
                    "pattern 3's step 4 played: RESET from the bass drum did not restart the "
                    "chain");
            if (stepped && v[PI_VIEW_PATTERN] == 2 && v[PI_VIEW_POS] == 1 && v[PI_VIEW_STEP] == 2 &&
                !resetArmed)
                resetArmed = loopFrame;
            if (resetArmed && stepped && v[PI_VIEW_POS] == 0 && v[PI_VIEW_PATTERN] == 1 &&
                v[PI_VIEW_STEP] == 0) {
                loopExpect(loopFrame - resetArmed <= 4, "RESET restarted the chain, but late");
                resetArmed = 0;
            } else if (resetArmed && loopFrame - resetArmed > 4) {
                loopFail("RESET did not restart the chain from pattern 2's step 1");
                resetArmed = 0;
            }
        } else {
            saveLoop();
            return;  // no passes: it runs until the module goes
        }
        if (boundary && loopStep == STEPS) {
            uint32_t need = loop == LOOP_PATTERNS ? 13u : loop == LOOP_DRAG ? 66u : 3u;
            if (!loopBad && loopActedPass >= need)
                loopPassed++;
            else {
                if (!loopBad) noteMismatch("loop: %s%s", "the pass ended short of its checks", "");
                loopFailed++;
            }
            loopRunning = false;
        }
    }

    // "save", the audio thread's half. saveTest: 0 dragging; 1 the tester asks the drag to stop; 2
    // stopped, and the last move taken by the engine; 3 the tester has the patch's snapshot; 4 the
    // truth is in `truth`. The tester puts it back to 0.
    void saveLoop() {
        uint32_t pub = published.load(std::memory_order_relaxed),
                 asked = savesAsked.load(std::memory_order_relaxed);
        if (pub != savePubSeen) {  // a save on the frame before
            if (asked ==
                saveAskedSeen) {  // not asked for: at least a quarter second after the one before
                if (saveLast)
                    saveClosest = std::min<uint64_t>(saveClosest, loopFrame - 1 - saveLast);
                saveThrottled.store(saveThrottled.load(std::memory_order_relaxed) + 1,
                                    std::memory_order_relaxed);
            }
            saveLast = loopFrame - 1;
            savePubSeen = pub;
            saveAskedSeen = asked;
        }
        saveFramesRun.store(uint32_t(loopFrame), std::memory_order_relaxed);
        if (saveClosest != saveClosestSent)
            saveClosestShown.store(
                uint32_t(std::min<uint64_t>(saveClosestSent = saveClosest, 0xffffffffu)),
                std::memory_order_relaxed);
        int phase = saveTest.load(std::memory_order_acquire);
        if (phase == 0) {
            if (loopFrame % 16 == 0) params[SLIDER_A].setValue(float(loopFrame / 16 * 257 % 65536));
            saveWait = 0;
        } else if (phase == 1) {
            if (++saveWait > 3 * pi::SCAN_FRAMES)
                saveTest.store(2, std::memory_order_release);  // the last move scanned and sent
        } else if (phase == 3) {
            if (++saveWait > rate / 10) {
                truthLen = pi_save(e, truth, sizeof truth);
                saveTest.store(4, std::memory_order_release);
            }
        }
    }

    // "written": D191 (ENGINE.md §13; issue 322), worked from it before the code ran. The module's A
    // OUT is in its own B IN and its B OUT in its A IN (selftest.sh), so what a hit takes from the
    // cables is not what the hand holds. By the module's own parameters: stopped, write on, key 5
    // turns its step on: one hit, a pulse on TRIGGERS' first channel, at the crossed values. Key 5
    // again, the sliders moved to 20000 and 40000: another (D195), from the cables still, which carry
    // the hit before (§19: out and back in is one hit late). Then play on, on edges, with no edge:
    // key 9 on and off, none. Stopped: one more, at the off-press's own values, crossed.
    void writtenLoop(pi_cmd* cmds, uint32_t& n) {
        const uint32_t MBPM = 120000, STEPS = 13;
        if (!loopRunning) {
            if (!rate || inputs[A_INPUT].getChannels() != int(PI_TRACKS) ||
                inputs[B_INPUT].getChannels() != int(PI_TRACKS))
                return;
            fresh(SEED);
            for (int k = 0; k < 23; k++) {
                holders[k] = 0;
                params[KEY_PARAMS + k].setValue(0.f);
            }
            latched = 0;
            cmds[n++] = pi_cmd{0, PI_CMD_TEMPO, 0, 0, 0, MBPM};
            cmds[n++] = pi_cmd{0, PI_CMD_SOURCE, 0, 0, 0, PI_SOURCE_TABLE};
            sourceSent = 0;
            writtenPulses = 0;
            writtenHigh = true;  // a pulse left from the pass before is not this one's
            loopRunning = true;
            loopBad = false;
            loopFrame = 0;
            loopStep = 0;
            loopActedPass = 0;
            return;
        }
        loopFrame++;
        // TRIGGERS as the frame before left it, on every channel.
        bool high = false;
        for (uint32_t t = 0; t < PI_TRACKS; t++)
            high = high || outputs[TRIGGERS_OUTPUT].getVoltage(t) > 0.f;
        if (high && !writtenHigh) writtenPulses++;
        writtenHigh = high;
        bool boundary = loopFrame == stepFrame(loopStep + 1, rate, MBPM);
        if (boundary) loopStep++;
        bool after = loopFrame == stepFrame(loopStep, rate, MBPM) + 1;
        auto key = [&](int k, float to) { params[KEY_PARAMS + k].setValue(to); };
        if (after) switch (loopStep) {
                case 1:
                    params[SLIDER_A].setValue(10000.f);
                    params[SLIDER_B].setValue(50000.f);
                    key(PI_KEY_WRITE, 1.f);
                    break;
                case 2:
                    key(PI_KEY_WRITE, 0.f);
                    break;
                case 3:
                case 5:
                    key(4, 1.f);
                    break;
                case 4:
                    key(4, 0.f);
                    params[SLIDER_A].setValue(20000.f);
                    params[SLIDER_B].setValue(40000.f);
                    break;
                case 6:
                    key(4, 0.f);
                    cmds[n++] = pi_cmd{0, PI_CMD_SOURCE, 0, 0, 0, PI_SOURCE_EDGES};
                    cmds[n++] = pi_cmd{0, PI_CMD_PLAY, 0, 0, 0, 1};
                    break;
                case 7:
                case 9:
                case 11:
                    key(8, 1.f);
                    break;
                case 8:
                    key(8, 0.f);
                    break;
                case 10:
                    key(8, 0.f);
                    cmds[n++] = pi_cmd{0, PI_CMD_PLAY, 0, 0, 0, 0};
                    break;
            }
        if (boundary) {
            uint8_t v[PI_VIEW_SIZE];
            pi_view(e, v, sizeof v);
            bool playing = v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_PLAYING;
            uint32_t field = u16(v, PI_VIEW_FIELD), fires = v[PI_VIEW_FIRES];
            auto hits = [&](uint32_t want) { return fires == want && writtenPulses == want; };
            switch (loopStep) {
                case 4:
                    loopExpect(!playing && field == 1u << 4 && hits(1) &&
                                   u16(v, PI_VIEW_HIT_A) == 50000 && u16(v, PI_VIEW_HIT_B) == 10000,
                               "stopped, a step turned on was not one hit, one pulse on TRIGGERS, "
                               "at A IN and B IN");
                    break;
                case 6:
                    loopExpect(!playing && field == 0 && hits(2) &&
                                   u16(v, PI_VIEW_HIT_A) == 50000 && u16(v, PI_VIEW_HIT_B) == 10000,
                               "stopped, a step turned off was not one hit, one pulse on TRIGGERS, "
                               "at A IN and B IN");
                    break;
                case 8:
                    loopExpect(playing && field == 1u << 8 && hits(2),
                               "play on and no edge: a step turned on was heard, or did not go on");
                    break;
                case 10:
                    loopExpect(playing && field == 0 && hits(2),
                               "play on and no edge: a step turned off was heard, or did not go");
                    break;
                case 12:
                    loopExpect(!playing && field == 1u << 8 && hits(3) &&
                                   u16(v, PI_VIEW_HIT_A) == 40000 && u16(v, PI_VIEW_HIT_B) == 20000,
                               "stopped again, a step turned on was not heard once");
                    break;
            }
        }
        if (boundary && loopStep == STEPS) {
            if (!loopBad && loopActedPass == 5)
                loopPassed++;
            else {
                if (!loopBad) noteMismatch("loop: %s%s", "the pass ended short of its checks", "");
                loopFailed++;
            }
            loopRunning = false;
        }
    }

    // "scale": D227 in the module, its table worked by hand there before the code ran. The patch's data holds
    // E minor and B OUT is in A IN (selftest.sh). `hold` and `keyTo` are what a mouse and a computer key call.
    void scaleLoop(pi_cmd* cmds, uint32_t& n) {
        const uint32_t MBPM = 120000, STEPS = 21, T = 14;
        if (!loopRunning) {
            if (!rate || inputs[A_INPUT].getChannels() != int(PI_TRACKS)) return;
            if (!scaleGiven) scaleGiven = scale.load();
            scale = scaleGiven;
            fresh(SEED);
            capNote = -1;
            for (int k = 0; k < 23; k++) holders[k] = 0;
            latched = 0;
            cmds[n++] = pi_cmd{0, PI_CMD_TEMPO, 0, 0, 0, MBPM};
            cmds[n++] = pi_cmd{0, PI_CMD_SOURCE, 0, 0, 0, PI_SOURCE_TABLE};
            sourceSent = 0;
            loopStep = 0;
            loopFrame = 0;
            loopActedPass = 0;
            loopRunning = true;
            loopBad = false;
            scaleLaid = 0;
            return;
        }
        // The beat, a step of it a frame: the block's commands are fewer than its 64.
        if (scaleLaid <= 16) {
            uint8_t s = uint8_t(scaleLaid++);
            if (s == 16) {  // the clock has run since the first of these: its step 1 is now
                cmds[n++] = pi_cmd{0, PI_CMD_RESET, 0, 0, 0, 0};
                cmds[n++] = pi_cmd{0, PI_CMD_PLAY, 0, 0, 0, 1};
            } else
                for (uint8_t t : {uint8_t(0), uint8_t(T)}) {
                    cmds[n++] = pi_cmd{0, PI_CMD_STEP, t, s, 0, 1};
                    cmds[n++] =
                        pi_cmd{0, PI_CMD_KEEP, t, s, 0, 10000u << 16 | (s & 1 ? 35499u : 35000u)};
                }
            return;
        }
        loopFrame++;
        bool boundary = loopFrame == stepFrame(loopStep + 1, rate, MBPM);
        if (boundary) loopStep++;
        auto put = [&](float to) { params[SLIDER_A].setValue(to); };
        auto choose = [&](int k, bool down) {
            if (down) hold(PI_KEY_SOUND, KEYBOARD, true);
            hold(k, KEYBOARD, down);
            if (!down) hold(PI_KEY_SOUND, KEYBOARD, false);
        };
        if (loopFrame == stepFrame(loopStep, rate, MBPM) + 1) switch (loopStep) {
                case 1:
                    choose(T, true);
                    break;
                case 2:
                    choose(T, false);
                    break;
                case 3:
                    sliderHeld[0] = true;
                    put(35000.f);
                    break;
                case 4:
                    put(35499.f);
                    break;
                case 5:
                    dragEnded(0);
                    break;
                case 7:
                    put(8000.f);
                    break;
                case 8:
                case 12:
                    put(keyTo(0, 4096, view));
                    break;
                case 9:
                    put(keyTo(0, -4096, view));
                    break;
                case 10:
                    choose(0, true);
                    break;
                case 11:
                    choose(0, false);
                    put(35000.f);
                    break;
                case 13:
                    choose(T, true);
                    break;
                case 14:
                    choose(T, false);
                    hold(PI_KEY_BPM, KEYBOARD, true);
                    break;
                case 15:
                    put(20480.f);
                    break;
                case 16:
                    put(0.f);
                    break;
                case 17:
                    hold(PI_KEY_BPM, KEYBOARD, false);
                    break;
                case 18:
                    scale = 0;
                    put(35000.f);
                    break;
            }
        if (loopStep && loopFrame == stepFrame(loopStep, rate, MBPM) + rate / 16) {
            struct Row {
                uint32_t a, param;
                int32_t note;
            };
            static const Row ROWS[STEPS] = {{0, 0, 0},
                                            {32768, 32768, -1},
                                            {32768, 32768, -1},
                                            {32768, 35000, 32768},
                                            {38229, 35499, 38229},
                                            {38229, 35499, 38229},
                                            {38229, 35499, 38229},
                                            {8192, 8000, 8192},
                                            {13654, 13654, 13654},
                                            {8192, 8192, 8192},
                                            {32768, 32768, -1},
                                            {35000, 35000, -1},
                                            {39096, 39096, -1},
                                            {8192, 8192, -1},
                                            {0, 0, -1},
                                            {0, 20479, -1},
                                            {0, 0, -1},
                                            {8192, 8192, -1},
                                            {35000, 35000, -1},
                                            {35000, 35000, -1},
                                            {35000, 35000, -1}};
            const Row& w = ROWS[loopStep];
            uint8_t v[PI_VIEW_SIZE];
            pi_view(e, v, sizeof v);
            bool bpm = loopStep >= 14 && loopStep <= 16, tone = loopStep < 10 || loopStep > 12;
            uint32_t swing = loopStep == 15 ? 15 : 0;
            loopExpect(scaleKeeps.load() && scaleGiven == pi::scaleOf(PI_SCALE_MINOR, 4),
                       "the patch's E minor was not read, or not kept (D227)");
            loopExpect(v[PI_VIEW_SEL] == (tone ? T : 0) && v[PI_VIEW_SWING] == swing &&
                           (bpm ? keyTo(0, 4096, v) == float(w.param + 4096)  // a 16th: no note
                                : u16(v, PI_VIEW_A) == w.a) &&
                           params[SLIDER_A].getValue() == float(w.param) &&
                           capNote.load() == w.note,
                       "slider A by hand, in a scale: not the note, or the parameter or the cap is "
                       "not where it should be (D227)");
            // A sound chosen is heard, so the hit after it reads that one's B.
            bool heard = loopStep < 3 || loopStep == 10 || loopStep == 11 || loopStep == 13 ||
                         loopStep == 14;
            bool held = tone && loopStep <= 18, odd = loopStep & 1;
            uint32_t hit = held ? (odd ? 32768 : 38229) : odd ? 35000 : 35499;
            loopExpect(
                heard || u16(v, PI_VIEW_HIT_A) == hit,
                "slider A by the cable: a tone not held to the scale, or a drum held (D227)");
        }
        if (boundary && loopStep == STEPS) {
            if (!loopBad && loopActedPass == 3 * (STEPS - 1))
                loopPassed++;
            else {
                if (!loopBad) noteMismatch("loop: %s%s", "the pass ended short of its checks", "");
                loopFailed++;
            }
            loopRunning = false;
        }
    }
    uint32_t scaleLaid = 0;

    void loopTest(pi_cmd* cmds, uint32_t& n) {
        if (loop == LOOP_SCALE) {
            scaleLoop(cmds, n);
            return;
        }
        if (loop == LOOP_WRITTEN) {
            writtenLoop(cmds, n);
            return;
        }
        if (loop == LOOP_PATTERNS || loop == LOOP_RESET || loop == LOOP_SAVE || loop == LOOP_DRAG) {
            patternLoop(cmds, n);
            return;
        }
        const uint32_t MBPM = 120000, STEPS = loop == LOOP_LATCH ? 32 : 16;
        if (!loopRunning) {
            // A pass starts once the looped inputs carry what the outputs sent.
            bool ready = loop == LOOP_RETURN ? inputs[RETURN_INPUT].getChannels() == int(PI_TRACKS)
                         : loop == LOOP_FX   ? inputs[FX_RETURN_INPUT].isConnected()
                         : loop == LOOP_SLIDERS
                             ? inputs[A_INPUT].getChannels() == int(PI_TRACKS) &&
                                   inputs[B_INPUT].getChannels() == int(PI_TRACKS)
                             : true;
            if (!ready || !rate) return;
            fresh(SEED);
            shadow = pi_init(mem2, sizeof mem2, rate, SEED);
            if (shadow) givePack(shadow);
            lend(shadow, line2, rate);
            for (int k = 0; k < 23; k++) holders[k] = 0;
            latched = 0;
            cmds[n++] = pi_cmd{0, PI_CMD_TEMPO, 0, 0, 0, MBPM};
            cmds[n++] = pi_cmd{0, PI_CMD_SOURCE, 0, 0, 0, PI_SOURCE_TABLE};
            sourceSent = 0;
            for (uint8_t st = 0; st < 16; st++) {
                if (st % 4 == 0) cmds[n++] = pi_cmd{0, PI_CMD_STEP, 0, st, 0, 1};
                if (st % 8 == 4) cmds[n++] = pi_cmd{0, PI_CMD_STEP, 1, st, 0, 1};
                if (st % 2 == 0 && st % 8 != 6) cmds[n++] = pi_cmd{0, PI_CMD_STEP, 2, st, 0, 1};
                if (st % 8 == 6) cmds[n++] = pi_cmd{0, PI_CMD_STEP, 3, st, 0, 1};
            }
            if (loop == LOOP_SLIDERS) {
                const uint32_t kept[4][2] = {
                    {10000, 20000}, {30000, 40000}, {50000, 60000}, {60000, 10000}};
                for (uint8_t i = 0; i < 4; i++)
                    cmds[n++] =
                        pi_cmd{0, PI_CMD_KEEP, 0, uint8_t(4 * i), 0, kept[i][0] << 16 | kept[i][1]};
            }
            cmds[n++] = pi_cmd{0, PI_CMD_PLAY, 0, 0, 0, 1};
            loopRunning = true;
            loopBad = false;
            loopFrame = 0;
            loopStep = 0;
            loopActedPass = 0;
            return;
        }
        loopFrame++;
        uint8_t v[PI_VIEW_SIZE];
        bool boundary = loopFrame == stepFrame(loopStep + 1, rate, MBPM);
        if (boundary)
            loopStep++;  // the step whose boundary this frame is; its ticks come in this frame's pi_process
        bool after = loopFrame == stepFrame(loopStep, rate, MBPM) +
                                      1;        // a frame after it, where a fixture's keys land
        if (boundary) pi_view(e, v, sizeof v);  // as the step before left it
        uint32_t held = boundary ? u32(v, PI_VIEW_HELD) : 0, fxBit = 1u << PI_KEY_FX;
        if (loop == LOOP_LATCH) {
            bool fxLatched = latched >> PI_KEY_FX & 1;
            if (after) switch (loopStep) {
                    case 2:
                        toggleLatch(PI_KEY_FX);
                        break;  // Ctrl+click fx
                    case 4:
                        hold(1, MOUSE, true);
                        break;  // a click on key 2, held for two steps
                    case 6:
                        hold(1, MOUSE, false);
                        break;
                    case 26:
                        hold(2, MOUSE, true);
                        break;  // a second click, on key 3: no Ctrl+click between
                    case 27:
                        hold(2, MOUSE, false);
                        break;
                    case 28:
                        toggleLatch(PI_KEY_FX);
                        break;  // Ctrl+click fx again: off
                    case 29:
                        hold(1, MOUSE, true);
                        break;  // now key 2 is a tap
                    case 30:
                        hold(1, MOUSE, false);
                        break;
                    case 12:
                        params[SLIDER_A].setValue(40000.f);
                        break;  // a hand on slider A (Session 33)
                }
            if (boundary) switch (loopStep) {
                    case 3:
                        loopExpect(fxLatched && !(held & fxBit),
                                   "fx latched sent fx down with no grid key down");
                        break;
                    case 5:
                        loopExpect(held == (fxBit | 1u << 1) && v[PI_VIEW_HEARD] == 2,
                                   "a click with fx latched did not punch effect 2");
                        break;
                    case 7:
                        loopExpect(fxLatched && held == 0 && u16(v, PI_VIEW_FX_STEPS) == 0x0060,
                                   "after the click fx was not let go, or the latch went, or the "
                                   "lane is not steps 6 and 7");
                        break;
                    case 22:
                        loopExpect(fxLatched && v[PI_VIEW_HEARD] == 2 &&
                                       u16(v, PI_VIEW_FX_STEPS) == 0x0060,
                                   "the lane did not replay under the latch: the latch emptied it");
                        break;
                    case 24:
                        loopExpect(u16(v, PI_VIEW_FX_STEPS) == 0x0060 && v[PI_VIEW_HEARD] == 0,
                                   "the latch changed the lane between clicks");
                        break;
                    case 27:
                        loopExpect(
                            held == (fxBit | 1u << 2) && v[PI_VIEW_HEARD] == 3,
                            "the second click did not punch: the latch let go after the first");
                        break;
                    case 28:
                        loopExpect(fxLatched && held == 0 && u16(v, PI_VIEW_FX_STEPS) == 0x0860,
                                   "the second click did not write step 12 alone");
                        break;
                    case 29:
                        fires1 = v[PI_VIEW_FIRES + 1];
                        break;
                    // Session 33 (D99): the module reads the sliders on its 16-frame scan; until now no
                    // self-test moved one outside a fixture, which scans every frame. Found by planting
                    // a fault that read them only in a fixture: nothing failed.
                    case 13:
                        loopExpect(u16(v, PI_VIEW_A) == 40000,
                                   "slider A moved on a player's module did not reach the core by "
                                   "the next step");
                        break;
                    case 30:
                        loopExpect(!fxLatched && held == 1u << 1 && v[PI_VIEW_HEARD] == 0 &&
                                       v[PI_VIEW_FIRES + 1] == uint8_t(fires1 + 1),
                                   "with the latch off key 2 was not a plain tap");
                        break;
                }
        } else if (loop != LOOP_SLIDERS && after && (loopStep == 4 || loopStep == 8)) {
            // fx and the key on one frame: process() sends fx down first and up last (D78's order).
            float to = loopStep == 4 ? 1.f : 0.f;
            params[KEY_PARAMS + PI_KEY_FX].setValue(to);
            params[KEY_PARAMS + (loop == LOOP_RETURN ? 1 : fxLoopEffect() - 1)].setValue(to);
        }
        if (boundary && loopStep == STEPS) {
            uint32_t need = loop == LOOP_LATCH ? 8u : 1u;
            if (!loopBad && loopActedPass >= need)
                loopPassed++;
            else {
                if (!loopBad)
                    noteMismatch("loop: %s%s", "the pass ended without the loop being heard", "");
                loopFailed++;
            }
            loopRunning = false;  // the next frame starts again, fresh
        }
    }

    // The shadow's frame, and the module's held to it. `in` is what the module gave the core,
    // `io` what came back, `channels` the layout it asked for.
    void loopShadow(const pi_cmd* cmds, uint32_t n, const float* in, const float* io,
                    uint32_t channels) {
        if (!shadow) return;
        pi_cmd sc[PI_EVENTS_MIN + 48];
        uint32_t sn = 0;
        if (loopFrame == 0) {  // the routes this patch should give
            if (loop == LOOP_RETURN)
                sc[sn++] = pi_cmd{0, PI_CMD_ROUTE, PI_ROUTE_SOUNDS, 0, 0, 0xffffu};
            if (loop == LOOP_FX) {  // FX SEND and FX RETURN are patched: the settings count
                sc[sn++] = pi_cmd{0, PI_CMD_ROUTE, PI_ROUTE_FX, 0, 0, fxSettings().route(true)};
                sc[sn++] =
                    pi_cmd{0, PI_CMD_ROUTE, PI_ROUTE_FX_INSERT, 0, 0, fxSettings().insert(true)};
                shadowJacks.clearSend();
            }
            if (loop == LOOP_SLIDERS) {
                sc[sn++] = pi_cmd{0, PI_CMD_ROUTE, PI_ROUTE_A, 0, 0, 0xffffu};
                sc[sn++] = pi_cmd{0, PI_CMD_ROUTE, PI_ROUTE_B, 0, 0, 0xffffu};
            }
        }
        for (uint32_t i = 0; i < n; i++)
            if (cmds[i].type != PI_CMD_ROUTE) sc[sn++] = cmds[i];
        float sio[PI_AUDIO_LOOP_SLIDERS] = {};
        uint32_t want = loop == LOOP_SLIDERS ? PI_AUDIO_LOOP_SLIDERS : PI_AUDIO_LOOP;
        if (loop == LOOP_RETURN) pi::returnIn(sio, prevVoices, 0xffffu);
        if (loop == LOOP_FX)
            pi::fxReturnIn(sio, prevSend, int(PI_TRACKS));  // the cable carries all sixteen
        if (loop == LOOP_SLIDERS) {
            pi::sliderIn(sio, PI_LOOP_A, prevA, 0xffffu);
            pi::sliderIn(sio, PI_LOOP_B, prevB, 0xffffu);
        }
        pi_event sev[PI_EVENTS_MIN];
        pi_process(shadow, 1, sc, sn, sev, PI_EVENTS_MIN, sio, want);
        uint8_t a[PI_VIEW_SIZE], b[PI_VIEW_SIZE];
        pi_view(e, a, sizeof a);
        pi_view(shadow, b, sizeof b);
        if (channels != want)
            loopFail("the module asked the core for another layout than its cables need");
        else if (std::memcmp(io, sio, want * sizeof(float)))
            loopFail("a frame is not the core's own, given what the cables carry");
        else if (std::memcmp(a, b, PI_VIEW_SIZE))
            loopFail("the view is not the core's own, given what the cables carry");
        else
            loopHeld++;
        std::memcpy(shadowIo, sio, sizeof shadowIo);
        if (loop == LOOP_FX)
            shadowJacks.fxSend(sio, b[PI_VIEW_HEARD], pi::rampStep(rate), shadowSend);
        // Was the loop heard? An effect on returned sound moves the mix off the plain sum of what
        // came back; a slider input shows as a last hit that is not what the output says.
        bool acted = false;
        if (loop == LOOP_SLIDERS)
            acted = u16(a, PI_VIEW_HIT_A) !=
                    uint32_t(std::lround(io[PI_LOOP_A + a[PI_VIEW_SEL]] * 65535.f));
        else if (a[PI_VIEW_HEARD]) {
            float sum = 0.f;
            for (uint32_t t = 0; t < PI_TRACKS; t++) sum += loop == LOOP_RETURN ? in[t] : io[t];
            acted = std::fabs(io[PI_LOOP_MIX] - sum) > 1e-3f;
        }
        if (acted) {
            loopActedPass++;
            loopActed++;
        }
    }

    // And what the looped output itself carries, once it is written: the shadow's own channel,
    // in volts. (Without this a wrong signal on FX SEND came back, was taken, and matched: the
    // shadow is given the module's own outputs. Found by planting it.) FX SEND's sixteen
    // channels, bit for bit what jacks.hpp makes of the shadow's frame and view. VOICES, A OUT
    // and B OUT bit for bit too: the shadow's channel times 5 or 10, the multiply jacks.hpp makes.
    //
    // Issue 59, 2026-12-04: by bits, not by a float `==`. Until then these three were held with
    // `==`, which the compiler makes a `ucomiss` and a branch on its flags; Rack's Intel half under
    // Rosetta 2 (CI's mac-x64 job, on an Apple silicon runner) took that branch about once in
    // 80,000 frames a module with both operands bit for bit equal, as the registers ucomiss
    // compared showed when caught (00000000 against 00000000, 40a000a0 against 40a000a0; run
    // 47348615193), and the same two registers compared again said equal. Never on native Intel
    // (GitHub's macos-15-intel, the same build with `==`: 0 of 20 loop patches, 0 of 20 loads;
    // run 47364416302), arm64, Linux or Windows. Comparing the bits is an integer compare, which does not go through
    // that instruction, and is stricter than `==` (a -0 for a +0 is now a failure too).
    static bool sameBits(float a, float b) {
        uint32_t x, y;
        std::memcpy(&x, &a, sizeof x);
        std::memcpy(&y, &b, sizeof y);
        return x == y;
    }
    void loopOutputs() {
        bool ok = true;
        if (loop == LOOP_FX)
            ok = outputs[FX_SEND_OUTPUT].getChannels() == int(PI_TRACKS) &&
                 !std::memcmp(outputs[FX_SEND_OUTPUT].getVoltages(), shadowSend, sizeof shadowSend);
        for (uint32_t t = 0; t < PI_TRACKS; t++) {
            if (loop == LOOP_RETURN)
                ok = ok && sameBits(outputs[VOICES_OUTPUT].getVoltage(t), 5.f * shadowIo[t]);
            if (loop == LOOP_SLIDERS)
                ok = ok &&
                     sameBits(outputs[A_OUTPUT].getVoltage(t), 10.f * shadowIo[PI_LOOP_A + t]) &&
                     sameBits(outputs[B_OUTPUT].getVoltage(t), 10.f * shadowIo[PI_LOOP_B + t]);
        }
        if (!ok) loopFail("a looped output does not carry the core's own channel, in volts");
    }

    void process(const ProcessArgs& args) override {
        if (!e) return;
        // Efficiency (AGENTS.md's rules; measured with perf in Session 13): nothing below
        // calls libm, takes a lock or makes a full memory barrier on a frame where nothing moved.
        uint32_t r = rate;
        if (args.sampleRate != rateSeen) {
            rateSeen = args.sampleRate;
            r = uint32_t(std::lround(rateSeen));
        }
        if (r != rate) {
            pi_set_sample_rate(e, r);
            lend(e, line, r);  // a new rate forgets the line (§18): lend it again
            if (rate != 0 && fixture >= 0 && running &&
                !edgesRun) {  // the table's frames start again
                aborted++;
                running = false;
            }
            if (rate != 0 && loopRunning) {  // and a loop pass
                aborted++;
                loopRunning = false;
            }
            rate = r;
            lastRate = r;
            msFrames = std::max<uint32_t>(1, r / 1000);
            gateFrames = std::max<uint32_t>(1, r / 100);
            viewFrames = r / 60;
            saveFrames = std::max<uint32_t>(1, r / 4);
            sendStep = pi::rampStep(r);
        }
        if (freshWanted.load(std::memory_order_relaxed) && freshWanted.exchange(false)) fresh(SEED);
        if (const Snap* s = inbox.take()) {
            (pi_load(e, s->b, s->len) == PI_OK ? loadsOk : loadsRefused)++;
            if (beatStage ==
                1) {  // a beat file fixture's beat, as the module's own path delivered it
                std::memcpy(beatSnap, s->b, s->len);
                beatSnapLen = s->len;
            }
            loadsTaken++;
            reseat = true;  // §20: a load is the one time a cap moves to what the beat holds
            mustPublish = true;
            viewNow = true;
        }

        bool edges = inputs[CLOCK_INPUT].isConnected();
        bool resetIn = resetTrig.process(inputs[RESET_INPUT].getVoltage(), 0.1f, 2.f);
        bool clockIn = clockTrig.process(inputs[CLOCK_INPUT].getVoltage(), 0.1f, 2.f);
        if (resetIn)
            sinceReset = 0;
        else if (sinceReset < 0xffffffffu)
            sinceReset++;
        if (sinceReset < msFrames) clockIn = false;
        // D138: PLAY in, read every frame as CLOCK and RESET; acted on only by the instrument
        // (a self-test plays alone). A finger on play wins: keyDown is what the core was told.
        bool playPatched = inputs[PLAY_INPUT].isConnected();
        bool playPress = playIn.frame(
            playPatched, playPatched ? inputs[PLAY_INPUT].getVoltage() : 0.f,
            view[PI_VIEW_FLAGS] & PI_VIEW_FLAG_PLAYING, keyDown[PI_KEY_PLAY], gateFrames);

        pi_cmd cmds[PI_EVENTS_MIN + 40];
        uint32_t n = 0;
        int wanted = fixtureWanted.load(std::memory_order_relaxed);
        if (wanted >= int(FIXTURES.size())) wanted = -1;
        int loopNow = wanted >= 0 ? int(LOOP_NONE) : loopWanted.load(std::memory_order_relaxed);
        // Issue 59: only a module under self-test asks. The instrument pays two compares of
        // what this frame has already read.
        if ((wanted >= 0 || loopNow != LOOP_NONE) && testOver(args.frame)) return;
        if (loopNow != loop) {
            if (loopRunning) aborted++;
            loopRunning = false;
            loop = loopNow;
        }
        if (wanted >= 0) {
            if (fixture != wanted || edgesRun != edges) {
                if (running) aborted++;
                running = false;
                fixture = wanted;
                edgesRun = edges;
            }
            selfTest(cmds, n, clockIn);
            if (asking) return;  // only a self-test with a pattern module beside it
            pi_cmd drop;
            while (menu.pop(drop)) {
            }  // the self-test plays alone
        } else if (loop != LOOP_NONE) {
            fixture = -1;
            loopTest(cmds, n);
            // RESET as the instrument sends it (only "reset" patches it: its own TRIGGERS).
            if (resetIn && loopRunning) cmds[n++] = pi_cmd{0, PI_CMD_RESET, 0, 0, 0, 0};
            pi_cmd drop;
            while (menu.pop(drop)) {
            }  // a loop self-test plays alone too
        } else {
            if (fixture >= 0) {  // the self-test was left: the instrument, empty
                fixture = -1;
                running = false;
                testedFixture = -1;
                fresh(SEED);
            }
            // Which source, a pure function (jacks.hpp): ABI 15 adds one edge a beat (D100).
            int source = int(pi::source(edges, clockBeat.load(std::memory_order_relaxed)));
            if (source != sourceSent) {
                cmds[n++] = pi_cmd{0, PI_CMD_SOURCE, 0, 0, 0, uint32_t(source)};
                sourceSent = source;
            }
            if (resetIn) cmds[n++] = pi_cmd{0, PI_CMD_RESET, 0, 0, 0, 0};
            // D138 (ENGINE.md §19, designed 2026-11-27): PLAY in presses play as a finger does,
            // down and up on this frame, after RESET and before CLOCK, so a press on the frame
            // an edge arrives starts on that edge. The core decides what the press means (D51,
            // §13). The view's playing flag is as of the last frame: only a command or a load
            // moves it, and both read the view.
            if (playPress) {
                cmds[n++] = pi_cmd{0, PI_CMD_KEY_DOWN, uint8_t(PI_KEY_PLAY), 0, 0, 0};
                cmds[n++] = pi_cmd{0, PI_CMD_KEY_UP, uint8_t(PI_KEY_PLAY), 0, 0, 0};
            }
            // D221: the pattern modules' triggers, before CLOCK. The view is as of the last frame, so an
            // edit that waits is left for the next one: a click on the same place would let it go.
            bool drove = false;
            pi::DriveMessage &l = *(pi::DriveMessage*)leftExpander.consumerMessage,
                             &r = *(pi::DriveMessage*)rightExpander.consumerMessage;
            if (l.any() || r.any()) {
                pi::DriveMessage m = {uint8_t(l.bar + r.bar), uint8_t(l.now + r.now),
                                      uint8_t(l.reset + r.reset)};
                l = r = pi::DriveMessage{};
                n += pi::driveChain(view, m, cmds + n);
                drove = true;
                if (m.reset) {  // as RESET's own: no CLOCK for a millisecond
                    sinceReset = 0;
                    clockIn = false;
                }
            }
            if (edges && clockIn) cmds[n++] = pi_cmd{0, PI_CMD_CLOCK, 0, 0, 0, 0};
            pi_cmd c;
            while (!drove && n < 40 && menu.pop(c)) {
                cmds[n++] = c;
                if (c.type == PI_CMD_KEY_DOWN || c.type == PI_CMD_KEY_UP)
                    told(c.a, c.type == PI_CMD_KEY_DOWN);
            }
        }

        // A parameter's change is what a finger did (ENGINE.md §13), in key order. Read on every
        // 16th frame and the first (D99; jacks.hpp, pi::scans), and on every frame of a fixture
        // self-test; a change is sent on the frame it is read. The loop self-tests scan as a
        // player's module does. Until Session 33 this read every frame: the 23 keys' compare was
        // 28% of this function's samples, stopped (Session 29; LEARNINGS.md, Session 33).
        bool scan = pi::scans(scanFrame++, fixture >= 0);
        if (firstFrame) {  // what a patch saved is where the parameters start, not a press
            firstFrame = false;
            for (int k = 0; k < 23; k++) keyDown[k] = params[KEY_PARAMS + k].getValue() > 0.5f;
            for (int s = 0; s < 2; s++) {
                sliderSeen[s] = params[SLIDER_A + s].getValue();
                sliderSent[s] = uint32_t(clamp(int(std::lround(sliderSeen[s])), 0, 65535));
                hand[s] = capAt[s] = sliderSent[s];
            }
        }
        uint32_t changed = 0;
        if (scan)
            for (int k = 0; k < 23; k++)
                changed |= uint32_t((params[KEY_PARAMS + k].getValue() > 0.5f) != keyDown[k]) << k;
        if (changed) {
            // In key order, but for this: on one frame a function key goes down before any grid
            // key and comes up after them, as a hand holds one (and as D78's latch needs: fx down,
            // then the key; the key up, then fx).
            // D222: sound, bpm, function or fx going down finishes `pattern` first, so then it comes up
            // before them all.
            const uint32_t ENDS = pi::KeyTaker::OWN & ~(1u << PI_KEY_PATTERN);
            uint32_t downs = 0;
            for (int k = 16; k < 23; k++) downs |= uint32_t(!keyDown[k]) << k;
            if ((changed >> PI_KEY_PATTERN & 1) && keyDown[PI_KEY_PATTERN] &&
                (changed & downs & ENDS)) {
                cmds[n++] = pi_cmd{0, PI_CMD_KEY_UP, uint8_t(PI_KEY_PATTERN), 0, 0, 0};
                keyDown[PI_KEY_PATTERN] = false;
                told(int(PI_KEY_PATTERN), false);
                changed &= ~(1u << PI_KEY_PATTERN);
            }
            for (int pass = 0; pass < 3; pass++)
                for (int k = pass == 1 ? 0 : 16; k < (pass == 1 ? 16 : 23); k++) {
                    bool down = !keyDown[k];
                    if (!(changed >> k & 1) || (pass == 0 && !down) || (pass == 2 && down) ||
                        n >= PI_EVENTS_MIN + 30)
                        continue;
                    if (k < 16) {  // the pattern module beside us may be waiting for it (D218)
                        uint32_t held = 0;
                        for (int f = 16; f < 23; f++) held |= uint32_t(keyDown[f]) << f;
                        if (taker.takes(k, down, held)) {
                            keyDown[k] = down;
                            changed &= ~(1u << k);
                            continue;
                        }
                    }
                    cmds[n++] = pi_cmd{
                        0, uint8_t(down ? PI_CMD_KEY_DOWN : PI_CMD_KEY_UP), uint8_t(k), 0, 0, 0};
                    keyDown[k] = down;
                    told(k, down);
                    changed &= ~(1u << k);  // sent: the last pass must not send it back up
                }
        }
        for (int s = 0; s < 2 && scan; s++) {
            // §20 (D193): the count first, then the value, so that a drag seen to have ended has
            // its last value here too; and the value sent first. The other way round, a value read
            // late would arm the slider again with nothing left to let it go.
            uint32_t ends = sliderEnds[s].load(std::memory_order_acquire);
            if (looseEnd[s] && n < PI_EVENTS_MIN + 32) {  // before a move, which begins it again
                cmds[n++] = pi_cmd{0, PI_CMD_PARAM_END, uint8_t(s), 0, 0, 0};
                looseEnd[s] = false;
            }
            float pv = params[SLIDER_A + s].getValue();
            if (pv != sliderSeen[s]) {
                sliderSeen[s] = pv;
                uint32_t v = uint32_t(clamp(int(std::lround(pv)), 0, 65535));
                // `before`, above: the slider put back, by nothing that is on it. Nothing is sent
                // and the drawn cap stands there. A pointer on the slider, or just off it, always
                // moves it.
                if (pv == before[s] && ends == endsSeen[s] &&
                    !sliderHeld[s].load(std::memory_order_relaxed)) {
                    sliderSent[s] = v;
                } else if (v != sliderSent[s] && n < PI_EVENTS_MIN + 32) {
                    // D227: the engine is told the note, and the cap stands there. The parameter
                    // keeps `v`, to which Rack adds the drag's next movement.
                    uint32_t to = s ? PI_SNAP_NONE : noteFor(view, v, PI_SNAP_NEAREST);
                    if (keyDown[PI_KEY_BPM]) to = PI_SNAP_NONE;  // the view may not show it yet
                    if (!s) capNote.store(to == PI_SNAP_NONE ? -1 : int32_t(to));
                    sliderSent[s] = v;
                    if (to != PI_SNAP_NONE) v = to;
                    cmds[n++] = pi_cmd{0, PI_CMD_PARAM, uint8_t(s), 0, 0, v};
                    capAt[s] = v;
                    before[s] = -1.f;
                    loose[s] = sliderHeld[s].load(std::memory_order_relaxed) || ends != endsSeen[s]
                                   ? -1
                                   : -2;
                    if (!keyDown[PI_KEY_BPM])
                        hand[s] = v;  // with bpm held it is swing or tempo (§13)
                }
            }
            if (ends != endsSeen[s] && n < PI_EVENTS_MIN + 34) {
                cmds[n++] = pi_cmd{0, PI_CMD_PARAM_END, uint8_t(s), 0, 0, 0};
                endsSeen[s] = ends;
            }
        }

        // Sound in (ENGINE.md §19; jacks.hpp). Which inputs are taken is ROUTE's, sent when it
        // changes; and the layout is the smallest that carries what is patched: with none of the
        // seven new jacks or RETURN in use it is PI_AUDIO_BOTH, the frame this module always asked for.
        // The effects' settings (ROUTE 1 and 4, ABI 11) count only while FX SEND or FX RETURN is
        // patched (D88 item 9).
        uint32_t route[5];
        bool fxPatched =
            outputs[FX_SEND_OUTPUT].isConnected() || inputs[FX_RETURN_INPUT].isConnected();
        pi::FxSettings fxSet = fxSettings();
        route[PI_ROUTE_SOUNDS] = pi::returnMask(returnChosen.load(std::memory_order_relaxed),
                                                inputs[RETURN_INPUT].getChannels());
        route[PI_ROUTE_FX] = fxSet.route(fxPatched);
        route[PI_ROUTE_A] =
            pi::returnMask(aChosen.load(std::memory_order_relaxed), inputs[A_INPUT].getChannels());
        route[PI_ROUTE_B] =
            pi::returnMask(bChosen.load(std::memory_order_relaxed), inputs[B_INPUT].getChannels());
        route[PI_ROUTE_FX_INSERT] = fxSet.insert(fxPatched);
        bool slidersOn = route[PI_ROUTE_A] || route[PI_ROUTE_B] ||
                         outputs[A_OUTPUT].isConnected() || outputs[B_OUTPUT].isConnected();
        bool loopOn = route[PI_ROUTE_SOUNDS] || fxPatched;
        uint32_t channels = pi::layout(slidersOn, loopOn);
        for (uint8_t a = 0; a < 5; a++)
            if (route[a] != routeSent[a] && n < PI_EVENTS_MIN + 36) {
                cmds[n++] = pi_cmd{0, PI_CMD_ROUTE, a, 0, 0, route[a]};
                routeSent[a] = route[a];
                routeShown[a].store(route[a], std::memory_order_relaxed);
            }
        float io[PI_AUDIO_LOOP_SLIDERS];
        if (channels != PI_AUDIO_BOTH) {
            if (route[PI_ROUTE_SOUNDS])
                pi::returnIn(io, inputs[RETURN_INPUT].getVoltages(), route[PI_ROUTE_SOUNDS]);
            // Always given: the core reads it on every loop frame (ABI 11). Every channel the
            // cable carries, summed (D88 item 11); unpatched, 0, which adds nothing.
            pi::fxReturnIn(io, inputs[FX_RETURN_INPUT].getVoltages(),
                           inputs[FX_RETURN_INPUT].getChannels());
            if (route[PI_ROUTE_A]) {
                pi::sliderIn(io, PI_LOOP_A, inputs[A_INPUT].getVoltages(), route[PI_ROUTE_A]);
                scaleIn.hold(io, route[PI_ROUTE_A], u16(view, PI_VIEW_SAMPLED),
                             scale.load(std::memory_order_relaxed));
            }
            if (route[PI_ROUTE_B])
                pi::sliderIn(io, PI_LOOP_B, inputs[B_INPUT].getVoltages(), route[PI_ROUTE_B]);
        }
        float given[PI_TRACKS];
        bool shadowed = loopRunning && loopHasShadow(loop);
        if (shadowed) std::memcpy(given, io, sizeof given);
        pi_event ev[PI_EVENTS_MIN];
        uint32_t count = pi_process(e, 1, cmds, n, ev, PI_EVENTS_MIN, io, channels);
        if (shadowed) loopShadow(cmds, n, given, io, channels);
        // The view: on any frame a command or a load could have moved it, so the volume and the
        // caps below are exact, and every self-test frame; else every 16th, for the drawing
        // (the playhead and the counts move with the clock, and 16 frames is under 0.4 ms).
        bool viewRead =
            viewNow || n || count || fixture >= 0 || loop != LOOP_NONE || (++frames & 15) == 0;
        if (viewRead) pi_view(e, view, sizeof view);
        viewNow = false;

        // D138, the play self-test's count: only while PLAY in is patched, so a module without
        // it pays one test a frame.
        if (playPatched) {
            if (!playTested.load(std::memory_order_relaxed)) playTested = true;
            bool now = view[PI_VIEW_FLAGS] & PI_VIEW_FLAG_PLAYING;
            if (now && !wasPlaying)
                playStarts.store(playStarts.load(std::memory_order_relaxed) + 1,
                                 std::memory_order_relaxed);
            wasPlaying = now;
            uint64_t sum = playSum.load(std::memory_order_relaxed);
            uint32_t steps = 0;
            for (uint32_t i = 0; i < count; i++)
                if (ev[i].type == PI_EV_STEP) {
                    sum = sum * 1000003u + uint64_t(args.frame) * 16u + ev[i].step;
                    steps++;
                }
            if (steps) {
                playSum.store(sum, std::memory_order_relaxed);
                playSteps.store(playSteps.load(std::memory_order_relaxed) + steps,
                                std::memory_order_relaxed);
            }
        }

        if (fixture >= 0 && running) {
            const RhythmFixture& fx = FIXTURES[fixture];
            for (uint32_t i = 0; i < count; i++, got++) {
                if (mismatch) continue;
                const pi_event& x = ev[i];
                bool ok = got < fx.expect.size();
                if (ok) {
                    const pi_event& w = fx.expect[got];
                    ok = x.tick == w.tick && x.type == w.type && x.track == w.track &&
                         x.step == w.step;
                }
                if (!ok) {
                    mismatch = true;
                    char a[80], b[80];
                    std::snprintf(b, sizeof b, "%u %s %u %u", x.tick,
                                  x.type == PI_EV_TRIG ? "trig" : "step", x.track, x.step);
                    if (got < fx.expect.size()) {
                        const pi_event& w = fx.expect[got];
                        std::snprintf(a, sizeof a, "line %u: %u %s %u %u", got + 1, w.tick,
                                      w.type == PI_EV_TRIG ? "trig" : "step", w.track, w.step);
                    } else
                        std::snprintf(a, sizeof a, "line %u: the end of the trace", got + 1);
                    noteMismatch("trace, expected %s, got %s", a, b);
                }
            }
            frameInRun++;
        }

        // §20 (D194; from D75 until then one hand for all sixteen): a cap is where the hand left
        // the chosen sound's slider. It moves by itself when another sound is chosen, to that
        // sound's; while bpm is held, to show swing and tempo, and back when it is let go; and
        // after a load, to what was loaded. Never while a pointer is on it. The parameter moves,
        // and the frame's scan above will not hear it as a press.
        bool bpmHeld = u32(view, PI_VIEW_HELD) >> PI_KEY_BPM & 1;
        // With bpm held the view has swing and tempo there, no sound's: wait until it is let go.
        bool chosen = viewRead && !bpmHeld && view[PI_VIEW_SEL] != handOf;
        if (chosen) handOf = view[PI_VIEW_SEL];
        for (int s = 0; s < 2; s++) {
            uint32_t shown = u16(view, PI_VIEW_A + 2 * s);
            if ((reseat && viewRead) || chosen) hand[s] = shown;
            uint32_t want = bpmHeld ? shown : hand[s];
            if (!sliderHeld[s].load(std::memory_order_relaxed) && want != capAt[s]) {
                if (before[s] < 0.f) before[s] = sliderSeen[s];
                params[SLIDER_A + s].setValue(float(want));
                sliderSent[s] = capAt[s] = want;
                sliderSeen[s] = float(want);
                if (!s) capNote.store(-1);
            }
        }
        if (viewRead) reseat = false;
        const uint8_t RECORDS = PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_WRITE;
        for (int s = 0; s < 2 && viewRead; s++) {
            if (loose[s] == -1) continue;
            int64_t step = u32(view, PI_VIEW_TICK) / 96;
            if ((view[PI_VIEW_FLAGS] & RECORDS) != RECORDS || keyDown[PI_KEY_WRITE] || bpmHeld)
                loose[s] = -1;
            else if (loose[s] == -2)
                loose[s] = step;
            else if (step != loose[s]) {
                loose[s] = -1;
                looseEnd[s] = true;
            }
        }

        // The jacks, out (jacks.hpp). VOICES is worked out only while patched (Session 39);
        // TRIGGERS' timers count every frame and only its live channels are written, patched or
        // not, so its voltages are always the pulses' (they start at 0 in Rack).
        if (route[PI_ROUTE_SOUNDS])
            returnFrames.store(++returnFramesSeen, std::memory_order_relaxed);
        // The self-test writes TRIGGERS and FX GATES anyway, to count and to hold them.
        bool trigOut = outputs[TRIGGERS_OUTPUT].isConnected() || fixture >= 0,
             voicesOut = outputs[VOICES_OUTPUT].isConnected();
        if (trigOut) outputs[TRIGGERS_OUTPUT].setChannels(PI_TRACKS);
        if (voicesOut) outputs[VOICES_OUTPUT].setChannels(PI_TRACKS);
        uint32_t left =
            jacks.frame(io, ev, count, msFrames, outputs[TRIGGERS_OUTPUT].getVoltages(), trigOut,
                        voicesOut ? outputs[VOICES_OUTPUT].getVoltages() : nullptr);
        if (left) pulses += left;  // what left, counted
        outputs[AUDIO_OUTPUT].setVoltage(jacks.audioOut(io[PI_LOOP_MIX]));
        // FX GATES (D68 item 1): what is heard is the view's, which is read on every frame a
        // command or a step could have changed it.
        if (outputs[FX_GATES_OUTPUT].isConnected() || fixture >= 0) {
            outputs[FX_GATES_OUTPUT].setChannels(PI_TRACKS);
            for (uint32_t t = 0; t < PI_TRACKS; t++)
                outputs[FX_GATES_OUTPUT].setVoltage(pi::gate(view[PI_VIEW_HEARD], t), t);
        }
        // FX SEND (D88 items 4 and 5): sixteen ramps, made here from the core's bus and the view's
        // `heard`, which is read on every frame a command or a step could change it, so a gain
        // leaves 0 on the frame the core's own ramp does. Every channel always live; a gain at 0
        // is not visited. Run on every loop frame, patched or not, so it never stands still.
        if (channels != PI_AUDIO_BOTH) {
            if (outputs[FX_SEND_OUTPUT].isConnected())
                outputs[FX_SEND_OUTPUT].setChannels(PI_TRACKS);
            jacks.fxSend(io, view[PI_VIEW_HEARD], sendStep, outputs[FX_SEND_OUTPUT].getVoltages());
        } else if (jacks.fxLive) {  // no bus in this layout: the send's gains go to 0 at once
            jacks.clearSend();
            for (uint32_t t = 0; t < PI_TRACKS; t++) outputs[FX_SEND_OUTPUT].setVoltage(0.f, t);
        }
        if (outputs[A_OUTPUT].isConnected()) {
            outputs[A_OUTPUT].setChannels(PI_TRACKS);
            jacks.sliderOut(io, PI_LOOP_A, outputs[A_OUTPUT].getVoltages());
        }
        if (outputs[B_OUTPUT].isConnected()) {
            outputs[B_OUTPUT].setChannels(PI_TRACKS);
            jacks.sliderOut(io, PI_LOOP_B, outputs[B_OUTPUT].getVoltages());
        }
        if (shadowed) loopOutputs();
        if (loop != LOOP_NONE) {  // what a cable from each output carries to the next frame's input
            std::memcpy(prevVoices, outputs[VOICES_OUTPUT].getVoltages(), sizeof prevVoices);
            std::memcpy(prevSend, outputs[FX_SEND_OUTPUT].getVoltages(), sizeof prevSend);
            std::memcpy(prevA, outputs[A_OUTPUT].getVoltages(), sizeof prevA);
            std::memcpy(prevB, outputs[B_OUTPUT].getVoltages(), sizeof prevB);
        }
        if (jacks.notFinite != notFiniteSeen)
            notFinite.store(notFiniteSeen = jacks.notFinite, std::memory_order_relaxed);
        uint32_t mv = uint32_t(std::fabs(outputs[AUDIO_OUTPUT].getVoltage()) * 1000.f);
        if (mv > peakMillivolts.load(std::memory_order_relaxed))
            peakMillivolts.store(mv, std::memory_order_relaxed);

        // ENGINE.md §14: hand the view on when anything past the tick has changed, and at least
        // sixty times a second while playing.
        // Compared only on a frame the view was read (issue 250): pi_view above is the one writer
        // of `view`, and `shownView` is written only here, as a copy of it, so on any other frame
        // the two are as the last comparison left them. Until then every frame compared, 356
        // bytes since ABI 18 (92 before): measured on a headless Rack, the pull request has it.
        sincePublish++;
        bool playing = view[PI_VIEW_FLAGS] & PI_VIEW_FLAG_PLAYING;
        if (!viewEverShown ||
            (viewRead && std::memcmp(view + 4, shownView + 4, PI_VIEW_SIZE - 4)) ||
            (playing && sincePublish >= viewFrames)) {
            std::memcpy(viewOut.write().b, view, PI_VIEW_SIZE);
            viewOut.publish();
            std::memcpy(shownView, view, PI_VIEW_SIZE);
            viewEverShown = true;
            sincePublish = 0;
            uint32_t ps = uint32_t(u16(view, PI_VIEW_USED)) << 16 |
                          uint32_t(view[PI_VIEW_CHAIN_LEN]) << 8 | view[PI_VIEW_PATTERN];
            if (ps != patternShown.load(std::memory_order_relaxed))
                patternShown.store(ps, std::memory_order_relaxed);
        }

        // ENGINE.md §8: when what a snapshot would hold has changed, save into our own buffer and
        // hand it over. The saving thread never touches the engine. Since ABI 16 (§21, "Saving
        // while playing"; D133 item 9) at most four times a second, the last move always once a
        // quarter second has passed, and at once when dataToJson asks: a save of sixteen patterns
        // costs about 78 µs, and a slider drag moves the generation on every 16th frame.
        uint32_t g = pi_generation(e);
        bool moved = g != generation || mustPublish;
        uint32_t ask = saveAsk.load(std::memory_order_relaxed);
        bool asked = ask != saveGate.answered;
        if (saveGate.frame(moved, ask, saveFrames)) {
            generation = g;
            mustPublish = false;
            moved = false;
            Snap& s = saved.write();
            s.len = pi_save(e, s.b, PI_SNAPSHOT_SIZE);
            s.loads = loadsTaken.load(std::memory_order_relaxed);
            // ABI 16 (§21): version 5 is as long as pi_save says, rarely PI_SNAPSHOT_SIZE; 0 is
            // the only refusal.
            if (s.len != 0) {
                saved.publish();
                published++;
                if (asked) savesAsked++;
            }
        }
        if (moved != unsavedSent) unsaved.store(unsavedSent = moved, std::memory_order_release);
        if (ask != saveDoneSent)
            saveDone.store(saveDoneSent = ask,
                           std::memory_order_release);  // after the save it asked for
        uint32_t d = pi_dropped(e);
        if (d != droppedSeen) dropped.store(droppedSeen = d, std::memory_order_relaxed);
    }

    void onReset(const ResetEvent& ev) override {
        Module::onReset(ev);  // the parameters to their defaults
        initialize();
    }
    // Initialize's own part, unchanged by issue 164 (D142 item 4: it gives the empty beat, never the
    // bank's): split out of onReset only so the bank's self-test can call it without Rack's UI
    // thread, which Module::onReset needs (a ParamQuantity reads APP).
    void initialize() {
        for (int k = 0; k < 23; k++) holders[k] = 0;
        latched = 0;
        patternChord = false;
        besideAnswer("");
        returnChosen = -1;
        aChosen = -1;
        bChosen = -1;
        fxRack = 0;
        fxInPlace = 0;
        clockBeat = false;  // D100 item 6
        freshWanted = true;
    }

    // ---- The beat in and out, on Rack's other threads. A patch's "snapshot" goes through these
    // two, and so will the menu's beat file (docs/BEAT.md; issue 142): pib_read's bytes into
    // queueLoad, currentSnapshot's into pib_write (beat/, issue 140). No reader here: D134. ----

    // The beat as it is now, as snapshot bytes; empty if there is none yet. §21: the audio thread
    // saves at most four times a second. If the engine holds a move it has not saved, ask for a
    // save and wait for it: the audio thread makes it on its next frame. 50 ms at most, so a
    // stopped engine (or one never run) costs little; then the last save made is given, as before
    // ABI 16. Never the audio thread's wait.
    std::vector<uint8_t> currentSnapshot() {
        if (unsaved.load(std::memory_order_acquire)) {
            uint32_t want = saveAsk.fetch_add(1, std::memory_order_acq_rel) + 1;
            int ms = 0;
            for (; ms < 50 && int32_t(saveDone.load(std::memory_order_acquire) - want) < 0; ms++)
                std::this_thread::sleep_for(std::chrono::milliseconds(1));
            (int32_t(saveDone.load(std::memory_order_acquire) - want) < 0 ? asksLate
                                                                          : asksAnswered)++;
        }
        uint32_t loads = 0;
        std::vector<uint8_t> s = newest(&loads);
        // A load asked for and not yet taken by the audio thread is still the beat to keep.
        return !s.empty() && loads >= loadsAsked ? s : pendingLoad;
    }
    // The newest snapshot published, copied out under the readers' lock (D187 item 3): the one way
    // any thread but the audio one reads it. Empty if there is none. Never waits for a save.
    std::vector<uint8_t> newest(uint32_t* loads = nullptr) {
        std::vector<uint8_t> out;
        saved.read([&](const Snap& s) {
            out.assign(s.b, s.b + s.len);
            if (loads) *loads = s.loads;
        });
        return out;
    }

    // ---- For a pattern module on either side (beside.hpp; D177, D187, D220): Rack's drawing thread, or
    // in a headless Rack that module's self-test in its place. Nothing here is on the audio thread.
    BesideView shown;
    pi::KeyTaker taker;
    pi::KeySides sides;
    // The pattern modules' jacks (D221), by Rack's expander messages: each side's module writes the one,
    // process() reads the other, and Rack turns them over between frames when a trigger was written.
    pi::DriveMessage driven[2][2] = {};
    bool escaped[2] = {};  // esc, or a finish, for each side's module to take
    // D222: what each side's hand does, and the answer that stands on the display.
    pi::Grip grips[2] = {{-1, -1, false}, {-1, -1, false}};
    char answer[56] = {};
    uint8_t gestureWas = pi::GESTURE_NONE;
    uint8_t lastFires[PI_TRACKS] = {};
    // The one reader of viewOut. The count is read first, so a snapshot of a higher number is newer
    // than this view (pi::PatternReader).
    const View* takeView() {
        uint32_t count = published.load(std::memory_order_acquire);
        const View* v = viewOut.take();
        // Nobody beside us now: nothing waits for our keys (D218 item 4).
        for (int side : {LEFT, RIGHT}) {
            Module* m = getExpander(side == RIGHT).module;
            if (m && m->model == modelPattern) continue;
            besideTaking(side, pi::Taking{});
            besideGrip(side, pi::Grip{-1, -1, false});
        }
        // `pattern` has begun something, by a hand or by MIDI-Map: an answer goes.
        uint8_t begun = besideGesture();
        if (begun && !gestureWas) besideAnswer("");
        gestureWas = begun;
        if (v) {
            // A firing lights the core for half a step at the view's tempo, 40 to 120 ms; since ABI
            // 15 at the tempo the edges play while the view has one (ext, §14; jacks.hpp). In every
            // row, write on or off (D120; until then a white face, only while the grid was sounds).
            double now = system::getTime();
            uint32_t mbpm = std::max<uint32_t>(1, pi::whiteMbpm(v->b));
            double hold = std::min(0.120, std::max(0.040, 7500.0 / mbpm));
            for (uint32_t t = 0; t < PI_TRACKS; t++) {
                uint8_t f = v->b[PI_VIEW_FIRES + t];
                if (shown.have && f != lastFires[t]) shown.coreUntil[t] = now + hold;
                lastFires[t] = f;
            }
            std::memcpy(shown.v, v->b, PI_VIEW_SIZE);
            shown.have = true;
        }
        shown.seen = count;
        return v;
    }
    const BesideView& besideView() override { return shown; }
    uint32_t besideCount() override { return published.load(std::memory_order_acquire); }
    std::vector<uint8_t> besideSnapshot() override { return newest(); }
    bool besideRoom(uint32_t n) override { return menu.room() >= n; }
    bool besideSend(const pi_cmd* c, uint32_t n) override {
        if (!n || menu.room() < n) return false;  // whole or not at all
        if (c[0].type == PI_CMD_KEY_DOWN && c[0].a < 16)
            patternUsed = true;  // a number on the line
        return menu.push(c, n);  // together: a copy and its CHAIN land on one frame
    }
    void besideTake() override { takeView(); }
    bool besideTaking(int side, const pi::Taking& t) override { return sides.ask(side, t, taker); }
    int besideKey(int side) override {
        if (escaped[side]) {
            escaped[side] = false;
            return BESIDE_ESC;
        }
        return sides.mine(side) ? taker.next() : -1;
    }
    // What our keys show for it: nothing while a key held here gives them a meaning of its own.
    pi::Taking takingShown() const override {
        return pi::KeyTaker::own(pi::viewU32(shown.v, PI_VIEW_HELD)) ? pi::Taking{} : taker.armed();
    }
    uint8_t besideGesture() override { return gestured.load(std::memory_order_relaxed); }
    void besideFinish() override { finishPattern(); }
    void besideGrip(int side, const pi::Grip& g) override { grips[side] = g; }
    void besideAnswer(const char* s) override { std::snprintf(answer, sizeof answer, "%s", s); }
    // One pointer, so one hand at most has a grip; what waits is the side's that began last (D220 item 6).
    pi::ChainWords wordsShown() override {
        pi::ChainShown c;
        c.read(shown.v);
        const pi::Grip& l = grips[LEFT];
        return pi::chainWords(c, besideGesture(), taker.armed(),
                              l.removing || l.first >= 0 ? l : grips[RIGHT], answer);
    }
    double besideNow() override { return clock(); }
    void besideClock(double at) override { stoppedAt.store(at, std::memory_order_relaxed); }
    void besideHold(int key, bool on) override { hold(key, MOUSE, on); }
    // A fixture whose cells the pattern module presses ("cellsBeside"): the audio thread stops at
    // each, asks, and goes on with whatever command comes, held to the fixture as any other.
    std::atomic<bool> cellsBeside{false};
    bool asking = false;  // audio thread only
    BesideCell askedCell = {};
    std::atomic<uint32_t> cellAsks{0};
    bool besideAsks(uint32_t answered, BesideCell& c) override {
        if (cellAsks.load(std::memory_order_acquire) <= answered) return false;
        c = askedCell;
        return true;
    }

    // A snapshot to load, of any version the core has written: the core checks which, and
    // refuses the rest. Version 5 can be as short as PI_SNAPSHOT_SIZE_MIN, 276 (ABI 16), under
    // version 1. The audio thread loads it between two frames (§8).
    void queueLoad(const std::vector<uint8_t>& bytes) {
        if (bytes.size() < PI_SNAPSHOT_SIZE_MIN) return;
        Snap& in = inbox.write();
        besideAnswer("");  // it was about the beat before (D222)
        in.len = uint32_t(std::min<size_t>(bytes.size(), PI_SNAPSHOT_SIZE));
        std::copy(bytes.begin(), bytes.begin() + in.len, in.b);
        pendingLoad.assign(bytes.begin(), bytes.begin() + in.len);
        loadsAsked++;
        inbox.publish();
    }

    // The beat file (docs/BEAT.md; D134; issue 142), through the beat/ crate's two calls and the
    // two above; no reader of our own (D134). Rack's other threads only, never process().
    // Open: the text read, and the bytes loaded by the ordinary load. "" if it opened, else why
    // not, and then nothing changed. `own`: the keys whose writer's own sample the file names
    // (bit k-1 for key k), which play the starter pack's here (D34).
    std::string openBeat(const std::vector<uint8_t>& text, uint32_t& own) {
        std::vector<uint8_t> snap(PIB_SNAPSHOT_MAX);
        char msg[PIB_MSG_MAX] = {};
        own = 0;
        int32_t n = pib_read(text.data(), uint32_t(text.size()), snap.data(), uint32_t(snap.size()),
                             &own, (uint8_t*)msg, sizeof msg);
        if (n < 0) return msg[0] ? std::string(msg) : string::f("not a beat file (%d)", int(n));
        snap.resize(size_t(n));
        queueLoad(snap);
        return "";
    }
    // The bank's n-th beat (D141, proposed): its file read now and opened by openBeat, as the
    // menu's Open opens a file. "" if it was asked for, and `said` names it; else why not, and
    // then nothing changed. `kept`, if given, gets the module's data as it was before the load:
    // the beat it replaces, kept once (D141 item 6) in Rack's undo history (bankLoad), so Edit,
    // Undo gives it back to dataFromJson. A refusal keeps nothing.
    std::string loadFromBank(const std::string& dir, int n, std::string& said,
                             json_t** kept = nullptr) {
        BankBeat b = bankBeat(dir, n);
        if (!b.why.empty()) return b.why;
        json_t* before = kept ? dataToJson() : nullptr;
        uint32_t own = 0;
        std::string why = openBeat(b.text, own);
        if (why.empty()) said = b.name.empty() ? b.file : b.name;
        if (kept) {
            if (why.empty())
                *kept = before;
            else
                json_decref(before);
        }
        return why;
    }
    // Copy beat link's half off the UI (D145 item 2): the beat as it is now (currentSnapshot, so
    // the save the audio thread owes is asked for first, as Save does), pib_link_write, the
    // published address in front. "" and the link, and `whole` D147's words for it; or why not.
    // Never the audio thread: pib_link_write uses about 96 KiB of stack.
    std::string linkBeat(std::string& link, std::string& whole) {
        std::vector<uint8_t> snap = currentSnapshot();
        if (snap.empty()) return "there is no beat yet: the module has not run";
        std::vector<uint8_t> work(PIB_TEXT_MAX), out(PIB_LINK_MAX);
        int32_t n = pib_link_write(snap.data(), uint32_t(snap.size()), 0, work.data(),
                                   uint32_t(work.size()), out.data(), uint32_t(out.size()));
        if (n == PIB_ERR_LONG) return "this beat is too long for a link: save it as a file";
        if (n == PIB_ERR_SNAPSHOT)
            return "the beat is still the patch's old snapshot, not yet saved again by the engine: "
                   "try again in a moment";
        if (n < 0) return string::f("the link could not be written (%d)", int(n));
        link = std::string(PUBLISHED) + "#" + std::string(out.begin(), out.begin() + n);
        whole = wholeBeat(snap);
        return "";
    }
    // Paste beat link's half off the UI: the text through pib_link_read, then the same load as the
    // bank's and Open's (queueLoad). "" if it was asked for, `said` D147's words for it and `own`
    // its keys (D34); else why not, `code` pib_link_read's, and then nothing changed. `kept`, if
    // given, gets the module's data as it was before the load, for Rack's undo history (pasteLink
    // in the widget), as loadFromBank keeps it. A refusal keeps nothing.
    std::string openLink(const std::string& text, uint32_t& own, std::string& said, int32_t& code,
                         json_t** kept = nullptr) {
        std::vector<uint8_t> work(PIB_TEXT_MAX), snap(PIB_SNAPSHOT_MAX);
        char msg[PIB_MSG_MAX] = {};
        own = 0;
        code = pib_link_read((const uint8_t*)text.data(),
                             uint32_t(std::min<size_t>(text.size(), UINT32_MAX)), work.data(),
                             uint32_t(work.size()), snap.data(), uint32_t(snap.size()), &own,
                             (uint8_t*)msg, sizeof msg);
        if (code < 0)
            return msg[0] ? std::string(msg) : string::f("not a beat link (%d)", int(code));
        snap.resize(size_t(code));
        json_t* before = kept ? dataToJson() : nullptr;
        queueLoad(snap);
        if (kept) *kept = before;
        said = wholeBeat(snap);
        return "";
    }
    // Save: the beat as it is now (currentSnapshot, so the last move is in it), as text. "" and
    // the text, or why not. Rack plays no sample a player loaded, so `own` is always none.
    std::string saveBeat(std::vector<uint8_t>& text) {
        std::vector<uint8_t> snap = currentSnapshot();
        if (snap.empty()) return "there is no beat yet: the module has not run";
        text.assign(PIB_TEXT_MAX, 0);
        int32_t n =
            pib_write(snap.data(), uint32_t(snap.size()), 0, text.data(), uint32_t(text.size()));
        if (n == PIB_ERR_SNAPSHOT)
            return "the beat is still the patch's old snapshot, not yet saved again by the engine: "
                   "try again in a moment";
        if (n < 0) return string::f("the beat could not be written (%d)", int(n));
        text.resize(size_t(n));
        return "";
    }

    // Rack calls these on its own thread while process() runs on the audio thread.
    json_t* dataToJson() override {
        json_t* root = json_object();
        std::vector<uint8_t> snap = currentSnapshot();
        if (!snap.empty())
            json_object_set_new(root, "snapshot",
                                json_string(string::toBase64(snap.data(), snap.size()).c_str()));
        json_object_set_new(root, "return", json_integer(returnChosen.load()));
        json_object_set_new(root, "a", json_integer(aChosen.load()));
        json_object_set_new(root, "b", json_integer(bChosen.load()));
        // ABI 11: each effect's setting, as two masks (pi::FxSettings). Until then "fx", the
        // effects FX RETURN took: read on a load below, never written.
        json_object_set_new(root, "fxRack", json_integer(fxRack.load()));
        json_object_set_new(root, "fxInPlace", json_integer(fxInPlace.load()));
        if (stillWeave.load()) json_object_set_new(root, "reducedMotion", json_true());
        scaleToJson(root);
        json_object_set_new(root, "clockBeat",
                            json_boolean(clockBeat.load()));  // ABI 15, D100 item 6
        int lp = loopWanted.load();
        if (lp > LOOP_NONE && lp <= LOOP_LAST)
            json_object_set_new(root, "loop", json_string(LOOP_NAMES[lp]));
        int fx = fixtureWanted.load();
        if (fx >= 0 && fx < int(FIXTURES.size()))
            json_object_set_new(root, "fixture", json_string(FIXTURES[fx].name));
        return root;
    }

    void dataFromJson(json_t* root) override {
        defaultWanted =
            false;  // D142: data, so not a new module; its beat, if it has one, is below
        stillWeave = json_is_true(json_object_get(root, "reducedMotion"));
        scaleFromJson(root);
        clockBeat = json_is_true(
            json_object_get(root, "clockBeat"));  // a patch from before ABI 15: one edge a step
        if (json_t* j = json_object_get(root, "return"))
            returnChosen = int32_t(clamp(int(json_integer_value(j)), -1, 0xffff));
        if (json_t* j = json_object_get(root, "a"))
            aChosen = int32_t(clamp(int(json_integer_value(j)), -1, 0xffff));
        if (json_t* j = json_object_get(root, "b"))
            bChosen = int32_t(clamp(int(json_integer_value(j)), -1, 0xffff));
        json_t* rack = json_object_get(root, "fxRack");
        if (rack) {
            fxRack = uint32_t(json_integer_value(rack)) & 0xffffu;
            json_t* inPlace = json_object_get(root, "fxInPlace");
            fxInPlace = inPlace ? uint32_t(json_integer_value(inPlace)) & 0xffffu : 0u;
        } else if (json_t* j =
                       json_object_get(root, "fx")) {  // a patch from before ABI 11 (D88 item 2)
            pi::FxSettings old =
                pi::FxSettings::fromOld(int32_t(clamp(int(json_integer_value(j)), -1, 0xffff)));
            fxRack = old.rack;
            fxInPlace = old.inPlace;
        }
        if (json_t* j = json_object_get(root, "loop"))
            for (int i = LOOP_RETURN; i <= LOOP_LAST; i++)
                if (json_is_string(j) && std::string(LOOP_NAMES[i]) == json_string_value(j))
                    loopWanted = i;
        if (loopWanted.load() == LOOP_SCALE) {  // out into a patch's data and back in
            json_t* kept = json_object();
            uint32_t sc = scale.load();
            scaleToJson(kept);
            scale = 0;
            scaleFromJson(kept);
            scaleKeeps = sc && scale.load() == sc;
            json_decref(kept);
        }
        if (loopWanted.load() == LOOP_SAVE && !tester.joinable())
            tester = std::thread([this] { saveTester(); });
        if (json_is_true(json_object_get(root, "bankTest")) && !tester.joinable())
            tester = std::thread([this] { bankTester(); });
        json_t* lt = json_object_get(root, "linkTest");
        if (json_is_object(lt) && !tester.joinable()) {
            auto str = [&](const char* k) {
                const char* s = json_string_value(json_object_get(lt, k));
                return std::string(s ? s : "");
            };
            linkPage = str("page");
            linkFixture = str("fixture");
            linkOwn = str("own");
            size_t i;
            json_t* c;
            json_array_foreach(json_object_get(lt, "refused"), i, c) {
                const char *n = json_string_value(json_object_get(c, "name")),
                           *l = json_string_value(json_object_get(c, "link")),
                           *m = json_string_value(json_object_get(c, "msg"));
                linkRefusals.push_back({n ? n : "", l ? l : "", m ? m : "",
                                        int32_t(json_integer_value(json_object_get(c, "code")))});
            }
            tester = std::thread([this] { linkTester(); });
        }
        if (json_t* j = json_object_get(root, "fixture"))
            for (size_t i = 0; i < FIXTURES.size(); i++)
                if (json_is_string(j) && FIXTURES[i].name == std::string(json_string_value(j)))
                    fixtureWanted = int(i);
        cellsBeside = json_is_true(json_object_get(root, "cellsBeside"));
        int fw = fixtureWanted.load();
        if (fw >= 0 && FIXTURES[fw].beat[0] && !tester.joinable())
            tester = std::thread([this, fw] { beatTester(fw); });
        if (json_t* j = json_object_get(root, "snapshot")) {
            std::vector<uint8_t> bytes;
            try {
                bytes = string::fromBase64(json_string_value(j) ? json_string_value(j) : "");
            } catch (const std::exception&) {
            }
            queueLoad(bytes);
        }
    }
};

// ---- The face. Everything below runs on Rack's drawing thread. ----

using namespace face;

namespace {

// design/DESIGN.md, "Function key": the band, and latched, the face. fx's band is fern
// (D112 item 3); its latched face stays ecru, as the other four's.
const NVGcolor FN_BAND[7] = {MADDER, OCHRE, SKY, ECRU, FERN, ECRU, ECRU};

// D139 (issue 150): larger keys and less empty space. design/DESIGN.md, "Larger keys and less
// empty space", and design/make_panel.py --positions; until then a key was 11.7 mm at a 12 mm
// pitch from (18.62, 50), its numeral 3.8 mm, a function key's word 2.8 and band 1.67, a
// slider's box 5.0 by 43.0 and its cap 5 by 3.
const float KEY_MM = 13.6f, PITCH_MM = 14.f, KEY1_X = 12.f, KEY1_Y = 51.f;
const float NUMERAL_MM = 4.4f, FN_WORD_MM = 3.2f, FN_BAND_MM = 1.9f;
const float SLIDER_X[2] = {68.f, 80.f}, SLIDER_TOP = 44.f, SLIDER_W = 8.f, SLIDER_H = 51.5f;
const float CAP_W_MM = 8.f, CAP_H_MM = 4.5f;
// The function keys' centres and sizes: the top three 14.6 by 27.7, the bottom four 10.8 by 27.7,
// 0.6 apart, from x 87.16 to the right margin and y 44.0 to 100.0.
const float FN_CX[7] = {94.46f, 109.66f, 124.86f, 92.56f, 103.96f, 115.36f, 126.76f};
const float FN_CY[2] = {57.85f, 86.15f}, FN_W_MM[2] = {14.6f, 10.8f}, FN_H_MM = 27.7f;
const NVGcolor FN_COLOUR[7] = {MADDER, OCHRE, SKY, ECRU, ECRU, ECRU, ECRU};

}  // namespace

// What the drawing thread knows: the latest view, and the cores it is holding (§14, D120).
struct Face {
    uint8_t v[PI_VIEW_SIZE] = {};
    bool have = false;
    double coreUntil[PI_TRACKS] = {};  // Rhythm::takeView works them out
    // §21's flicker counts from the moment pattern went down (held, or latched by the host), so
    // the active pattern's key is lit for the first quarter second, as on the page.
    bool patternWas = false;
    double patternSince = 0;
    void patternShown(bool shown, double now) {
        if (shown && !patternWas) patternSince = now;
        patternWas = shown;
    }

    void take(Rhythm* m) {
        const View* nv = m ? m->takeView() : nullptr;
        if (!nv) return;
        std::memcpy(v, nv->b, PI_VIEW_SIZE);
        std::memcpy(coreUntil, m->shown.coreUntil, sizeof coreUntil);
        have = true;
    }
#ifdef PI_FACE_SHOT
    // For Rack's screenshot mode only (design/DESIGN.md, "What is in this folder"): there the
    // module is null and nothing is lit, so a scratch build fills the face by hand. Never shipped.
    // 1: playing on step 5, write off, sound 1's steps lit with the stitch, effect 6 punched
    // (fx and key 6 down: the twill, fern cores on 1 and 6, a white core on 10, the effect marks:
    // Rack's beside ours on 4, in its place on 2), the lane on steps 5 to 8.
    // 2: stopped, sound held: the sounds in use, the bar, a dash on each sample, a ring where
    // RETURN takes the sound, cores on 1 and 4.
    // 3 and 4 (ABI 16, §21): playing on step 5 with effect 6 heard and key 6 sounding, as 1, but
    // pattern held: patterns 1, 2 and 4 used, pattern 2 playing in the chain 2 4 (at its first
    // place, "1/2"), the chain 4 waiting ("→ 4") and stitched; no frame, core or twill. 3 with
    // pattern 2's key in its lit quarter second, 4 in its dark one.
    // 5 (ABI 17, §16; issue 175): the whole view from PI_SHOT_VIEW, PI_VIEW_SIZE bytes in hex, as
    // a real engine wrote it, so the weave's colour is the core's own; cores on what fired last.
    // 6 (D218): `copy` waits on the pattern module: patterns 1 to 4 used, 1 playing in the chain
    // 1 2 3 4, key 2 pressed once, so that it asks, and 5 the next free, with D222's words.
    pi::Routes shotRoutes{};
    pi::Taking shotTaking{};
    bool shotFlicker = true;
    void shot() {
        std::memset(v, 0, sizeof v);
        auto put16 = [&](unsigned at, uint32_t x) {
            v[at] = uint8_t(x);
            v[at + 1] = uint8_t(x >> 8);
        };
        auto held32 = [&](uint32_t x) {
            for (int i = 0; i < 4; i++) v[PI_VIEW_HELD + i] = uint8_t(x >> 8 * i);
        };
        uint32_t mbpm = 120000;
        for (int i = 0; i < 4; i++) v[PI_VIEW_TEMPO + i] = uint8_t(mbpm >> 8 * i);
        v[PI_VIEW_VOLUME] = 12;  // pi_init's (D168)
        v[PI_VIEW_LENGTH] = 16;
        put16(PI_VIEW_A, 32768);
        put16(PI_VIEW_B, 32768);
        put16(PI_VIEW_HIT_A, 32768);
        put16(PI_VIEW_HIT_B, 32768);
        const char* hex = PI_FACE_SHOT >= 5 ? std::getenv("PI_SHOT_VIEW") : nullptr;
        for (unsigned i = 0; hex && i < PI_VIEW_SIZE && hex[2 * i] && hex[2 * i + 1]; i++) {
            char b[3] = {hex[2 * i], hex[2 * i + 1], 0};
            v[i] = uint8_t(std::strtoul(b, nullptr, 16));
        }
        if (PI_FACE_SHOT == 5) {
            const char* cores = std::getenv("PI_SHOT_CORES");  // tracks, comma separated
            for (const char* c = cores; c && *c;) {
                coreUntil[std::strtoul(c, nullptr, 10) & 15] = 1e18;
                c = std::strchr(c, ',');
                if (c) c++;
            }
        } else if (PI_FACE_SHOT == 1) {
            v[PI_VIEW_FLAGS] = PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP | PI_VIEW_FLAG_SOUNDS;
            v[PI_VIEW_STEP] = 4;
            put16(PI_VIEW_FIELD, 0x1111);
            put16(PI_VIEW_STITCH, 0x4454);
            put16(PI_VIEW_BAR, 0x0001);
            held32(1u << 5 | 1u << PI_KEY_FX);
            v[PI_VIEW_HEARD] = 6;
            put16(PI_VIEW_FX_STEPS, 0x00F0);
            put16(PI_VIEW_FX_SOUNDS, 0xFFFF & ~(1u << 9));
            shotRoutes = pi::Routes{0u, 1u << 3 | 1u << 1, 1u << 1};
            for (int t : {0, 5, 9}) coreUntil[t] = 1e18;
        } else if (PI_FACE_SHOT == 3 || PI_FACE_SHOT == 4) {
            v[PI_VIEW_FLAGS] = PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
            v[PI_VIEW_STEP] = 4;
            put16(PI_VIEW_FIELD, 1u << 0 | 1u << 1 | 1u << 3);  // the used patterns
            put16(PI_VIEW_STITCH, 1u << 3);                     // the next chain, while one waits
            put16(PI_VIEW_BAR, 1u << 1);                        // the active pattern
            held32(1u << PI_KEY_PATTERN);
            v[PI_VIEW_HEARD] = 6;
            put16(PI_VIEW_FX_STEPS, 0x00F0);
            put16(PI_VIEW_FX_SOUNDS, 0xFFFF);
            v[PI_VIEW_PATTERN] = 1;
            v[PI_VIEW_POS] = 0;
            v[PI_VIEW_CHAIN_LEN] = 2;
            v[PI_VIEW_NEXT_LEN] = 1;
            put16(PI_VIEW_USED, 1u << 0 | 1u << 1 | 1u << 3);
            v[PI_VIEW_CHAIN] = 0x31;  // 2 then 4
            v[PI_VIEW_NEXT] = 0x03;   // 4
            for (int t : {0, 5}) coreUntil[t] = 1e18;
            shotFlicker = PI_FACE_SHOT == 3;
        } else if (PI_FACE_SHOT == 6) {
            // Over PI_SHOT_VIEW's view, for its weave. In the scene "loop" nothing waits: place 3 loops.
            v[PI_VIEW_FLAGS] |= PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
            v[PI_VIEW_PATTERN] = v[PI_VIEW_POS] = v[PI_VIEW_NEXT_LEN] = 0;
            v[PI_VIEW_CHAIN_LEN] = 4;
            v[PI_VIEW_CHAIN] = 0x10;
            v[PI_VIEW_CHAIN + 1] = 0x32;
            put16(PI_VIEW_USED, 0x000F);
            shotTaking = pi::Taking{pi::TAKING_COPY, 4, 1, 0};
            const char* scene = std::getenv("PI_SHOT_SCENE");
            if (scene && !std::strcmp(scene, "loop")) {
                shotTaking = pi::Taking{};
                v[PI_VIEW_PATTERN] = v[PI_VIEW_POS] = v[PI_VIEW_THEN] = 2;
                v[PI_VIEW_LOOP] = v[PI_VIEW_ASK] = 2;
                v[PI_VIEW_LOOP_LEN] = v[PI_VIEW_ASK_LEN] = 1;
            }
        } else {
            v[PI_VIEW_FLAGS] = PI_VIEW_FLAG_SOUNDS;
            put16(PI_VIEW_FIELD, 1u << 0 | 1u << 1 | 1u << 5 | 1u << 8);
            put16(PI_VIEW_BAR, 0x0001);
            put16(PI_VIEW_SAMPLED, 1u << 2 | 1u << 3 | 1u << 8);
            held32(1u << PI_KEY_SOUND);
            put16(PI_VIEW_FX_SOUNDS, 0xFFFF);
            shotRoutes = pi::Routes{1u << 8 | 1u << 11, 0u, 0u};
            for (int t : {0, 3}) coreUntil[t] = 1e18;
        }
        have = true;
    }
#endif
#ifdef PI_FACE_SHOT
    pi::ChainWords shotWords() const {
        pi::ChainShown c;
        c.read(v);
        return pi::chainWords(c, pi::GESTURE_NONE, shotTaking, pi::Grip{-1, -1, false}, "");
    }
#endif
    bool held(int k) const { return have && (u32(v, PI_VIEW_HELD) >> k & 1); }
    bool flag(uint32_t f) const { return have && (v[PI_VIEW_FLAGS] & f); }
};

struct RhythmKey : app::ParamWidget {
    Rhythm* rm = nullptr;
    const Face* face = nullptr;
    int k = 0;
    bool latchClick = false;

    void onButton(const ButtonEvent& e) override {
        // D61, D113: Shift+click latches the five (Ctrl+click until D113), and write since D135
        // item 2. ⚠ Whether Rack gives Shift+click on a parameter a meaning of its own was not
        // found (R47 was read for Ctrl); the click is consumed here either way.
        bool shift = (e.mods & RACK_MOD_MASK) == RACK_MOD_SHIFT;
        if (rm && e.button == GLFW_MOUSE_BUTTON_LEFT && e.action == GLFW_PRESS && shift &&
            rm->latches(k)) {
            rm->toggleLatch(k);
            latchClick = true;
            e.consume(this);
            return;
        }
        ParamWidget::onButton(
            e);  // a left press for MIDI-Map's learning; a right-click, Rack's menu
    }
    void onDragStart(const DragStartEvent& e) override {
        if (e.button != GLFW_MOUSE_BUTTON_LEFT || latchClick || !rm) return;
        rm->hold(k, Rhythm::MOUSE, true);
    }
    void onDragEnd(const DragEndEvent& e) override {
        if (e.button != GLFW_MOUSE_BUTTON_LEFT || !rm) return;
        if (latchClick) {
            latchClick = false;
            return;
        }
        rm->hold(k, Rhythm::MOUSE, false);
    }
    void onDoubleClick(const DoubleClickEvent& e) override {}  // a key has no default to go back to

    void draw(const DrawArgs& args) override {
        NVGcontext* vg = args.vg;
        float w = box.size.x, h = box.size.y;
        bool pressed = face && face->held(k);
        if (k < 16)
            drawGrid(vg, w, h, pressed);
        else
            drawFunction(vg, w, h, pressed);
    }

    // design/DESIGN.md, "A key's lights" (D112, D115; D120): frame, twill, field, core,
    // stitch, bar and source mark, from the outside in, each from pi::keyLights. ⚠ Sizes read
    // off a board nobody saw rendered: frame and twill each an eighth of the key, the core two
    // fifths with a 0.37 mm dark line. D139 item 4: the key grew from 11.7 to 13.6 mm and every
    // light keeps its share of it, so each size below is in u, a millimetre of the 11.7 mm key
    // (the line 0.43 mm at 13.6, the stitch 1.63, the bar 1.16, the dash 2.09 by 0.58, the
    // ring and the disc 1.74 across).
    void drawGrid(NVGcontext* vg, float w, float h, bool) {
        const uint8_t* v = face ? face->v : nullptr;
        bool have = face && face->have;
        pi::Lights l{};
        pi::Taking taking{};
        if (have) {
            pi::Routes r{
                rm ? rm->routeShown[PI_ROUTE_SOUNDS].load(std::memory_order_relaxed) : 0u,
                rm ? rm->routeShown[PI_ROUTE_FX].load(std::memory_order_relaxed) : 0u,
                rm ? rm->routeShown[PI_ROUTE_FX_INSERT].load(std::memory_order_relaxed) : 0u};
#ifdef PI_FACE_SHOT
            if (!rm) r = face->shotRoutes;
#endif
            // §21: while pattern is held or latched, the active pattern's key flickers on this
            // thread's clock, from when pattern went down, and the frame, core and twill are not
            // drawn (pi::keyLights).
            double now = system::getTime();
            bool flicker = pi::patternFlicker(now - face->patternSince);
#ifdef PI_FACE_SHOT
            if (!rm) flicker = face->shotFlicker;
#endif
            l = pi::keyLights(v, k, now < face->coreUntil[k], rm && (rm->latched >> PI_KEY_FX & 1),
                              r, rm && (rm->latched >> PI_KEY_PATTERN & 1), flicker);
            // The pattern module waits for a key: they are the patterns (D218 item 5).
            if (rm) taking = rm->takingShown();
#ifdef PI_FACE_SHOT
            if (!rm) taking = face->shotTaking;
#endif
            if (taking.mode) {
                l = pi::takingLights(v, k, flicker, taking.mode == pi::TAKING_COPY);
                if (rm && rm->holders[k]) l.pressed = true;  // the core is not told of it
            }
        }
        float f = w / 8.f;  // the frame: an eighth of the key; the twill as wide again
        float u =
            w /
            11.7f;  // D139: a light's size as a share of the key, in the 11.7 mm key's millimetres
        bool sure = taking.mode && taking.again == k;  // a used pattern that asks: red (D222)
        NVGcolor faceC = l.pressed ? WHITE : sure ? MADDER : l.field ? ECRU : TILE;
        bool lit = l.field || l.pressed;
        fillRect(vg, 0, 0, w, h, l.pressed ? GROUND : TILE);
        if (l.frame && !l.pressed) band(vg, 0, 0, w, h, f, OCHRE);
        if (l.twill) {  // hatched at 45°, fern and ground, so it reads the same lit or dark
            nvgSave(vg);
            nvgScissor(vg, f, f, w - 2 * f, h - 2 * f);
            fillRect(vg, f, f, w - 2 * f, h - 2 * f, FERN);
            float p = 0.8f * u;
            nvgBeginPath(vg);
            for (float t = -h; t < w; t += p) {
                nvgMoveTo(vg, t, h);
                nvgLineTo(vg, t + p / 2, h);
                nvgLineTo(vg, t + p / 2 + h, 0);
                nvgLineTo(vg, t + h, 0);
                nvgClosePath(vg);
            }
            nvgFillColor(vg, GROUND);
            nvgFill(vg);
            nvgRestore(vg);
            fillRect(vg, 2 * f, 2 * f, w - 4 * f, h - 4 * f, faceC);
        } else {
            fillRect(vg, f, f, w - 2 * f, h - 2 * f, faceC);
            if (l.frame && l.field && !l.pressed)
                band(vg, f, f, w - 2 * f, h - 2 * f, 0.66f * u, GROUND);
        }
        float in = f + 0.3f * u;
        if (l.stitch) {
            float st = 1.4f * u;
            fillRect(vg, w - in - st, in, st, st, lit ? GROUND : ECRU);
        }
        if (l.bar)
            fillRect(vg, f, h - f - 1.0f * u, w - 2 * f, 1.0f * u,
                     face->held(PI_KEY_PATTERN) || taking.mode ? OCHRE : MADDER);
        if (l.mark != pi::MARK_NONE) {  // D112 item 4: a dash, a ring or a disc, top left
            NVGcolor c = lit ? GROUND : ECRU;
            float r = 0.75f * u, cx = in + r, cy = in + r;
            if (l.mark == pi::MARK_DASH)
                fillRect(vg, in, in + r - 0.25f * u, 1.8f * u, 0.5f * u, c);
            else {
                nvgBeginPath(vg);
                nvgCircle(vg, cx, cy, l.mark == pi::MARK_RING ? r - 0.175f * u : r);
                if (l.mark == pi::MARK_RING) {
                    nvgStrokeColor(vg, c);
                    nvgStrokeWidth(vg, 0.35f * u);
                    nvgStroke(vg);
                } else {
                    nvgFillColor(vg, c);
                    nvgFill(vg);
                }
            }
        }
        if (l.core) {  // two fifths of the key, a dark line round it; fern through the effect
            float c = w * 0.4f, line = 0.37f * u;
            fillRect(vg, (w - c) / 2, (h - c) / 2, c, c, GROUND);
            fillRect(vg, (w - c) / 2 + line, (h - c) / 2 + line, c - 2 * line, c - 2 * line,
                     l.fern ? FERN : WHITE);
        }
        // A copy waits: the source says "copy", the next free pattern, framed, "free", and a used one
        // that asks "again" (D222).
        const char* word = pi::takingWord(taking, k);
        if (word && !l.pressed) {
            if (taking.free == k)
                band(vg, 0.7f * u, 0.7f * u, w - 1.4f * u, h - 1.4f * u, 0.5f * u, ECRU);
            text(vg, w / 2, h - 2.9f * u, 2.6f, lit ? GROUND : ECRU,
                 NVG_ALIGN_CENTER | NVG_ALIGN_MIDDLE, word);
        }
        char num[12];
        std::snprintf(num, sizeof num, "%d", k + 1);
        text(vg, w / 2, h / 2, NUMERAL_MM, lit || l.core ? GROUND : ECRU,
             NVG_ALIGN_CENTER | NVG_ALIGN_MIDDLE, num);
    }

    // "Function key": idle, a band across the top; pressed, white pulled in; latched, the face lit.
    void drawFunction(NVGcontext* vg, float w, float h, bool pressed) {
        int i = k - 16;
        bool ctrlLatched = rm && (rm->latched >> k & 1);  // latched (by Shift since D113)
        bool on = (k == int(PI_KEY_PLAY) && face && face->flag(PI_VIEW_FLAG_PLAYING)) ||
                  (k == int(PI_KEY_WRITE) && face && face->flag(PI_VIEW_FLAG_WRITE)) ||
                  // Patterns are being added by the module's `+` (D222): lit as if it were on.
                  (k == int(PI_KEY_PATTERN) && rm && rm->takingShown().mode == pi::TAKING_ADD);
        float frame = mm2px(KEY_MM) / 8.f,
              bandH = mm2px(FN_BAND_MM);  // a grid key's frame (1.70 mm); the band 1.9 (D139)
        NVGcolor label = GROUND;
        if (ctrlLatched) {
            fillRect(vg, 0, 0, w, h, FN_COLOUR[i]);
        } else if (pressed) {
            fillRect(vg, 0, 0, w, h, GROUND);
            fillRect(vg, frame, frame, w - 2 * frame, h - 2 * frame, WHITE);
        } else if (on) {
            fillRect(vg, 0, 0, w, h, FN_COLOUR[i]);
        } else {
            fillRect(vg, 0, 0, w, h, TILE);
            fillRect(vg, 0, 0, w, bandH, FN_BAND[i]);
            label = ECRU;
        }
        // The word runs up the key, read from the right.
        nvgSave(vg);
        nvgTranslate(vg, w / 2,
                     h / 2 + (ctrlLatched || on || pressed ? 0 : bandH / 2));  // below the band
        nvgRotate(vg, -M_PI / 2);
        text(vg, 0, 0, FN_WORD_MM, label, NVG_ALIGN_CENTER | NVG_ALIGN_MIDDLE, FN_NAMES[i]);
        nvgRestore(vg);
    }
};

// A slider: Rack's own vertical drag (so Rack's knob settings apply), a cap drawn from the
// parameter, or on the note a scale put it on (D227), which is the hand's (§20: the module moves it only when another sound is chosen, with
// bpm held or after a load), and a second mark from the view's bytes 60 to 63.
struct RhythmSlider : app::SliderKnob {
    Rhythm* rm = nullptr;
    const Face* face = nullptr;
    int which = 0;
    RhythmSlider() { smooth = false; }  // every value a drag passes through is a PARAM; no ramp

    void onDragStart(const DragStartEvent& e) override {
        if (rm && e.button == GLFW_MOUSE_BUTTON_LEFT) rm->sliderHeld[which] = true;
        SliderKnob::onDragStart(e);
    }
    void onDragEnd(const DragEndEvent& e) override {
        SliderKnob::onDragEnd(e);
        // §20 (D193): the recording ends with the drag. A double-click's too: Rack reports it on
        // the press, before this (R183).
        if (rm && e.button == GLFW_MOUSE_BUTTON_LEFT) rm->dragEnded(which);
    }
    // D63: back to where it started: a sound's middle, or with bpm held swing 0 and 120 bpm
    // (21845, the value the view shows for 120: ENGINE.md §14). Not Rack's fixed default.
    void onDoubleClick(const DoubleClickEvent& e) override {
        ParamQuantity* q = getParamQuantity();
        if (!q) return;
        bool bpm = face && face->held(PI_KEY_BPM);
        q->setValue(bpm ? (which ? 21845.f : 0.f) : 32768.f);
        e.consume(this);
    }
    void draw(const DrawArgs& args) override {
        ParamQuantity* q = getParamQuantity();
        float v = q ? q->getValue() / 65535.f : 0.5f;
        int32_t note = rm && !which ? rm->capNote.load() : -1;
        if (note >= 0) v = float(note) / 65535.f;              // D227 item 6
        float capH = mm2px(CAP_H_MM), capW = mm2px(CAP_W_MM);  // D139: 8 by 4.5 (5 by 3 until then)
        float y = (1.f - v) * (box.size.y - capH);
        bool held = rm && rm->sliderHeld[which].load();
        NVGcolor c = held ? WHITE : ECRU;
        float x = (box.size.x - capW) / 2;
        fillRect(args.vg, x, y, capW, capH, c);
        fillRect(args.vg, x, y + capH * 0.385f, capW, capH * 0.23f,
                 GROUND);  // the slot across the middle
        // §20: the second mark, what the chosen sound was last hit with: a thin line across the
        // track at that value, where the cap's middle would be. ⚠ design/DESIGN.md does not
        // draw it yet; a thin line is the plan's stand-in (Session 21), madder since 2026-11-24
        // (it was thread, which Kenny could not see).
        if (face && face->have) {
            float h = u16(face->v, PI_VIEW_HIT_A + 2 * which) / 65535.f, th = mm2px(0.35f);
            float ym = (1.f - h) * (box.size.y - capH) + capH / 2;
            fillRect(args.vg, x - mm2px(0.5f), ym - th / 2, capW + mm2px(1.f), th, MADDER);
        }
    }
};

// The display (D53): the tempo, bpm, the write mark, the step number and the sixteen step
// marks; since Session 19 (D81) the effect heard and the lane, from the same bytes the page
// draws them from; and since Session 14 the weave: the core's cells for the view (pi_weave,
// ENGINE.md §16; a first attempt, D84), painted and nothing more. Which cells are lit is the
// core's (core/src/weave.rs); since D167 (ABI 18) so are the colours (pi_weave_rgb) and the
// glide (pi_weave_glide): this holds a square and a hatch, as the page does, and no palette.
// rack/weave-shot.sh holds a screenshot of it to the core. pi_weave takes no engine, so this
// thread may call it (§8). In a self-test the weave's area says how the test is going instead.
struct RhythmDisplay : widget::Widget {
    Rhythm* rm = nullptr;
    const Face* face = nullptr;
    widget::Widget* helper = nullptr;  // the keys helper the ? opens

    Rect helpMark() const {
        return Rect(Vec(box.size.x - mm2px(1.3f + 4.2f), mm2px(1.25f)), mm2px(Vec(4.2f, 4.2f)));
    }
    void onButton(const ButtonEvent& e) override {
        if (helper && e.button == GLFW_MOUSE_BUTTON_LEFT && e.action == GLFW_PRESS &&
            helpMark().contains(e.pos)) {
            helper->visible = true;
            e.consume(this);
            return;
        }
        Widget::onButton(e);
    }
    uint8_t wove[PI_VIEW_SIZE] = {};  // the view the cells below were woven from
    uint32_t woveFlags = ~0u;
    uint8_t cells[PI_WEAVE_CELLS_GLIDE] = {};  // the grid, then the column leaving at the left
    uint32_t glide = 0;                        // pi_weave_glide for the same view and flags
    // The painted cells in two parts, each ordered by colour so a colour is one path: the
    // cloth (left of the beater, and the leaving column at x -1), drawn `clothDx` right and cut
    // off at the beater; the head (the beater at x `edge`, the warp right of it, and the last
    // warp column again at x 78, which runs on as the head moves left), drawn `headDx`.
    struct Cell {
        int8_t x;
        uint8_t y, c;
    };
    Cell cloth[PI_WEAVE_CELLS_GLIDE], head[PI_WEAVE_CELLS_GLIDE];
    uint32_t nCloth = 0, nHead = 0;
    int edge =
        0;  // the beater's column: the first with no over or under (the cloth's all have one)
    // Every value's colour, once from the core (pi_weave_rgb): Rack holds no weave palette.
    NVGcolor colour[0x80];
    bool coloured = false;

    // Each part ordered by colour, a counting sort over the 127 values a cell can paint.
    void sortCells() {
        edge = 0;
        while (edge < int(PI_WEAVE_W) && (cells[edge] & (PI_WEAVE_OVER | PI_WEAVE_UNDER))) edge++;
        // Every painted place, row by row: x -1 the leaving column, 0 to 77 the grid, 78 the
        // last warp column again.
        static const int PLACES = PI_WEAVE_H * (PI_WEAVE_W + 2);
        Cell all[PLACES];
        int n = 0;
        for (int y = 0; y < int(PI_WEAVE_H); y++)
            for (int x = -1; x <= int(PI_WEAVE_W); x++) {
                uint8_t c = x < 0                 ? cells[PI_WEAVE_CELLS + y]
                            : x < int(PI_WEAVE_W) ? cells[y * PI_WEAVE_W + x]
                                                  : cells[y * PI_WEAVE_W + PI_WEAVE_W - 1];
                if (c & 0x7f) all[n++] = Cell{int8_t(x), uint8_t(y), c};
            }
        uint32_t count[2][0x81] = {};
        for (int i = 0; i < n; i++) count[all[i].x < edge ? 0 : 1][(all[i].c & 0x7f) + 1]++;
        for (int p = 0; p < 2; p++)
            for (int c = 1; c <= 0x80; c++) count[p][c] += count[p][c - 1];
        nCloth = count[0][0x80];
        nHead = count[1][0x80];
        for (int i = 0; i < n; i++) {
            int p = all[i].x < edge ? 0 : 1;
            (p ? head : cloth)[count[p][all[i].c & 0x7f]++] = all[i];
        }
    }

    // One part: its cells, one path a colour, then every hatch in it as one fern path; all
    // inside the scissor the caller set.
    void drawCells(NVGcontext* vg, const Cell* list, uint32_t n, float x0, float y0, float cell,
                   float dx, float beaterDx) {
        // D171 (Kenny, 2026-12-02): the hatch is never thinner than one screen pixel, as the page
        // holds its own to 1 px. A screen pixel in our units: the current transform's scale
        // (Rack's zoom) times the framebuffer's pixels to the window's (NanoVG's device ratio).
        float xf[6];
        nvgCurrentTransform(vg, xf);
        float scale = std::sqrt(xf[0] * xf[0] + xf[1] * xf[1]) *
                      (APP && APP->window ? APP->window->windowRatio : 1.f);
        float side = cell * 5.f / 6.f, thick = side / 6.f;
        if (scale > 0.f) thick = std::min(side, std::max(thick, 1.f / scale));
        auto at = [&](const Cell& k) { return x0 + k.x * cell + (k.x == edge ? beaterDx : dx); };
        for (uint32_t i = 0; i < n;) {
            uint8_t c = list[i].c & 0x7f;
            nvgBeginPath(vg);
            for (; i < n && (list[i].c & 0x7f) == c; i++)
                nvgRect(vg, at(list[i]), y0 + list[i].y * cell, side, side);
            nvgFillColor(vg, colour[c]);
            nvgFill(vg);
        }
        // PI_WEAVE_HATCH: a fern diagonal, bottom left to top right, a sixth of the cell thick,
        // on and below the line (as the page draws it).
        bool any = false;
        nvgBeginPath(vg);
        for (uint32_t i = 0; i < n; i++) {
            if (!(list[i].c & PI_WEAVE_HATCH)) continue;
            float x = at(list[i]), y = y0 + list[i].y * cell;
            nvgMoveTo(vg, x, y + side);
            nvgLineTo(vg, x + side, y);
            nvgLineTo(vg, x + side, y + thick);
            nvgLineTo(vg, x + thick, y + side);
            nvgClosePath(vg);
            any = true;
        }
        if (!any) return;
        nvgFillColor(vg, colour[PI_WEAVE_FERN]);
        nvgFill(vg);
    }

    // The cells, 1 mm each from the area's top left, each a flat square five sixths of its
    // place (design/DESIGN.md, "The animation"), in flat colour: no gradient, glow or shadow.
    // Woven again only when the view or the menu's choice has changed (views come at least 60
    // times a second while playing, §14); Rack draws every frame whatever we do.
    void drawWeave(NVGcontext* vg, float x0, float y0, float areaW) {
        // ABI 18 (ENGINE.md section 16, D167): each value's colour is the core's (pi_weave_rgb),
        // over and under included; where the moving part is between cells is the core's too
        // (pi_weave_glide). Reduced motion is the menu's "Display: reduced motion": the cloth
        // steps, the shuttle jumps.
        if (!coloured) {
            for (uint32_t c = 0; c < 0x80; c++) {
                uint32_t rgb = pi_weave_rgb(c);
                colour[c] = nvgRGB(rgb >> 16 & 255, rgb >> 8 & 255, rgb & 255);
            }
            coloured = true;
        }
        uint32_t flags = rm && rm->stillWeave.load() ? PI_WEAVE_REDUCED : 0;
#ifdef PI_FACE_SHOT
        if (std::getenv("PI_SHOT_REDUCED")) flags = PI_WEAVE_REDUCED;
#endif
        if (flags != woveFlags || std::memcmp(wove, face->v, PI_VIEW_SIZE) != 0) {
            if (pi_weave(face->v, PI_VIEW_SIZE, flags, cells, sizeof cells) != PI_WEAVE_CELLS_GLIDE)
                return;
            glide = pi_weave_glide(face->v, PI_VIEW_SIZE, flags);
            std::memcpy(wove, face->v, PI_VIEW_SIZE);
            woveFlags = flags;
            sortCells();
        }
        // The glide (§16): the lag, in 96ths of a cell, that the moving part is drawn behind the
        // grid. With GLIDE_CLOTH the cloth (and the leaving column) is drawn that far right, cut
        // off at the beater; without, the beater and all right of it that far left, the warp
        // running on to the edge. GLIDE_NUDGE: the beater a further third of a cell left.
        float cell = areaW / PI_WEAVE_W, lag = (glide & PI_WEAVE_GLIDE_LAG) / 96.f * cell;
        bool moveCloth = glide & PI_WEAVE_GLIDE_CLOTH;
        float nudge = glide & PI_WEAVE_GLIDE_NUDGE ? cell / 3.f : 0.f;
        float clothDx = moveCloth ? lag : 0.f, headDx = moveCloth ? 0.f : -lag;
        float beater = x0 + edge * cell + headDx, h = PI_WEAVE_H * cell;
        nvgSave(vg);
        nvgIntersectScissor(vg, x0, y0, beater - x0, h);
        drawCells(vg, cloth, nCloth, x0, y0, cell, clothDx, clothDx);
        nvgRestore(vg);
        nvgSave(vg);
        nvgIntersectScissor(vg, x0, y0, areaW, h);
        drawCells(vg, head, nHead, x0, y0, cell, headDx, headDx - nudge);
        nvgRestore(vg);
    }

    // D222: what to do next, over the foot of the weave: a label on rows 9 to 12 of its sixteen, the
    // sentence on rows 13 to 16. At Rest those four alone, and with nothing to say none.
    void drawWords(NVGcontext* vg, float x, float y, float w) {
        pi::ChainWords words = {{0}, {0}};
        if (rm && face->have) words = rm->wordsShown();
#ifdef PI_FACE_SHOT
        if (!rm) words = face->shotWords();
#endif
        const float four = 4 * w / PI_WEAVE_W;
        const char* const lines[2] = {words.label, words.sentence};
        int first = words.label[0] ? 0 : words.sentence[0] ? 1 : 2;
        // One rectangle, so that no weave shows between the two lines.
        if (first < 2) fillRect(vg, x, y + (2 + first) * four, w, (2 - first) * four, DISPLAY);
        for (int i = first; i < 2; i++) {
            text(vg, x, y + (2.5f + i) * four, 2.67f, i ? ECRU : LILAC,
                 NVG_ALIGN_LEFT | NVG_ALIGN_MIDDLE, lines[i]);
        }
    }

    void draw(const DrawArgs& args) override {
        NVGcontext* vg = args.vg;
        float W = box.size.x, H = box.size.y, px = mm2px(2.67f), py = mm2px(2.f);
        float right = mm2px(25.f), gap = mm2px(3.f);
        float leftW = W - 2 * px - right - gap, rx = W - px;  // the right column's right edge
        bool have = face && face->have;
        const uint8_t* v = face ? face->v : nullptr;
        bool playing = have && face->flag(PI_VIEW_FLAG_PLAYING),
             stepped = have && face->flag(PI_VIEW_FLAG_STEP);
        // The sixteen step marks under the weave: beats taller, the playing step tallest, ochre.
        float markGap = mm2px(0.83f), mw = (leftW - 15 * markGap) / 16, base = H - py;
        for (int n = 0; n < 16; n++) {
            bool now = playing && stepped && v[PI_VIEW_STEP] == n;
            float mh = mm2px(now ? 2.67f : n % 4 == 0 ? 1.67f : 1.f);
            fillRect(vg, px + n * (mw + markGap), base - mh, mw, mh, now ? OCHRE : THREAD);
        }
        // D81 item 2: the lane (the view's bytes 56 and 57). A step that holds an effect has a
        // small madder tick above its mark, on one line clear of the tallest mark, so the marks
        // themselves do not change. ⚠ The tick's size and line are a stand-in (design/DESIGN.md).
        uint16_t lane = have ? u16(v, PI_VIEW_FX_STEPS) : 0;
        float tickH = mm2px(0.67f), tickY = base - mm2px(2.67f) - mm2px(0.6f) - tickH;
        for (int n = 0; n < 16; n++)
            if (lane >> n & 1)
                fillRect(vg, px + n * (mw + markGap), tickY, mw, tickH,
                         FERN);  // madder until D112 item 3
        // The right column: tempo and bpm on top; the write mark and the step number below.
        // Since ABI 15 (ENGINE.md §14, designed 2026-11-25; jacks.hpp, pi::tempoShown): on edges
        // "ext" in bpm's place, size and colour, and the edges' tempo, or "--" with none (D100
        // item 5: a stand-in for Kenny's eye).
        char s[32];
        const char* label = "bpm";
        if (have)
            label = pi::tempoShown(v, s, sizeof s);
        else
            std::snprintf(s, sizeof s, "120");
        float top = py + mm2px(7.6f);
        text(vg, rx - right, top, 10.f, ECRU, NVG_ALIGN_LEFT | NVG_ALIGN_BASELINE, s);
        text(vg, rx, top, 2.5f, LILAC, NVG_ALIGN_RIGHT | NVG_ALIGN_BASELINE, label);
        if (stepped)
            std::snprintf(s, sizeof s, "step %02u", unsigned(v[PI_VIEW_STEP]) + 1);
        else
            std::snprintf(s, sizeof s, "step --");
        float low = H - py - mm2px(0.9f);
        text(vg, rx, low, 2.67f, ECRU, NVG_ALIGN_RIGHT | NVG_ALIGN_BASELINE, s);
        float bw = mm2px(11.f), bh = mm2px(3.6f);
        if (have && face->flag(PI_VIEW_FLAG_WRITE)) {
            fillRect(vg, rx - right, low - bh + mm2px(0.9f), bw, bh, OCHRE);
            text(vg, rx - right + bw / 2, low, 2.67f, GROUND, NVG_ALIGN_CENTER | NVG_ALIGN_BASELINE,
                 "write");
        }
        // D81 item 1: while an effect is heard (the view's byte 55), a block like the write mark
        // with fx and its number, in madder, just above the write mark's place in the column
        // (whether or not write is on). ⚠ Its place, and madder, are a stand-in (design/DESIGN.md).
        if (have && v[PI_VIEW_HEARD]) {
            float fxLow = low - bh - mm2px(0.8f);
            fillRect(vg, rx - right, fxLow - bh + mm2px(0.9f), bw, bh,
                     FERN);  // madder until D112 item 3
            std::snprintf(s, sizeof s, "fx %u", unsigned(v[PI_VIEW_HEARD]));
            text(vg, rx - right + bw / 2, fxLow, 2.67f, GROUND,
                 NVG_ALIGN_CENTER | NVG_ALIGN_BASELINE, s);
        }
        // ABI 16 (ENGINE.md §21, "The display"; pi::patternText): which pattern plays, on a line
        // of its own under the tempo; the chain's place at its right while a chain of more than
        // one runs; and the pattern waiting at the right of the fx block's row. ⚠ A stand-in, not
        // drawn on the canvas: how each host draws it waits for Kenny to rule a look.
        if (have) {
            pi::PatternText pt = pi::patternText(v);
            float patY = top + mm2px(3.4f);
            text(vg, rx - right, patY, 2.67f, ECRU, NVG_ALIGN_LEFT | NVG_ALIGN_BASELINE,
                 pt.pattern);
            if (pt.place[0])
                text(vg, rx, patY, 2.67f, LILAC, NVG_ALIGN_RIGHT | NVG_ALIGN_BASELINE, pt.place);
            if (pt.next[0])
                text(vg, rx, low - bh - mm2px(0.8f), 2.67f, ECRU,
                     NVG_ALIGN_RIGHT | NVG_ALIGN_BASELINE, pt.next);
        }
        // D119 item 6: the keys helper's ?, 4.2 mm square, 1.3 mm in from the glass's right edge
        // and 1.25 mm down from its top (design/DESIGN.md, "Layout B"; ⚠ the board's numbers).
        Rect q = helpMark();
        fillRect(vg, q.pos.x, q.pos.y, q.size.x, q.size.y, TILE);
        text(vg, q.pos.x + q.size.x / 2, q.pos.y + q.size.y / 2, 3.0f, ECRU,
             NVG_ALIGN_CENTER | NVG_ALIGN_MIDDLE, "?");
        // A self-test: its name and its count where the weave is, and a light. Otherwise the weave.
        int fx = rm ? rm->fixtureWanted.load() : -1;
        // (With no view yet, or in Rack's module browser, the view is all zeros: a bare loom.)
        if (face && !(rm && fx >= 0)) {
            drawWeave(vg, px, py, leftW);
            drawWords(vg, px, py, leftW);
        }
        if (rm && fx >= 0 && fx < int(FIXTURES.size())) {
            bool bad = rm->failed.load() != 0, good = !bad && rm->passed.load() != 0;
            fillRect(vg, px, py, mm2px(3.f), mm2px(3.f),
                     bad    ? MADDER
                     : good ? nvgRGB(0x4C, 0xC2, 0x6E)
                            : THREAD);
            text(vg, px + mm2px(4.5f), py + mm2px(2.6f), 2.67f, LILAC,
                 NVG_ALIGN_LEFT | NVG_ALIGN_BASELINE, FIXTURES[fx].name);
            std::snprintf(s, sizeof s, "%u passed, %u not", rm->passed.load(), rm->failed.load());
            text(vg, px, py + mm2px(7.f), 2.67f, LILAC, NVG_ALIGN_LEFT | NVG_ALIGN_BASELINE, s);
        }
    }
};

// The keys helper (D116 item 3, D119 items 3 and 6; the canvas's "keys helper" board): one sheet
// over the panel, opened by ? or the display's ?, closed by esc or a click on it. ⚠ Its layout
// on the panel is the build's: the board drew it at phone size.
struct RhythmHelper : widget::Widget {
    void onButton(const ButtonEvent& e) override {
        if (e.action == GLFW_PRESS) visible = false;
        e.consume(this);
    }
    void draw(const DrawArgs& args) override {
        NVGcontext* vg = args.vg;
        const float m = mm2px(1.f);
        auto at = [&](float x) { return x * m; };
        fillRect(vg, 0, 0, box.size.x, box.size.y, GROUND);
        const int L = NVG_ALIGN_LEFT | NVG_ALIGN_BASELINE, C = NVG_ALIGN_CENTER | NVG_ALIGN_MIDDLE;
        text(vg, at(8), at(14), 5.f, ECRU, L, "keys");
        fillRect(vg, at(112), at(7), at(18), at(9), TILE);
        text(vg, at(121), at(11.5f), 3.2f, ECRU, C, "esc");
        const char* grid = "1234qwerasdfzxcv";
        for (int i = 0; i < 16; i++) {
            float x = at(8 + 9 * (i % 4)), y = at(20 + 9 * (i / 4));
            fillRect(vg, x, y, at(8), at(8), ECRU);
            char c[2] = {grid[i], 0};
            text(vg, x + at(4), y + at(4), 4.f, GROUND, C, c);
        }
        const char* sl[4] = {"t", "y", "g", "h"};
        text(vg, at(50), at(23), 3.2f, ECRU, C, "A");
        text(vg, at(59), at(23), 3.2f, ECRU, C, "B");
        for (int i = 0; i < 4; i++) {
            float x = at(46 + 9 * (i % 2)), y = at(29 + 9 * (i / 2));
            fillRect(vg, x, y, at(8), at(8), TILE);
            fillRect(vg, x, y, at(8), at(1), LILAC);
            text(vg, x + at(4), y + at(4.5f), 4.f, ECRU, C, sl[i]);
        }
        const char* fk[7] = {"7", "8", "9", "u", "i", "o", "p"};
        for (int i = 0; i < 7; i++) {
            bool top = i < 3;
            float w = top ? 19.f : 14.f, x = at(70 + (top ? i * 20.f : (i - 3) * 15.f)),
                  y = at(top ? 20 : 34);
            fillRect(vg, x, y, at(w), at(12), TILE);
            fillRect(vg, x, y, at(w), at(1.2f), FN_BAND[i]);
            text(vg, x + at(1.5f), y + at(6), 4.f, ECRU, L, fk[i]);
            text(vg, x + at(1.5f), y + at(10.5f), 2.6f, ECRU, L, FN_NAMES[i]);
        }
        const char* lines[5] = {
            "Two keys at once. Hold the first, press the second: 7 q chooses sound 5.",
            "Shift + key or Shift + click latches it, so one hand or a mouse can do it.",
            // At most 72 characters: 1.68 mm each, from 8 mm, on a panel 137 mm wide.
            "pattern needs no Shift. It and fx stay on; the others last one key.",
            "esc lets everything go.", ""};
        for (int i = 0; i < 4; i++)
            text(vg, at(8), at(62 + 6 * i), 2.8f, i == 0 ? ECRU : LILAC, L, lines[i]);
        const char* keys[8][2] = {{"space", "play, stop"},      {", .", "tempo down, up"},
                                  {"< >", "swing less, more"},  {"- =", "volume down, up"},
                                  {"t g", "slider A up, down"}, {"y h", "slider B up, down"},
                                  {"m", "this module's menu"},  {"?", "this helper"}};
        for (int i = 0; i < 8; i++) {
            float x = at(i < 4 ? 8 : 72), y = at(92 + 7 * (i % 4));
            text(vg, x, y, 3.f, ECRU, L, keys[i][0]);
            text(vg, x + at(16), y, 3.f, LILAC, L, keys[i][1]);
        }
    }
};

#ifdef PI_HIT_TEST
// The keys', function keys' and sliders' boxes from design/make_panel.py --positions (rack/hittest.sh).
struct HitTarget {
    const char* name;
    float cx, cy, w, h;
};
const HitTarget HIT_TARGETS[] = {
#include "hit-points.inc"
};
#endif

struct RhythmWidget : ModuleWidget {
    Face face;
    std::vector<RhythmKey*> keys;
    RhythmHelper* helper = nullptr;

    RhythmWidget(Rhythm* module) {
        setModule(module);
        setPanel(createPanel(asset::plugin(pluginInstance, "res/panel.svg")));
        addChild(createWidget<ThemedScrew>(Vec(RACK_GRID_WIDTH, 0)));
        addChild(createWidget<ThemedScrew>(Vec(box.size.x - 2 * RACK_GRID_WIDTH, 0)));
        addChild(
            createWidget<ThemedScrew>(Vec(RACK_GRID_WIDTH, RACK_GRID_HEIGHT - RACK_GRID_WIDTH)));
        addChild(createWidget<ThemedScrew>(
            Vec(box.size.x - 2 * RACK_GRID_WIDTH, RACK_GRID_HEIGHT - RACK_GRID_WIDTH)));

        // design/DESIGN.md's positions table, in mm from the top left: layout B at 27 HP
        // (D114, D119; design/make_panel.py --positions), the keys, sliders and function keys
        // since D139 (issue 150). Until issue 101, 24 HP, the display at 61 and two rows of jacks
        // under the keys. Port numbers do not change (RACK-RULES.md).
        RhythmDisplay* d =
            createWidget<RhythmDisplay>(mm2px(Vec(68.58f - 103.16f / 2, 19.5f - 24.3f / 2)));
        d->box.size = mm2px(Vec(103.16f, 24.3f));
        d->rm = module;
        d->face = &face;
        addChild(d);
        for (int k = 0; k < 16; k++)
            addKey(k, KEY1_X + PITCH_MM * (k % 4), KEY1_Y + PITCH_MM * (k / 4), KEY_MM, KEY_MM);
        for (int i = 0; i < 7; i++)
            addKey(16 + i, FN_CX[i], FN_CY[i >= 3], FN_W_MM[i >= 3], FN_H_MM);
        for (int s = 0; s < 2; s++) {
            // By its corner: a new widget's size is infinite, so centring it first gives NaN.
            RhythmSlider* sl = createParam<RhythmSlider>(
                mm2px(Vec(SLIDER_X[s] - SLIDER_W / 2, SLIDER_TOP)), module, Rhythm::SLIDER_A + s);
            sl->box.size = mm2px(Vec(SLIDER_W, SLIDER_H));
            sl->rm = module;
            sl->face = &face;
            sl->which = s;
            addParam(sl);
        }
        // CLOCK over RESET left of the display, AUDIO right of it, and the ten sixteen-channel
        // jacks in one row of four groups (SOUNDS, SLIDER A, SLIDER B, FX).
        // D138: PLAY under RESET, and the column moved up a little (Kenny): CLOCK was at 13.5,
        // RESET at 27.5. Only the pictures move; no port's number does.
        addInput(createInputCentered<RhythmPort<false>>(mm2px(Vec(9.5f, 13.15f)), module,
                                                        Rhythm::CLOCK_INPUT));
        addInput(createInputCentered<RhythmPort<false>>(mm2px(Vec(9.5f, 25.95f)), module,
                                                        Rhythm::RESET_INPUT));
        addInput(createInputCentered<RhythmPort<false>>(mm2px(Vec(9.5f, 38.75f)), module,
                                                        Rhythm::PLAY_INPUT));
        addOutput(createOutputCentered<RhythmPort<true>>(mm2px(Vec(126.58f, 21.f)), module,
                                                         Rhythm::AUDIO_OUTPUT));
        const float ROW = 116.3f;
        addOutput(createOutputCentered<RhythmPort<true>>(mm2px(Vec(10.6f, ROW)), module,
                                                         Rhythm::TRIGGERS_OUTPUT));
        addOutput(createOutputCentered<RhythmPort<true>>(mm2px(Vec(21.8f, ROW)), module,
                                                         Rhythm::VOICES_OUTPUT));
        addInput(createInputCentered<RhythmPort<false>>(mm2px(Vec(33.1f, ROW)), module,
                                                        Rhythm::RETURN_INPUT));
        addOutput(createOutputCentered<RhythmPort<true>>(mm2px(Vec(49.35f, ROW)), module,
                                                         Rhythm::A_OUTPUT));
        addInput(createInputCentered<RhythmPort<false>>(mm2px(Vec(60.65f, ROW)), module,
                                                        Rhythm::A_INPUT));
        addOutput(createOutputCentered<RhythmPort<true>>(mm2px(Vec(76.91f, ROW)), module,
                                                         Rhythm::B_OUTPUT));
        addInput(createInputCentered<RhythmPort<false>>(mm2px(Vec(88.21f, ROW)), module,
                                                        Rhythm::B_INPUT));
        addOutput(createOutputCentered<RhythmPort<true>>(mm2px(Vec(104.46f, ROW)), module,
                                                         Rhythm::FX_GATES_OUTPUT));
        addOutput(createOutputCentered<RhythmPort<true>>(mm2px(Vec(115.66f, ROW)), module,
                                                         Rhythm::FX_SEND_OUTPUT));
        addInput(createInputCentered<RhythmPort<false>>(mm2px(Vec(126.96f, ROW)), module,
                                                        Rhythm::FX_RETURN_INPUT));
        // The helper last, so it lies over everything; hidden until asked for.
        helper = createWidget<RhythmHelper>(Vec(0, 0));
        helper->box.size = box.size;
        helper->visible = false;
        addChild(helper);
        d->helper = helper;
#ifdef PI_HIT_TEST
        hitTest();
#endif
    }

#ifdef PI_HIT_TEST
    // A scratch build for Rack's screenshot mode only (rack/hittest.sh; issue 150): every key,
    // function key and slider must answer a left press at its centre and 0.3 mm inside each
    // corner of the box design/make_panel.py --positions gives it (HIT_TARGETS, made from that
    // table at build time); a press in a gap between them must reach none; and a press where
    // the keys of 11.7 mm at a 12 mm pitch left a gap (until D139) must land on a key. The
    // press goes through Rack's own dispatch (Widget::onButton: the topmost visible child whose
    // box holds the point), not a copy of it. The module is null here, so nothing is played.
    // Never shipped.
    std::string answer(Vec mm) {
        widget::EventContext ctx;
        ButtonEvent e;
        e.context = &ctx;
        e.pos = mm2px(mm);
        e.button = GLFW_MOUSE_BUTTON_LEFT;
        e.action = GLFW_PRESS;
        e.mods = 0;
        Widget::onButton(e);
        if (auto* k = dynamic_cast<RhythmKey*>(ctx.target))
            return k->k < 16 ? string::f("key %d", k->k + 1) : std::string(FN_NAMES[k->k - 16]);
        if (auto* sl = dynamic_cast<RhythmSlider*>(ctx.target))
            return string::f("slider %c (travel)", 'A' + sl->which);
        return ctx.target ? "another widget" : "nothing";
    }
    void hitTest() {
        int good = 0, bad = 0, oldGaps = 0, oldOnKey = 0, gaps = 0;
        auto expect = [](Vec p) -> std::string {
            for (const HitTarget& t : HIT_TARGETS)
                if (std::fabs(p.x - t.cx) < t.w / 2 && std::fabs(p.y - t.cy) < t.h / 2)
                    return t.name;
            return "nothing";
        };
        auto check = [&](const char* what, Vec p, std::string want) {
            std::string got = answer(p);
            if (got == want)
                good++;
            else {
                bad++;
                WARN("Pocket Instruments hit test: %s at (%.2f, %.2f) mm answered by %s, not %s",
                     what, p.x, p.y, got.c_str(), want.c_str());
            }
        };
        const float in = 0.3f;
        for (const HitTarget& t : HIT_TARGETS) {
            check("centre", Vec(t.cx, t.cy), t.name);
            for (int c = 0; c < 4; c++) {
                float dx = (c & 1 ? 1 : -1) * (t.w / 2 - in),
                      dy = (c & 2 ? 1 : -1) * (t.h / 2 - in);
                check("corner", Vec(t.cx + dx, t.cy + dy), t.name);
            }
        }
        // Until D139: keys 11.7 mm at a 12 mm pitch from (18.62, 50), 0.3 mm apart. The middle of
        // each gap between two keys, across and down, answers as the table says. 21 of the 24
        // are on a key now; the three between keys 13 to 16, on the old bottom row's centre line
        // (y 86), fall in the new gap between rows 3 and 4 (85.8 to 86.2), so the log names them.
        for (int r = 0; r < 4; r++)
            for (int c = 0; c < 4; c++) {
                for (int down = 0; down < 2; down++) {
                    if ((down ? r : c) == 3) continue;
                    Vec p = down ? Vec(18.62f + 12.f * c, 56.f + 12.f * r)
                                 : Vec(24.62f + 12.f * c, 50.f + 12.f * r);
                    std::string want = expect(p);
                    check("old gap", p, want);
                    oldGaps++;
                    if (want.rfind("key ", 0) == 0)
                        oldOnKey++;
                    else
                        INFO(
                            "Pocket Instruments hit test: the old gap at (%.2f, %.2f) mm is in a "
                            "gap now, not on a key",
                            p.x, p.y);
                }
            }
        // The gaps between neighbours now (two keys side by side or one over the other, as the
        // table has them): the middle of the gap, level with their centres, reaches no widget.
        for (const HitTarget& a : HIT_TARGETS)
            for (const HitTarget& b : HIT_TARGETS)
                for (int down = 0; down < 2; down++) {
                    float across = down ? b.cy - a.cy : b.cx - a.cx,
                          along = down ? b.cx - a.cx : b.cy - a.cy;
                    float room = across - (down ? a.h + b.h : a.w + b.w) / 2;
                    if (std::fabs(along) > 0.01f || across <= 0 || room <= 0 || room > 1.f)
                        continue;  // neighbours, under 1 mm apart
                    Vec p = down ? Vec(a.cx, a.cy + a.h / 2 + room / 2)
                                 : Vec(a.cx + a.w / 2 + room / 2, a.cy);
                    check("gap", p, "nothing");
                    gaps++;
                }
        INFO(
            "Pocket Instruments hit test: %d presses answered as make_panel.py --positions says, "
            "%d not; %zu widgets at centre and corners, "
            "%d in the old gaps (%d on a key now), %d in the gaps now",
            good, bad, sizeof HIT_TARGETS / sizeof HIT_TARGETS[0], oldGaps, oldOnKey, gaps);
    }
#endif

    void addKey(int k, float cx, float cy, float w, float h) {
        RhythmKey* key = createParam<RhythmKey>(mm2px(Vec(cx - w / 2, cy - h / 2)),
                                                getModule<Rhythm>(), Rhythm::KEY_PARAMS + k);
        key->box.size = mm2px(Vec(w, h));
        key->rm = getModule<Rhythm>();
        key->face = &face;
        key->k = k;
        keys.push_back(key);
        addParam(key);
    }

    void step() override {
        Rhythm* m = getModule<Rhythm>();
        face.take(m);
        face.patternShown(face.held(PI_KEY_PATTERN) || (m && (m->latched >> PI_KEY_PATTERN & 1)) ||
                              (m && m->takingShown().mode),
                          system::getTime());
#ifdef PI_FACE_SHOT
        if (!m && !face.have) face.shot();
#endif
        // A computer key let go while the pointer was elsewhere: its release never came here.
        if (m)
            for (int k = 0; k < 23; k++)
                if ((m->holders[k] & Rhythm::KEYBOARD) &&
                    glfwGetKey(APP->window->win, KEYS[k]) != GLFW_PRESS)
                    m->hold(k, Rhythm::KEYBOARD, false);
        if (m && (m->holders[PI_KEY_PLAY] & Rhythm::SPACE) &&
            glfwGetKey(APP->window->win, GLFW_KEY_SPACE) != GLFW_PRESS)
            m->hold(PI_KEY_PLAY, Rhythm::SPACE, false);
        ModuleWidget::step();
    }

    // D57 item 5: the computer keys, while the pointer is over the module. Real holds; Shift
    // with a function key latches it (D113); the one-key shortcuts and the helper (D119 items 3
    // and 6). GLFW's key codes are places on a US keyboard, as KEYS are. ⚠ Each key was not
    // checked against everything Rack itself does with it; Rack's own module keys found are
    // with Ctrl (and Delete, Backspace), which these leave alone.
    void onHoverKey(const HoverKeyEvent& e) override {
        Rhythm* m = getModule<Rhythm>();
        int mods = e.mods & RACK_MOD_MASK;
        bool press = e.action == GLFW_PRESS;
        if (m && helper && helper->visible) {
            if (press &&
                (e.key == GLFW_KEY_ESCAPE || (e.key == GLFW_KEY_SLASH && mods == RACK_MOD_SHIFT)))
                helper->visible = false;
            e.consume(this);  // the sheet is over the keys: nothing under it plays
            return;
        }
        int k = -1;
        for (int i = 0; m && i < 23; i++)
            if (KEYS[i] == e.key) k = i;
        if (k >= 0 && press && mods == RACK_MOD_SHIFT && m->latches(k)) {
            m->toggleLatch(k);
            e.consume(this);
            return;
        }
        // Shift changes nothing for a grid key, nor for `pattern` but in a chord (D222).
        bool plain = mods == RACK_MOD_SHIFT && (k < 16 || k == int(PI_KEY_PATTERN));
        if (k >= 0 && (e.action == GLFW_RELEASE || mods == 0 || plain)) {
            if (e.action == GLFW_PRESS)
                m->hold(k, Rhythm::KEYBOARD, true);
            else if (e.action == GLFW_RELEASE)
                m->hold(k, Rhythm::KEYBOARD, false);
            e.consume(this);  // a repeat is consumed and does nothing
            return;
        }
        if (m && (mods == 0 || mods == RACK_MOD_SHIFT) &&
            shortcut(m, e.key, e.action, mods == RACK_MOD_SHIFT)) {
            e.consume(this);
            return;
        }
        ModuleWidget::onHoverKey(e);
    }

    // ⚠ How far one press moves is the build's reading, not ruled, as on the page: a slider
    // 4096 (a sixteenth), the tempo one bpm, the swing one, the volume one.
    bool shortcut(Rhythm* m, int key, int action, bool shift) {
        bool press = action == GLFW_PRESS, again = press || action == GLFW_REPEAT;
        const uint8_t* v = face.have ? face.v : nullptr;
        auto nudge = [&](int which, int d) {
            if (!again) return;
            ParamQuantity* q = m->paramQuantities[Rhythm::SLIDER_A + which];
            q->setValue(m->keyTo(which, d, v));
        };
        auto edit = [&](uint8_t type, uint32_t value) {
            m->menu.push(pi_cmd{0, type, 0, 0, 0, value});
        };
        switch (key) {
            case GLFW_KEY_T:
                nudge(0, 4096);
                return true;
            case GLFW_KEY_G:
                nudge(0, -4096);
                return true;
            case GLFW_KEY_Y:
                nudge(1, 4096);
                return true;
            case GLFW_KEY_H:
                nudge(1, -4096);
                return true;
            case GLFW_KEY_SPACE:  // play held while the bar is down, as a finger on the key
                if (press)
                    m->hold(PI_KEY_PLAY, Rhythm::SPACE, true);
                else if (action == GLFW_RELEASE)
                    m->hold(PI_KEY_PLAY, Rhythm::SPACE, false);
                return true;
            case GLFW_KEY_COMMA:
            case GLFW_KEY_PERIOD: {
                if (!again || !v) return true;
                int d = key == GLFW_KEY_PERIOD ? 1 : -1;
                if (shift)
                    edit(PI_CMD_SWING,
                         uint32_t(clamp(int(v[PI_VIEW_SWING]) + d, 0, int(PI_SWING_MAX))));
                else
                    edit(PI_CMD_TEMPO, uint32_t(clamp(int(pi::viewU32(v, PI_VIEW_TEMPO)) + 1000 * d,
                                                      60000, 240000)));
                return true;
            }
            case GLFW_KEY_MINUS:
            case GLFW_KEY_EQUAL: {
                // The volume has no edit: bpm held and a key (ENGINE.md §13), sent as one gesture.
                // Not while bpm, or the key it would press, is held by a hand.
                if (!again || !v) return true;
                int n = int(v[PI_VIEW_VOLUME]) + (key == GLFW_KEY_EQUAL ? 1 : -1);
                if (n < 1 || n > 16 || m->holders[PI_KEY_BPM] || m->holders[n - 1]) return true;
                m->menu.push(pi_cmd{0, PI_CMD_KEY_DOWN, PI_KEY_BPM, 0, 0, 0});
                m->menu.push(pi_cmd{0, PI_CMD_KEY_DOWN, uint8_t(n - 1), 0, 0, 0});
                m->menu.push(pi_cmd{0, PI_CMD_KEY_UP, uint8_t(n - 1), 0, 0, 0});
                m->menu.push(pi_cmd{0, PI_CMD_KEY_UP, PI_KEY_BPM, 0, 0, 0});
                return true;
            }
            case GLFW_KEY_M:  // the sounds sheet: in Rack, the module's menu, where the Sounds are
                if (press) createContextMenu();
                return true;
            case GLFW_KEY_SLASH:
                if (!shift) return false;
                if (press && helper) helper->visible = true;
                return true;
            case GLFW_KEY_ESCAPE:
                if (press) m->letGo();
                return true;
            default:
                return false;
        }
    }

    // The beat file (docs/BEAT.md; issue 142): the menu's Open and Save, on Rack's UI thread. The
    // dialogs are Rack's own, osdialog (the SDK's dep/include/osdialog.h, which Rack's patch menu
    // uses; VCV's plugin guide names no file dialog). The text goes through Rhythm::openBeat and
    // saveBeat, the beat/ crate's pair; nothing here reads a beat.
    std::string beatDir;
    void openBeatDialog(Rhythm* m) {
        osdialog_filters* filters = osdialog_filters_parse("Beat file:beat");
        char* path = osdialog_file(OSDIALOG_OPEN, beatDir.empty() ? nullptr : beatDir.c_str(),
                                   nullptr, filters);
        osdialog_filters_free(filters);
        if (!path) return;
        std::string p = path;
        std::free(path);
        beatDir = system::getDirectory(p);
        std::ifstream f(p, std::ios::binary);
        std::vector<uint8_t> text((std::istreambuf_iterator<char>(f)),
                                  std::istreambuf_iterator<char>());
        uint32_t own = 0;
        std::string why = f.good() || f.eof() ? m->openBeat(text, own)
                                              : std::string("the file could not be read");
        if (!why.empty()) {
            osdialog_message(OSDIALOG_WARNING, OSDIALOG_OK,
                             ("Not opened, and nothing changed: " + why).c_str());
            return;
        }
        if (own) {  // D34: a player's own sample is not carried; the starter pack's plays there
            std::string keys;
            for (int k = 0; k < 16; k++)
                if (own >> k & 1)
                    keys += string::f(
                        "Key %d used its writer's own sample; playing the starter pack's.\n",
                        k + 1);
            osdialog_message(OSDIALOG_INFO, OSDIALOG_OK, keys.c_str());
        }
    }
    void saveBeatDialog(Rhythm* m) {
        std::vector<uint8_t> text;
        std::string why = m->saveBeat(text);
        if (!why.empty()) {
            osdialog_message(OSDIALOG_WARNING, OSDIALOG_OK, ("Not saved: " + why).c_str());
            return;
        }
        osdialog_filters* filters = osdialog_filters_parse("Beat file:beat");
        char* path = osdialog_file(OSDIALOG_SAVE, beatDir.empty() ? nullptr : beatDir.c_str(),
                                   "rhythm.beat", filters);
        osdialog_filters_free(filters);
        if (!path) return;
        std::string p = path;
        std::free(path);
        if (system::getExtension(p) != ".beat") p += ".beat";
        beatDir = system::getDirectory(p);
        std::ofstream f(p, std::ios::binary);
        f.write(reinterpret_cast<const char*>(text.data()), std::streamsize(text.size()));
        if (!f)
            osdialog_message(OSDIALOG_WARNING, OSDIALOG_OK,
                             ("Not saved: " + p + " could not be written").c_str());
    }

    // D141 (proposed; issue 164): the bank's n-th beat, opened by the module's own openBeat, and
    // put in Rack's undo history as a preset load is (history::ModuleChange: the module's JSON
    // before and after), so Edit, Undo (Ctrl+Z) brings back the beat it replaced, and Redo the
    // bank's. ⚠ Rack's history restoring a module's data is Rack's own (ModuleChange::undo calls
    // the widget's fromJson, so dataFromJson queues the old snapshot): the self-test's "bank"
    // loop does what undo does; the menu's own Ctrl+Z is for Kenny to try.
    void bankLoad(Rhythm* m, int n) {
        json_t *oldJ = toJson(), *kept = nullptr;
        std::string said;
        std::string why = m->loadFromBank(bankFolder(), n, said, &kept);
        if (!why.empty()) {
            json_decref(oldJ);
            osdialog_message(OSDIALOG_WARNING, OSDIALOG_OK,
                             ("Not loaded, and nothing changed: " + why).c_str());
            return;
        }
        json_object_set_new(oldJ, "data",
                            kept);  // the beat the load replaced, as the module kept it
        history::ModuleChange* h = new history::ModuleChange;
        h->name = "load " + said;
        h->moduleId = m->id;
        h->oldModuleJ = oldJ;
        h->newModuleJ = toJson();
        APP->history->push(h);
    }

    // The beat link (docs/LINK.md, "Sharing"; D145 item 2, D147): Copy and Paste beat link, on
    // Rack's UI thread, through GLFW's clipboard, as Rack's own text fields copy and paste
    // (glfwSetClipboardString, glfwGetClipboardString on APP->window->win). The link itself is
    // made and read by the module's linkBeat and openLink, which the self-test runs without a UI.
    // ⚠ The clipboard and the dialogs are not reachable headless: for Kenny to try.
    void copyLink(Rhythm* m) {
        std::string link, whole;
        std::string why = m->linkBeat(link, whole);
        if (!why.empty()) {
            osdialog_message(OSDIALOG_WARNING, OSDIALOG_OK, ("Not copied: " + why).c_str());
            return;
        }
        glfwSetClipboardString(APP->window->win, link.c_str());
        std::string said = copyWords(link, whole);
        if (!said.empty()) osdialog_message(OSDIALOG_INFO, OSDIALOG_OK, said.c_str());
    }
    // A good link loads as a bank pick does, with a history::ModuleChange holding the module's
    // data from before, so Edit, Undo (Ctrl+Z) brings the old beat back (as bankLoad, above).
    void pasteLink(Rhythm* m) {
        const char* clip = glfwGetClipboardString(APP->window->win);
        std::string text = clip ? clip : "";
        if (text.empty()) {
            osdialog_message(
                OSDIALOG_WARNING, OSDIALOG_OK,
                refusedWords("the clipboard holds no text: copy a beat link first", 0).c_str());
            return;
        }
        json_t *oldJ = toJson(), *kept = nullptr;
        uint32_t own = 0;
        int32_t code = 0;
        std::string said;
        std::string why = m->openLink(text, own, said, code, &kept);
        if (!why.empty()) {
            json_decref(oldJ);
            osdialog_message(OSDIALOG_WARNING, OSDIALOG_OK, refusedWords(why, code).c_str());
            return;
        }
        json_object_set_new(oldJ, "data",
                            kept);  // the beat the paste replaced, as the module kept it
        history::ModuleChange* h = new history::ModuleChange;
        h->name =
            "Paste beat link (all patterns)";  // docs/LINK.md's words ⚠, not tried in Rack's Edit menu
        h->moduleId = m->id;
        h->oldModuleJ = oldJ;
        h->newModuleJ = toJson();
        APP->history->push(h);
        if (own) osdialog_message(OSDIALOG_INFO, OSDIALOG_OK, ownWords(own).c_str());
    }

    void appendContextMenu(Menu* menu) override {
        Rhythm* m = getModule<Rhythm>();
        if (!m) return;
        menu->addChild(new MenuSeparator);
        menu->addChild(createMenuLabel(string::f("Build %s", pi_build)));
        // Issue 142: the beat as a text file (docs/BEAT.md). Opening one replaces the beat.
        menu->addChild(createMenuItem("Open beat file...", "", [=]() { openBeatDialog(m); }));
        menu->addChild(createMenuItem("Save beat file...", "", [=]() { saveBeatDialog(m); }));
        // Issue 7 (D145 item 2, D147): the beat as a link, beside Open and Save. "all patterns" in
        // the right-hand text says a link is the whole beat. The words are stand-ins ⚠.
        menu->addChild(createMenuItem("Copy beat link", "all patterns", [=]() { copyLink(m); }));
        menu->addChild(createMenuItem("Paste beat link", "all patterns", [=]() { pasteLink(m); }));
        // Issue 164 (D141, D142, proposed): the bank, read when the submenu opens. Words only, a
        // stand-in until Kenny rules a look. Initialize, above, gives the empty beat, as before.
        menu->addChild(createSubmenuItem("Beat", "", [=](Menu* sub) {
            sub->addChild(
                createMenuLabel("The bank: a beat replaces this one (Edit, Undo brings it back)"));
            std::string dir = bankFolder();
            int count = int(bankOrder(dir).size());
            if (!count) sub->addChild(createMenuLabel("(the bank lists no beat)"));
            for (int n = 1; n <= count; n++) {
                BankBeat b = bankBeat(dir, n);
                if (!b.why.empty()) {
                    sub->addChild(createMenuLabel(string::f("%d  (%s)", n, b.why.c_str())));
                    continue;
                }
                sub->addChild(createMenuItem(
                    string::f("%d  %s", n, (b.name.empty() ? b.file : b.name).c_str()), "",
                    [=]() { bankLoad(m, n); }));
            }
            sub->addChild(createMenuLabel("Initialize empties the module"));
        }));
        // Each key's code or sample (D50). The switch, then the sound as it now is, in one frame
        // (VOICE first), as the page's sheet does (D60 item 4) ⚠.
        menu->addChild(createSubmenuItem("Sounds", "", [=](Menu* sub) {
            sub->addChild(createMenuItem("All code", "", [=]() {
                for (uint8_t t = 0; t < PI_TRACKS; t++)
                    m->menu.push(pi_cmd{0, PI_CMD_VOICE, t, 0, 0, 0});
            }));
            sub->addChild(createMenuItem("All samples", "", [=]() {
                for (uint8_t t = 0; t < PI_TRACKS; t++)
                    m->menu.push(pi_cmd{0, PI_CMD_VOICE, t, 0, 0, 1});
            }));
            sub->addChild(new MenuSeparator);
            for (int t = 0; t < int(PI_TRACKS); t++)
                sub->addChild(createCheckMenuItem(
                    string::f("%d %s: sample", t + 1, SOUND_NAMES[t]), "",
                    [=]() { return face.have && (u16(face.v, PI_VIEW_SAMPLED) >> t & 1); },
                    [=]() {
                        uint32_t on = face.have ? u16(face.v, PI_VIEW_SAMPLED) >> t & 1 : 0;
                        m->menu.push(pi_cmd{0, PI_CMD_VOICE, uint8_t(t), 0, 0, on ? 0u : 1u});
                        m->menu.push(pi_cmd{0, PI_CMD_FIRE, uint8_t(t), 0, 0, 0});
                    }));
            // D66 item 4, D68: which sounds go through the effects (and so to FX SEND). The
            // page's sheet has the same switch.
            sub->addChild(new MenuSeparator);
            sub->addChild(createSubmenuItem("Through fx", "", [=](Menu* fxs) {
                fxs->addChild(createMenuItem("All", "", [=]() {
                    for (uint8_t t = 0; t < PI_TRACKS; t++)
                        m->menu.push(pi_cmd{0, PI_CMD_FXSOUND, t, 0, 0, 1});
                }));
                fxs->addChild(createMenuItem("None", "", [=]() {
                    for (uint8_t t = 0; t < PI_TRACKS; t++)
                        m->menu.push(pi_cmd{0, PI_CMD_FXSOUND, t, 0, 0, 0});
                }));
                fxs->addChild(new MenuSeparator);
                for (int t = 0; t < int(PI_TRACKS); t++)
                    fxs->addChild(createCheckMenuItem(
                        string::f("%d %s: through fx", t + 1, SOUND_NAMES[t]), "",
                        [=]() { return !face.have || (u16(face.v, PI_VIEW_FX_SOUNDS) >> t & 1); },
                        [=]() {
                            uint32_t on = face.have ? u16(face.v, PI_VIEW_FX_SOUNDS) >> t & 1 : 1;
                            m->menu.push(pi_cmd{0, PI_CMD_FXSOUND, uint8_t(t), 0, 0, on ? 0u : 1u});
                        }));
            }));
        }));
        // D227: the scale slider A of the tones is held to. A row clicked leaves the menu open, so that
        // the scale and its root are one visit.
        menu->addChild(createSubmenuItem("Scale", scaleSaid(m->scale.load()), [=](Menu* sub) {
            sub->addChild(createMenuLabel("Holds slider A of sounds 15 and 16 to its notes"));
            for (uint32_t k = 0; k < PI_SCALES; k++)
                sub->addChild(createCheckMenuItem(
                    SCALE_NAMES[k], "", [=]() { return pi::scaleKind(m->scale.load()) == k; },
                    [=]() { m->scale = pi::scaleOf(k, pi::scaleRoot(m->scale.load())); }, false,
                    true));
            sub->addChild(new MenuSeparator);
            sub->addChild(createMenuLabel("From"));
            for (uint32_t k = 0; k < 12; k++)
                sub->addChild(createCheckMenuItem(
                    ROOT_NAMES[k], "", [=]() { return pi::scaleRoot(m->scale.load()) == k; },
                    [=]() { m->scale = pi::scaleOf(pi::scaleKind(m->scale.load()), k); }, false,
                    true));
        }));
        // ABI 15 (D64 item 2, D100 item 6): CLOCK in counts one edge a beat, for a clock module's
        // x1 output; off, one edge a step, as SEQ-3 counts.
        menu->addChild(createCheckMenuItem(
            "CLOCK: one edge a beat", "", [=]() { return m->clockBeat.load(); },
            [=]() { m->clockBeat = !m->clockBeat.load(); }));
        // §16 (D84): the display's weave with reduced motion: the shuttle jumps, nothing flashes.
        menu->addChild(createCheckMenuItem(
            "Display: reduced motion", "", [=]() { return m->stillWeave.load(); },
            [=]() { m->stillWeave = !m->stillWeave.load(); }));
        // D62 item 3: which sounds RETURN replaces; and the same for A IN and B IN (D76 item 4).
        auto channelsMenu = [=](const char* name, const char* what, int input,
                                std::atomic<int32_t> Rhythm::* chosen) {
            menu->addChild(createSubmenuItem(name, "", [=](Menu* sub) {
                sub->addChild(createCheckMenuItem(
                    "As the cable carries", "", [=]() { return (m->*chosen).load() < 0; },
                    [=]() { (m->*chosen) = -1; }));
                sub->addChild(new MenuSeparator);
                for (int t = 0; t < int(PI_TRACKS); t++)
                    sub->addChild(createCheckMenuItem(
                        string::f("Sound %d %s", t + 1, what), SOUND_NAMES[t],
                        [=]() {
                            int32_t c = (m->*chosen).load();
                            return ((c < 0 ? pi::returnMask(-1, m->inputs[input].getChannels())
                                           : uint32_t(c)) >>
                                        t &
                                    1) != 0;
                        },
                        [=]() {
                            int32_t c = (m->*chosen).load();
                            uint32_t now = c < 0
                                               ? pi::returnMask(-1, m->inputs[input].getChannels())
                                               : uint32_t(c);
                            (m->*chosen) = int32_t((now ^ (1u << t)) & 0xffffu);
                        }));
            }));
        };
        channelsMenu("RETURN", "from RETURN", Rhythm::RETURN_INPUT, &Rhythm::returnChosen);
        channelsMenu("A IN", "takes slider A from A IN", Rhythm::A_INPUT, &Rhythm::aChosen);
        channelsMenu("B IN", "takes slider B from B IN", Rhythm::B_INPUT, &Rhythm::bChosen);
        // D88 item 1: each effect Ours, Rack's beside the dry, or Rack's in place of the dry, in
        // one submenu where FX RETURN's ticks were ⚠. A row shows its setting and opens the
        // three (two for the repeats, 9 to 12: D88 item 3). The greyed line is D88 item 10's.
        static const char* const SETTINGS[3] = {"Ours", "Rack's, beside the dry",
                                                "Rack's, in place of the dry"};
        menu->addChild(createSubmenuItem("FX SEND and FX RETURN", "", [=](Menu* sub) {
            sub->addChild(createMenuLabel("Not fully wet? In place of the dry"));
            sub->addChild(new MenuSeparator);
            for (int n = 1; n <= int(PI_TRACKS); n++) {
                pi::FxSetting now = m->fxSettings().of(n);
                sub->addChild(createSubmenuItem(
                    string::f("%d %s", n, FX_NAMES[n - 1]), SETTINGS[now], [=](Menu* three) {
                        for (pi::FxSetting st : {pi::FX_OURS, pi::FX_BESIDE, pi::FX_IN_PLACE}) {
                            if (st == pi::FX_BESIDE && !pi::offersBeside(n)) continue;
                            three->addChild(createCheckMenuItem(
                                SETTINGS[st], "", [=]() { return m->fxSettings().of(n) == st; },
                                [=]() {
                                    pi::FxSettings f = m->fxSettings();
                                    f.set(n, st);
                                    m->fxRack = f.rack;
                                    m->fxInPlace = f.inPlace;
                                }));
                        }
                    }));
            }
        }));
        // The self-test (rack/selftest.sh runs it headless): choose a fixture, or play.
        int fx = m->fixtureWanted.load();
        menu->addChild(
            createSubmenuItem("Self-test", fx >= 0 ? FIXTURES[fx].name : "off", [=](Menu* sub) {
                sub->addChild(createCheckMenuItem(
                    "Off: play it", "", [=]() { return m->fixtureWanted.load() < 0; },
                    [=]() { m->fixtureWanted = -1; }));
                for (int i = 0; i < int(FIXTURES.size()); i++)
                    sub->addChild(createCheckMenuItem(
                        FIXTURES[i].name, "", [=]() { return m->fixtureWanted.load() == i; },
                        [=]() { m->fixtureWanted = i; }));
            }));
        if (fx >= 0)
            menu->addChild(createMenuLabel(
                string::f("%u passes matched, %u did not", m->passed.load(), m->failed.load())));
    }
};

Model* modelRhythm = createModel<Rhythm, RhythmWidget>("Rhythm");
