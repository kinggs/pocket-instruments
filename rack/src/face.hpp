// The look the modules share (design/DESIGN.md, "The palette"): the colours, a filled rectangle, a band
// and the typeface. Drawing thread only.
// SPDX-License-Identifier: MIT
#pragma once

#include <rack.hpp>

extern rack::Plugin* pluginInstance;

namespace face {
using namespace rack;

const NVGcolor GROUND = nvgRGB(0x14, 0x13, 0x1F), TILE = nvgRGB(0x2B, 0x29, 0x42),
               DISPLAY = nvgRGB(0x0B, 0x0A, 0x12), TABLE = nvgRGB(0x07, 0x06, 0x0C),
               ECRU = nvgRGB(0xF2, 0xE8, 0xD0), WHITE = nvgRGB(0xFF, 0xFF, 0xFF),
               OCHRE = nvgRGB(0xF0, 0xB4, 0x29), MADDER = nvgRGB(0xF0, 0x65, 0x4A),
               SKY = nvgRGB(0x8F, 0xAA, 0xF7), LILAC = nvgRGB(0xC9, 0xC2, 0xDD),
               THREAD = nvgRGB(0x6E, 0x6A, 0x92),
               EMPTY = nvgRGB(0x3B, 0x38, 0x58),  // an empty pattern on the chain line (D222)
    FERN = nvgRGB(0x6F, 0xD6, 0xA0);              // the effects (D112 item 3; a proposed value)

inline void fillRect(NVGcontext* vg, float x, float y, float w, float h, NVGcolor c) {
    nvgBeginPath(vg);
    nvgRect(vg, x, y, w, h);
    nvgFillColor(vg, c);
    nvgFill(vg);
}
// A band of width t inside the rectangle (the frame, the rim).
inline void band(NVGcontext* vg, float x, float y, float w, float h, float t, NVGcolor c) {
    nvgBeginPath(vg);
    nvgRect(vg, x, y, w, h);
    nvgPathWinding(vg, NVG_SOLID);
    nvgRect(vg, x + t, y + t, w - 2 * t, h - 2 * t);
    nvgPathWinding(vg, NVG_HOLE);
    nvgFillColor(vg, c);
    nvgFill(vg);
}
inline std::shared_ptr<window::Font> font() {
    return APP->window->loadFont(
        asset::plugin(pluginInstance, "res/fonts/JetBrainsMono-ExtraBold.ttf"));
}
inline bool text(NVGcontext* vg, float x, float y, float sizeMm, NVGcolor c, int align,
                 const char* s) {
    std::shared_ptr<window::Font> f = font();
    if (!f || f->handle < 0) return false;
    nvgFontFaceId(vg, f->handle);
    nvgFontSize(vg, mm2px(sizeMm));
    nvgFillColor(vg, c);
    nvgTextAlign(vg, align);
    nvgText(vg, x, y, s, nullptr);
    return true;
}

// design/DESIGN.md, "Socket": an ecru ring round a dark hole for an input, a dark ring round a
// pale hole for an output.
template <bool OUT>
struct RhythmPort : app::PortWidget {
    RhythmPort() { box.size = mm2px(Vec(8.f, 8.f)); }
    void draw(const DrawArgs& args) override {
        NVGcontext* vg = args.vg;
        Vec c = box.size.div(2);
        nvgBeginPath(vg);
        nvgCircle(vg, c.x, c.y, mm2px(4.f));
        nvgFillColor(vg, OUT ? GROUND : ECRU);
        nvgFill(vg);
        nvgBeginPath(vg);
        nvgCircle(vg, c.x, c.y, mm2px(1.75f));
        nvgFillColor(vg, OUT ? ECRU : TABLE);
        nvgFill(vg);
        PortWidget::draw(args);
    }
};

}  // namespace face
