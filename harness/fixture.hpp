// What both C++ harnesses share: just enough JSON for the fixture formats, a fixture's
// commands as pi_cmd records, and a view block as text (formats 2 to 5). harness.cpp runs the fixtures (P2); race.cpp is P6.
//
// SPDX-License-Identifier: MIT
#pragma once
#include "pi_engine.h"

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <sstream>
#include <string>
#include <utility>
#include <vector>

static_assert(sizeof(pi_cmd) == 12, "pi_cmd is 12 bytes");
static_assert(sizeof(pi_event) == 12, "pi_event is 12 bytes");

[[noreturn]] static void die(const std::string& why) {
    std::fprintf(stderr, "%s\n", why.c_str());
    std::exit(1);
}

// ---- just enough JSON for fixture format 1: objects, arrays, strings, whole numbers ----

struct Json {
    enum Kind { Num, Str, Arr, Obj } kind = Num;
    uint64_t num = 0;
    std::string str;
    std::vector<Json> arr;
    std::vector<std::pair<std::string, Json>> obj;

    const Json* find(const std::string& key) const {
        for (auto& f : obj)
            if (f.first == key) return &f.second;
        return nullptr;
    }
    const Json& at(const std::string& key) const {
        const Json* j = find(key);
        if (!j) die("missing field " + key);
        return *j;
    }
    uint64_t n(const std::string& key) const { return at(key).num; }
    uint64_t n_or(const std::string& key, uint64_t d) const {
        return find(key) ? find(key)->num : d;
    }
};

struct Parser {
    const std::string& s;
    size_t i = 0;
    void space() {
        while (i < s.size() && std::strchr(" \t\r\n", s[i])) i++;
    }
    char peek() {
        space();
        if (i >= s.size()) die("JSON ends early");
        return s[i];
    }
    void eat(char c) {
        if (peek() != c) die(std::string("JSON: expected ") + c);
        i++;
    }
    std::string string() {
        eat('"');
        std::string out;
        while (i < s.size() && s[i] != '"') {
            if (s[i] == '\\') {
                char e = s.at(++i);
                if (e == 'n')
                    out += '\n';
                else if (e == 't')
                    out += '\t';
                else if (e == '"' || e == '\\' || e == '/')
                    out += e;
                else
                    die("JSON: an escape that is not in format 1");
            } else
                out += s[i];
            i++;
        }
        i++;
        return out;
    }
    Json value() {
        Json j;
        char c = peek();
        if (c == '{') {
            j.kind = Json::Obj;
            eat('{');
            if (peek() != '}')
                for (;;) {
                    std::string k = string();
                    eat(':');
                    j.obj.emplace_back(k, value());
                    if (peek() != ',') break;
                    eat(',');
                }
            eat('}');
        } else if (c == '[') {
            j.kind = Json::Arr;
            eat('[');
            if (peek() != ']')
                for (;;) {
                    j.arr.push_back(value());
                    if (peek() != ',') break;
                    eat(',');
                }
            eat(']');
        } else if (c == '"') {
            j.kind = Json::Str;
            j.str = string();
        } else if (c >= '0' && c <= '9') {
            while (i < s.size() && s[i] >= '0' && s[i] <= '9')
                j.num = j.num * 10 + uint64_t(s[i++] - '0');
        } else
            die("JSON: unexpected character");
        return j;
    }
};

static pi_cmd cmd(uint8_t type, uint8_t a = 0, uint8_t b = 0, uint32_t value = 0) {
    return pi_cmd{0, type, a, b, 0, value};
}

// Format 2: what a finger did. These land a frame after their step's boundary.
[[maybe_unused]] static bool is_key(const std::string& name) {
    return name == "key_down" || name == "key_up" || name == "param" || name == "param_end" ||
           name == "cell" || name == "loop" || name == "remove" || name == "copy_from";
}

// Format 11 (section 20, D231): not records but calls between blocks, pi_save and pi_load of what
// it gave. These two types are the harness's own marks in a schedule; no engine is sent one.
enum : uint8_t { CALL_SAVE = 254, CALL_LOAD = 255 };
[[maybe_unused]] static bool is_call(const std::string& name) {
    return name == "save" || name == "load";
}

static bool is_edit(const std::string& name) {
    return name == "step" || name == "prob" || name == "swing" || name == "length" ||
           name == "fx" || name == "fxsound" || name == "keep" || name == "pattern" ||
           name == "chain" || name == "copy";  // the last three format 5's
}

static pi_cmd to_cmd(const Json& c) {
    const std::string& name = c.at("cmd").str;
    uint8_t track = uint8_t(c.n_or("track", 0)), step = uint8_t(c.n_or("step", 0));
    uint32_t value = uint32_t(c.n_or("value", 0));
    if (name == "play") return cmd(PI_CMD_PLAY, 0, 0, value);
    if (name == "reset") return cmd(PI_CMD_RESET);
    if (name == "step") return cmd(PI_CMD_STEP, track, step, value);
    if (name == "prob") return cmd(PI_CMD_PROB, track, step, value);
    if (name == "swing") return cmd(PI_CMD_SWING, 0, 0, value);
    if (name == "length") return cmd(PI_CMD_LENGTH, 0, 0, value);
    if (name == "fx") return cmd(PI_CMD_FX, step, 0, value);             // format 3
    if (name == "fxsound") return cmd(PI_CMD_FXSOUND, track, 0, value);  // format 3
    if (name == "keep")
        return cmd(PI_CMD_KEEP, track, step,
                   uint32_t(c.n("a")) << 16 | uint32_t(c.n("b")));   // format 4
    if (name == "pattern") return cmd(PI_CMD_PATTERN, 0, 0, value);  // format 5 (section 21)
    if (name == "chain") return cmd(PI_CMD_CHAIN, 0, 0, value);
    if (name == "copy") return cmd(PI_CMD_COPY, 0, 0, value);
    if (name == "key_down") return cmd(PI_CMD_KEY_DOWN, uint8_t(c.n("key")));
    if (name == "key_up") return cmd(PI_CMD_KEY_UP, uint8_t(c.n("key")));
    if (name == "param") return cmd(PI_CMD_PARAM, uint8_t(c.n("slider")), 0, value);
    if (name == "param_end")
        return cmd(PI_CMD_PARAM_END, uint8_t(c.n("slider")));  // format 8 (section 20, D193)
    if (name == "cell")                                        // format 9 (section 13, D198)
        return cmd(PI_CMD_CELL, track, step, uint32_t(c.n("pattern")));
    if (name == "loop")  // format 10's three (section 21, D214, D215)
        return cmd(PI_CMD_LOOP, uint8_t(c.n("first")), uint8_t(c.n("last")), value);
    if (name == "remove") return cmd(PI_CMD_REMOVE);
    if (name == "copy_from") return cmd(PI_CMD_COPY_FROM, uint8_t(c.n("from")), 0, value);
    if (name == "save") return cmd(CALL_SAVE);  // format 11
    if (name == "load") return cmd(CALL_LOAD);
    if (name == "sound")
        return cmd(PI_CMD_SOUND, track, uint8_t(c.n_or("param", 0)), value);        // P7 only
    if (name == "route") return cmd(PI_CMD_ROUTE, uint8_t(c.n("what")), 0, value);  // P7 only (§19)
    if (name == "voice") return cmd(PI_CMD_VOICE, track, 0, value);  // D50, render scenarios only
    die("unknown fixture command " + name);
}

static Json read_fixture(const std::string& path) {
    std::stringstream text;
    text << std::ifstream(path).rdbuf();
    std::string s = text.str();
    if (s.empty()) die("cannot read " + path);
    Parser p{s};
    Json fx = p.value();
    uint64_t format = fx.n("format");
    // Format 6 (ABI 17's colour) is retired with its fields since ABI 18 (section 16, D167).
    if (format < 1 || format > 11 || format == 6 || fx.n("ticks_per_step") != PI_TICKS_PER_STEP)
        die(path + ": not a format this harness runs");
    if (format == 1 && fx.find("views")) die(path + ": views are format 2's to 11's");
    // A fixture's "beat" (issue 140) is read by harness.cpp with the beat reader; race.cpp leaves
    // such a fixture out.
    if (fx.find("beat") && fx.at("beat").kind != Json::Str) die(path + ": beat names a file");
    return fx;
}

// ENGINE.md section 14's text line for a view block: what a format 2 fixture holds. For
// format 3, section 17's three fields on its end; for format 4, then section 20's two.
[[maybe_unused]] static std::string view_text(const uint8_t* b, uint64_t format = 2) {
    if (format == 8) format = 4;   // format 8 is one more command, not one more field
    if (format == 11) format = 4;  // format 11 is two calls more
    if (format == 9) format = 5;   // format 9 is two more commands, not one more field
    auto u16 = [&](unsigned i) { return unsigned(b[i] | b[i + 1] << 8); };
    auto u32 = [&](unsigned i) {
        return uint32_t(b[i]) | uint32_t(b[i + 1]) << 8 | uint32_t(b[i + 2]) << 16 |
               uint32_t(b[i + 3]) << 24;
    };
    unsigned flags = b[PI_VIEW_FLAGS];
    auto flag = [&](unsigned bit) { return flags & bit ? 1 : 0; };
    std::string step = flags & PI_VIEW_FLAG_STEP ? std::to_string(b[PI_VIEW_STEP]) : "-";
    char line[320];
    std::snprintf(
        line, sizeof line,
        "view play=%d write=%d edges=%d sounds=%d step=%s sel=%u vol=%u tempo=%u len=%u swing=%u "
        "held=%06x field=%04x stitch=%04x bar=%04x sampled=%04x a=%u b=%u fires=",
        flag(PI_VIEW_FLAG_PLAYING), flag(PI_VIEW_FLAG_WRITE), flag(PI_VIEW_FLAG_EDGES),
        flag(PI_VIEW_FLAG_SOUNDS), step.c_str(), unsigned(b[PI_VIEW_SEL]),
        unsigned(b[PI_VIEW_VOLUME]), u32(PI_VIEW_TEMPO), unsigned(b[PI_VIEW_LENGTH]),
        unsigned(b[PI_VIEW_SWING]), u32(PI_VIEW_HELD), u16(PI_VIEW_FIELD), u16(PI_VIEW_STITCH),
        u16(PI_VIEW_BAR), u16(PI_VIEW_SAMPLED), u16(PI_VIEW_A), u16(PI_VIEW_B));
    std::string out = line;
    for (unsigned t = 0; t < PI_TRACKS; t++)
        out += (t ? "," : "") + std::to_string(b[PI_VIEW_FIRES + t]);
    if (format >= 3) {
        char fx[64];
        std::snprintf(fx, sizeof fx, " fx=%u fxsteps=%04x fxsounds=%04x",
                      unsigned(b[PI_VIEW_HEARD]), u16(PI_VIEW_FX_STEPS), u16(PI_VIEW_FX_SOUNDS));
        out += fx;
    }
    if (format >= 4) {
        char keep[32];
        std::snprintf(keep, sizeof keep, " ea=%u eb=%u", u16(PI_VIEW_HIT_A), u16(PI_VIEW_HIT_B));
        out += keep;
    }
    if (format >= 5) {
        // Section 21: the patterns, the chain and the next chain a hex digit an entry.
        auto nibbles = [&](unsigned at, unsigned len) {
            std::string s;
            for (unsigned i = 0; i < len; i++)
                s += "0123456789abcdef"[b[at + i / 2] >> (4 * (i & 1)) & 15];
            return s;
        };
        std::string next = b[PI_VIEW_NEXT_LEN] ? nibbles(PI_VIEW_NEXT, b[PI_VIEW_NEXT_LEN]) : "-";
        char used[8];
        std::snprintf(used, sizeof used, "%04x", u16(PI_VIEW_USED));
        out += " pat=" + std::to_string(b[PI_VIEW_PATTERN]) +
               " pos=" + std::to_string(b[PI_VIEW_POS]) +
               " chain=" + nibbles(PI_VIEW_CHAIN, b[PI_VIEW_CHAIN_LEN]) + " next=" + next +
               " used=" + used;
    }
    if (format == 7) {
        // Section 16, ABI 18 (D167): the shed, and the cloth newest first, each entry
        // <fired>.<effect>.<density>; "-" before any step is woven.
        char shed[16];
        std::snprintf(shed, sizeof shed, " shed=%04x", u16(PI_VIEW_SHED));
        out += shed;
        out += " cloth=";
        uint32_t woven = uint32_t(b[PI_VIEW_WOVEN]) | uint32_t(b[PI_VIEW_WOVEN + 1]) << 8 |
                         uint32_t(b[PI_VIEW_WOVEN + 2]) << 16 |
                         uint32_t(b[PI_VIEW_WOVEN + 3]) << 24;
        uint32_t n = woven < PI_VIEW_CLOTH_STEPS ? woven : PI_VIEW_CLOTH_STEPS;
        if (n == 0) out += "-";
        for (uint32_t a = 0; a < n; a++) {
            unsigned at = PI_VIEW_CLOTH + PI_VIEW_CLOTH_ENTRY * a;
            char e[24];
            std::snprintf(e, sizeof e, "%s%04x.%u.%u", a ? "," : "", u16(at), unsigned(b[at + 2]),
                          unsigned(b[at + 3]));
            out += e;
        }
    }
    if (format == 10) {
        // Section 21, ABI 22 (D214): the loop playing and the loop asked for, each its first and
        // last place, a hex digit each, or "-"; then the place that plays next.
        auto range = [&](unsigned at) {
            const char* hex = "0123456789abcdef";
            unsigned first = b[at], len = b[at + 1];
            return len ? std::string{hex[first & 15], hex[(first + len - 1) & 15]}
                       : std::string("-");
        };
        out += " loop=" + range(PI_VIEW_LOOP) + " ask=" + range(PI_VIEW_ASK) + " then=";
        out += "0123456789abcdef"[b[PI_VIEW_THEN] & 15];
    }
    return out;
}
