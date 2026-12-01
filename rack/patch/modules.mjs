// The modules the reference patch uses, as Rack saves them: each param's and port's name, and
// the value each param has once Rack has loaded a patch that does not name it (LOAD). Rack saves
// every param, so make-showcase.mjs writes every param, and a saved patch can be compared with it
// param for param (diff-showcase.mjs).
//
// From Rhythm.cpp's enums and Fundamental 2.6.4's src/*.cpp (tag v2.6.4); Core's Audio 2 (one
// LEVEL param, 1) only from Kenny's save, not from Rack's source ⚠. LOAD is configParam's default, except where a module's paramsFromJson sets a
// param to 1 before it reads the patch (Fundamental's Delay, VCF and ADSR: their CV attenuators,
// "didn't exist in version <2.0, so set to 1 in case they are not overwritten"). So a patch that
// leaves out ADSR's ATTACK CV opens with it at 100%, not at configParam's 0. Checked against the
// patch Kenny saved from Rack 2.6.6 on 2026-11-30: every param he did not touch has these values.
//
// SPDX-License-Identifier: MIT
const n = (k, name) => Array.from({ length: k }, (_, i) => `${name} ${i + 1}`);
const DELAY_TIME_DEFAULT = Math.log10(0.5 * 1000) / 4; // Delay.cpp: timeDefault, 0.5 s

export const MODULES = {
  Rhythm: {
    params: [
      ...n(16, "Key"),
      "SOUND",
      "PATTERN",
      "BPM",
      "FUNCTION",
      "FX",
      "PLAY",
      "WRITE",
      "SLIDER A",
      "SLIDER B",
    ],
    load: [...Array(23).fill(0), 32768, 32768],
    inputs: ["CLOCK", "RESET", "SOUNDS IN", "FX RETURN", "SLIDER A IN", "SLIDER B IN", "PLAY"],
    outputs: [
      "SOUNDS TRIG",
      "SOUNDS OUT",
      "AUDIO",
      "FX GATES",
      "FX SEND",
      "SLIDER A OUT",
      "SLIDER B OUT",
    ],
  },
  LFO: {
    params: ["OFFSET (unipolar)", "INVERT", "FREQ", "FM", "FM2 (removed)", "PW", "PWM"],
    load: [1, 0, 1, 0, 0, 0.5, 0],
    inputs: ["FM", "FM2 (removed)", "RESET", "PW", "CLOCK"],
    outputs: ["SIN", "TRI", "SAW", "SQR"],
  },
  Push: {
    params: ["PUSH", "HOLD"],
    load: [0, 0],
    inputs: ["HOLD", "PUSH"],
    outputs: ["TRIG", "GATE"],
    data: { hold: false },
  },
  Delay: {
    params: ["TIME", "FEEDBACK", "TONE", "MIX", "TIME CV", "FEEDBACK CV", "TONE CV", "MIX CV"],
    load: [DELAY_TIME_DEFAULT, 0.5, 0.5, 0.5, 0, 1, 1, 1],
    inputs: ["TIME", "FEEDBACK", "TONE", "MIX", "IN", "CLOCK"],
    outputs: ["MIX", "WET"],
  },
  VCMixer: {
    params: ["MIX", ...n(4, "CH")],
    load: [1, 1, 1, 1, 1],
    inputs: ["MIX CV", ...n(4, "CH"), ...n(4, "CH CV")],
    outputs: ["MIX", ...n(4, "CH")],
    data: { chExp: false, mixExp: false },
  },
  AudioInterface2: { params: ["LEVEL"], load: [1], inputs: ["1", "2"], outputs: ["1", "2"] },
  Split: { params: [], load: [], inputs: ["POLY"], outputs: n(16, "CH") },
  Merge: { params: [], load: [], inputs: n(16, "CH"), outputs: ["POLY"], data: { channels: -1 } },
  Random: {
    params: [
      "RATE",
      "SHAPE",
      "OFFSET (unipolar)",
      "MODE (removed)",
      "PROB",
      "RAND",
      "RATE CV",
      "SHAPE CV",
      "PROB CV",
      "RAND CV",
    ],
    load: [1, 1, 0, 0, 1, 1, 0, 0, 0, 0],
    inputs: ["RATE", "SHAPE", "TRIG", "EXTERNAL", "PROB", "RAND"],
    outputs: ["STEPPED", "LINEAR", "SMOOTH", "EXPONENTIAL", "TRIG"],
  },
  "8vert": {
    params: n(8, "ROW gain"),
    load: Array(8).fill(0),
    inputs: n(8, "ROW"),
    outputs: n(8, "ROW"),
  },
  Quantizer: { params: ["OFFSET"], load: [0], inputs: ["PITCH"], outputs: ["PITCH"] },
  VCO: {
    params: [
      "MODE (removed)",
      "SYNC (hard)",
      "FREQ",
      "FINE (removed)",
      "FM",
      "PW",
      "PW CV",
      "LINEAR",
    ],
    load: [0, 1, 0, 0, 0, 0.5, 0, 0],
    inputs: ["V/OCT", "FM", "SYNC", "PW"],
    outputs: ["SIN", "TRI", "SAW", "SQR"],
  },
  VCF: {
    params: ["FREQ", "FINE (removed)", "RES", "FREQ CV", "DRIVE", "RES CV", "DRIVE CV"],
    load: [0.5, 0, 0, 0, 0, 1, 1],
    inputs: ["FREQ", "RES", "DRIVE", "IN"],
    outputs: ["LPF", "HPF"],
  },
  ADSR: {
    params: [
      "ATTACK",
      "DECAY",
      "SUSTAIN",
      "RELEASE",
      "ATTACK CV",
      "DECAY CV",
      "SUSTAIN CV",
      "RELEASE CV",
      "PUSH",
    ],
    load: [0.5, 0.5, 0.5, 0.5, 1, 1, 1, 1, 0],
    inputs: ["ATTACK", "DECAY", "SUSTAIN", "RELEASE", "GATE", "RETRIG"],
    outputs: ["ENV"],
  },
  "VCA-1": {
    params: ["LEVEL", "EXP/LIN (linear)"],
    load: [1, 1],
    inputs: ["CV", "IN"],
    outputs: ["OUT"],
  },
  Notes: { params: [], load: [], inputs: [], outputs: [] },
};

// Every param of a module, as Rack saves them: LOAD, with the ones given set.
export function allParams(model, given) {
  const m = MODULES[model];
  if (!m) throw new Error(`modules.mjs: no table for ${model}`);
  const v = [...m.load];
  for (const [id, value] of given) {
    if (id >= v.length) throw new Error(`modules.mjs: ${model} has no param ${id}`);
    v[id] = value;
  }
  return v.map((value, id) => [id, value]);
}
