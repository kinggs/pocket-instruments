// P2 from C++: the static library through pi_engine.h, the way the Rack plugin will link it.
// Every fixture on both clock sources at three sample rates and three block sizes.
// fixtures/README.md says how a harness runs one; the Rust tests and trace.test.mjs do the
// same and write the same report.
//
//   harness <fixtures dir> [report file]        exits 0 only if every trace matched
//   harness --weave <views file> <report file>  pi_weave for each view (ENGINE.md §16)
//   harness --render <scenario.json> <prefix>   P7: writes <prefix>-<source>-<rate>.f32, the mix,
//                                               and <...>-16ch.f32 / -17ch.f32 for its "layouts";
//                                               "delay": 1 lends effect 4 a line (ABI 12)
//   harness --beat <cases file> <report file>   the beat reader and writer (docs/BEAT.md) on the
//                                               static library, each case the Rust tests wrote
//
// Since issue 140 it links the beat file's static library too (beat/include/pi_beat.h): a
// fixture with a "beat" starts from its file, read by pib_read.
//
// SPDX-License-Identifier: MIT
#include "fixture.hpp"
#include "pi_beat.h"

#include <algorithm>
#include <cstring>
#include <iterator>
#include <filesystem>

// ---- the engine, in memory this program owns ----

static std::string hex(const std::vector<uint8_t>& bytes) {
    std::string out;
    for (uint8_t x : bytes) {
        char two[3];
        std::snprintf(two, sizeof two, "%02x", x);
        out += two;
    }
    return out;
}

static std::vector<uint8_t> unhex(const std::string& h) {
    if (h.size() % 2) die("odd hex");
    std::vector<uint8_t> out(h.size() / 2);
    for (size_t i = 0; i < out.size(); i++)
        out[i] = uint8_t(std::stoul(h.substr(2 * i, 2), nullptr, 16));
    return out;
}

static std::vector<uint8_t> read_file(const std::string& path) {
    std::ifstream f(path, std::ios::binary);
    if (!f) die("cannot read " + path);
    return std::vector<uint8_t>((std::istreambuf_iterator<char>(f)),
                                std::istreambuf_iterator<char>());
}

struct Host {
    std::vector<uint64_t> mem;
    pi_engine* e;
    Host(uint32_t rate, uint32_t seed) : mem((pi_size() + 7) / 8) {
        e = pi_init(mem.data(), uint32_t(mem.size() * 8), rate, seed);
        if (!e) die("pi_init refused good memory");
    }
};

using Timed = std::pair<uint64_t, pi_cmd>;
// A view to read: the frame its block ends on, and the text expected there (format 2).
using View = std::pair<uint64_t, std::string>;

// What to send and when, and the frame the run ends before.
static uint64_t schedule(const Json& fx, uint32_t rate, uint32_t source, bool from_snapshot,
                         std::vector<Timed>& cmds, std::vector<View>* views = nullptr) {
    uint64_t mbpm = fx.n("mbpm"), steps = fx.n("steps");
    auto F = [&](uint64_t n) { return (n * rate * 15000 + mbpm - 1) / mbpm; };
    uint64_t anchor = 0, anchor_step = 0;
    std::vector<uint64_t> step_frames;
    if (!from_snapshot) cmds.push_back({0, cmd(PI_CMD_TEMPO, 0, 0, uint32_t(mbpm))});
    cmds.push_back({0, cmd(PI_CMD_SOURCE, 0, 0, source)});
    for (uint64_t m = 0; m < steps; m++) {
        uint64_t at = anchor + F(m - anchor_step);
        step_frames.push_back(at);
        for (const Json& c : fx.at("commands").arr) {
            if (c.n("at") != m) continue;
            const std::string& name = c.at("cmd").str;
            if (is_key(name) || is_call(name)) continue;
            if (from_snapshot && m == 0 && is_edit(name)) continue;  // the snapshot carries these
            cmds.push_back({at, to_cmd(c)});
            if (name == "reset") {
                anchor = at;
                anchor_step = m;
            }
        }
        if (source == PI_SOURCE_EDGES) cmds.push_back({at, cmd(PI_CMD_CLOCK)});
        // Keys and sliders: one frame on, so the step's tick 0 is behind them on both sources.
        // Format 11's saves and loads there too, before them.
        for (const Json& c : fx.at("commands").arr)
            if (c.n("at") == m && is_call(c.at("cmd").str)) cmds.push_back({at + 1, to_cmd(c)});
        for (const Json& c : fx.at("commands").arr)
            if (c.n("at") == m && is_key(c.at("cmd").str)) cmds.push_back({at + 1, to_cmd(c)});
    }
    uint64_t end = anchor + F(steps - anchor_step);
    // A view is read where its run step ends: on the frame the next one falls on. Written
    // for the table run; the edges run differs in that one flag.
    if (views && fx.find("views"))
        for (const Json& v : fx.at("views").arr) {
            uint64_t at = v.n("at");
            if (at >= steps) die("a view past the end of the run");
            std::string text = v.at("view").str;
            size_t flag = text.find(" edges=0 ");
            if (source == PI_SOURCE_EDGES && flag != std::string::npos) text[flag + 7] = '1';
            views->push_back({at + 1 < steps ? step_frames[at + 1] : end, text});
        }
    return end;
}

// Runs to `end` in blocks of `block`, ending a block wherever a view is to be read. Returns
// the trace; with `views`, each one read is appended to `seen` as a line, and `ok` is cleared
// if any is not the text expected.
static std::string run(Host& h, const std::vector<Timed>& cmds, uint64_t end, uint32_t block,
                       std::vector<float>* audio = nullptr,
                       const std::vector<View>* views = nullptr, std::string* seen = nullptr,
                       bool* ok = nullptr, uint32_t channels = PI_AUDIO_MIX, uint64_t format = 2) {
    if (audio) audio->assign(end * channels, 0.f);
    // §19: a loop layout is read as well as written, so every frame's channels are given
    // something first. Any numbers do, so long as the .wasm harness gives the same: sixteenths
    // of sixteenths, exact in a float, from the frame and the channel (trace.test.mjs has it too).
    if (audio && channels >= PI_AUDIO_LOOP)
        for (uint64_t f = 0; f < end; f++)
            for (uint32_t c = 0; c < channels; c++)
                (*audio)[f * channels + c] = float((f * 31 + c * 17) % 256) / 256.f - 0.25f;
    std::string out;
    std::vector<pi_cmd> these;
    pi_event ev[256];
    size_t next = 0, view = 0;
    std::vector<uint8_t> saved;  // format 11: what the last save gave
    for (uint64_t start = 0; start < end;) {
        for (;
             next < cmds.size() && cmds[next].first == start && cmds[next].second.type >= CALL_SAVE;
             next++) {
            if (cmds[next].second.type == CALL_SAVE) {
                saved.resize(PI_SNAPSHOT_SIZE);
                saved.resize(pi_save(h.e, saved.data(), uint32_t(saved.size())));
            } else if (pi_load(h.e, saved.data(), uint32_t(saved.size())) != PI_OK)
                die("pi_load refused what the fixture saved");
        }
        uint64_t stop = views && view < views->size() ? (*views)[view].first : end;
        uint32_t n = uint32_t(std::min<uint64_t>(block, stop - start));
        these.clear();
        for (; next < cmds.size() && cmds[next].first < start + n; next++) {
            pi_cmd c = cmds[next].second;
            if (c.type >= CALL_SAVE) {  // the block ends where a save or a load is
                n = uint32_t(cmds[next].first - start);
                if (n == 0) die("a save or a load after a command of its own frame");
                break;
            }
            c.frame = uint32_t(cmds[next].first - start);
            these.push_back(c);
        }
        uint32_t got = pi_process(h.e, n, these.data(), uint32_t(these.size()), ev, 256,
                                  audio ? audio->data() + start * channels : nullptr,
                                  audio ? channels : PI_AUDIO_NONE);
        for (uint32_t i = 0; i < got; i++) {
            char line[64];
            if (ev[i].type == PI_EV_STEP)
                std::snprintf(line, sizeof line, "%u step %u\n", ev[i].tick, ev[i].step);
            else if (ev[i].type == PI_EV_TRIG)
                std::snprintf(line, sizeof line, "%u trig %u %u\n", ev[i].tick, ev[i].track,
                              ev[i].step);
            else
                die("unknown event type");
            out += line;
        }
        start += n;
        while (views && view < views->size() && (*views)[view].first == start) {
            uint8_t b[PI_VIEW_SIZE];
            if (pi_view(h.e, b, sizeof b) != PI_VIEW_SIZE) die("pi_view");
            std::string got = view_text(b, format);
            if (got != (*views)[view].second) *ok = false;
            *seen += got + "\n";
            view++;
        }
    }
    if (views && view != views->size()) die("a view was never read");
    if (pi_dropped(h.e) != 0) die("events were dropped");
    return out;
}

// D50: the starter pack as the engine reads it, in track order (samples/tracks.txt), from
// beside the harness folder the scenario is in. Little-endian on disk; every target is too.
static std::vector<std::vector<int16_t>> starter_pack(const std::string& scenario) {
    std::filesystem::path dir = std::filesystem::path(scenario).parent_path() / ".." / "samples";
    std::ifstream list(dir / "tracks.txt");
    std::vector<std::vector<int16_t>> pack;
    for (std::string name; std::getline(list, name);) {
        std::ifstream f(dir / "raw" / (name + ".s16"), std::ios::binary);
        std::vector<char> bytes((std::istreambuf_iterator<char>(f)),
                                std::istreambuf_iterator<char>());
        if (bytes.empty() || bytes.size() % 2) die("cannot read the sample " + name);
        pack.emplace_back(bytes.size() / 2);
        std::memcpy(pack.back().data(), bytes.data(), bytes.size());
    }
    if (pack.size() != PI_TRACKS) die("samples/tracks.txt does not name sixteen samples");
    return pack;
}

// P7: the scenario on both clock sources at three rates, as raw little-endian floats: the mix,
// and each other layout its "layouts" names (§15), with the channel count in the file's name.
// trace.test.mjs writes the same from the .wasm and compare.mjs holds the two to the bar.
static int render(const std::string& scenario, const std::string& prefix) {
    Json fx = read_fixture(scenario);
    std::vector<std::vector<int16_t>> pack;
    if (fx.n_or("samples", 0)) pack = starter_pack(scenario);
    std::vector<uint32_t> layouts{PI_AUDIO_MIX};
    if (fx.find("layouts")) {
        layouts.clear();
        for (const Json& l : fx.at("layouts").arr) layouts.push_back(uint32_t(l.num));
    }
    for (uint32_t c : layouts)
        if (c != PI_AUDIO_MIX && c != PI_AUDIO_TRACKS && c != PI_AUDIO_BOTH)
            die("a layout this core does not have");
    // "loops": the loop layouts (§19), each rendered with its inputs given (run() says how).
    if (fx.find("loops"))
        for (const Json& l : fx.at("loops").arr) {
            if (uint32_t(l.num) != PI_AUDIO_LOOP && uint32_t(l.num) != PI_AUDIO_LOOP_SLIDERS)
                die("a loop layout this core does not have");
            layouts.push_back(uint32_t(l.num));
        }
    if (std::find(layouts.begin(), layouts.end(), PI_AUDIO_MIX) == layouts.end())
        die("every render has the mix");
    const std::pair<const char*, uint32_t> sources[] = {{"table", PI_SOURCE_TABLE},
                                                        {"edges", PI_SOURCE_EDGES}};
    for (auto& [source_name, source] : sources)
        for (uint32_t rate : {44100u, 48000u, 96000u}) {
            std::vector<Timed> cmds;
            uint64_t end = schedule(fx, rate, source, false, cmds);
            std::vector<float> by[PI_AUDIO_LOOP_SLIDERS + 1];
            for (uint32_t channels : layouts) {
                Host h(rate, uint32_t(fx.n("seed")));
                for (uint32_t t = 0; t < pack.size(); t++)
                    if (pi_set_sample(h.e, t, pack[t].data(), uint32_t(pack[t].size())) != 1)
                        die("pi_set_sample refused a sample");
                // "delay": 1 lends effect 4 its line (ABI 12, §18), pi_delay_frames(rate) floats.
                std::vector<float> line(fx.n_or("delay", 0) ? pi_delay_frames(rate) : 0);
                if (!line.empty() && pi_set_delay(h.e, line.data(), uint32_t(line.size())) != 1)
                    die("pi_set_delay refused a line");
                std::vector<float>& audio = by[channels];
                run(h, cmds, end, 128, &audio, nullptr, nullptr, nullptr, channels);
                std::string suffix =
                    channels == PI_AUDIO_MIX ? "" : "-" + std::to_string(channels) + "ch";
                std::ofstream out(
                    prefix + "-" + source_name + "-" + std::to_string(rate) + suffix + ".f32",
                    std::ios::binary);
                out.write(reinterpret_cast<const char*>(audio.data()),
                          std::streamsize(audio.size() * sizeof(float)));
                if (!out) die("cannot write the render");
            }
            // §15: the seventeen channels are the sixteen, then the mix, bit for bit.
            if (!by[PI_AUDIO_BOTH].empty()) {
                if (by[PI_AUDIO_TRACKS].empty()) die("layout 17 is held to layout 16: render both");
                const std::vector<float>&b = by[PI_AUDIO_BOTH], &t = by[PI_AUDIO_TRACKS],
                      &m = by[PI_AUDIO_MIX];
                for (uint64_t f = 0; f < end; f++) {
                    if (std::memcmp(&b[f * 17], &t[f * 16], 16 * sizeof(float)) != 0)
                        die("layout 17's tracks are not layout 16's");
                    if (std::memcmp(&b[f * 17 + 16], &m[f], sizeof(float)) != 0)
                        die("layout 17's mix is not layout 1's");
                }
            }
        }
    return 0;
}

// ---- the beat file (docs/BEAT.md): the same cases and the same report as the Rust tests ----

// FNV-1a, 32 bits, as core/src/tests/beat.rs hashes a case's bytes for the report.
static uint32_t fnv(const std::vector<uint8_t>& b) {
    uint32_t h = 0x811C9DC5u;
    for (uint8_t x : b) h = (h ^ x) * 0x01000193u;
    return h;
}

// pib_read: the snapshot, or the code and the message.
static int32_t beat_read(const std::vector<uint8_t>& text, std::vector<uint8_t>& snap,
                         uint32_t& own, std::string& msg) {
    snap.assign(PIB_SNAPSHOT_MAX, 0);
    uint8_t m[PIB_MSG_MAX];
    own = 0;
    int32_t n = pib_read(text.data(), uint32_t(text.size()), snap.data(), uint32_t(snap.size()),
                         &own, m, sizeof m);
    if (n < 0) {
        msg = reinterpret_cast<const char*>(m);
        snap.clear();
    } else
        snap.resize(size_t(n));
    return n;
}

static std::vector<uint8_t> beat_write(const std::vector<uint8_t>& snap, uint32_t own) {
    std::vector<uint8_t> text(PIB_TEXT_MAX);
    int32_t n =
        pib_write(snap.data(), uint32_t(snap.size()), own, text.data(), uint32_t(text.size()));
    if (n < 0) die("pib_write refused a snapshot: " + std::to_string(n));
    text.resize(size_t(n));
    return text;
}

// The core as referee: the bytes load, and pi_save gives them back.
static void core_saves_the_same(const std::vector<uint8_t>& bytes, const std::string& label) {
    Host h(48000, 99);
    if (pi_load(h.e, bytes.data(), uint32_t(bytes.size())) != PI_OK)
        die(label + ": pi_load refused what pib_read gave");
    std::vector<uint8_t> again(PI_SNAPSHOT_SIZE);
    again.resize(pi_save(h.e, again.data(), uint32_t(again.size())));
    if (again != bytes) die(label + ": pi_save gives other bytes");
}

static int beat(const char* cases, const char* out) {
    std::ifstream in(cases);
    if (!in) die("cannot read the beat cases");
    std::string line, report;
    int snaps = 0, texts = 0;
    while (std::getline(in, line)) {
        if (line.empty() || line[0] == '#') continue;
        size_t a = line.find(' '), b = line.find(' ', a + 1);
        if (a == std::string::npos || b == std::string::npos)
            die("a beat case is not a kind, a label and bytes");
        std::string kind = line.substr(0, a), label = line.substr(a + 1, b - a - 1);
        std::vector<uint8_t> bytes = unhex(line.substr(b + 1));
        char tail[160];
        if (kind == "snap") {
            std::vector<uint8_t> text = beat_write(bytes, 0x0101), back;
            uint32_t own;
            std::string msg;
            if (beat_read(text, back, own, msg) < 0) die(label + ": its own text refused: " + msg);
            if (back != bytes) die(label + ": text and back, other bytes");
            if (beat_write(back, own) != text) die(label + ": other text again");
            core_saves_the_same(back, label);
            std::snprintf(tail, sizeof tail, " snap %zu text %zu %08x back %zu %08x own %u\n",
                          bytes.size(), text.size(), fnv(text), back.size(), fnv(back), own);
            report += label + tail;
            snaps++;
        } else if (kind == "text") {
            std::vector<uint8_t> snap;
            uint32_t own;
            std::string msg;
            int32_t n = beat_read(bytes, snap, own, msg);
            if (n < 0)
                report += label + " refused " + std::to_string(n) + " " + msg + "\n";
            else {
                core_saves_the_same(snap, label);
                std::vector<uint8_t> text = beat_write(snap, own);
                std::snprintf(tail, sizeof tail, " read %zu %08x own %u text %zu %08x\n",
                              snap.size(), fnv(snap), own, text.size(), fnv(text));
                report += label + tail;
            }
            texts++;
        } else
            die("a beat case of an unknown kind: " + kind);
    }
    if (snaps < 50 || texts < 100) die("expected the beat cases");
    std::ofstream(out, std::ios::binary) << report;
    std::printf(
        "harness --beat: %d snapshots and %d texts through libpi_beat.a, the core the referee\n",
        snaps, texts);
    return 0;
}

// §16 (ABI 18; D167): the weave for each view of fixtures/weave-views.txt, as text: a line
// `# <name> <flags> glide=<hex>`, the sixteen rows and the leaving column, two hex digits a
// cell. The Rust tests and the Node harness write the same file, and the Makefile compares
// the three.
static int weave(const char* views, const char* out) {
    std::ifstream in(views);
    if (!in) die("cannot read the views");
    std::string line, report;
    int n = 0;
    while (std::getline(in, line)) {
        if (line.empty() || line[0] == '#') continue;
        size_t a = line.find(' '), b = line.find(' ', a + 1);
        // A view is the whole of ABI 18's (PI_VIEW_SIZE, section 16).
        size_t len =
            a == std::string::npos || b == std::string::npos ? 0 : (line.size() - b - 1) / 2;
        if (len != PI_VIEW_SIZE || line.size() - b - 1 != 2 * len)
            die("a line of the views is not a name, flags and 360 bytes");
        std::string name = line.substr(0, a), flags = line.substr(a + 1, b - a - 1);
        uint8_t view[PI_VIEW_SIZE], cells[PI_WEAVE_CELLS_GLIDE];
        for (unsigned i = 0; i < len; i++)
            view[i] = uint8_t(std::stoul(line.substr(b + 1 + 2 * i, 2), nullptr, 16));
        uint32_t f = uint32_t(std::stoul(flags));
        if (pi_weave(view, uint32_t(len), f, cells, sizeof cells) != PI_WEAVE_CELLS_GLIDE)
            die("pi_weave refused a view");
        char head[32];
        std::snprintf(head, sizeof head, " glide=%x\n", pi_weave_glide(view, uint32_t(len), f));
        report += "# " + name + " " + flags + head;
        auto hex = [&](unsigned from, unsigned n) {
            for (unsigned i = from; i < from + n; i++) {
                report += "0123456789abcdef"[cells[i] >> 4];
                report += "0123456789abcdef"[cells[i] & 15];
            }
            report += "\n";
        };
        for (unsigned y = 0; y < PI_WEAVE_H; y++) hex(y * PI_WEAVE_W, PI_WEAVE_W);
        hex(PI_WEAVE_CELLS, PI_WEAVE_H);
        n++;
    }
    if (n < 40) die("expected the set of views");
    std::ofstream(out, std::ios::binary) << report;
    return 0;
}

int main(int argc, char** argv) {
    if (argc < 2) die("usage: harness <fixtures dir> [report file]");
    if (pi_abi_version() != PI_ABI_VERSION) die("the library's ABI is not the header's");
    if (std::string(argv[1]) == "--weave")
        return argc == 4 ? weave(argv[2], argv[3])
                         : (die("usage: harness --weave <views file> <report file>"), 1);
    if (std::string(argv[1]) == "--render")
        return argc == 4 ? render(argv[2], argv[3])
                         : (die("usage: harness --render <scenario.json> <prefix>"), 1);
    if (std::string(argv[1]) == "--beat")
        return argc == 4 ? beat(argv[2], argv[3])
                         : (die("usage: harness --beat <cases file> <report file>"), 1);

    std::vector<std::filesystem::path> files;
    for (auto& entry : std::filesystem::directory_iterator(argv[1]))
        if (entry.path().extension() == ".json") files.push_back(entry.path());
    std::sort(files.begin(), files.end());
    if (files.size() < 9) die("expected the nine fixtures");

    const uint32_t rates[] = {44100, 48000, 96000}, blocks[] = {1, 128, 512};
    const std::pair<const char*, uint32_t> sources[] = {{"table", PI_SOURCE_TABLE},
                                                        {"edges", PI_SOURCE_EDGES}};
    std::string report;
    int runs = 0, failed = 0, beats = 0;

    for (auto& path : files) {
        Json fx = read_fixture(path.string());
        std::string name = path.stem().string();
        uint32_t seed = uint32_t(fx.n("seed"));
        uint64_t format =
            fx.n("format");  // format 3's views carry section 17's fields, 4's section 20's too
        std::string want;
        for (const Json& l : fx.at("expect").arr) want += l.str + "\n";

        // The report holds each run's trace, then its views.
        auto check = [&](const std::string& label, const std::string& got, const std::string& seen,
                         bool views_ok) {
            runs++;
            if (got != want || !views_ok) {
                failed++;
                std::fprintf(stderr, "MISMATCH %s%s\n", label.c_str(), views_ok ? "" : " (a view)");
            }
            report += "# " + label + "\n" + got + seen;
        };

        // A fixture with a beat file (fixtures/README.md, format 5): read by pib_read and loaded
        // before frame 0; no tempo or step-0 edits of the harness's and no run from a snapshot,
        // since the beat is one. Its bytes go in the report once.
        if (fx.find("beat")) {
            std::vector<uint8_t> snap;
            uint32_t own;
            std::string msg;
            std::string file = (path.parent_path() / fx.at("beat").str).string();
            if (beat_read(read_file(file), snap, own, msg) < 0) die(file + ": " + msg);
            report += "# " + name + " beat " + hex(snap) + "\n";
            for (auto& [source_name, source] : sources)
                for (uint32_t rate : rates)
                    for (uint32_t block : blocks) {
                        std::vector<Timed> cmds;
                        std::vector<View> views;
                        uint64_t end = schedule(fx, rate, source, true, cmds, &views);
                        Host h(rate, seed + 12345);
                        if (pi_load(h.e, snap.data(), uint32_t(snap.size())) != PI_OK)
                            die(name + ": pi_load refused its beat");
                        std::string seen;
                        bool ok = true;
                        std::string got = run(h, cmds, end, block, nullptr, &views, &seen, &ok,
                                              PI_AUDIO_MIX, format);
                        check(name + " " + source_name + " " + std::to_string(rate) + " " +
                                  std::to_string(block),
                              got, seen, ok);
                    }
            beats++;
            continue;
        }

        for (auto& [source_name, source] : sources) {
            for (uint32_t rate : rates) {
                std::string where = name + " " + source_name + " " + std::to_string(rate);
                for (uint32_t block : blocks) {
                    std::vector<Timed> cmds;
                    std::vector<View> views;
                    uint64_t end = schedule(fx, rate, source, false, cmds, &views);
                    Host h(rate, seed);
                    std::string seen;
                    bool ok = true;
                    std::string got =
                        run(h, cmds, end, block, nullptr, &views, &seen, &ok, PI_AUDIO_MIX, format);
                    check(where + " " + std::to_string(block), got, seen, ok);
                }

                // Save, load into a fresh engine with another seed, same trace. Since ABI 16
                // (section 21) a snapshot is as long as pi_save says: version 5, 276 bytes and
                // 1 364 a pattern written.
                std::vector<uint8_t> snap(PI_SNAPSHOT_SIZE);
                {
                    Host a(rate, seed);
                    std::vector<Timed> edits{{0, cmd(PI_CMD_TEMPO, 0, 0, uint32_t(fx.n("mbpm")))}};
                    for (const Json& c : fx.at("commands").arr)
                        if (c.n("at") == 0 && is_edit(c.at("cmd").str))
                            edits.push_back({0, to_cmd(c)});
                    run(a, edits, 1, 1);
                    uint32_t n = pi_save(a.e, snap.data(), uint32_t(snap.size()));
                    if (n < PI_SNAPSHOT_SIZE_MIN ||
                        (n - PI_SNAPSHOT_SIZE_MIN) % PI_SNAPSHOT_PATTERN)
                        die("pi_save");
                    snap.resize(n);
                }
                Host b(rate, seed + 12345);
                if (pi_load(b.e, snap.data(), uint32_t(snap.size())) != PI_OK)
                    die("pi_load refused a good snapshot");
                std::vector<Timed> cmds;
                std::vector<View> views;
                uint64_t end = schedule(fx, rate, source, true, cmds, &views);
                std::string seen;
                bool ok = true;
                std::string got =
                    run(b, cmds, end, 128, nullptr, &views, &seen, &ok, PI_AUDIO_MIX, format);
                check(where + " snapshot " + hex(snap), got, seen, ok);
                // One flipped bit is refused.
                std::vector<uint8_t> bad = snap;
                bad[40] ^= 1;
                if (pi_load(b.e, bad.data(), uint32_t(bad.size())) != PI_ERR_CRC)
                    die("pi_load took a corrupted snapshot");
                // Not below for a fixture in which a step that keeps nothing follows its sound's
                // slider (bare_steps; fixtures/README.md, D194): kept, it would not.
                if (fx.n_or("bare_steps", 0) == 1) continue;

                // Section 20 (Session 21): and from the snapshot a beat entered by keys saves,
                // every step that is on keeping its sound's own A and B (tests/fixtures.rs).
                // Since ABI 16 written into version 5's bytes, in each pattern written, as a
                // KEEP there would write them; then loaded and saved again: the core's bytes.
                std::vector<uint8_t> kept = snap;
                {
                    auto u16 = [&](size_t i) { return unsigned(kept[i] | kept[i + 1] << 8); };
                    unsigned written = u16(92), n = 0;
                    for (unsigned p = 0; p < PI_PATTERNS; p++) n += written >> p & 1;
                    for (size_t at = PI_SNAPSHOT_SIZE_MIN - 4; n > 0;
                         n--, at += PI_SNAPSHOT_PATTERN)
                        for (unsigned t = 0; t < PI_TRACKS; t++) {
                            unsigned on = u16(at + 2 * t), has = u16(at + 304 + 2 * t);
                            for (unsigned st = 0; st < PI_STEPS; st++)
                                if ((on >> st & 1) && !(has >> st & 1))
                                    std::memcpy(&kept[at + 336 + 4 * (16 * t + st)],
                                                &kept[24 + 4 * t], 4);
                            kept[at + 304 + 2 * t] = uint8_t(on | has);
                            kept[at + 305 + 2 * t] = uint8_t((on | has) >> 8);
                        }
                    // The CRC again, bit by bit (the zip one: ENGINE.md section 8).
                    uint32_t crc = 0xFFFFFFFFu;
                    for (size_t i = 0; i + 4 < kept.size(); i++) {
                        crc ^= kept[i];
                        for (int k = 0; k < 8; k++)
                            crc = crc >> 1 ^ (0xEDB88320u & (0u - (crc & 1)));
                    }
                    crc = ~crc;
                    for (int k = 0; k < 4; k++) kept[kept.size() - 4 + k] = uint8_t(crc >> (8 * k));
                    Host a(rate, seed);
                    if (pi_load(a.e, kept.data(), uint32_t(kept.size())) != PI_OK)
                        die("pi_load refused a kept snapshot");
                    std::vector<uint8_t> again(PI_SNAPSHOT_SIZE);
                    again.resize(pi_save(a.e, again.data(), uint32_t(again.size())));
                    if (again != kept)
                        die("the core saves other bytes than the kept snapshot it loaded");
                }
                Host c(rate, seed + 12345);
                if (pi_load(c.e, kept.data(), uint32_t(kept.size())) != PI_OK)
                    die("pi_load refused a kept snapshot");
                seen.clear();
                ok = true;
                got = run(c, cmds, end, 128, nullptr, &views, &seen, &ok, PI_AUDIO_MIX, format);
                check(where + " kept snapshot " + hex(kept), got, seen, ok);
            }
        }
    }

    if (argc > 2) std::ofstream(argv[2], std::ios::binary) << report;
    std::printf("harness: %d runs, %d failed\n", runs, failed);
    // Less each-sound-its-own-sliders' kept snapshot (bare_steps).
    return failed == 0 &&
                   runs + 2 * 3 == (int(files.size()) - beats) * 2 * 3 * 5 + beats * 2 * 3 * 3
               ? 0
               : 1;
}
