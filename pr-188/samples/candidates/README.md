# Candidates for the starter pack (issue 11)

Twenty-four sounds that could replace a key's sample, for Kenny's ear, key by key. **None of
them plays in the instrument.** `samples/tracks.txt`, `samples/raw/` and the sixteen rows of
`samples/README.md` are as they were; no host reads this folder except the listening page.

**To hear them:** `web/listen.html` (`make hear`, or the live site's `web/listen.html`). Tap
a key, then under "Which sample" today's or a candidate: it plays through the engine and
becomes that key's pick; the page's beat plays your picks, and lists them so a ruling can be
copied out.

## Where they come from

Kenny heard them first on "Ringside", a sampler that draws Teenage Engineering's EP-133 in a
browser (`docs/REFERENCES.md`, R134). Its credits name its sources: VCSL and VSCO 2 Community
Edition, both Versilian Studios', both CC0 1.0 by the licence files in their repositories
(R132, R133). **Every file here is made from those originals, fetched from Versilian's
repositories at a pinned commit, and from nothing of the sampler's.** The sampler's own work
stays on its site: its "processed" and "synthesized" sounds are its author's, its CC0 sentence
is on a web page with no author named and no licence file ⚠, and a page drawn after a Teenage
Engineering instrument is no place to take audio from on its word alone. Using its files
directly would be Kenny's ruling, not a build's.

What that means key by key:

- Where the sampler plays a VCSL or VSCO file as it is (the hats, the cross-stick, the claves,
  the cymbal, the congas, the toms, the cowbell, the bass), the candidate is the same original,
  lossless, cut as below.
- Where it says "processed" (its kick dusty, snr dusty, snr tight), the candidate is the
  original with **our own** processing, documented in `make-candidates.py`: a low-pass and a
  high-pass and a tanh drive. A guess at the direction, not a copy; the untouched original is
  beside one of them so the difference can be heard.
- Where it says "synthesized" (its 808 and 909 kicks, snares, hats, clap, cowbell, toms, the
  basses), there is no candidate: those are that site's own synthesis. Our answer to them is
  our own code voices (D148, issue 177).

## The list

All CC0 1.0 (R132; key 16 R133). Mono, 16-bit, 44.1 kHz, peak at full scale: what
`samples/make-raw.py` makes of them is exactly their own samples (checked for all 24).
"The sampler's" names the sound on that site that starts from the same file.

| Key | Role | Candidate | Original | Length | Why |
|---|---|---|---|---|---|
| 1 | Bass drum | `k01a-vcsl-bdrum1-v7-driven` | VCSL Bass Drum 1, `BDrumNew_hit_v7_rr1_Sum.wav`, our drive | 450 ms | the file of the sampler's "kick dusty", driven toward it |
| 1 | | `k01b-vcsl-bdrum1-v7` | the same, untouched | 450 ms | what the drive adds |
| 1 | | `k01c-vcsl-cajon-hit3` | VCSL Cajon, `Cajon_hit3_f_rr1.wav` | 300 ms | the sampler's "kick cajon": a tight, dry thump |
| 2 | Snare | `k02a-vcsl-snare2-v9-driven` | VCSL Snare Drum, Modern 1, `Snare2_HitSN_v9_rr1_Mid.wav` (48 kHz, resampled), our drive | 350 ms | the file of the sampler's "snr dusty" |
| 2 | | `k02b-vcsl-snare4-v5-driven` | VCSL Snare Drum, Modern 3, `Snare4_HitSN_v5_rr1_Mid.wav`, our drive | 250 ms | the file of the sampler's "snr tight" |
| 3 | Closed hat | `k03a-vcsl-hihat-closed` | VCSL Hi-Hat Cymbal, `HiHat_HitC_v4_rr1_Mid.wav` | 250 ms | a real closed hat (the sampler's "hh closed") |
| 3 | | `k03b-vcsl-hihat-pedal` | VCSL Hi-Hat Cymbal, `HiHat_Close_rr1_Mid.wav` | 250 ms | a foot-pedal chick, softer |
| 4 | Open hat | `k04a-vcsl-hihat-loose` | VCSL Hi-Hat Cymbal, `HiHat_HitLoose_rr1_Mid.wav` | 500 ms | half-open (the sampler's "hh loose") |
| 5 | Synth snare | none | | | VCSL has no electronic snare; today's stays |
| 6 | Sticks | `k06a-vcsl-xstick` | VCSL Snare Drum, Modern 2, `Snare3M_Xstick_v2_rr1_Mid.wav` | 250 ms | a cross-stick |
| 6 | | `k06b-vcsl-claves` | VCSL Claves, `Claves1_Hit_v3_rr1_Mid.wav` | 250 ms | two sticks struck |
| 7 | Cymbal | `k07a-vcsl-cymbal-stick` | VCSL Suspended Cymbal 1, `susCymb1_hit_stick_f1.wav` | 800 ms | the sampler's "cym ride", cut |
| 8 | Noise | `k08a-vcsl-shaker` | VCSL Shaker, Small, `Mid_ShakerHighFaster_Down_rr1.wav` | 178 ms | a stand-in: VCSL has no noise burst |
| 9 | Clap | `k09a-vcsl-clap-group` | VCSL Claps, `Clap_rr1.wav` | 400 ms | a real clap, where today's is a finger snap (D35) ⚠ the sampler's "Clap1" taken to be this file |
| 9 | | `k09b-vcsl-clap-solo` | VCSL Claps, `SoloClap_vl3.wav` | 179 ms | one pair of hands, drier |
| 10 | Click | `k10a-vcsl-sfx-click` | VCSL Legacy Snares, drum2, `sfx_click.wav` | 150 ms | a click from a snare kit; longer than today's 11 ms |
| 11 | Low tom | `k11a-vcsl-tom-low` | VCSL Tom 2, `TomL_HitS_v3_rr1_Mid.wav` | 450 ms | a kit's low tom |
| 11 | | `k11b-vcsl-conga-low` | VCSL Conga, `Tumba_HitN_v4_rr1_Sum.wav` | 450 ms | a low conga |
| 12 | High tom | `k12a-vcsl-tom-high` | VCSL Tom 1, `TomH_HitS_v4_rr1_Mid.wav` | 450 ms | a kit's high tom (the sampler's "tom kit") |
| 12 | | `k12b-vcsl-conga-high` | VCSL Conga, `Quinto_HitN_v3_rr1_Sum.wav` | 450 ms | a high conga |
| 13 | Cow bell | `k13a-vcsl-cowbell2` | VCSL Cowbells, `Cowbell2_Normal_v3_rr1_Mid.wav` | 350 ms | the sampler's "cowbell" |
| 13 | | `k13b-vcsl-cowbell1` | VCSL Cowbells, `Cowbell1_Normal_v3_rr1_Mid.wav` | 350 ms | the other cowbell |
| 14 | Blip | none | | | nothing electronic in VCSL; today's stays |
| 15 | Tone | `k15a-vcsl-marimba-c4` | VCSL Marimba, `Marimba_hit_Outrigger_C4_med_01.wav` | 600 ms | one note; measured 524 Hz, C5 (VCSL names it C4) |
| 15 | | `k15b-vcsl-glock-g4` | VCSL Glockenspiel, `glock_medium_G4_01.wav` | 600 ms | one note; measured 788 Hz, G5 (VCSL names it G4), nearest today's 880 Hz |
| 16 | Bass tone | `k16a-vsco-bass-pizz-c1` | VSCO 2 CE, Solo Contrabass, `BKCtbss_Pizz_C1_v3_rr1.wav` | 600 ms | a plucked double bass; measured 64 Hz, C2, today's pitch |

VCSL paths are under <https://github.com/sgossner/VCSL/tree/c1ea7bcc3c7309650ab0da9d15c9cd1fbc4a4c7e>;
VSCO's under <https://github.com/sgossner/VSCO-2-CE/tree/440300901dfe9275fd84e0b7763af1f8443ae62e>.
The full paths are in `make-candidates.py`. Mix and match is the point: any key can keep
today's sample, take a candidate, or stay on its code voice.

Pitch is the loudest partial, measured by `make-candidates.py`; slider A tunes a sample an
octave either way (D50). Lengths are cut: the start trimmed to the hit, the end to 60 dB below
the peak, and each cut to a cap with a 10 ms fade (the cap is in the script, a first value).

## Size

The 24 FLACs are 575 KB, beside the pack's 413 KB. They are here for the audition only: once
Kenny has ruled, the chosen ones move to `samples/` in place of the files they replace, and
this folder is deleted.

## A swap, prepared and not made

For each key Kenny rules: copy `<name>.flac` to `samples/`, **remove** the file it replaces
(FLAC and `raw/<name>.s16`: the core's test counts sixteen raw files, and the Rack plugin
packs every one in `raw/`), change the line in `samples/tracks.txt` and the name in
`term/src/samples.rs` and `samples/index.html`, run `python3 samples/make-raw.py`, and
replace the row in `samples/README.md`. The rows it would need, drafted:

```
| 9 | Hand clap | `k09a-vcsl-clap-group.flac` | Versilian Studios (VCSL) | https://github.com/sgossner/VCSL/blob/c1ea7bcc3c7309650ab0da9d15c9cd1fbc4a4c7e/Idiophones/Struck%20Idiophones/Claps/Clap_rr1.wav | a real group clap in place of the finger snap; cut to 400 ms, mono, peak at full scale (samples/candidates/make-candidates.py) | `b04e95662ac9` |
```

(and the same shape for any other key, its checksum from the list above:
`sha256sum samples/candidates/*.flac`). `samples/README.md`'s header would then say the pack
is from two sources, its Licence section would name VCSL's (R132) beside Sonic Pi's, and its
column "Freesound author" would become "Author". In `CREDITS.md`, a row in "In the repository":

```
| [VCSL](https://github.com/sgossner/VCSL) (and [VSCO 2 CE](https://github.com/sgossner/VSCO-2-CE) if key 16 is taken) | Versilian Studios LLC and contributors (VSCO 2 CE: recorded by Sam Gossner and Simon Dalzell) | CC0 1.0 | N FLAC files in `samples/`, cut, summed to mono and scaled by `samples/candidates/make-candidates.py` (the drive on keys 1 and 2 if taken), and the same as raw 16-bit audio in `samples/raw/` | [samples/README.md](samples/README.md) |
```

and under "The inspiration", a line for the sampler that led here: "Ringside
(ko-ii-133.vercel.app), whose sounds Kenny liked; nothing of it is in the repository: its
credits led us to VCSL." CC0 asks for no credit; Versilian Studios is named because it is right.
