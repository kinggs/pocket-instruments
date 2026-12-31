// The voice breakout (issue 13; D178, D229): one cable of sixteen channels on sixteen jacks, and REST, the
// same cable without the ones that are patched. 11 HP, no engine, no key and no light. It is not an
// expander: it takes any cable, Rhythm's SOUNDS OUT first of all, and works anywhere in the rack.
// breakout.hpp has the rules; rack/selftest.sh runs it between two Probes and in Rhythm's own loop.
// SPDX-License-Identifier: MIT
#include <rack.hpp>

#include "breakout.hpp"
#include "face.hpp"

using namespace rack;
using namespace face;
extern const char* const pi_build;

struct Breakout : Module {
    enum { POLY_INPUT, INPUTS_LEN };
    // Output n is port n - 1. Only ever appended to (docs/RACK-RULES.md).
    enum { REST_OUTPUT = pi::BREAKOUT_OUTS, OUTPUTS_LEN };

    Breakout() {
        config(0, INPUTS_LEN, OUTPUTS_LEN, 0);
        configInput(POLY_INPUT, "Polyphonic");
        for (int n = 0; n < pi::BREAKOUT_OUTS; n++) configOutput(n, string::f("Channel %d", n + 1));
        configOutput(REST_OUTPUT, "Rest")->description =
            "The whole cable, with the channels patched above silent";
        // Bypassed, the whole mix goes back, not silence.
        configBypass(POLY_INPUT, REST_OUTPUT);
    }

    void process(const ProcessArgs&) override {
        const float* in = inputs[POLY_INPUT].getVoltages();
        const int channels = inputs[POLY_INPUT].getChannels();
        uint32_t patched = 0;
        for (int n = 0; n < pi::BREAKOUT_OUTS; n++)
            if (outputs[n].isConnected()) {
                patched |= 1u << n;
                outputs[n].setVoltage(pi::breakoutOut(in, channels, n));
            }
        Output& rest = outputs[REST_OUTPUT];
        if (rest.isConnected())
            rest.setChannels(pi::breakoutRest(in, channels, patched, rest.getVoltages()));
    }
};

struct BreakoutWidget : ModuleWidget {
    BreakoutWidget(Breakout* module) {
        setModule(module);
        setPanel(createPanel(asset::plugin(pluginInstance, "res/panel-breakout.svg")));
        for (int i = 0; i < 4; i++)
            addChild(createWidget<ThemedScrew>(
                Vec(i & 1 ? box.size.x - 2 * RACK_GRID_WIDTH : RACK_GRID_WIDTH,
                    i & 2 ? RACK_GRID_HEIGHT - RACK_GRID_WIDTH : 0)));
        auto at = [](pi::BreakoutAt p) { return mm2px(Vec(p.x, p.y)); };
        for (int n = 0; n < pi::BREAKOUT_OUTS; n++)
            addOutput(createOutputCentered<RhythmPort<true>>(at(pi::breakoutSocket(n)), module, n));
        addInput(createInputCentered<RhythmPort<false>>(at(pi::BREAKOUT_IN), module,
                                                        Breakout::POLY_INPUT));
        addOutput(createOutputCentered<RhythmPort<true>>(at(pi::BREAKOUT_REST), module,
                                                         Breakout::REST_OUTPUT));
    }
    void appendContextMenu(Menu* menu) override {
        menu->addChild(new MenuSeparator);
        menu->addChild(createMenuLabel(string::f("Build %s", pi_build)));
    }
};

Model* modelBreakout = createModel<Breakout, BreakoutWidget>("Breakout");
