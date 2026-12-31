# Rhythm: the manual

Rhythm is a drum machine with sixteen sounds, sixteen steps and sixteen patterns. It plays in
VCV Rack, in a browser and in a Linux terminal. All three run the same engine, so a beat sounds
the same in each.

Rhythm follows the way Teenage Engineering's PO-12 is played, on purpose: the same keys in the
same places, the same holds. Pocket Instruments is not affiliated with Teenage Engineering, and
nothing of theirs is in it. For the real thing, read
[their PO-12 guide](https://teenage.engineering/guides/po-12) and
[buy one](https://teenage.engineering/products/po).

To install Rhythm, see [the README](../README.md#install-it).

## Contents

1. [Make a beat in two minutes](#make-a-beat-in-two-minutes)
2. [The face](#the-face)
3. [How it plays](#how-it-plays)
4. [Every key combination](#every-key-combination)
5. [The sixteen sounds](#the-sixteen-sounds)
6. [The sixteen effects](#the-sixteen-effects)
7. [Patterns and chains](#patterns-and-chains)
8. [Beats: the bank, files and links](#beats-the-bank-files-and-links)
9. [In VCV Rack](#in-vcv-rack)
10. [On the page](#on-the-page)
11. [In a terminal](#in-a-terminal)
12. [How it differs from the hardware](#how-it-differs-from-the-hardware)
13. [Where this is specified](#where-this-is-specified)

## Make a beat in two minutes

A new Rhythm opens on a beat from the bank. These steps start from nothing, so you hear only
what you write.

The keys are named as the face labels them. The steps below hold one key and press another. If
you have one finger, a mouse or a terminal, read [One finger, a mouse or a keyboard](#one-finger-a-mouse-or-a-keyboard) first.

1. **Empty the instrument.** On the page: `menu`, then `Beat`, then `Empty`. In Rack:
   right-click the module and choose `Initialize`. In the terminal: type `:new` and press
   enter. The grid goes dark.
2. **Press `write`.** The display shows `write`. The sixteen keys are now the sixteen steps of
   the chosen sound, which is sound 1, the bass drum.
3. **Press keys 1, 5, 9 and 13.** Each one lights, and you hear it. That is a bass drum on every beat.
4. **Press `play`.** You hear four bass drums a bar. A frame moves along the keys to show the
   step that is playing.
5. **Hold `sound` and press key 2.** You hear the snare drum, and it is now the chosen sound.
   The grid shows the snare's steps, which are none. The bass drum's steps show as a small
   square in the corner of their keys.
6. **Press keys 5 and 13.** The snare plays on beats 2 and 4.
7. **Hold `sound` and press key 3,** then press keys 3, 7, 11 and 15. A closed hat plays
   between the beats.
8. **Press `write` again** to leave write mode. Now each key plays its own sound when you
   press it. Try a few over the beat.
9. **Hold `fx` and hold key 3 for a bar or so, then let both go.** You hear the beat crushed
   while the key is down. When the bar comes round again you hear the crush on the same steps:
   it was recorded.
10. **Hold `fx` alone for a bar.** The steps that pass lose their effect.
11. **Press `bpm` briefly.** The tempo moves to the next of 80, 120 and 140.

This example beat is written fresh for this manual. It is not from the bank or from any other
machine.

## The face

Every host has the same parts: a display, sixteen keys in a grid of four by four, two sliders
named A and B, and seven function keys.

The page, on a phone:

![Rhythm on the page: the display at the top, the sixteen keys, the two sliders and the seven function keys](../design/page-lights-playing.png)

The Rack module:

![Rhythm in VCV Rack: jacks beside the display and along the bottom, the keys, the sliders and the function keys between](../design/rack-weave-record-early-200.png)

The terminal:

![Rhythm in a terminal: the weave across the top, the keys and sliders below](../design/term-playing.svg)

| Part | What it is |
|---|---|
| The grid | Keys 1 to 16, numbered left to right and top to bottom. A key is a sound, a step, a pattern, an effect or a volume level, by what is held |
| `sound`, `pattern`, `bpm` | The top row of function keys. Each is held while you press a grid key |
| `function`, `fx`, `play`, `write` | The bottom row of function keys |
| Sliders A and B | For the drums, A is pitch and B is length. With `bpm` held, A is swing and B is tempo |
| The display | The tempo, the step playing, the pattern playing, `write` while write mode is on, `fx` and a number while an effect is heard, and the weave |

**The weave** is the picture on the display. It draws what you hear as cloth on a loom: a row
for each sound, with sound 1 at the bottom, and a column for each step. Each new step joins the
cloth at its right edge, and once the cloth is full it moves left. It shows what was played. It
does not change the sound. When the beat stops, the cloth stays as it was.

Under the weave the display has a row of sixteen marks, one for each step. A small mark above a
step says that step holds an effect.

### What a key shows

| Light | Means |
|---|---|
| A lit face | A step of the chosen sound is on here |
| A small square in the corner | Another sound has a step here |
| A frame round the key | This step is playing now |
| A small square in the middle | This key's sound is sounding now. It is green while the sound goes through an effect |
| A hatched band | The effect on this key is heard now |
| A bar along the bottom | This is the chosen sound |

While you hold `sound`, lit faces are the sounds that have steps in this pattern, and a dash
marks a sound that plays a sample. While you hold `pattern`, the keys are the sixteen patterns
(see [Patterns and chains](#patterns-and-chains)). While you hold `bpm`, the lit keys are the
volume: key 1 up to the level set.

![The page with sound held: lit faces are the sounds in use](../design/page-sound-held.png)

## How it plays

### Sounds

Each key has its own sound. With write mode off, pressing a key plays that key's sound. It does
not change the chosen sound.

Hold `sound` and press a key to choose a sound. You hear it. The chosen sound is the one that
write mode edits.

### Steps

Press `write` to turn write mode on. The display shows `write`. Now a grid key is a step of the
chosen sound. Press a key to put the sound on that step. Press it again to take it off.

While the beat is stopped, you hear the chosen sound at each press, on or off, where the sliders
are. While it plays, a press is silent: you hear the step when the beat reaches it. In Rack, a
module whose play is on counts as playing even if its clock has stopped.

Press `write` again to turn write mode off. The steps of the chosen sound stay lit in both
modes.

### Play

Press `play` to start. The beat starts from step 1, at once. Press `play` again to stop. Play
always starts from step 1 of the first pattern in the chain.

### The sliders

Each sound has its own slider positions. Moving a slider changes the sound you have chosen, and no
other. Choose another sound and the sliders go to where you last left them for that one.

A step keeps the slider positions it was written with. So to write a low bass drum on step 1
and a high one on step 9: turn write mode on, move slider A down, press key 1, move slider A
up, press key 9.

To change what a written step keeps, take the step off and put it back with the sliders where
you want them. Or record a move into the steps while the beat plays.

**To record a slider's movement,** play the beat, turn write mode on and move a slider. Each step of
the chosen sound that arrives takes the slider's position as it is then. You hear it at once,
and again each time round. Holding `write` while you move the slider does the same, and leaves write
mode as it was.

So while the beat plays with write mode on, you cannot move a slider without recording it. To try a
sound out and keep nothing, turn write mode off first.

- Only steps that are on are changed, and only the chosen sound's, in the pattern playing.
- Only a slider you move is recorded. If you move just A, a step that kept its own B still has it.
- Once you have moved a slider, it goes on being recorded until you let go of it, even while you
  hold it still. Let it go and the steps after are left as they were. Move it again to record more.
- To flatten a recording, nudge the slider and keep hold of it for the whole bar.
- With the computer keys there is nothing to let go of. In write mode, the next step takes what a key
  did, and no step after it unless you press again. While you hold `write`, a slider moved by a key
  is recorded until you let go of `write`.
- In a terminal that reports keys coming up, hold the key and the whole sweep is recorded, a position a
  step, and it goes on being recorded at the end of the travel. Let go: the next step takes where it
  stopped, and the ones after are left alone.
- The step already playing when you first move is not changed. The next one is.
- `write` changes write mode as you press it. If you hold it, your first move puts it back to what it
  was.
- The other sounds are left alone. If you choose another sound, recording waits until you move a
  slider.
- While the beat is stopped, nothing is recorded.

A sound reads the sliders when it is hit. Moving a slider never changes a note that is already
sounding.

The thin line on each slider shows what the chosen sound was last played with. The cap shows
where your hand left the slider for the chosen sound. The cap moves by itself in three cases only:
when you choose a sound, when it goes to that sound's position; while `bpm` is held, when it shows
swing and tempo; and after a beat is loaded, when it shows what the beat holds.

On the page and in Rack, double-click a slider to put it back to the middle. With `bpm` held, a
double-click sets swing to 0 (slider A) or the tempo to 120 (slider B).

### Playing in a scale

Slider A of the tone (15) and the bass (16) is a note. Choose a scale and, as you move it, it stops only
on the notes of that scale: E minor, say, or C major pentatonic. The cap stands on the note.

| Where | How |
|---|---|
| The page | `menu`, `Settings`, `Scale`: the root in the first list, the scale in the second. It is kept in this browser |
| A terminal | `:` or `esc`, then `t`. Up and down choose the scale, left and right its root. `esc` closes. It lasts until you leave Rhythm |
| VCV Rack | Right-click the module, `Scale`: a scale, and the note it starts from. The menu stays open while you choose. It is kept in the patch |

The scales are major, minor, major pentatonic, minor pentatonic, and semitones, which is every note. Off is
how Rhythm starts. In a terminal, a line such as `scale = "E minor"` in the settings file starts it in
that scale; `pocket-instruments --help` says where the file is.

- With a scale chosen, one press of `t` or `g` is one note up or down, with Shift too.
- Steps already written keep their notes. Choosing a scale moves nothing until you move the slider.
- What you record or write is the notes themselves, so a beat plays the same with the scale off, and for
  anyone you send it to. The scale is not saved in the beat.
- In Rack, a cable into `SLIDER A` `IN` is held to the scale too, on channels 15 and 16: each hit plays the
  nearest note. The whole 0 to 10 V is the slider's two octaves, so it is not one volt an octave.
- The other fourteen sounds, and slider B, move as they always do.

### Tempo, swing and volume

| To set | Do | Range |
|---|---|---|
| The tempo, to a preset | Press `bpm` for under half a second and let go. It moves to the next of 80, 120 and 140, then back to 80 | 80, 120, 140 |
| The tempo, finely | Hold `bpm` and move slider B | 60 to 240, in whole bpm |
| The swing | Hold `bpm` and move slider A | 0 to 48. Every second step plays late, by up to half a step at 48 |
| The volume | Hold `bpm` and press a grid key | 1 to 16. A new instrument starts at 12 |

If you hold `bpm` for longer than half a second and do nothing else, the tempo does not change.
If you set the volume, the swing or the fine tempo while `bpm` is down, letting go does not
step the preset.

A tempo change is heard at once. The tempo, the swing and the volume belong to the whole beat,
not to one pattern.

The sixteen-channel sound outputs in Rack are not changed by the volume. Only the mix is.

### Effects

Hold `fx` and a grid key while the beat plays. You hear that key's effect at once, for as long
as you hold the key. The display shows `fx` and the effect's number.

The effect is also recorded. Each step that arrives while you hold the key keeps the effect.
The next time those steps play, you hear it again. This happens with write mode on or off.

Hold `fx` alone while the beat plays to clear. Each step that arrives while you hold it loses
its effect.

| If you | Then |
|---|---|
| Hold `fx` and two grid keys | You hear the one pressed last. Let it go and the first comes back |
| Press the key in the middle of a step | You hear the effect at once. The step that was already playing is not recorded, unless the effect is a repeat (9 to 12). The steps after it are |
| Hold `fx` and a key while stopped | Nothing is heard and nothing is recorded |
| Change a step's notes later | The effect stays on the step |
| Clear the pattern | Its effects are cleared too |

Each pattern has its own recorded effects.

Each sound has a switch that says whether it goes through the effects. All sixteen do at first.
Switch a sound out and the effects leave it alone: a hat can keep time while the rest of the
beat is filtered. The switch is in each host's sounds list.

### One finger, a mouse or a keyboard

A phone's touch screen takes two fingers, so hold and press as written.

With a mouse or a computer keyboard, on the page and in Rack, **Shift latches a key**:

- Shift+click (or Shift and the computer key) `sound`, `bpm` or `function`. It
  stays down. Press the next key and it lets go by itself. So Shift+click `sound`, then click
  key 16, chooses sound 16.
- Shift+click `fx` and it stays latched until you Shift+click it again. While it is latched,
  each grid key plays its effect for as long as you hold that key.
- Shift+click a latched key again to let it go.
- `esc` lets every latch go.
- **`pattern` needs no Shift:** tap it, or press `8`, and it stays on until you press it again. A terminal is
  the same.

Three gestures need more than one press:

- **To chain with one finger:** press `pattern`, press each pattern's key in order, then press `pattern` again.
- **To copy with one finger:** Shift+click `write`, then Shift+click `pattern`.
  Then click the key of the slot to copy to. The page has [a `copy` key](#the-chain-line) too, which needs no Shift.
- **To record a slider with one finger:** while the beat plays, click `write` so that write mode is
  on, then drag the slider. Let the slider go and the recording stops. Drag again to record again, or
  choose another sound and drag for that one. Click `write` again when you are done. Shift+click
  works too: `write` stays latched while you drag and while you choose sounds, and lets go after any
  other key.

The same works with the computer keys: `8` is `pattern`, and Shift+`p` latches `write`. Only in Rack does
`pattern` need Shift+`8`.

The computer keys are the same on every host:

| Keys | Are |
|---|---|
| `1` `2` `3` `4`, `q` `w` `e` `r`, `a` `s` `d` `f`, `z` `x` `c` `v` | The grid, keys 1 to 16, row by row |
| `7` `8` `9` | `sound`, `pattern`, `bpm` |
| `u` `i` `o` `p` | `function`, `fx`, `play`, `write` |
| `space` | Play and stop. In a terminal, with [the pattern's cursor](#the-pattern-in-the-terminal) up, the step under it |
| `,` `.` | Tempo down and up, by 1 bpm, from 60 to 240 |
| `<` `>` | Swing less and more, by 1, from 0 to 48 |
| `-` `=` | Volume down and up, by 1, from 1 to 16 |
| `t` `g` | Slider A up and down |
| `y` `h` | Slider B up and down |
| `m` | The sounds list (in Rack, the module's menu) |
| `` ` `` | The pattern, every sound at once: on the page, that or the keys, where they take turns; in a terminal, that or the weave, and at 150 columns or wider, where both show, it moves you between the keys and the steps. It is the key left of `1` |
| `?` | The keys helper |
| `esc` | Lets every latch go, and closes a sheet. On the page it first finishes choosing patterns, or drops a copy, and last brings the keys back. In a terminal the pattern's cursor goes first, and with nothing to let go of it opens the list that `:` opens |
| Arrow keys | In a terminal, a cursor in the pattern and on the chain. With Shift, several places of the chain |

The keys are read by their place on the keyboard, not by the letter printed on them. So on
another layout, the key where `q` sits on a US keyboard is still key 5. A terminal that does
not report key places reads the letters themselves.

On the page, rest the mouse on a key, a slider or `menu` and a small hint names its computer
key: `keyboard: q` on key 5, `keyboard: o or space` on `play`. A finger brings up no hint.

One press of `t`, `g`, `y` or `h` moves a slider by a sixteenth of its travel. Hold the key and it
repeats. In a terminal that reports keys coming up, a held key moves the slider smoothly instead, from one
end to the other in a second, until you let go. In any terminal, Shift with the key moves it by a
sixty-fourth, to set a sound finely. [In a scale](#playing-in-a-scale), slider A of sounds 15 and 16
moves a note a press instead.

## Every key combination

"Hold" means keep the key down. "+" means while holding.

| To do this | Press | What happens |
|---|---|---|
| Play a sound | A grid key, write mode off | The key's sound plays. The chosen sound does not change |
| Choose a sound | Hold `sound` + a grid key | That sound plays and becomes the chosen sound |
| Turn write mode on or off | `write` | The display shows `write` while it is on |
| Write or remove any sound's step | A cell of the pattern: pressed [on the page](#the-pattern-every-sound-at-once), clicked on [Rack's pattern module](#the-pattern-module), or in [the terminal](#the-pattern-in-the-terminal) the arrows, then space | The step turns on, keeping its sound's slider positions, or turns off. Its sound becomes the chosen sound. Stopped: you hear it once. Playing: silent |
| Write or remove a step | A grid key, write mode on | The chosen sound's step turns on, keeping the sliders as they are now, or turns off. Stopped: you hear the sound, on or off. Playing: silent |
| Start and stop | `play` | Starts from step 1 of the chain's first pattern. Stops at once |
| Shape the sounds | Choose a sound, then move slider A or B | Sets that slider for that sound, from its next hit |
| Record a slider's movement | Playing, write mode on or `write` held, move slider A or B | Each step of the chosen sound that arrives, if it is on, keeps that slider's position, until you let the slider go. Moved by a computer key: the next step, or with `write` held, every step until you let go of it. After a hold, write mode goes back to what it was |
| Next tempo preset | `bpm`, under half a second | 80, 120, 140, then 80 again |
| Fine tempo | Hold `bpm` + slider B | 60 to 240 bpm |
| Swing | Hold `bpm` + slider A | 0 to 48 |
| Volume | Hold `bpm` + a grid key | Level 1 to 16. The keys up to that level light |
| Play and record an effect | Playing, hold `fx` + a grid key | The effect is heard at once and kept on each step that arrives |
| Clear effects | Playing, hold `fx` alone | Each step that arrives loses its effect |
| Choose a pattern | Hold `pattern` + a grid key | Stopped: at once. Playing: at the end of the bar |
| Chain patterns | Hold `pattern` + grid keys in order | The first key starts a new chain. Each further key adds to it, up to sixteen |
| Copy the pattern | Hold `write` and `pattern` + a grid key | The pattern playing is copied to that slot, with its effects. Write mode goes back to what it was |
| Clear the pattern | Hold `function`, then press `pattern` | The pattern playing is emptied: steps and effects. Nothing else changes |

Two orders matter:

- **Clear is `function` first, then `pattern`.** `pattern` first and then `function` does
  nothing.
- **`write` changes write mode as soon as you press it,** in a copy and in a recording too.
  The copy puts write mode back when it lands, and the recording when the slider first moves.

Holding `function` and pressing a grid key does nothing.

## The sixteen sounds

Every sound is made in code by the engine. Any key can play a sample from the starter pack
instead. The switch is per key, in each host's sounds list. A new instrument plays code on
every key. The bank's Amen Break sets some keys to their samples.

For the drums, slider A is pitch and slider B is length. Slider B is the time the sound takes
to die away.

| Key | Sound | Slider A | Slider B |
|---|---|---|---|
| 1 | Bass drum | 40 to 90 Hz | 100 to 600 ms |
| 2 | Snare drum | Body, 130 to 230 Hz | The noise, 50 to 250 ms |
| 3 | Closed hat | Brightness, 5 to 10 kHz | 10 to 60 ms |
| 4 | Open hat | Brightness, 5 to 10 kHz | 100 to 500 ms |
| 5 | Synth snare | 200 to 460 Hz | 20 to 150 ms |
| 6 | Sticks | 500 Hz to 1 kHz | 10 to 40 ms |
| 7 | Cymbal | Brightness: two bands, 2.4 to 4.4 kHz and 5.5 to 9 kHz | 200 to 1200 ms |
| 8 | Noise | Brightness, 500 Hz to 8.5 kHz | 50 to 600 ms |
| 9 | Hand clap | 700 Hz to 2.2 kHz | The tail, 50 to 300 ms |
| 10 | Click | 500 Hz to 2 kHz | 5 to 40 ms |
| 11 | Low tom | 60 to 120 Hz | 150 to 600 ms |
| 12 | High tom | 120 to 250 Hz | 100 to 400 ms |
| 13 | Cow bell | 400 to 680 Hz | 30 to 300 ms |
| 14 | Blip | Starts at 1 to 3 kHz and rises an octave | 20 to 100 ms |
| 15 | Tone | A2 to A4 in semitones, A3 at the middle | 50 to 500 ms |
| 16 | Bass tone | A0 to A2 in semitones, A1 at the middle | 50 to 500 ms |

**The tones play in tune.** Slider A moves keys 15 and 16 in semitones, 25 notes from the
bottom to the top. Because a step keeps its sliders, each step of a tone can be its own note.
That is how a bass line or a melody is written. To keep it to a scale, see
[Playing in a scale](#playing-in-a-scale).

**There is no velocity.** A quieter hit is a shorter one: write that step with slider B lower.

**The open hat and the closed hat do not cut each other off.**

**With a sample,** slider A is the playing speed, an octave up or down, and slider B is how
much of the sample plays before it fades. From the middle of slider B upward the whole sample
plays.

The starter pack is sixteen public-domain (CC0) samples. Their authors are listed in
[samples/README.md](../samples/README.md). Rhythm does not load samples of your own.

## The sixteen effects

The effect on a key is heard while `fx` and that key are held, or when a step that holds it
plays. One effect is heard at a time.

Effects reach only the sounds switched through the effects. All sixteen sounds are at first.

| Key | Effect | What you hear |
|---|---|---|
| 1 | Low sample rate | The sounds at a quarter of their speed: two octaves lower and four times as long |
| 2 | Distortion | The sounds driven hard into a clip |
| 3 | Bit crush | The sounds cut to a few coarse levels: gritty and stepped |
| 4 | Delay | One quiet echo, about 175 ms later. The time is fixed. It does not follow the tempo |
| 5 | Lowpass | A resonant low-pass filter at 210 Hz: only the bottom is left |
| 6 | Lowpass sweep | A resonant low-pass filter that sweeps from 2.7 kHz down to 165 Hz and back, once every six steps |
| 7 | Hipass | A resonant high-pass filter at 1.8 kHz: only the top is left |
| 8 | Hipass sweep | A resonant high-pass filter that sweeps from 220 Hz up to 3.3 kHz and back, once every six steps |
| 9 | Repeat, 4 a beat | One step's sounds played again and again, four times a beat |
| 10 | Repeat, 3 a beat | The same, three times a beat |
| 11 | Repeat, 8 a beat | The same, eight times a beat |
| 12 | Repeat, 6 a beat | The same, six times a beat |
| 13 | Note shuffle | Each note plays as another sound: the one twelve keys on, counting round. Sound 1 plays as 13, 2 as 14, 3 as 15, 4 as 16, 5 as 1, and so on |
| 14 | Feedback | The sounds fed back on themselves in a short loop that rings near 1.1 kHz |
| 15 | Parameter LFO | Each hit's sliders A and B are moved by a slow wave, by a different amount on each step. Steps 1, 6, 11 and 16 keep their pitch and ring longer. The others land higher or lower |
| 16 | Vibrato | The slowed sounds of effect 1 with the speed wobbling, once a step |

**The repeats (9 to 12).** A repeat plays the step its key came down on. If that step is empty,
the repeat is silent for as long as it lasts. A repeat starts at the next step. When a recorded
repeat plays back, it repeats the first step it was recorded on. Repeats take no swing. Each
repeat is a new hit of the sound, so in Rack the trigger output carries it.

**Effects 13 and 15 change notes, not sound.** They act on each hit as it starts. In Rack the
trigger output carries what note shuffle plays.

**Effects 15 and 16 are Pocket Instruments' own.** Their names match the hardware's keys. What
they do is our own design.

## Patterns and chains

Rhythm holds sixteen patterns. A pattern holds each sound's sixteen steps, the slider values
those steps keep, and its own recorded effects.

The tempo, the swing, the volume, the sliders, each sound's sample switch and each sound's
effects switch belong to the whole beat. They do not change with the pattern.

### Choose a pattern

Hold `pattern` and press a grid key. Or tap `pattern`: it stays on until you press it again.

- Stopped, the pattern changes at once.
- Playing, the change waits for the end of the bar. The display shows `→` and the number of
  the pattern that waits.

Everything you write goes into the pattern that is playing. When stopped, that is the pattern
that will play.

### Chain patterns

Hold `pattern` and press grid keys one after another, then let go. The first key starts a new
chain. Each further key adds a pattern to it. A chain holds up to sixteen patterns, and the
same pattern can be in it more than once. A seventeenth key is ignored. If part of
the chain is looping, adding a pattern ends the loop.

The chain plays in order and then starts over. While a chain of more than one pattern plays,
the display shows its place: `2/4` is the second of four.

- Choosing one pattern while a chain plays replaces the chain, at the end of the bar.
- `play` always starts a chain from its first pattern.
- The chain is saved with the beat.

### What the grid shows while `pattern` is held

| Light | Means |
|---|---|
| A lit face | This pattern has something in it |
| A flickering face | This is the pattern playing |
| A small square in the corner | This pattern is in the chain |

While `pattern` is held the grid shows no playing step and no sounds firing.

![The page with pattern held: the patterns in use are lit](../design/page-pattern-held.png)

### Copy and clear

**To copy:** hold `write` and `pattern`, and press the grid key of the slot to copy to. The
pattern playing is copied there whole, with its recorded effects. The pattern playing stays the
one playing. Write mode goes back to what it was before you pressed `write`.

**To clear:** hold `function`, then press `pattern`. The pattern playing is emptied: every step
off and every recorded effect gone. The other fifteen patterns, the chain, the tempo, the
swing, the volume and the sliders stay.

The page has [a `copy` key and the chain itself](#the-chain-line) beside the steps. A copy made with that
key also joins the end of the chain; one made with `write` and `pattern` does not.

### Effects and patterns

If you hold an effect across a change of pattern, it stays heard, and it is recorded on the new
pattern's steps as they arrive. A repeat that is running starts again on the new pattern's
first step.

## Beats: the bank, files and links

A beat is everything Rhythm holds: sixteen patterns, the chain, the tempo, the swing, the
volume, the sliders, each sound's sample and effects switches, a name and a credit.

Loading a beat replaces the whole beat that is there. Each host keeps the beat it replaced,
once, so you can get it back. The sections for each host say how.

### The bank

Nine beats come with Rhythm. All were written for Pocket Instruments.

| No. | Name | Tempo | What it shows |
|---|---|---|---|
| 1 | Amen Break | 136 | Four patterns in a chain. The beat a new Rhythm opens on |
| 2 | Floor | 124 | A bass drum on every beat, a clap on 2 and 4, hats between |
| 3 | Boom Bap | 90 | A slow, swung beat |
| 4 | Two Step | 132 | A skipping bass drum and heavy swing |
| 5 | Half Time | 140 | The bass tone playing notes under a half-time beat. Two patterns |
| 6 | Stutter | 120 | Recorded effects: a high-pass, then a repeat. The hat stays out of the effects and keeps time |
| 7 | Backbeat and Fill | 100 | A backbeat three times, then a fill. Two patterns, chained 1 1 1 2 |
| 8 | Psy Roller | 145 | A rolling bass on the three steps after every kick. Eight patterns, chained into sixteen bars, with a break under the two filter sweeps |
| 9 | Slow Bloom | 124 | A slow build: a sound or two more each bar, a break under the delay, then a fill. Eight patterns, chained into sixteen bars |

### The beat file

A beat saves as a `.beat` file. It is plain text that you can read, edit and send. Any host
opens a file saved by any other.

This is the bank's Stutter:

```
pocket-instruments beat 1
name Stutter
credit Pocket Instruments contributors, 2026; CC0
volume 12
seed 1
sound 3 dry

pattern 1
1  kick  x...x...x...x...
2  snare ....x.......x...
3  hat   x.x.x.x.x.x.x.x.
fx 9=7 10=7 11=7 12=7 13=11 14=11 15=11 16=11
```

Each row is a sound: its key, its name and its sixteen steps. `x` is a step that is on. `.` is
a step that is off. The `fx` line puts effect 7 on steps 9 to 12 and effect 11 on steps 13 to
16. `sound 3 dry` keeps the hat out of the effects. A line that is left out takes its default:
this beat has no `tempo` line, so it plays at 120.

Two things can only be set in a beat file. No key sets them:

- **A step's chance of playing.** `prob 2=60` on a row gives step 2 a 60% chance each time
  round.
- **A pattern's length.** `pattern 1 length 12` makes pattern 1 twelve steps long. A shorter
  pattern moves on at its own end.

A beat file can also hold a tempo from 30 to 300 bpm. The keys reach 60 to 240.

A file with a mistake is not opened. Rhythm says which line is wrong, and the beat that was
there stays. The full form of the file is in [docs/BEAT.md](../docs/BEAT.md), under "The form".

### The link

A link carries a whole beat, all its patterns, in the address itself. Nothing is uploaded. Open
the link and the page opens with that beat.

- A link made in Rack or the terminal opens on the page, and a link made on the page opens in
  Rack and the terminal.
- Opening a link never replaces your beat without asking. On the page, a link asks first, and
  it names the beat, its patterns, its chain and its tempo. In Rack and the terminal, a link
  opens only when you paste it yourself.
- A link to a large beat is long. Past 2000 characters Rhythm warns that some messengers cut
  long links. Send the file instead.

## In VCV Rack

Rhythm is a 27 HP module in the Pocket Instruments plugin. Rhythm Pattern, 20 HP, not in a release yet,
goes beside it and shows [every sound's steps at once](#the-pattern-module). Breakout, 11 HP, not in a release yet
either, gives [each sound a jack of its own](#the-breakout). A fourth module, Probe, is in the plugin
for testing. It is not an instrument, and the module browser does not show it.

### Playing it with a mouse

- Click a key to press it. It is down while the mouse button is.
- Shift+click latches a function key, as [above](#one-finger-a-mouse-or-a-keyboard).
- **`pattern` needs no Shift.** Click it and it stays on while you press patterns, one after another. Click it
  again, or press `esc`, to finish. The display says what to do next, over the foot of the weave. Hold it
  for half a second or more, or press a pattern while you hold it, and it lets go when you do.
- `sound`, `bpm`, `function` and `fx` finish it too. `play` and `write` do not.
- The computer keys play the module while the pointer is over it.
- Double-click a slider to centre it.
- Click the `?` in the corner of the display, or press `?`, for the keys helper.
- Right-click a key or a slider for Rack's own parameter menu.

### The jacks

Rhythm has fourteen jacks. The pattern module has [three of its own](#its-jacks-step-through-the-chain). The four beside the display carry one channel each. The ten along
the bottom carry sixteen channels each, and are grouped by what they carry.

`[PICTURE TO COME: the Rack panel with each jack numbered to match this table]`

Beside the display:

| Jack | In or out | Carries |
|---|---|---|
| `CLOCK` | In | An external clock. A rising edge is one step. See [The clock](#the-clock) |
| `RESET` | In | A rising edge goes back to step 1 of the chain's first pattern |
| `PLAY` | In | Presses play. A gate plays while it is high and stops when it goes low. A trigger shorter than 10 ms toggles play |
| `AUDIO` | Out | The mix, mono. 5 V is full level. Louder peaks are bent smoothly towards 10 V and never clip hard |

`CLOCK`, `RESET` and `PLAY` read a rising edge at 2 V, and read low again at 0.1 V. Patch a
sixteen-channel cable into one of them and it reads channel 1 alone. So `SOUNDS` `TRIG`
straight into `RESET` is the bass drum's trigger.

Along the bottom, by group:

| Group | Jack | In or out | Carries, on sixteen channels |
|---|---|---|---|
| `SOUNDS` | `TRIG` | Out | Channel *n*: a 10 V trigger, 1 ms long, each time sound *n* fires. Taps and an effect's repeats fire it too |
| `SOUNDS` | `OUT` | Out | Channel *n*: sound *n* alone, 5 V at full level, before the volume |
| `SOUNDS` | `IN` | In | Channel *n* takes sound *n*'s place in the mix, 5 V at full level. The menu calls this jack `RETURN` |
| `SLIDER A` | `OUT` | Out | Channel *n*: 0 to 10 V, the slider A value sound *n* was last hit with |
| `SLIDER A` | `IN` | In | Channel *n*: 0 to 10 V, read as slider A when sound *n* is hit |
| `SLIDER B` | `OUT` | Out | The same, for slider B |
| `SLIDER B` | `IN` | In | The same, for slider B |
| `FX` | `GATES` | Out | Channel *n*: 10 V while effect *n* is heard |
| `FX` | `SEND` | Out | Channel *n*: the sounds that go through the effects, before any effect and before the volume, while effect *n* is heard. 5 V at full level |
| `FX` | `RETURN` | In | Every channel is summed and added to the mix, before the volume. It is heard playing or stopped |

### Sixteen channels on one cable

The ten jacks along the bottom carry sixteen channels on one cable. Channel *n* is always key
*n*: channel 1 the bass drum, channel 2 the snare, up to channel 16 the bass tone. On `FX`
`GATES` and `FX` `SEND`, channel *n* is effect *n*. `FX` `RETURN` sums whatever it is given.

Two of Rack's own modules, in Fundamental, take a cable apart and put one together:

- **Split** takes a sixteen-channel cable in and gives each channel on its own output: output 1
  is channel 1, output 16 is channel 16. Our own [Breakout](#the-breakout) does the same, and can also give
  back the channels you did not patch.
- **Merge** takes up to sixteen one-channel cables and gives one cable out. Unless you set
  its channel count in its menu, the cable carries as many channels as its last patched input:
  patch input 2 alone and it carries two channels, the first silent.

What each input of Rhythm makes of a cable:

| Input | A sixteen-channel cable | A one-channel cable |
|---|---|---|
| `SOUNDS` `IN`, `SLIDER A` `IN`, `SLIDER B` `IN` | Each channel to its own sound | Sound 1 only |
| `FX` `RETURN` | Every channel summed | That channel |
| `CLOCK`, `RESET`, `PLAY` | Channel 1 only | That channel |

**Which sounds an input takes.** A cable cannot tell a silent channel from a missing one. So by
default, `SOUNDS` `IN` takes the sounds from 1 up to the number of channels the cable carries,
and a silent channel there silences that sound. A Merge with only input 2 patched carries two
channels, so it replaces the snare and silences the bass drum. To choose the sounds yourself,
right-click the module, open `RETURN`, and tick or untick each `Sound n from RETURN`. A ticked
sound that the cable does not carry is silent. `As the cable carries` goes back to the
default. The `A IN` and `B IN` menus do the same for the slider inputs, where a ticked sound the
cable does not carry reads 0 V: the bottom of the slider.

A one-channel cable reaches sound 1 only, even with other sounds ticked. To send one voltage to
several sounds, patch it into those inputs of a Merge: one output can feed several cables.

`SOUNDS` `OUT` always carries Rhythm's own sound on each channel, whatever is patched into
`SOUNDS` `IN`. `SOUNDS` `TRIG`, `SLIDER A` `OUT` and `SLIDER B` `OUT` do not change either.

### The reference patch

The reference patch shows most of the jacks at work, using Rhythm and Rack's own Core and
Fundamental modules only, so it needs no other plugin. Each release carries it as
`Showcase.vcv`. Its source is [rack/patch/showcase.json](../rack/patch/showcase.json),
written by [rack/patch/make-showcase.mjs](../rack/patch/make-showcase.mjs), whose comments say
why each part is set as it is.

1. Download `Showcase.vcv` from [the latest release](https://github.com/kinggs/pocket-instruments/releases).
2. In Rack, choose `File`, then `Open`, and open it.
3. Choose your sound card on the Audio module at the right of the top row.
4. Press `HOLD` on the button left of the LFO. Both Rhythm modules start from step 1 together.
   Press it again and both stop.

It has four rows, each read left to right, the way the signal goes:

| Row | What is in it | What it shows |
|---|---|---|
| Drums and out | A Push, an LFO, the DRUMS Rhythm, a Split and a Delay, a VCA Mix, the Audio module | One LFO is the clock for both Rhythm modules: its square goes into both `CLOCK` inputs, one edge a step. Push's gate goes into both `PLAY` inputs and its trigger into both `RESET` inputs, so one button starts both. The drums are the bank's Amen Break. Effect 4 is Rack's Delay: `FX` `SEND`'s channel 4 goes through a Split into the Delay, and the Delay's wet output into `FX` `RETURN` |
| Melody | The MELODY Rhythm, three Splits, a Merge, a fourth Split and a Delay | This Rhythm plays no drums. Its sounds 15 and 16 play the two voices below. Splits take `SOUNDS` `TRIG`, `SLIDER A` `OUT` and `SLIDER B` `OUT` apart; a Merge brings both voices back into `SOUNDS` `IN` on channels 15 and 16, with only those two ticked in `RETURN`. So the voices take the place of sounds 15 and 16 in the mix, and Rhythm's effects reach them |
| Lead | Random, 8vert, Quantizer, two VCOs, VCF, ADSR, VCA-1 | Sound 15's trigger makes Random take a new voltage, held to a scale by the Quantizer: a new note on each hit. Slider A, kept by each step, opens the filter. Slider B sets how long the envelope rings |
| Bass | 8vert, Quantizer, VCO, VCF, ADSR, VCA-1 | Slider A, kept by each step of sound 16, is the note: Rhythm is the bass line's sequencer. Slider B sets the filter |

Hold `fx` and press key 4 on either module to punch the Delay by hand.

### Patch 1: one drum through a Rack filter

This takes the snare out on its own, through Fundamental's VCF, and back into Rhythm in the
snare's place. Rhythm's effects still reach it.

1. Patch `SOUNDS` `OUT` into a Split.
2. Patch the Split's output 2, the snare, into a VCF's `IN`.
3. Patch the VCF's `LPF` output into input 2 of a Merge.
4. Patch the Merge into `SOUNDS` `IN`. You hear the bass drum go: the Merge carries two
   channels and the first is silent.
5. Right-click Rhythm, open `RETURN`, and untick `Sound 1 from RETURN`. Only the snare is
   taken now. The bass drum comes back, and the snare is filtered.
6. Turn the VCF's `CUTOFF`. The snare darkens and brightens. Hold `fx` and a key: the effect
   reaches the filtered snare as it did the old one.

To filter more drums, patch more Split outputs through more modules into the same Merge, and
tick those sounds.

### Patch 2: a Rack voice played by a sound

Each step of sound 16 keeps its own slider A, so `SLIDER A` `OUT` channel 16 changes with
every step. Here it plays a bass line on Fundamental modules, as the reference patch's bass
does. Start from the bank's Half Time, which writes notes on sound 16.

1. Patch `SOUNDS` `TRIG` into a Split, and `SLIDER A` `OUT` into a second Split.
2. Patch the second Split's output 16 into row 1 of an 8vert, set to 0.2. Slider A's 0 to
   10 V becomes 0 to 2 V: two octaves, as sound 16's own slider spans.
3. Patch the 8vert into a Quantizer, and the Quantizer into a VCO's `V/OCT`.
4. Patch the first Split's output 16 into an ADSR's `GATE`. The trigger is 1 ms long, so the
   envelope rises and falls at once: set `REL` for the length of each note.
5. Patch the VCO's `SQR` into a VCA-1's `IN`, and the ADSR's `ENV` into the jack above `IN`,
   which has no word on it: the VCA-1's CV input.
6. Patch the VCA-1 into input 16 of a Merge, and the Merge into `SOUNDS` `IN`. The Merge
   carries sixteen channels, fifteen of them silent, so every other sound goes quiet.
7. Open `RETURN` and untick every sound but `Sound 16 from RETURN`. The drums come back.

You hear Rhythm's bass tone replaced by the VCO, on the same steps, its notes following each
step's slider A, inside Rhythm's mix and its effects. Turn the VCO's `FREQ` to tune it, and
choose the Quantizer's notes for the scale.

`SLIDER B` `OUT` works the same way: patch its channel 16 into the VCF's cutoff, or the ADSR's
release, and slider B shapes each note.

`SLIDER A` `IN` and `SLIDER B` `IN` go the other way. A voltage on channel *n* is used as that
slider when sound *n* is hit, in place of the value the step keeps. An LFO there moves a
sound's pitch or length from hit to hit. Read [Timing when you patch](#timing-when-you-patch)
before you drive them from something on the same clock.

Rhythm has no input for triggers: its steps come from its own patterns. From outside you can
drive its clock, reset and play, its sliders, and what each sound and effect sounds like.

### Patch 3: a Rack effect on an effect key

`FX` `SEND` and `FX` `RETURN` make a loop for each effect. To make effect 4 Fundamental's
Delay:

1. Patch `FX` `SEND` into a Split. Output 4 carries sound only while effect 4 is heard.
2. Patch output 4 into a Delay's `IN`.
3. Patch the Delay's `WET` output into `FX` `RETURN`. The wet output has no dry sound in it.
4. Right-click Rhythm, open `FX SEND and FX RETURN`, then `4 delay`, and choose
   `Rack's, beside the dry`.
5. Hold `fx` and key 4 while the beat plays. You hear the beat with Rack's echoes. Let go and
   the echoes ring on.

To follow the tempo, patch the same clock into the Delay's `CLK`.

To make effect 5 a Rack filter in place of Rhythm's lowpass, do the same with Split output 5
into a VCF's `IN` and the VCF's `LPF` into `FX` `RETURN`, and choose `Rack's, in place of the
dry` for `5 lowpass`. While effect 5 is heard you hear only what comes back from the VCF.

Each effect has one of three settings:

| Setting | Rhythm's own effect | The dry sounds |
|---|---|---|
| `Ours` | Plays | As the effect leaves them |
| `Rack's, beside the dry` | Silent | Stay in the mix. Use it for a fully wet send, such as a delay or a reverb |
| `Rack's, in place of the dry` | Silent | Leave the mix while the effect is heard. Use it for an insert, such as a filter |

- Every effect is `Ours` at first.
- The repeats (9 to 12) offer `Ours` and `Rack's, in place of the dry` only. A repeat still
  repeats in either.
- The settings count only while `FX` `SEND` or `FX` `RETURN` is patched. With neither patched,
  every effect is Rhythm's own.
- `FX` `SEND` and `FX` `GATES` work whatever the setting. A gate on channel *n* can open a VCA
  or start an envelope whenever effect *n* is heard.

### The clock

With nothing in `CLOCK`, Rhythm keeps its own tempo.

With a cable in `CLOCK`, Rhythm follows it. Each rising edge is one step, a sixteenth note. The
display shows `ext` in place of `bpm`, and the tempo it measures from the edges. It shows `--`
until the second edge arrives.

- Press `play` and the beat starts from step 1 on the next edge.
- If the clock stops, the beat waits. Nothing plays until the next edge.
- Swing still works. Rhythm places the late steps between the edges.
- For a clock that sends one pulse a beat, tick `CLOCK: one edge a beat` in the module's menu.
  Each edge is then four steps.
- After a `RESET`, Rhythm ignores `CLOCK` for 1 ms, and plays step 1 on the first edge after
  that. See [Clock, reset and play](#clock-reset-and-play) below.

To start several Rhythm modules together, patch one gate or trigger into each module's `PLAY`
and one clock into each module's `CLOCK`.

### Timing when you patch

**The one rule: every cable in Rack is one sample late.** A signal that goes through a module on
its way adds one more cable, so one more sample. At 48 kHz a sample is about 21 microseconds.
Rhythm does not make up for it anywhere. You will not hear a few samples on their own. They
matter where two signals that should meet arrive by paths of different lengths.

**What just works:**

- **A sound sent out and back.** A sound that leaves by `SOUNDS` `OUT` and comes back through
  `SOUNDS` `IN` arrives one sample late for each cable on its way: two samples through one
  module, four through three. The sounds that did not leave are on time. Because `SOUNDS` `IN`
  takes the sound's place, rather than adding to it, nothing is heard of it.
- **Several Rhythm modules on one clock.** One clock into each `CLOCK`, and one gate into each
  `PLAY`, reach every module on the same sample, so they step together.
- **A Rack voice played from `SOUNDS` `TRIG`.** Its note starts a sample or two after Rhythm's
  own would have. Nothing is heard of it.

**Three things to do or avoid:**

1. **Do not mix a processed copy beside the dry sound.** If a sound comes back late and is
   added to the same sound on time, the two cancel at some pitches and you hear a thin, hollow
   tone (a comb filter). Two samples apart, the deepest cut is at a quarter of the sample rate,
   12 kHz at 48 kHz. So: to process one sound, return it through `SOUNDS` `IN`, which replaces
   it. For an effect key set `Rack's, beside the dry`, send back only the wet sound, such as the
   Delay's `WET` output. An effect that keeps some dry sound of its own goes `Rack's, in place
   of the dry`, which takes the dry out while it is heard. The menu reminds you: `Not fully
   wet? In place of the dry`.
2. **Give a slider input its voltage before the step.** `SLIDER A` `IN` and `SLIDER B` `IN` are
   read on the sample a sound is hit, and never again for that note. A module that changes its
   output on a clock edge, such as Random or a sequencer, changes it one sample after it sees
   the edge, so Rhythm on the same clock reads the old value: every hit plays the value meant
   for the step before. To line them up, patch Rhythm's `CLOCK` through one more module than the
   other's: for example through an 8vert set to 1.0. Rhythm then steps one sample later and
   reads the new value. The same holds for a voltage made from Rhythm's own `SOUNDS` `TRIG`:
   it reaches the next hit, not this one.
3. **Do not feed a slider output straight back.** `SLIDER A` `OUT` says what each sound was
   last hit with, and `SLIDER A` `IN` is read on the next hit. Patched through a module and
   back, each step plays with the values of the hit before it. With every step keeping the
   same values you hear nothing of it. With steps written at different values, the values
   arrive one hit late.

#### Clock, reset and play

- **`RESET` makes the next `CLOCK` edge step 1.** An edge on the same sample as the reset, or
  less than 1 ms after it, is ignored. So a clock module that sends its reset together with an
  edge, and counts that edge as its step 1, has Rhythm play step 1 on its step 2: Rhythm runs
  one step behind it. A reset that arrives more than 1 ms before an edge makes that edge step
  1.
- **`PLAY` and `CLOCK` on the same sample start on that edge.** If the play gate arrives one
  sample after the edge, for example through one more module, Rhythm starts on the next edge.
  So to start Rhythm in step with a clock module, patch its run gate into `PLAY`, by as many
  cables as its clock takes to `CLOCK`.
- **`SOUNDS` `TRIG` into Rhythm's own `RESET`** restarts the chain from the bass drum: on its
  own tempo, two samples after the hit; on a `CLOCK`, at the next edge. The hit that resets
  still plays.

### The right-click menu

| Item | Does |
|---|---|
| `Build` and a code | Says which build this is |
| `Open beat file...` | Opens a `.beat` file. It replaces the beat |
| `Save beat file...` | Saves the beat as a `.beat` file |
| `Copy beat link` | Puts a link to the whole beat on the clipboard |
| `Paste beat link` | Opens the beat in a link on the clipboard. It replaces the beat |
| `Beat` | The bank's nine beats. Choosing one replaces the beat |
| `Sounds` | `All code`, `All samples`, a sample switch for each sound, and `Through fx` with a switch for each sound |
| `Scale` | [The scale](#playing-in-a-scale) slider A of sounds 15 and 16 keeps to, and its first note |
| `CLOCK: one edge a beat` | Reads `CLOCK` as one pulse a beat |
| `Display: reduced motion` | The weave moves in steps and nothing flashes |
| `RETURN`, `A IN`, `B IN` | Which channels each of those inputs takes |
| `FX SEND and FX RETURN` | Each effect's setting, as above |
| `Self-test` | For testing the module. Leave it on `Off: play it` |

Rack's own `Initialize` empties the beat. A beat loaded from the bank or from a link goes into
Rack's undo history, so Edit, Undo brings the old beat back.

The beat is saved in the patch. A module added from the browser opens on the Amen Break. A
module in a saved patch opens on its own beat.

### The pattern module

Rhythm Pattern is not in a release yet: the module browser of a released plugin does not show it.

**Rhythm Pattern** shows all sixteen sounds' steps, sixteen rows of sixteen, with the chain in one line
under them. Add it from the module browser and push it against Rhythm, on **either side**, so the two touch.
It makes no sound of its own, and it has no beat of its own either: it shows and changes
Rhythm's, always the pattern playing or, when stopped, the one that will play.

![Rhythm Pattern](../design/rack-pattern-200.png)

- **Click a cell** to turn that step on or off, with `write` on or off. Its sound becomes the chosen
  sound. Stopped, you hear it once; playing, it is silent.
- **Click a row's number** and that sound plays and becomes the chosen one, as `sound` and its key do.
- **A step lights as it plays,** as a key does: a white centre, green when the sound goes through an
  effect, and its sound's number lit. While an effect is heard, the number of that effect has a green
  hatch round it.

**The chain line** is the chain, in order. The place playing has a frame. After the last place comes `+`.

**While you choose patterns, the line is patterns 1 to 16** in place of the chain: while `pattern` is on, on
Rhythm, or after you click `+` or `copy` here. Click a number on the line or press its key on Rhythm; both do the
same. A lit number is a pattern in use, a small square marks one that is in the chain, and the one playing has
a frame. **Rhythm's display says what to do next**, over the foot of the weave.

- **Start a new chain:** click `pattern` on Rhythm, then the patterns in order. The `copy` key here reads `done`:
  click it to finish. While Rhythm plays, the new chain waits for the end of the bar.
- **`+`** adds to the end of the chain. Click it, then the patterns, then `done`. What plays carries on. A chain
  holds sixteen patterns.
- **`copy`** copies the looped place's pattern (the first place's, if several loop), or the one playing if none
  loops. Click it, then where the copy goes. The next unused pattern is framed, and its key on Rhythm says
  `free`. A pattern in use turns red, its key says `again`, and a second press copies over it. **The copy also
  joins the end of the chain,** unless that pattern is in the chain already or the chain is full. Click `copy`
  again, or the pattern you are copying, to stop.
- **Hold a place** for half a second to copy that place's pattern. Let go, then press where the copy goes.
- **Click a place** and it alone loops; the others go dark. Click it again for the whole chain. **Drag
  across places** and those loop, once you let the button go. While Rhythm plays, the change comes at the end
  of the bar, and the place that plays next flickers until then. The chain itself is kept whole, and a loop
  is not saved: a beat opened again plays its whole chain. A drag across every place plays the whole chain
  too, and with one place there is nothing to loop. **A place you add ends the loop,** so that you hear it.
- **Click `remove`** to take the looped places out of the chain, or the last place if none loops. While you add
  patterns it takes the last one back. What plays goes on, and the pattern itself is kept. One place always
  stays.
- **Hold `remove`** for three quarters of a second to clear the chain to the pattern playing. It turns red first:
  let go then and nothing happens. The patterns are kept.
- **`esc`**, with the pointer over either module, finishes adding, stops a copy or drops a drag.

While patterns are chosen, a press on Rhythm's sixteen keys makes no sound. Press `sound`, `bpm`, `function` or
`fx` on Rhythm and choosing ends; the keys then do what they always do with it.

![Rhythm while copy waits: the display says what to do, 1 is the pattern copied, 2 is in use and asks for a second press, 5 is the next free](../design/rack-pattern-copy-200.png)

![The chain line while copy waits: the sixteen patterns](../design/rack-pattern-line-200.png)

The rows you are not working on can be a quarter of a second behind. Anywhere nothing answers, drag to
move the module; the chain line always answers, its empty places too. Rack's Edit, Undo does not take back a click here; click the cell again.

You can put one on each side of Rhythm. Both show the same beat and both work. Rhythm's keys, and the words on its
display, go with the one where you last clicked `+` or `copy`; the other lets go, and its line stays the chain. `pattern`
on Rhythm turns both lines. Between two Rhythms, a pattern module belongs to the
one on its right.

If it says `no Rhythm beside me`, neither of its sides touches a Rhythm. It then does nothing. The
computer keys play Rhythm only while the pointer is over Rhythm.

#### Its jacks: step through the chain

Three trigger inputs move the loop from place to place, as a sequential switch does. The chain is kept
whole, and nothing of this is saved.

| Jack | In or out | A trigger |
|---|---|---|
| `NEXT BAR` | In | Loops the next place of the chain, at the end of the bar. Stopped, at once |
| `NEXT NOW` | In | Loops the next place at once, from its first step |
| `RESET` | In | Goes to the first place at once, from its first step |

- **Next** is the place after the one that loops, or after the one playing if none loops. After the last place
  comes the first.
- **Several triggers into `NEXT BAR` in one bar** each move on one more. The place that will play next flickers.
- **Seven steps against sixteen:** divide the clock that goes into Rhythm's `CLOCK` by seven, and patch that
  into `NEXT NOW`. Each place plays seven steps, then the next one starts.
- **At once** means straight away when Rhythm plays at its own tempo, and at the next edge when something is
  patched into `CLOCK`. The sound you are hearing rings on.
- **`RESET` here and `RESET` on Rhythm** do the same while nothing loops: the whole chain starts again. While a
  place loops, this one moves the loop to the first place; Rhythm's starts the loop again where it is.
- **While you choose patterns** the jacks go on working, and a trigger does not end it.
- **Click a place** at any time. The next trigger counts from it. To hear the whole chain again, click the
  place that loops.
- **With one place in the chain,** `NEXT BAR` does nothing. `NEXT NOW` and `RESET` start it again.

The jacks read a rising edge at 2 V, low again at 0.1 V, on channel 1 of a cable. A trigger reaches Rhythm one
sample later than a cable into Rhythm itself. So one that arrives on the very sample the bar ends counts for
the bar that has just begun. For 1 ms after a `RESET` the other two are not read.

### The breakout

Breakout is not in a release yet: the module browser of a released plugin does not show it.

**Breakout** takes one cable of sixteen channels and gives each channel a jack. Cable Rhythm's `SOUNDS` `OUT`
into its `IN`, and jack 1 is the bass drum, jack 2 the snare, up to jack 16, the bass tone. It works on a cable, so
it can stand anywhere in the rack, and it splits any cable: `SOUNDS` `TRIG`, `FX` `SEND`, or another maker's.

![Breakout](../design/rack-breakout-200.png)

| Jack | In or out | Carries |
|---|---|---|
| `IN` | In | The cable to take apart, up to sixteen channels |
| `OUT` 1 to 16 | Out | Jack *n*: channel *n* of the cable, unchanged. 0 V if the cable does not carry it |
| `REST` | Out | The same cable, as many channels, with the channel of every jack you patched silent |

- **Patching a jack takes nothing out of Rhythm's mix.** The sound is on the jack and in `AUDIO` too.
- **To take the patched sounds out of the mix,** cable `REST` into Rhythm's `SOUNDS` `IN`. `AUDIO` then
  carries the sounds you did not patch, and each one you patch leaves it. Unpatch the jack and the sound comes back.
  The sounds come back two samples late, all alike, so nothing is heard of it.
- **A one-channel cable** into `IN` reaches jack 1 only. The other jacks are 0 V.
- **With nothing in `IN`** every jack is 0 V, and `REST` is one silent channel. Left in `SOUNDS` `IN`, that
  silences the bass drum: take the `REST` cable out too.
- **Bypassed** (Rack's own menu), `REST` carries the whole cable, so Rhythm's whole mix comes back, and
  the jacks are 0 V.
- **While effect 13 is heard,** each hit plays as another sound, and it leaves by the jack of the sound it plays as.

It has no keys, no lights and no settings. Its right-click menu says which build it is.

## On the page

The page is at <https://kinggs.github.io/pocket-instruments/web/rhythm.html>. It needs no
install and no account. Sound starts on your first touch.

### Touch and mouse

- On a touch screen, hold one key and press another with two fingers. Nothing latches.
- With a mouse, Shift+click latches, as [above](#one-finger-a-mouse-or-a-keyboard). The
  computer keys work too.
- Drag a slider's cap to move it. Double-click or double-tap to centre it.
- Held sideways, a phone may be too short for the keys. The page then asks you to turn it
  upright. The beat plays on while it asks.

### The menu

Press `menu` at the corner of the display.

![The page's menu](../design/page-menu-open.png)

| Row | Holds |
|---|---|
| `Playing it` | A short way in |
| `Keys` | Every computer key. `?` opens it at once |
| `Beat` | `Open a beat`, `Save the beat`, the bank, `Empty`, and `Your last beat` |
| `Patterns` | Every sound's steps in the keys' place, or the keys again: [below](#the-pattern-every-sound-at-once). In a window that shows both, the row is not there |
| `Sounds` | For each sound: tap its name to hear it, its switch to change between code and sample, and `through fx` to switch it in or out of the effects. `m` opens it at once |
| `Settings` | Reduced motion: as the system asks, on, or off. [The scale](#playing-in-a-scale) slider A of sounds 15 and 16 keeps to |
| `Share` | Shares the whole beat as a link, at once |
| `Watch a PO-12 played` | Links to two videos by other people |
| `Credits` | What this is, and what it is not |

### The pattern, every sound at once

The sixteen keys show one sound's steps. The pattern shows all sixteen sounds: a row for each, sound
1 at the top, and a cell for each step. In a wide window and on a tablet it is always there, beside the
keys. On a phone the two take turns.

| You see | Means |
|---|---|
| A lit cell | That sound has a step there |
| A frame down a column | The step playing now |
| A white square in a cell, its row's name or number lit | That sound is firing. The square is green while the sound goes through an effect |
| A row with a bar under it | The chosen sound |
| Hollow cells at the end of the rows | The pattern is shorter than sixteen steps. A small mark is a step kept there, not played |

**Press a cell** to turn that step on, and again to turn it off. Write mode can be on or off. The cell's
sound becomes the chosen sound, and the step keeps that sound's own slider positions. Stopped, you hear
the sound once, on or off; playing, you hear the step when its turn comes. A finger, a mouse and a pen
all do the same, at every size.

- A latched key stays latched. So with `write` latched you can move a slider, press cells and move the
  slider again.
- While a slider's movement is being recorded, a cell of another sound ends the recording. Move the
  slider again to record into the new sound.

#### On a phone, or in a smaller window

The display has two words, **`keys`** and **`steps`**, and the lit one is what you see. **Tap them** and
the other takes its place. All of the display does it but `menu`, so you need not aim. The `` ` `` key does
it too, and is drawn beside the words when you have a mouse or have pressed a computer key. The steps bring
[the chain line](#the-chain-line) with them, so the sliders and the seven function keys are smaller while they are up.

![The steps in the keys' place on a phone, the chain line under them](../design/page-patterns-phone.png)

While the steps are up:

- The display names the chosen sound, as `sound 2`. While an effect is heard, the effect's number has
  that place.
- Hold `sound`, `pattern`, `bpm` or `fx` and the sixteen keys come back for as long as you hold it. So
  you can choose a sound, a pattern or a volume, or play an effect. Let go and the steps return. A
  key latched with Shift keeps the keys until the latch lets go, and so does `pattern` while it is on.
- `write`, `function` and `play` leave the steps up.

While the page asks you to turn the phone, there are no steps to see.

#### On a tablet, or in a wide window

The keys and the steps stand side by side, and there is nothing to open or close.

- **A tablet,** or any window from 768 pixels wide and 682 high: the display across the top, the keys and
  the steps, the chain line, then the sliders and the function keys. Each row of steps has its sound's
  name, or its number where a name does not fit.
- **From 1280 pixels wide and 418 high** all of it is in one line, the steps as tall as the keys. In a larger
  window it grows, up to twice the size.

![The steps in line with the instrument in a wide window](../design/page-patterns-beside.png)

**Press a row's name** and that sound plays and becomes the chosen one, as `sound` and its key do.

#### The chain line

The chain line is a place for each pattern in the chain, up to sixteen, with its number. On a tablet and in a wide
window it is always in sight. On a phone it is there with the steps, so tap `steps` in the display; with the keys up,
the display says which place plays (`2/4`, where it has room) and what loops.
The place playing has an ochre frame. Everything below works while the beat plays, and nothing you do
here starts it over.

| To do this | Press |
|---|---|
| Add patterns to the end | `+`, then each pattern you want, then `done`. With sixteen in the chain there is no `+` |
| Loop one place | Tap it. The others go dark. Tap it again and the whole chain plays |
| Loop several | Drag from the first to the last. A drag over the whole chain, or over the places that loop already, plays the whole chain |
| Take a place out | Tap `remove`: the looped place or places, or the last one if none is looped. The pattern itself is kept, and one place always stays |
| Clear the chain | Hold `remove`. After a quarter of a second it turns red; at three quarters the chain is the pattern playing, alone. Every pattern is kept. Let go while it is red and nothing happens |
| Copy a pattern | `copy`, then where the copy goes. It copies the looped place's pattern, the first of several, or the one playing if none is looped |
| Copy from any place | Hold the place for half a second. Lift your finger, and press where the copy goes |
| Start a new chain | `pattern`, the patterns in order, then `done` |

- **A loop or a new chain waits for the end of the bar.** Until then the place that plays next flickers.
- **A pattern you add ends a loop,** so that you hear it when its turn comes. `+` alone does not.
- A chain of one place cannot be looped.
- A loop is not saved with the beat: a beat you open again plays its whole chain.

##### Choosing on the page

After `pattern`, `+` or `copy`, **the chain line is the patterns 1 to 16, and so are the sixteen keys.** Press a
number on either: they do the same, and no key makes a sound. On a phone with the keys up there is no line: `pattern`
and the keys do it all, and `pattern` again finishes.

| You see | Means |
|---|---|
| A lit number | This pattern has something in it |
| An ochre frame on the line, a flickering key | The pattern playing |
| A small square in the corner | This pattern is in the chain |
| `copy` | The pattern being copied. Press it to cancel |
| A light frame, and `free` | The next empty pattern |
| Red, and `again` | This pattern is in use. Press it again to replace it |

- **`pattern` stays on after a tap.** Press the patterns, then `pattern` again or `done`. Or hold it, press them
  and let go. Held for half a second with nothing pressed, it also lets go.
- **`done` is the `copy` key** while you add. It finishes, and so does `esc`.
- **`remove` takes the last place out** while you add, and you go on adding. The sixteenth pattern does not end it.
- **A copy joins the end of the chain,** if the pattern is not in the chain already and there is a place left.
- `esc`, or `copy` again, drops a copy.
- `play` and `write` leave you choosing, so you can start and stop as you add. `sound`, `bpm`, `function`, `fx`,
  `menu` and a press on the words `keys` and `steps` finish it, or drop a copy.
- With `function` or `write` already held, `pattern` [clears or copies](#copy-and-clear) as ever.

**The display says what to press next,** over the top of the weave, and what your last press did: `press to add,
then done`, or `copied 1 to 5 and added it`. The step marks stay in sight, so you see the bar's end coming.
Where a number has no room for a word, on a narrow phone or in a wide window, the keys have it.

![Pattern held on a phone: the keys and the chain line are both the patterns, and the display says what to press](../design/page-patterns-held.png)

`esc` goes one step back at a time: it finishes choosing, or drops a copy, then lets a latched key go, then
brings the keys back where the steps have their place.

### Your beat is kept in the browser

The page keeps your beat, your sound choices and your sliders in this browser's own storage.
Come back and they are there. A private window keeps nothing.

`Save the beat` downloads it as a `.beat` file, to keep it for good or to move it.

When a beat from the bank, `Empty` or a link replaces yours, the page keeps yours once.
`Your last beat`, in `Beat`, brings it back. It holds one beat: the next load replaces it.
`Open a beat` asks before it replaces yours and does not keep it, so save first.

### Share

`Share` makes a link that carries the whole beat. Where the browser has a share sheet, it
opens. If not, the link is copied to the clipboard. If that fails too, the page shows the link
to copy by hand.

When you open a link and the page already holds a beat of yours, it asks: `Open it`,
`Keep mine`, or `Save yours as a file first`. On a page that holds no beat yet, the link's beat
opens at once.

### Install it

The page can be installed from the browser's menu: `Install app` or `Add to Home screen`. It
then opens full screen like an app. After one visit the page also loads and plays with no
network.

## In a terminal

The terminal program is `pocket-instruments`, for Linux. It opens on a menu of instruments.
`pocket-instruments rhythm` goes straight in.

### The keys

The keys are the computer keys in [the table above](#one-finger-a-mouse-or-a-keyboard), and
these:

| Key | Does |
|---|---|
| `:` | Opens a command line, and a list of what it can do |
| `esc` | Lets go of what is held, latched or half done, a step at a time. With nothing to let go of, it opens the same list as `:`. Again closes it |
| `Ctrl+Q` | Quits, from anywhere |

The key on each drawn key is the one you press: the fifth key shows `q`, not 5.

### Hold or tap

A terminal may or may not tell a program when a key comes up. Rhythm works either way, and
chooses by itself.

**Hold mode** is used where the terminal reports key-up: foot, kitty, Ghostty and WezTerm among
them. Keys are held as on the other hosts. Shift and a function key latches it. `8` needs no Shift: tap it
and `pattern` stays on until you press `8` again.

**Tap mode** is used everywhere else, tmux included. The footer shows `tap`. In tap mode:

| Tap | Does |
|---|---|
| A grid key | A press and release at once |
| `7` `9` `u` `i` | Latches `sound`, `bpm`, `function` or `fx`. Tap it again to let go |
| A grid key, with `fx` latched | Starts that effect. Tap it again to stop it. Tap another key to switch to that effect |
| `8`, a grid key, `8` | Chooses a pattern |
| `8`, the grid keys in order, `8` | Makes a chain of those patterns |
| `8`, `p`, a grid key, `8` | Copies the pattern playing, and leaves the chain as it is |
| `u`, then `8` | Clears the pattern |
| `p`, then `t` `g` `y` `h`, while playing | Records each move into the next step that arrives. `p` again turns write mode off |
| Shift+`p`, then `t` `g` `y` `h`, while playing | Records the slider into every step that arrives. Shift+`p` again, or `esc`, ends it |
| `esc` | Lets everything go. With nothing to let go of, it opens the list |

`--keys hold` and `--keys tap` force either mode.

In a terminal that does not report key places, Shift with a number key is read as on a US
keyboard layout.

### The display

While `sound`, `bpm` or `fx` is held or latched, the display lists what each grid key now means: the
sixteen sounds, the volume levels, or the sixteen effects. `pattern` covers nothing: the grid keys and
[the chain line](#the-chain-line) show the sixteen patterns.

The status line shows the pattern playing, the chain's place, the pattern that waits, the step
and the tempo.

### The pattern in the terminal

The sixteen keys show one sound's steps. The pattern shows all sixteen sounds. Press the backquote key,
`` ` ``, under Esc and left of `1`, and it takes the weave's place across the top. Press it again and the
weave is back. The bottom line of the screen names the key.
Nothing else moves: the keys, the sliders and the function keys stay lit and work as they always do.

Two words at the top, `keys` and `steps`, say which side you are in: `steps` is lit while the cursor
below is up, and a red edge stands beside the steps.

![The pattern across the top, with the keys, the sliders and the function keys below](../design/term-pattern-display.svg)

Each column is a step, under the letter of the key that plays it. Each line holds two sounds: the
upper half of the line is the first number's, the lower half the second's.

| You see | Means |
|---|---|
| A lit block | That sound has a step there |
| A step with a bright white centre | That sound is firing. The centre is green when it goes through the effect you hear |
| A lit letter, with its column lighter | The step playing now |
| A red number | The chosen sound |
| A white number | A sound that is firing |
| No columns at the end | The pattern is shorter than sixteen steps. A small mark is a step kept there, not played |

**Write in it with the arrows and space.** Press an arrow key and a cursor stands on a cell, on the
chosen sound's row. If the weave is up, the pattern comes up with it. Then:

| Press | Does |
|---|---|
| `←` `→` | A step left or right, as far as the pattern is long |
| `↑` `↓` | A sound up or down. Down from sound 16 is [the chain line](#the-chain-line) |
| Space | Turns that step on or off, with write mode on or off. Its sound becomes the chosen sound. Stopped, you hear it once; playing, it is silent |
| `o` | Plays and stops. Space is the cell's while the cursor is there |
| `esc` | Puts the cursor away, and space plays and stops again |
| `` ` `` | Puts the pattern away, and the cursor with it |

![The cursor on the open hat's step 7, which is off](../design/term-cursor-display.svg)

The cursor is the two red marks either side of the cell. Every other key does what it always does: `7`
with a key chooses a sound, and with write mode on a grid key writes a step of the chosen sound,
wherever the cursor is.

Hold or latch `sound`, `bpm`, `function` or `fx` and the display lists what the keys now
mean; let go and the pattern returns. While the list covers the cursor, the arrows do nothing and space
plays and stops.

#### The chain line

The line under the pattern, and under the weave, is the chain: a place for each pattern in it, in the
order they play. A lit place plays, and the ochre one is playing now. What you change while playing lands at
the end of the bar: until then the place that plays next flickers. A new chain that waits stands there in
place of the old one, and the top line says what still plays.

![The chain 1 2 3, the first playing and the cursor on the second](../design/term-chain-display.svg)

Move the cursor down past sound 16 to reach it, along it with `←` and `→`, and back with `↑`.

| Space on | Does |
|---|---|
| A place | Loops it, and the others go dark. Space on it again plays the whole chain |
| `+` | The keys add to the chain: see below |
| `copy` | The next key is where a copy goes: see below |
| `remove` | Takes the looped places out of the chain, or the last place if none is looped. The patterns are kept, and one place always stays |

While you choose patterns, the line and the grid keys are both patterns 1 to 16, and pressing them makes no sound. A
lit one has steps in it, a small square marks one that is in the chain, and an ochre frame the one playing. Press a grid
key, or move the cursor to a number and press space. Words on the screen say what to do next: on the bottom line, or
at 150 columns beside `copy` and `remove`.

![Adding to the chain: the line shows the sixteen patterns, and the word copy reads done](../design/term-chain-adding.svg)

| To | Press |
|---|---|
| Make a new chain | `8`, the patterns in order, then `8`. Or hold `8` meanwhile, in hold mode |
| Add to the chain | Space on `+`, the patterns, then space. The cursor is on `done` for you. A loop ends when you add |
| Copy a pattern | Space on `copy`, then where it goes. It copies the looped place's pattern, or the one playing, and adds the copy to the end of the chain. The next empty pattern has a light frame. A used one asks first: press it again to replace it |
| Copy any place | In hold mode, hold space on it for half a second, let go, and press where it goes. In tap mode, loop the place and use `copy` |
| Loop several places | Hold Shift and press `←` or `→` from one to the other. Let go of Shift and they loop; in tap mode, press space. The whole chain, or the places that loop already, plays the whole chain |
| Clear the chain | In hold mode, hold space on `remove` until it clears. The chain is then the pattern playing, and every pattern is kept. In tap mode, press `8`, the key of the pattern playing, and `8` |

`esc`, or `8` again, finishes a new chain or an addition, and `esc` cancels a copy. So does pressing the pattern
being copied. Moving the cursor, playing, stopping and writing steps end none of them.

A loop is not saved with the beat. It goes on through stop and play, and a new chain ends it.

**In a terminal 150 columns wide or more,** and 24 rows or more, the pattern stands beside the
instrument, a line for each sound, and the weave stays. It is always there; `` ` `` puts
the cursor in it, and takes it out again. The chain line is under it, with `copy` and `remove` one line
further down, beside words that say where the cursor is.

![The instrument with the pattern beside it](../design/term-pattern-beside.svg)

The pocket screen has no room for the pattern or the chain line, and says so when you press `` ` `` or an arrow.
There `8` and the grid keys make a chain: it is spelled in the second row, and the words are at the bottom.

### Commands

Press `:`, or `esc` when nothing is held, latched or half done, and type a command, then enter. `esc` closes
the line.

![The terminal with the command line open: the list of what it can do, over the keys](../design/term-colon-list.svg)

| Command | Does |
|---|---|
| `:w` or `:save` | Saves the beat. With a file name, saves to that file |
| `:e FILE` or `:open FILE` | Opens a beat file. It replaces the beat |
| `:e LINK` or `:open LINK` | Opens the beat in a link |
| `:link` | Shows the beat's link to select and copy, and offers it to the terminal's clipboard |
| `:bank` or `:b` | Lists the bank. `:bank 3` loads its third beat |
| `:new` | The empty beat |
| `:wq` or `:x` | Saves and leaves |
| `:q` or `:quit` | Leaves |

A single letter on the command line shows one row of the list: `p` playing it, `k` the keys,
`b` the bank, `s` the sounds, `t` the settings and the scale, `l` the link, `v` two videos, `q` leaving.

**The sounds sheet** opens with `m`. A grid key switches its sound between code and sample and
plays it. Shift and a grid key switches the sound in or out of the effects. `esc` or `m`
closes it.

### Your beat is kept in a file

The terminal saves your beat by itself, to `~/.local/share/pocket-instruments/rhythm.beat`, and
opens it the next time. `--beat FILE` uses another file. The first time, with no file there, it
opens on the Amen Break.

When `:bank`, `:new` or a link replaces your beat, the terminal first writes yours to
`rhythm.previous.beat` beside it. `:e` with that file's path opens it again.

### Size and colour

| The terminal is | Rhythm draws |
|---|---|
| 150 by 24 or larger | The main screen, with the pattern beside it |
| 80 by 24 or larger | The main screen |
| 48 by 10 up to 79 by 23 | The pocket screen. `--pocket` forces it |
| Smaller | One line that asks for 48 by 10. The sound goes on |

Rhythm draws in full colour where the terminal says it has it (`COLORTERM` set to `truecolor`
or `24bit`). Elsewhere it draws with no colour, using normal, bold and reversed text. Every
light can still be told apart. `--color` forces colour, and `--no-color` or `NO_COLOR` turns it
off.

`--reduced-motion` makes the weave move in steps. `--audio none` runs silent.
`pocket-instruments --help` lists every option and the settings file.

## How it differs from the hardware

Rhythm follows the hardware's way of playing. These are the places it differs, on purpose or
for now.

**Different on purpose:**

| Rhythm | Why |
|---|---|
| Sliders where the hardware has knobs | The look is our own |
| Our own sixteen sounds, in the same roles on the same keys | Nothing is sampled from the hardware |
| Each sound can play a public-domain sample instead | A choice the hardware does not have |
| Each sound has a switch for going through the effects | So one sound can stay clean. With every switch on, the effects reach everything |
| A step's sliders change only by writing the step again, or by recording a slider's movement | The simple rule first |
| Each sound keeps its own slider positions, and the sliders go to them when you choose it | A drawn slider can move by itself. A knob cannot |
| Write mode records a slider you move, with nothing held. Letting the slider go ends it | A mouse cannot hold `write` and drag |
| A thin line on each slider shows what the chosen sound was last played with | A drawn slider can show it |
| A sound firing and the step playing are two lights | The hardware flashes one key for both |
| The display names the pattern, the chain's place and the pattern that waits | A screen can say it |
| While `bpm` is held the grid shows the volume | Lit keys can say it |
| Shift latches a key | A mouse is one finger |
| A beat saves as text and travels in a link | Software can |
| In Rack: jacks for every sound's trigger, audio and sliders, and for every effect | Rack has cables |
| In Rack: `RESET` restarts the chain | Rack has a reset jack |
| No sync modes, clock, alarm or battery functions | Those are the hardware's business |
| Effects 9, 10, 15 and 16 are our own designs under the hardware's key roles | What the hardware does there is not settled |

**Not built yet:**

- Recording live: holding `write` and playing keys while the beat runs.
- Repeating a step within itself.

## Where this is specified

This manual is written for players. The design documents say why each thing is as it is:

- What each press does: [docs/WORKFLOW.md](../docs/WORKFLOW.md)
- The sounds: [docs/VOICES.md](../docs/VOICES.md)
- The engine, the effects, the jacks and the patterns: [docs/ENGINE.md](../docs/ENGINE.md)
- The beat file, the bank and the link: [docs/BEAT.md](../docs/BEAT.md),
  [docs/BANK.md](../docs/BANK.md), [docs/LINK.md](../docs/LINK.md)
- The terminal: [docs/TERMINAL.md](../docs/TERMINAL.md)
- What a Rack module of ours is held to: [docs/RACK-RULES.md](../docs/RACK-RULES.md)
- Credits and licences: [CREDITS.md](../CREDITS.md)

Rhythm is free and open source, under the MIT licence. It is not affiliated with or endorsed by
Teenage Engineering.
