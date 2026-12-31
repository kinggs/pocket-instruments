# D227 — A scale you choose holds slider A of the two tones to its notes
**2026-12-31 · asked for by Kenny; every choice below is a reading ⚠ until Kenny has tried it · adds to D49 and D219 (a slider key's step); D199's recording stands · one call added to the core, no command, no snapshot byte, no beat file change · pull request 321**

Kenny, 2026-12-31 (dictated): "What I really need is in my options, um, under escape somewhere, um, for
the sounds that use slider A as the, um, tone and as the, um. As the note where it basically moves up and
down in almost like voltage per octave way, I need to be able to do, um, a couple of standard scales, um,
to snap these two, almost like when we use a ... quantizer. So to basically quantize those, specifically
what I'm looking for is when we're in performative mode to, for example, set it to like a major or minor
scale or maybe even something specific like an E minor type of a scale if I want. It depends on which
options we want in there. Um, so that when I then performatively move it up and down it stays within the
scales we've got until we get nice tunes coming out. So that's the objective here." And: "Otherwise just
take your best guess at it, build it and merge it."

1. **The scale is between the hand and the instrument.** With one chosen, a move of slider A on a sound it
   concerns goes to the nearest position whose note is in the scale, before the engine is told. What sounds,
   what a step keeps and what a file saves is that position. A beat plays the same for a player with no
   scale chosen, and nothing already written is altered. Off, the default, changes nothing at all.
2. **The choice is a root, C to B, and a scale:** off, major, minor (natural), major pentatonic, minor
   pentatonic, semitones. Semitones is every note: the pitches are those of off, and one press of a key is one note.
3. **The sounds are 15, the tone, and 16, the bass.** They are the two whose slider A is a note: semitones, two
   octaves, "almost like voltage per octave" (D49). The drums' slider A is a pitch too, but a line in hertz
   that the sound falls to or through, and no other sound's is in semitones.
4. **The notes are the engine's own:** A2 to A4 on 15 and two octaves lower on 16, equal temperament from A =
   440 Hz. Playing its sample, 16 is a C at the middle, not an A (`samples/README.md`), so its positions are
   named from C; 15's sample is an A, 10 cents sharp by measurement.
5. **A press of a slider key is one note of the scale,** up or down, with Shift too: a 16th of the travel is a
   semitone and a half, and could round back to where it was. Held, D219's pace is kept, a note at a time.
6. **The cap stands on the note,** so the hand sees the steps.
7. **One rule for the three hosts:** `pi_snap` in the core (`ENGINE.md` §23), a pure function that takes no
   engine. It is added to ABI 22, which has not reached `main` or a release, so the number does not move again.
8. **Where the choice is** (a stand-in look): in the terminal, the settings row of the list `:` opens, changed
   there with the arrows; on the page, the menu's Settings; in Rack, Rhythm's right-click menu.
9. **Where it is kept:** the page, in the browser beside reduced motion. Rack, in the patch. The terminal
   reads `scale = "E minor"` from its config file and never writes that file, so a choice made while playing
   lasts until the instrument is left. Never in the beat, the snapshot or a link.
10. **In Rack a cable into `SLIDER A` `IN` is held to the scale too,** as a quantizer would, for sounds 15
    and 16 only.

Not chosen: snapping inside the engine as a note sounds, which would make a beat play differently for each
player; a table in each host, which could drift apart; a longer list of scales.

**Added the same day, for Rack's build ⚠:**

11. **The slider's Rack parameter keeps what the hand, or a controller, gave it;** the note is what the engine is
    told and where the cap is drawn. Rack adds each small movement of a drag to the parameter, so putting it
    on the note would swallow a slow drag. It stands on the note after a computer key, and when the module next
    moves it (another sound chosen, `bpm`, a load).
12. **The cable is held at the voltage's nearest note,** by the same positions, 0 to 10 V being the slider's travel.
    It is not volts per octave: the two octaves are 10 V.

The self-test "scale", worked by hand: E minor from the patch's data, 120 bpm, sounds 15 and 1 on every step, each step
keeping B = 35000 (steps 0, 2, ...) or 35499 (steps 1, 3, ...), B OUT in A IN. A hit reads the hit before
it: with E minor, sound 15's A is 32768 on odd steps and 38229 on even ones; sound 1's, and sound 15's
with the scale off, 35000 and 35499. The hand, by step: what is done just after it, and what half a step later shows.

| Step | Done | A in the engine | The parameter | The cap on a note |
|---|---|---|---|---|
| 1, 2 | sound 15 chosen | 32768 | 32768 | |
| 3 | a drag to 35000 | 32768 | 35000 | 32768 |
| 4 | on to 35499 | 38229 | 35499 | 38229 |
| 5, 6 | let go; nothing | 38229 | 35499 | 38229 |
| 7 | 8000, no pointer on it | 8192 | 8000 | 8192 |
| 8 | `t` | 13654 | 13654 | 13654 |
| 9 | `g` | 8192 | 8192 | 8192 |
| 10 | sound 1 chosen | 32768 | 32768 | no |
| 11 | 35000 | 35000 | 35000 | no |
| 12 | `t` | 39096 | 39096 | no |
| 13 | sound 15 chosen | 8192 | 8192 | no |
| 15 | `bpm` held since 14; 20480 | swing 15, not the 14 of 19115 | 20479, as the view says swing 15 (§14: 15 × 65535 / 48, down) | no |
| 16, 17 | 0: swing 0; `bpm` let go | 8192 | 8192 | no |
| 18 | the scale off, 35000 | 35000 | 35000 | no |

## Open

| ID | Question | Needs |
|---|---|---|
| O227 | The build's readings ⚠: (1) the six entries (item 2); (2) sounds 15 and 16 only, the drums left alone (item 3); (3) one press is one note, Shift too (item 5); (4) a cable into `SLIDER A` `IN` is held as well (item 10); (5) the terminal does not keep a choice made while playing (item 9); (6) where the choice is on each host (item 8). `esc` in the terminal lets things go and opens nothing: should it open the list when there is nothing to let go? (7) `pi_snap` within ABI 22 (item 7); (8) in Rack the parameter keeps the raw position (item 11); (9) the cable is the slider's travel, not volts per octave (item 12) | Kenny, by playing it. Recommended: (1) to (5) and (7) to (9) as built; (6) the places as built, and yes to `esc` |

## Answers

- O227 (6): in part. In the terminal `esc` opens the list when there is nothing to let go of. Kenny,
  2026-12-31: "yes, make esc open the terminal's options list". The places themselves are still open.
