#!/usr/bin/env python3
"""Candidates for the starter pack (issue 11), prepared as a swap would ship them, for Kenny's
ear. Nothing the engine reads comes from this folder: samples/tracks.txt, samples/raw/ and the
sixteen rows of samples/README.md are untouched until Kenny rules a key.

    python3 samples/candidates/make-candidates.py <originals-dir>

<originals-dir> holds the original files by their basenames, fetched 2026-11-30 from
  VCSL:        https://raw.githubusercontent.com/sgossner/VCSL/c1ea7bcc3c7309650ab0da9d15c9cd1fbc4a4c7e/<path>
  VSCO 2 CE:   https://raw.githubusercontent.com/sgossner/VSCO-2-CE/440300901dfe9275fd84e0b7763af1f8443ae62e/<path>
with <path> as in CANDIDATES below. Both repositories are CC0 1.0 by their LICENSE files
(docs/REFERENCES.md, R132 and R133). Nothing here is taken from the sampler at ko-ii-133.vercel.app:
it pointed the way, and its own processed and synthesized files stay on its site. Needs ffmpeg.

Each candidate becomes <name>.flac here: mono (the sum of the sides, as samples/make-raw.py
sums them), 16-bit, 44.1 kHz, its loudest point at full scale, so make-raw.py turns it into
exactly these samples. On the way, in this order:
  - our processing, only where a row names it (`drive`): a one-pole low-pass and high-pass,
    then x -> tanh(gain x) on the signal scaled to a peak of 1. It is our guess at what the
    sampler's "processed into a boom-bap kick/snare" did, not a copy of it;
  - the start: everything before the first point within 40 dB of the peak, less 1 ms, goes;
  - the end: everything after the last point within 60 dB of the peak goes;
  - longer than the row's cap, it is cut there with a 10 ms fade to zero (the engine's own
    fade on a shortened sample is 10 ms, D50).
Resampling (the 48 kHz snare) is ffmpeg's default. list.txt is written for the listening page:
key, name, frames, origin, why, one candidate a line, tab-separated. For keys 15 and 16 the
pitch is measured here and printed.

A swap is then as samples/candidates/README.md says ("A swap, prepared and not made").

SPDX-License-Identifier: MIT
"""
import math
import pathlib
import subprocess
import sys
from array import array

RATE = 44100
here = pathlib.Path(__file__).resolve().parent
src_dir = pathlib.Path(sys.argv[1])

BD, SN, HH = "Membranophones/Struck Membranophones/", "Membranophones/Struck Membranophones/", "Idiophones/Struck Idiophones/"
# key, name, path at the source, origin, cap in ms, drive (low-pass Hz, high-pass Hz, gain) or None, why
CANDIDATES = [
    (1, "k01a-vcsl-bdrum1-v7-driven", BD + "Bass Drum 1/BDrumNew_hit_v7_rr1_Sum.wav", "VCSL, Bass Drum 1, BDrumNew_hit_v7, with our drive", 450, (4000, 30, 3.0), "the file the sampler's 'kick dusty' starts from, driven by us toward it"),
    (1, "k01b-vcsl-bdrum1-v7", BD + "Bass Drum 1/BDrumNew_hit_v7_rr1_Sum.wav", "VCSL, Bass Drum 1, BDrumNew_hit_v7, as recorded", 450, None, "the same hit untouched, cut to 450 ms: what the drive adds"),
    (1, "k01c-vcsl-cajon-hit3", HH + "Cajon/Cajon_hit3_f_rr1.wav", "VCSL, Cajon, Cajon_hit3_f, bass tone, as recorded", 300, None, "the file of the sampler's 'kick cajon': a tight, dry thump"),
    (2, "k02a-vcsl-snare2-v9-driven", SN + "Snare Drum, Modern 1/Snare2_HitSN_v9_rr1_Mid.wav", "VCSL, Snare Drum, Modern 1, Snare2_HitSN_v9 (48 kHz, resampled), with our drive", 350, (8000, 150, 2.5), "the file of the sampler's 'snr dusty', driven by us toward it"),
    (2, "k02b-vcsl-snare4-v5-driven", SN + "Snare Drum, Modern 3/Snare4_HitSN_v5_rr1_Mid.wav", "VCSL, Snare Drum, Modern 3, Snare4_HitSN_v5, with our drive", 250, (12000, 200, 2.0), "the file of the sampler's 'snr tight', driven by us toward it"),
    (3, "k03a-vcsl-hihat-closed", HH + "Hi-Hat Cymbal/HiHat_HitC_v4_rr1_Mid.wav", "VCSL, Hi-Hat Cymbal, HiHat_HitC_v4, closed", 250, None, "the sampler's 'hh closed', a real closed hat"),
    (3, "k03b-vcsl-hihat-pedal", HH + "Hi-Hat Cymbal/HiHat_Close_rr1_Mid.wav", "VCSL, Hi-Hat Cymbal, HiHat_Close, foot pedal", 250, None, "the sampler's 'hh pedal', a softer chick"),
    (4, "k04a-vcsl-hihat-loose", HH + "Hi-Hat Cymbal/HiHat_HitLoose_rr1_Mid.wav", "VCSL, Hi-Hat Cymbal, HiHat_HitLoose, half-open", 500, None, "the sampler's 'hh loose', cut to 500 ms"),
    (6, "k06a-vcsl-xstick", SN + "Snare Drum, Modern 2/Snare3M_Xstick_v2_rr1_Mid.wav", "VCSL, Snare Drum, Modern 2, Snare3M_Xstick_v2, cross-stick", 250, None, "the sampler's 'xstick': a stick across a drum's rim"),
    (6, "k06b-vcsl-claves", HH + "Claves/Claves1_Hit_v3_rr1_Mid.wav", "VCSL, Claves, Claves1_Hit_v3", 250, None, "the sampler's 'claves': two sticks struck"),
    (7, "k07a-vcsl-cymbal-stick", HH + "Suspended Cymbal 1/susCymb1_hit_stick_f1.wav", "VCSL, Suspended Cymbal 1, susCymb1_hit_stick_f1, stick hit", 800, None, "the sampler's 'cym ride', cut to 800 ms"),
    (8, "k08a-vcsl-shaker", HH + "Shaker, Small/Mid_ShakerHighFaster_Down_rr1.wav", "VCSL, Shaker, Small, Mid_ShakerHighFaster_Down", 300, None, "a stand-in: VCSL has no noise burst; a shaker is a short burst of noise"),
    (9, "k09a-vcsl-clap-group", HH + "Claps/Clap_rr1.wav", "VCSL, Claps, Clap_rr1, group hand claps", 400, None, "a real clap where key 9 has a finger snap (D35) ⚠ the sampler's 'Clap1' is taken to be this file"),
    (9, "k09b-vcsl-clap-solo", HH + "Claps/SoloClap_vl3.wav", "VCSL, Claps, SoloClap_vl3, one pair of hands", 400, None, "a single clap: drier"),
    (10, "k10a-vcsl-sfx-click", SN + "Legacy Snares/drum2/sfx_click.wav", "VCSL, Legacy Snares, drum2, sfx_click", 150, None, "a click from a snare kit"),
    (11, "k11a-vcsl-tom-low", SN + "Tom 2/Stick/TomL_HitS_v3_rr1_Mid.wav", "VCSL, Tom 2, TomL_HitS_v3, stick", 450, None, "a kit's low tom, cut to 450 ms"),
    (11, "k11b-vcsl-conga-low", SN + "Conga/Tumba_HitN_v4_rr1_Sum.wav", "VCSL, Conga, Tumba_HitN_v4, open tone", 450, None, "the sampler's 'conga lo': a hand drum"),
    (12, "k12a-vcsl-tom-high", SN + "Tom 1/Stick/TomH_HitS_v4_rr1_Mid.wav", "VCSL, Tom 1, TomH_HitS_v4, stick", 450, None, "the sampler's 'tom kit', cut to 450 ms"),
    (12, "k12b-vcsl-conga-high", SN + "Conga/Quinto_HitN_v3_rr1_Sum.wav", "VCSL, Conga, Quinto_HitN_v3, open tone", 450, None, "the sampler's 'conga hi'"),
    (13, "k13a-vcsl-cowbell2", HH + "Cowbells/Cowbell2_Normal_v3_rr1_Mid.wav", "VCSL, Cowbells, Cowbell2_Normal_v3", 350, None, "the sampler's 'cowbell', cut to 350 ms"),
    (13, "k13b-vcsl-cowbell1", HH + "Cowbells/Cowbell1_Normal_v3_rr1_Mid.wav", "VCSL, Cowbells, Cowbell1_Normal_v3", 350, None, "the other cowbell"),
    (15, "k15a-vcsl-marimba-c4", HH + "Marimba/Marimba_hit_Outrigger_C4_med_01.wav", "VCSL, Marimba, Outrigger C4 med", 600, None, "one pitched note, cut to 600 ms"),
    (15, "k15b-vcsl-glock-g4", HH + "Glockenspiel/glock_medium_G4_01.wav", "VCSL, Glockenspiel, medium G4", 600, None, "a bell-like note, cut to 600 ms"),
    (16, "k16a-vsco-bass-pizz-c1", "Strings/Solo Contrabass/Pizz/BKCtbss_Pizz_C1_v3_rr1.wav", "VSCO 2 CE, Solo Contrabass, Pizz C1 v3", 600, None, "a plucked double bass, the sampler's 'bass pizz'; cut to 600 ms"),
]


def decode(path):
    """The file at 44.1 kHz, its sides summed, as floats."""
    ch = int(subprocess.run(["ffprobe", "-v", "error", "-show_entries", "stream=channels", "-of", "csv=p=0", str(path)],
                            check=True, capture_output=True, text=True).stdout.split()[0])
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-ar", str(RATE), "-f", "s32le", "-acodec", "pcm_s32le", "-"],
                         check=True, capture_output=True).stdout
    pcm = array("i", raw)
    if sys.byteorder != "little":
        pcm.byteswap()
    return [float(sum(pcm[i:i + ch])) for i in range(0, len(pcm), ch)]


def drive(x, lp, hp, gain):
    peak = max(abs(s) for s in x)
    a = 1 - math.exp(-2 * math.pi * lp / RATE)   # one-pole low-pass
    b = math.exp(-2 * math.pi * hp / RATE)       # one-pole high-pass
    y, low, prev_in, prev_out = [], 0.0, 0.0, 0.0
    for s in x:
        low += a * (s / peak - low)
        prev_out = b * (prev_out + low - prev_in)
        prev_in = low
        y.append(math.tanh(gain * prev_out))
    return y


def prepare(x, cap_ms):
    peak = max(abs(s) for s in x)
    start = next(i for i, s in enumerate(x) if abs(s) >= peak / 100)          # within 40 dB
    start = max(0, start - RATE // 1000)
    end = max(i for i, s in enumerate(x) if abs(s) >= peak / 1000) + 1       # within 60 dB
    y = x[start:end]
    cap = RATE * cap_ms // 1000
    if len(y) > cap:
        y = y[:cap]
        fade = RATE // 100
        for j in range(fade):
            y[cap - fade + j] *= (fade - 1 - j) / fade
    peak = max(abs(s) for s in y)
    out = array("h", (int(math.floor(abs(s) * 32767 / peak + 0.5)) * (1 if s >= 0 else -1) for s in y))
    return out


def pitch(y):
    """The loudest partial, 40 Hz to 4 kHz in 2 Hz steps, over 8192 frames from 30 ms in, Hann
    windowed. (A first try by autocorrelation took the glockenspiel's G5 for A5: its partials
    are not harmonic. The loudest partial is the note on all three tonal candidates here.)"""
    w = [s / 32768 for s in y[RATE * 3 // 100:RATE * 3 // 100 + 8192]]
    n = len(w)
    w = [x * (0.5 - 0.5 * math.cos(2 * math.pi * i / n)) for i, x in enumerate(w)]
    best, at = -1.0, 0
    for f in range(40, 4000, 2):
        k = 2 * math.pi * f / RATE
        c = sum(x * math.cos(k * i) for i, x in enumerate(w))
        s = sum(x * math.sin(k * i) for i, x in enumerate(w))
        if c * c + s * s > best:
            best, at = c * c + s * s, f
    return float(at)


def note(hz):
    m = round(69 + 12 * math.log2(hz / 440))
    return "C C# D D# E F F# G G# A A# B".split()[m % 12] + str(m // 12 - 1)


rows = []
for key, name, path, origin, cap_ms, shape, why in CANDIDATES:
    x = decode(src_dir / pathlib.PurePosixPath(path).name)
    if shape:
        x = drive(x, *shape)
    out = prepare(x, cap_ms)
    le = array("h", out)
    if sys.byteorder != "little":
        le.byteswap()
    flac = here / (name + ".flac")
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "-",
                    "-compression_level", "12", "-map_metadata", "-1", "-fflags", "+bitexact", str(flac)],
                   input=le.tobytes(), check=True)
    back = subprocess.run(["ffmpeg", "-v", "error", "-i", str(flac), "-f", "s16le", "-acodec", "pcm_s16le", "-"],
                          check=True, capture_output=True).stdout
    assert back == le.tobytes(), name + ": the FLAC does not decode to the prepared samples"
    extra = ""
    if key in (15, 16):
        hz = pitch(out)
        extra = f"; measured {hz:.0f} Hz, {note(hz)}"
    rows.append("\t".join([str(key), name, str(len(out)), origin + extra, why]))
    print(f"{name}: {len(out)} frames, {len(out) / RATE * 1000:.0f} ms, {flac.stat().st_size} bytes{extra}")
(here / "list.txt").write_text("\n".join(rows) + "\n", encoding="utf-8")
