# Decisions

Append only. A decision is never edited away: it is superseded by a later one that says why.
States: `decided` (the owner chose it) · `proposed` (the reviewer's assumption, not yet put to
the owner) · `open` · `superseded by Dn`.

**Since D124 (2026-11-26):** "the owner" in an entry written before D124 means Kenny, the maintainer. Those entries are not rewritten.

**D197 on: a file each, in [`decisions/`](decisions/README.md), with its open questions and answers. A pull request opened after 2026-12-29 adds nothing here (D197).**

Evidence lives in `REVIEW.md` (F-numbers) and `REFERENCES.md` (R-numbers).

## From the brief (v0.1), and where each stands

| ID | Decision in the brief | State after Review 1 |
|---|---|---|
| D1 | Near-replica form factor and UI philosophy | **Superseded by D11.** The interaction philosophy survives; the replica look does not |
| D2 | Prove one shared Rust engine early | Stands. Sharpened by D13 and D15 |
| D3 | Start with a simple sequencer or controller; original synthesis later | **Superseded by D12.** A sequencer with original sound first; no controller |
| D4 | Visually PO-like from the first prototype | **Superseded by D11 and D15.** Nothing visual before P3; the look is our own |
| D5 | Share DSP selectively | Stands as a hypothesis. P7 tests it |
| D6 | Browser is a virtual tabletop, not a modular rack | Stands |
| D7 | Explicit credit to Teenage Engineering, genuine purchase links, no affiliate links | Stands |
| D8 | Free and permissively licensed, ideally MIT | Stands. MIT is allowed for a free Rack plugin (R1) |
| D9 | Optional Rack expanders | Deferred. See D16 |
| D10 | First instrument and top-jack roles | **Resolved by D12** |

## Decisions since

### D11 — Our own look, in the calculator format; ask Teenage Engineering once there is a mockup
**2026-11-18 · decided (owner) · supersedes D1, D4**

The instruments get an original visual identity in the same format: a small portrait board, a
grid of keys, two knobs, a lively display. The inspiration is credited in words (D7). Once a
real mockup exists, it is shown to Teenage Engineering with a request for their view; a yes
could move the design closer to the original.

Why: VCV's Library forbids cloning a panel design or component layout without the owner's
permission (F1, R1, R2); Teenage Engineering holds live design patents and the POCKET OPERATOR
mark (F2, R4 to R7); every Rack precedent the brief cited had permission (F3).

Not chosen: a near-replica shipped outside the Library (carries the full risk and loses the
Library); asking before any mockup (stalls visual work on an answer that may never come);
never asking (gives up a possible blessing).

### D12 — The first instrument is a tiny rhythm machine
**2026-11-18 · decided (owner) · supersedes D3, resolves D10**

Sixteen steps, two to four synthesised drum sounds, hold a sound and tap steps. In Rack: CLOCK
in on the left jack, AUDIO out on the right. It is built after the headless proofs (D15).

Why: it makes sound on its own in both hosts, fits the two-jack shape, and exercises clocking,
editing while playing, saved state and shared sound. Pocket Keys tested none of those (F6, F9).

Not chosen: a clocked melodic sequencer (four jacks, no shared sound); Pocket Keys.

### D13 — Rust, with kill criteria
**2026-11-18 · decided (owner) · sharpens D2**

The core starts in Rust. Fixtures stay language-neutral. If P3 (it runs in Rack) or P5 (it
ships) fails, the core is re-implemented in C++ against the same fixtures and compiled to
WebAssembly with Emscripten. A third trigger: two build sessions spent on P1 to P3 without a
pass.

Why: Rust fits the core best, and all its risk is in distribution, which is unproven (F5,
R12 to R16a).

### D14 — Incubate in public
**2026-11-18 · decided (owner)**

The folder is committed and pushed to the public sidequests repo, brief and review included.

Why: the project is meant to be open, nothing infringing is being built, and the record shows
the brief's "near-replica" intent being corrected (F4). The alternative was a private repo now.

### D15 — Headless proofs before anything visual
**2026-11-18 · decided (owner, with D12) · sharpens D2**

P1 to P4 run with no panel and no artwork. The first instrument's look starts after P3.

Why: the engine's risks do not depend on the look, and the look has its own gate (P9).

### D16 — Rack jacks under the instrument before any expander
**2026-11-18 · proposed · defers D9**

If a Pocket Operator is about 60 by 104 mm ⚠ (measure it), a 12 HP panel holds one near
life-size with about 24 mm spare. Extra Rack jacks go in a row there. An expander waits until
an instrument needs more than that row.

Why: expanders need adjacency and add a sample of latency per hop (F9, R18).

### D17 — Engine interface principles
**2026-11-18 · proposed · to be tested by P2 and P6**

The seven principles in `REVIEW.md` F7: the instrument never owns the transport; time is
integers; inputs are timestamped commands; outputs are a fixed event buffer; the caller owns
the memory; one C ABI for both hosts; state leaves as a versioned snapshot.

### D18 — Browser build: plain web code, raw WebAssembly, one worklet
**2026-11-18 · proposed · changes the brief's §9 (React, Vite)**

No React or Vite. Raw `wasm32-unknown-unknown` exports with no generated glue. Message passing
between UI and audio, no shared memory. One AudioWorklet and one WASM instance for the whole
table. Phone and touch first.

Why: F10, R19 to R21. Fewer dependencies for contributors; no cross-origin isolation needed on
GitHub Pages.

### D19 — Open about the intent; ask permission; never commercial
**2026-11-18 · decided (owner) · confirms D7, D8, D14**

The project says plainly what it is: an homage to instruments we admire. Nothing about the
inspiration is hidden, permission is asked for, and nothing is ever sold. The owner was told
that naming the patents in a public repo is evidence of knowing about them, and accepts that.

Before asking Teenage Engineering, there must be something good to show them: the tiny rhythm
machine (D12), playable from a link, with its own look (D11, D20). "The worst they can say is
no."

Reviewer's note: being free and credited shapes how a rights holder responds; it does not
remove patent or trademark exposure. The realistic worst case for an open, non-commercial
project that asks first is a request to change or stop.

### D20 — What "our own look" must avoid, from the patent drawings
**2026-11-18 · proposed (the reviewer's reading of the drawings, not a lawyer's) · narrows D11**

The drawings (R4, R5, R6) claim three things. Our design stays clear of each:

1. **The board and key arrangement** (R5, the broad one: display and hanger are not part of
   it). A rounded portrait board carrying a top row of three keys and two knobs above a
   five-by-four grid of exposed tact switches. So: not that arrangement, not that outline, not
   bare tact switches as the key style.
2. **The whole object** (R4): add the hanger, the pin-row display and the side battery clips.
   No hanger tab, no pin rows, no clips, not even as decoration.
3. **The display artwork** (R6 and its continuations): the cartoon scenes. All animation is
   our own, in a style of our own.

What stays free, because it is function and not appearance: sixteen steps as a four-by-four
grid, two knobs, a small animated display, sound and pattern keys, the workflow.

Consequence for D11: "the same format" was too loose. The design brief for the look is "a
sixteen-step pocket instrument that could not be mistaken for the original at a glance". The
Rack panel helps: it is a 128.5 mm strip with its own proportions, not a hanging card.

Why proposed: a design patent is judged on the overall impression to an ordinary observer.
Where that line falls for a real mockup is the lawyer's question in O7 and Teenage
Engineering's in D19.

### D21 — The layout: three blocks, left to right
**2026-11-18 · decided (owner) · applies D20, realises D11**

A wider module, read left to right:

1. **The grid.** Four by four keys, one to sixteen. The keys themselves glow; there is no
   separate little LED beside a key.
2. A divider.
3. **Two sliders**, in place of the two knobs.
4. A divider.
5. **The function keys**, in two rows: sound, pattern, bpm above; function, fx, play, write
   below. The first three in clearly different colours.

The owner designs the look in Claude Design. The export goes in `pocket-instruments/design/`.
Design work may run alongside the engine proofs; D15 still holds for building anything.

Why: it keeps the flow of the original (the same keys, the same names, the same combinations)
and gives up its appearance: a different outline, a different arrangement, sliders for knobs,
lit keys for tact switches. Each of those is a point on D20's avoid list.

Reviewer's notes, for the design:

- **Width.** At a 12 mm key pitch the three blocks come to roughly 120 mm, about 24 HP ⚠
  (estimate). The panel is 128.5 mm tall and the grid uses under half of it, so the display
  can run across the top and the Rack jacks along the bottom (D16).
- **The same three blocks should stack on a phone.** Side by side they do not fit a portrait
  screen. Design them as blocks that sit in a row in Rack and in a column in the browser (O9).
- **Sliders are better than knobs on a touch screen**, and Rack has lit sliders. They are
  absolute controls, as the hardware's knobs are ⚠ (check on the PO-12).
- **Glowing keys can carry more than the hardware's LEDs:** the playing step, the steps set
  for the selected sound, a held or latched modifier. That last one matters for O8.

### D22 — It teaches the workflow, so the workflow is the thing kept faithful
**2026-11-18 · decided (owner) · promotes the brief's education goal; sharpens D11, D19**

The instruments are *inspired by* the originals and meant to let someone *learn* how they are
played. The look is ours; the workflow stays really close: the same key names, the same
combinations, the same order of doing things, so that what is learned here carries over to
the hardware.

Why: it is the honest description of the project, it is what makes it worth showing Teenage
Engineering (it sends people towards the real thing), and workflow is function, which is free
to follow (D20).

Consequence: P8 (it feels like the real thing) becomes a gate for the showpiece, not a
nicety. Every deliberate difference from the hardware is listed and explained.

### D23 — Combinations with one pointer: function keys latch
**2026-11-19 · decided (owner) · answers O8**

In Rack, a click on a function key latches it and it glows, until the next grid press or a
second click. The phone browser uses real multi-touch and does not latch.

Proposed alongside, not yet decided: the keys can also be driven from a computer keyboard and
from MIDI, so combinations can be held for real.

- Every key and slider is an ordinary Rack parameter, so Rack's own MIDI mapping reaches them
  with no code of ours ⚠ (check what it maps: controllers only, or notes too).
- Computer keys while the pointer is over the module: a four-by-four block of the keyboard
  for the grid, a row for the function keys. Keyboards report several held keys at once.
- In the browser: the same keyboard block; Web MIDI where the browser has it ⚠ (not on every
  phone browser).
- None of this touches the core. It only ever sees key-down and key-up commands (D17), so
  mapping is each host's own business.

### D24 — The time base, and swing on an external clock
**2026-11-19 · decided (owner) · answers O4 · applies D17**

A step is a sixteenth note of 96 ticks. In Rack one clock edge is one step. The clock layer
turns frames into ticks; the sequencer sees only ticks. On an external clock, tick 0 is the
edge and the rest are interpolated from the gap between the last two edges; an early edge
flushes the ticks not yet reached, a late one holds. Swing delays odd steps of the grid, not
of the pattern. The full rules are `ENGINE.md` §2 to §5.

Why: every tick is emitted once and in order whatever the host does, so the trace cannot
differ between hosts, sample rates or block sizes. A model of the rules gave one trace across
both clock sources at three sample rates before any engine existed (`fixtures/README.md`).

Not chosen: following the hardware's sync pulse (its rate is not published, R23, and Rack
clocks send one edge a step); dropping unreached ticks (a clock that speeds up would lose
notes); swing by pattern step (it would leave the beat when the length is odd).

### D25 — Saved state is a versioned binary snapshot each host wraps
**2026-11-19 · decided (owner) · answers O5 · applies D17**

The core writes and reads a 100-byte block with a version, a kind and a checksum. Rack stores
it as text inside the patch; the browser the same in its storage. It holds the pattern,
length, swing, tempo and seed, and not the playhead. Layout: `ENGINE.md` §8.

Why: one writer and one reader cannot drift, and the core stays free of an allocator and a
JSON parser. Not chosen: a readable format both hosts write (two writers, and a parser in the
audio code). A readable export can be a tool later.

### D26 — Two families of command: edits now, keys with the instrument
**2026-11-19 · decided (owner) · applies D17, D22, D23**

The core takes edits (set a step, a probability, the swing, the length) and, later, keys
(key down, key up, slider). The workflow inside the core will turn keys into edits. The proofs
P1 to P4 use edits only. Key numbers are fixed now; they do nothing in ABI 1.

Why: the workflow is not confirmed on the hardware (`WORKFLOW.md`), and the sequencer's
fixtures should not move when it is. ABI 1 is sized for the tiny rhythm machine: four tracks,
sixteen steps, one pattern. More is a new snapshot version, not a redesign.

### D27 — The owner's rulings on D17, D18 and D20
**2026-11-19 · decided (owner)**

- **D17 is decided**, as written out in `ENGINE.md`. P2 and P6 still test it; a failed proof
  reopens it.
- **D18 is decided**: plain web code, raw WebAssembly, one worklet, messages, phone first.
- **D20 is decided** as the brief for the look. It remains the reviewer's reading of the
  drawings; O7 and D19 still have the last word at P9.
- **D16 stays proposed.** It waits for the measurements (`WORKFLOW.md`, question 11). D21
  already puts the Rack jacks along the bottom of a wider panel, so no expander is planned.

### D28 — Computer keys in both hosts; no MIDI code of ours
**2026-11-19 · decided (owner) · settles D23's proposal**

Beside the latch, the keys answer to the computer keyboard: a four-by-four block for the grid
and a row for the function keys, in Rack while the pointer is over the module and in the
browser. MIDI is whatever Rack's own mapping gives: controllers reach every key and slider,
notes do not (R24). No MIDI input of our own and no Web MIDI until someone asks.

Why: it lets combinations be held for real at no cost to the core, which only sees key-down
and key-up. ⚠ Rack reports key presses and releases under the pointer (R25); whether it
reports several held at once is to be tried at P8. The key positions wait on `WORKFLOW.md`,
question 10.

### D29 — The workflow is confirmed as we go, not up front
**2026-11-19 · decided (owner) · changes how D22 is reached**

The hour with the PO-12 is not happening before the build. `WORKFLOW.md` is built from as it
stands, from the published guide (R23). Each mismatch the owner notices against the hardware
goes into its differences table, marked deliberate or to fix. P8 still gates the showpiece.

Why: the owner's time. D26 makes it cheap: the proofs and the sequencer use edits only, so a
wrong guess about a key press costs a change in the workflow layer and no fixture.

The cost, stated: the eleven questions in `WORKFLOW.md` are now guesses until someone trips
on them. Where the instrument must pick one before then, it picks the plainest reading and
marks it ⚠ in the table.

Consequence for D16: the panel is taken as 24 HP with the jacks along the bottom (D21), as
the design prompt says (`design/PROMPT.md`). It no longer waits on a measurement.

### D30 — Sixteen tracks from the start
**2026-11-19 · decided (owner) · answers O11 · supersedes the "two to four sounds" in D12 and the size in D26**

The engine has sixteen tracks, one for each grid key: key *n* plays track *n*. Voices are
filled in a few at a time; a track without a voice sequences and lights but is silent.

Why: on the hardware each key is its own sound (R26, R27, R30). Four sounds would leave
twelve dead keys and nothing to learn about which key is which drum (D22). Sequencing sixteen
tracks costs a constant and 216 bytes of snapshot; the three fixtures are unchanged. The cost
is in the voices, and those can arrive one by one.

What stays from D12: it is still a tiny rhythm machine first: one pattern, no chains, no
effects, built after the headless proofs.

### D31 — Our own sixteen sounds, in the hardware's roles
**2026-11-19 · decided (owner) · applies D22 and README rule 6**

The sixteen voices take the same roles in the same key order as the hardware (bass drum on 1,
snare on 2, and so on), and aim to be close in character. They are synthesised by us from
the recipes in `VOICES.md`. Nothing is sampled, from the hardware or from anyone's recording
of it. The judge of "close enough" is the owner's ear at P8.

Why: the role on each key is workflow, which D22 keeps faithful; a recording is material,
which rule 6 keeps out. Open-source emulations were read for behaviour and their samples
measured for rough starting values, outside the repo (R30). ⚠ Those samples' origin is not
stated; nothing of them is here but a few rounded numbers.

Reviewer's note: "close in character" is a judgment, like the look. Sound-alike synthesis of
ordinary drum types is common practice; it is still worth letting Teenage Engineering hear it
when they are shown the showpiece (D19).

### D32 — Voices may be public-domain samples, one manifest line each
**2026-11-19 · proposed (the owner asked for it; the choices are not made) · would supersede "nothing is sampled" in D31** · carried out: the choices by D35, the per-key switch by D50 (2026-11-20)

A voice is either a CC0 sample or a recipe, chosen per key by ear. The first source is Sonic
Pi's bundled set (R31). Each file used is listed with its origin and author. Samples are data
the host loads and hands to the core. Nothing from the hardware, and nothing whose licence or
origin is unstated (so nothing from R30). Detail and candidates: `VOICES.md`.

Why: a good known kick is better than a first-attempt synthesised one, and sample playback is
exactly repeatable across hosts. Cost: half a megabyte of assets, and a sound further from
the hardware's synthetic character.

### D33 — Individual outputs: sixteen channels on one jack first, an expander later
**2026-11-19 · proposed · extends D16 · the owner raised it**

In Rack every track has a trigger out and an audio out. First as two sixteen-channel jacks on
the main panel (TRIGGERS, VOICES); later an expander with a jack per sound, where a patched
audio jack takes that sound out of the mix. The core already emits what triggers need; for
audio, P7 must render per track. Detail: `VOICES.md`.

### D34 — Any key can take the player's own sample; browsing Freesound inside the instrument is parked
**2026-11-19 · proposed · extends D32 · the owner raised it**

Each of the sixteen keys can be given a sound file by the player: a file picker in the
browser, the module's menu in Rack. Where the file comes from is the player's business;
Freesound is one click away in another tab. The instrument ships with a good default bank
(D32) so nobody has to.

Parked, not refused: searching and auditioning Freesound from inside the interface.

Why the first is cheap: D32 already has the host loading samples and handing them to the
core. A player's file is the same path with a different source. The new work is in each
host: decoding, and remembering which file is on which key.

Why the second is parked:

- Freesound's API needs a credential for every search and preview, and a signed-in user
  (OAuth2) to download an original file (R32). A page on GitHub Pages cannot keep a
  credential secret, and this project has no server.
- It is a second product: search, audition, licence filter, attribution, rate limits, and
  what to do offline. None of it teaches the workflow (D22).
- In Rack, a module that calls the network is unusual; a file from disk is what players expect.
- Licences vary by sound. A beat shared from a link would carry sounds that need credit, or
  that may not be shared at all.

What it costs to keep the door open: nothing. If it is ever built, it is a panel in the
browser host that ends by handing a decoded sound to the same loader.

Open inside this: a shared link to a beat cannot carry the player's own samples. It would
fall back to the default bank, and say so.

### D35 — The starter pack: sixteen public-domain samples, chosen and committed
**2026-11-19 · decided (owner asked for one pack to start from) · decides D32 · amends D31**

`samples/` holds one sound for each key, all from Sonic Pi's CC0 set (R31), with a manifest
of origin and author and a page to hear them on. D31's "nothing is sampled" is withdrawn;
its other half stands: nothing from the hardware or a recording of it.

Why one pack and not a choice: the owner looked at Freesound and found too much. A default
that is good enough beats a catalogue. Any row can be swapped later by ear.

Three things about this pack that are stand-ins, said plainly: key 9 is a finger snap (the
set has no clap); keys 15 and 16 are single tones that slider A will have to tune; and the
picks were made by measurement, not by listening.

### D36 — The look is Loom: dark, high contrast, two lights to a key
**2026-11-19 · decided (owner) · carries out D21; answers O9**

The owner chose direction B, Loom, from three drawn in Claude Design to `design/PROMPT.md`,
and asked for it to be dark, high contrast and easy to read with weak eyes. The record is
`design/DESIGN.md`: the tokens, the key states, the panel in mm and the phone layout.

Each key has two lights. The field (the whole face) means something is here; the frame (a
band round the edge) means the playhead is here; white means the key is sounding. No state
depends on hue. The owner kept three grid states the prompt did not ask for: other sound,
chosen and queued.

Why Loom: the owner prefers dark designs. Why two lights: D21 put more on a glowing key than
one lamp can say, and shape survives colour blindness where a second hue does not.

It departs from the prompt in three places, each listed with its reason in `DESIGN.md`:
function keys at 10 mm pitch, labels running up tall keys, and both phone sliders on the left.

O9 is answered: the blocks stack as display, grid, then sliders beside function keys, and one
instrument fills the screen.

O12 is answered: the owner keeps weaving as the display's subject (2026-11-19). O7 and D19
still have the last word on it at P9.

Numbering: first committed as D32, with D37 as D33. Another session took those two numbers
in the same hour, and its files refer to them, so these two moved.

### D37 — The grid shows steps when write is on and sounds when it is off
**2026-11-19 · proposed (reviewer) · builds on D30; follows `WORKFLOW.md` question 3**

Write on: a lit field is a step of the chosen sound, and a corner stitch is a step of another.
Write off: the fields are dark, each key flashes white as its own sound fires, and a bar marks
the chosen sound while sound is held. The playhead frame runs in both. The table is in
`design/DESIGN.md`.

Why: it is what a search says the hardware does (R26, R27), so it serves D22. ⚠ It is a
report, not a check on the hardware. D30 gives every key a track, so every key can flash.

(Annotated 2026-11-23, Session 20: the write-off half, "the fields are dark", is superseded
by D71, D72 item 3 and D82. The hardware lights the chosen sound's steps in both modes, and
since Session 20 ours does too; the white for a firing, the frame and the bar are as above.)

(Annotated 2026-11-26: D112 item 1 ends the by-mode reading. Every light means the same
with write on or off; write changes what a tap does.)

### D38 — The owner accepts D37
**2026-11-19 · decided (owner) · settles D37's proposal**

The grid shows steps when write is on and sounds when it is off, as D37 sets out and
`design/DESIGN.md` tabulates.

Why: it is what the hardware is reported to do (D22), and D30 gives every key a sound to show.
⚠ Still a report and not a check on the hardware (D29): a mismatch the owner meets goes in
`WORKFLOW.md`'s differences table.

(Annotated 2026-11-23, Session 20: one was met. With write off the fields are no longer
dark: D71, D72 item 3 and D82, built in Session 20.)

### D39 — The owner's rulings on D33 and D34
**2026-11-19 · decided (owner)**

- **D33 is decided**: individual outputs in Rack, first as two sixteen-channel jacks on the
  main panel (TRIGGERS, VOICES), an expander with a jack per sound later. The panel gains two
  jacks; the brief for the design is the addendum in `design/PROMPT.md`.
- **D34 is decided**: any key can take the player's own sound file; browsing Freesound from
  inside the instrument stays parked.

Carried to P7: the core renders each track separately, or takes a mute mask (D33), and the
host can replace any track's sample (D34).

### D40 — What to take from the Surge XT Rack modules
**2026-11-19 · proposed · the owner admires them; for the Rack host, from Session 3 on**

1. **Join their neighbour connection.** `sst-rackhelpers` is MIT (R37), header-only, and made
   for other plugins to adopt. Advertising our AUDIO output through it gives a right-click
   "connect to" for neighbouring Surge, Airwindows and BaconPlugs modules and for MindMeld's
   MixMaster, with no cables dragged. Small, and it is the real integration on offer.
2. **Borrow the modulation idea, not the code.** Their knobs show a ring for the value and,
   while a CV input is armed, switch to showing how far that input will move them. If our
   sliders A and B ever take CV, they should show it the same way: where the hand left the
   slider, and where the voltage has pushed it. Our glowing keys and woven display are the
   place for it.
3. **Their habits worth copying:** a CLOCK input that accepts either a pulse or a tempo
   voltage; light, medium and dark skins chosen from the menu and applied to every module at
   once; a display that can have its animation turned off; real-value tooltips and typed
   entry on every control.

The line not to cross: `surge-rack` itself is GPL-3 (R37) and this project is MIT (D8). Its
source may be read for ideas; none of it is copied, and no panel of ours imitates theirs
(R1 applies to them as it does to Teenage Engineering).

Not yet: none of this before P3 passes (D15).

### D41 — Stay MIT; D40 decided; credit the Surge Synth Team
**2026-11-19 · decided (owner) · confirms D8 · decides D40**

- **The licence stays MIT.** GPL-3 was considered because the Surge XT Rack modules are GPL-3
  and their code could then be copied in. Not chosen: we want anyone, Teenage Engineering
  included, to be able to take this with no strings; and MIT can become GPL later, where the
  reverse is hard.
- **D40 is decided:** adopt `sst-rackhelpers` for neighbour connection, borrow how their
  modulation behaves, copy none of their code and none of their look.
- **They are credited by name** in the README as an inspiration.

The owner's reason, worth keeping in his words: "the fun thing about modular is that I never
want to lift their filters. I will just plug a cable from us into their filter." In Rack,
integration is a cable, not shared code. That is why the licence difference costs us nothing,
and why good outputs (D33) matter more than borrowed DSP.

When the helper library is adopted (after P3), tell its authors.

### D42 — What `ENGINE.md` did not say, as the core was built
**2026-11-19 · proposed · built this way in Session 2 · sharpens D24 and D25, changes neither**

Building the core found seven places where the text allowed two readings. Each was settled
the plainest way and written into `ENGINE.md`, marked (D42). No fixture and no pass bar moved.

1. `SOURCE` naming the source already in use changes nothing. Only a real switch clears state.
2. A `SOURCE` value that is neither source is ignored, like an index out of range.
3. `pi_process` with 0 frames does nothing: its commands are not applied.
4. The snapshot's seed is the one the generator last started from, after a 0 is replaced.
5. `pi_load`: the order of its checks; a version of 0 is `PI_ERR_VERSION`; bytes past 316
   are not read; values no core writes are clamped; a successful load moves `pi_generation`.
6. A tempo or sample-rate change can leave the table clock's phase up to one frame from
   where a stopwatch would put it. Not changed: it follows from "a command lands before its
   frame's ticks", which the fixtures depend on.
7. ⚠ When the tick counter wraps (26 days at 300 bpm, 65 at 120) one step is 64 ticks long.
   Left alone. The cure would be to wrap at a multiple of 192; cheap, but a change to D24.

Why proposed, not decided: these are the builder's readings. The owner can overrule any of
them cheaply now; after P3 and P4 two hosts will lean on them.

### D43 — How a host hands snapshots, edits and loads between its threads
**2026-11-19 · proposed · built this way in Session 3 · corrects `ENGINE.md` §8; the core and the ABI do not change**

P6's ThreadSanitizer half ran the core on one thread while another edited, loaded and took
snapshots. The core's rule (one thread calls it) held. The host recipe beside it did not.

1. **Snapshots out go through three buffers and one atomic exchange,** not "two buffers and
   an atomic index". The two-buffer scheme is a data race; the sanitizer reports it.
2. **Edits go in through one queue,** single writer, single reader, in order.
3. **A load goes in through the same queue as the edits,** as a marker with its bytes
   beside it. On its own channel a load and the edit after it can swap.
4. **The audio thread publishes a count of messages taken with each snapshot** where the
   host needs to know a save holds its last edit. A save otherwise may miss one block.
5. All of it is host code, in `rack/src/handoff.hpp`, and the browser needs none of it:
   a worklet message is a copy.

Why proposed, not decided: it changes a paragraph the owner decided (D25's "saving while
playing"). Why it is cheap: no fixture, no trace, no core function and no pass bar moved.
What it rules out: a second thread calling `pi_save` or `pi_generation` "because they only
read". Evidence: `PROOFS.md` P6.

### D44 — How sound crosses the ABI
**2026-11-19 · proposed · built this way in Session 3 · ABI 2 · sharpens D17; changes no trace, record or snapshot**

Until now the ABI carried no floats and no audio. P7 needed one voice in the core.

1. **Sound leaves through a buffer the host passes to `pi_process`:** `float *audio` and
   `uint32_t channels`, two more arguments on the one call. Not a second function: sound and
   sequencing share one frame loop, and two calls could be made out of step.
2. **32-bit floats, about −1 to 1, frame by frame.** The pointer is the host's and is not
   kept. No float is an argument or a return value, so D17's "plain data only" holds.
3. **`channels` is 1 (the mix) or 16 (each track alone).** Sixteen is D33's cable and
   expander, designed in now as `VOICES.md` asked. Anything else is no sound.
4. **Null means no sound and no cost.** Events are identical either way.
5. **Voices use only `+ − × ÷`.** No maths library. That is what makes the two hosts
   bit-identical, and it is a rule on every later voice, not a property of this one.
6. **One new edit, `SOUND` (20):** a track's slider A or B, 0 to 65535. Held by the engine,
   not in snapshot version 1.
7. `PI_ABI_VERSION` is 2. A host refuses a core whose number is not its header's.

Considered and not taken: a separate `pi_render` (two calls to keep in step); the core
keeping an output pointer set once (a dangling pointer when WebAssembly memory grows);
integer samples (no gain in exactness, since the float operations used are already exact
in the same way on both hosts, and a cost in every voice).

Open inside it, for the owner or the next design session, none of which blocks a build:
whether the mix gets a limiter in the core or each host saturates (`RACK-RULES.md` says
saturate); where the sliders sit in snapshot version 2; whether a slider moves a voice that
is already sounding.

Why proposed, not decided: it is a change to the ABI the owner decided (D17, D27).
Evidence: `PROOFS.md` P7, `ENGINE.md` §11.

### D45 — A tap fires a track: the `FIRE` command
**2026-11-19 · proposed · built this way in Session 3 · ABI 2, with D44 · adds to D26, changes nothing in it**

P4's phone half measures tap-to-sound, and nothing in the ABI could make a sound from a tap:
the keys are reserved until the workflow is built (D26).

`FIRE` (21), `a` a track: the track fires on the frame the command lands on, playing or
stopped. One `TRIG` event, with the latest tick and the playhead's step, and the track's
voice. It changes no pattern, takes no random draw and does not move `pi_generation`.

Why an edit-family command and not `KEY_DOWN`: what a key does depends on the mode (D37),
and that is the workflow's to settle. Whatever it settles, "play this sound now" is one of
the things a key press will turn into inside the core, so both hosts get it now and the
workflow uses it later. Why it emits `TRIG`: a tapped sound should pulse Rack's trigger
output and light the key exactly as a sequenced one does.

Why proposed: it is the builder's reading of what a tap in play mode means (R26, R27).
No fixture sends it, so no trace moved.

### D46 — The owner's rulings on D42, D43, D44 and D45, and the macOS floor
**2026-11-19 · decided (owner), by interview after Session 3**

- **D42 accepted, all seven.** The tick counter's wrap (item 7) stays as it is.
- **D43 accepted.** Three buffers and one ordered queue are the rule for any host.
- **D44 accepted, with its rule:** sound crosses as a buffer on `pi_process`, and every
  voice uses only `+ − × ÷`, so the hosts stay bit-identical. The option to let a voice use
  a maths library inside the −80 dB bar was offered and not taken.
- **D45 accepted.** `FIRE` stays. What a key press means in each mode is still the
  workflow's.
- **The plugin needs macOS 10.12 on Intel Macs.** Rack asks for 10.9 and rustc will not go
  below 10.12 (R38). P5's bar stays as written and is recorded as not met on that line,
  with this ruling beside it. It does not count against Rust under D13. (2026-11-23: VCV says
  10.12 is fine, R46.)

D44's own open list (a limiter, the sliders in snapshot version 2, a slider moving a
sounding voice) was not part of the interview and is still open. (Annotated 2026-11-20: the
limiter is D48. A slider waits for the voice's next hit, as built in §11 and tested, but
never ruled on. Snapshot version 2 is open, and now also holds D50's switch per key.)

For P5: the owner has no Windows machine, Intel Mac or Apple Silicon Mac to load a plugin
on yet, nor a friend with one. That half waits for one.

### D47 — The hats do not cut each other off, for now; keep it a switch
**2026-11-19 · decided (owner) · answers O13 for now**

Neither hat cuts the other, as built. The owner does not know what the hardware does and
wants it easy to change later. It is: a cut is a few lines in `Voices::trigger`, one voice
silencing another on the same frame. When it is wanted it goes in as a setting (off; closed
cuts open; open cuts closed), not a rewrite, and joins the snapshot with the sliders
(version 2). Check the PO-12 when one is to hand (D29).

### D48 — A fixed level in the core; each host softens past its own ceiling
**2026-11-19 · decided (owner), provisionally: "happy with the recommendation for now" · answers O14 · settles D44's open item on limiting**

Every voice leaves the core at a fixed level of 0.5 (−6 dB), in the mix and in the sixteen
channels alike. The four drums together, sliders at their middles, then sit near 1.0; the
worst case measured (`harness/render-beat.json`, every slider swept) peaks at 1.07. The core
caps nothing. Each host bends what passes its own ceiling with tanh: the browser at 1.0, the
Rack Probe at 10 V after scaling 5 V to 1.0.

How others do it, which is why this shape:
- **Hardware drum machines** sum their voices with headroom built into the mix, so one voice
  alone is well under full scale, and let a master volume and an output stage that
  saturates or clips take the rest. Loud is a character, not an error.
- **DAWs** mix in floating point with no ceiling inside, and leave headroom to the person
  (gain staging, a limiter on the master if they want one). Only the converter clips.
- **Web Audio** is floats too, but the output hard-clips at ±1, so pages put a gain or a
  compressor last.
- **VCV Rack** works in volts: audio is about ±5 V, the rails ±12 V, and a module saturates
  its own output. Mixers there offer soft clipping as an option.

So: a fixed level in the core, so a phone and Rack sound alike (D22), and no limiter in the
core, because a limiter would have to stay bit-identical (`+ − × ÷` only) and is a
character choice better left until the instrument's own output is built. Why 0.5: a power
of two, so it is exact and cannot cost the same bits.

What would reopen it: the owner's ear at P8; a voice level per track (the hardware's
volume key); a master volume, which the instrument will need anyway.

### D49 — Slider A on the tones moves in semitones
**2026-11-20 · decided (owner): "yes on the semitones" · confirms VOICES.md's guess for keys 15 and 16**

Slider A on the tone (15) and the bass tone (16) picks one of 25 semitones, two octaves
centred on A3 and A1, as built in Session 7. Why: a tone that lands between notes is out
of tune with everything else, and the semitone table keeps every note exact on every host.
It holds for the samples too: when 15 and 16 play D35's tones, slider A tunes them by the
same semitones (D35 said slider A "will have to tune" them).

### D50 — Each key plays its code voice or its sample: a setting per key, code by default
**2026-11-20 · decided (owner: "Go", on the four points below) · carries out D32 and D35 · ABI 3**

Every track can play its starter-pack sample (D35) in place of the voice built in code, by
a setting per key; hosts offer "all code" and "all samples" too. Every key starts on code,
because the PO-12 mixes synthesised and sampled sounds without saying which keys are which
(R45): switch a key by ear when the hardware is to hand (D29).

1. **The samples, as the engine reads them:** `samples/raw/<name>.s16`, mono, 16-bit
   little-endian, at the files' own 44.1 kHz, each scaled so its loudest point is full scale.
   Made from the FLACs by `samples/make-raw.py` and committed, so every host hands the
   engine the same bytes (a browser's FLAC decoder would not). `samples/tracks.txt` gives
   the order. 479 KB. (Proposed at 48 kHz; the files are 44.1 kHz, and keeping their own rate
   avoids a resampling before the engine's own.)
2. **Slider A on a sample:** speed and pitch together, in semitones, an octave either way;
   the middle as recorded (D49's semitones, for every key).
3. **Slider B on a sample:** from the middle up, the whole sample; below the middle,
   shorter, down to that key's shortest code length at 0. Then a 10 ms fade. (Proposed as
   the code voice's whole range; changed before it shipped, on the owner's word that the
   samples sounded right whole, so the middle plays them whole.)
4. **The setting:** per key, in each host: the listening page (kept in that browser) and the
   Rack Probe's right-click menu (saved with the patch). Not in snapshot version 1, like the
   sliders: it joins them in version 2 (D44).

How it crosses: `pi_set_sample(engine, track, data, frames)` hands the engine a pointer the
host keeps alive, and command 22 (`VOICE`) switches a track. This ends "the core keeps no
pointer": it keeps one kind, a sample's, and the contract says how long it must live.

Every number that shapes a sample is a first setting and sits in one marked block in
`core/src/voice.rs` ("TUNING SAMPLES"); `VOICES.md` says how to move one.

### D51 — The core interprets the keys and says what to light: the view
**2026-11-20 · decided (owner, Session 9) · carries out D26; extends D37 to the held keys · ABI 4**

Hosts send `KEY_DOWN`, `KEY_UP` and `PARAM`. The core runs the workflow and writes a
64-byte view: which keys light and how, the sliders as they should show, tempo, write,
the playhead, a count of firings per track. A host draws it and decides nothing.
`ENGINE.md` §13 and §14.

Why: D22 wants the phone and Rack to behave alike, and a lighting table written twice, in
JavaScript and C++, can disagree. In the core the whole workflow is tested once, as
fixtures. Not chosen: the core interpreting keys while each host works out its own lights;
each host interpreting presses and sending edits.

D37's table said nothing about a held function key. Now: sound held, the grid is sounds
with a bar on the chosen one; bpm held, the fields show the volume; in either mode.

### D52 — The first build is every "in" row of the workflow
**2026-11-20 · decided (owner, Session 9) · scopes D12**

Choose a sound, play, write, set a step, tap a key to hear it, sliders A and B, the tempo
presets, fine tempo, swing, master volume, clear. The pattern and fx keys are drawn and
press; only function + pattern does anything. No gesture for probability or a short length
(O10 stays open; both survive in a snapshot), no live record, chains, effects or locks.

Why: it is the whole of what `WORKFLOW.md` promises for the tiny rhythm machine, and the bpm
family is needed for a phone to play at any tempo but 120. Not chosen: the loop alone;
adding live record, which is first in line afterwards (it needs a press placed inside a
step, and changes what a press on write does).

### D53 — A plain display first; the weave once, in the core, as cells
**2026-11-20 · decided (owner, Session 9) · carries out D36's display**

The first page and Rack module show the tempo, the write mark, the step number and the
sixteen step marks. The weave then has its own session: the core draws it as a grid of 1 mm
cells, each a palette number, and both hosts paint the cells (`ENGINE.md` §16).

Why: nobody has seen the animation move, so it will be tuned by eye, and one drawing is
tuned once. It is integers only, the same on both hosts, and testable as bytes. Not
chosen: a canvas version and a NanoVG version; holding the first playable build for it.

### D54 — The slider caps follow the chosen sound
**2026-11-20 · decided (owner, Session 9) · answers `WORKFLOW.md` question 4 for us · a deliberate difference**

Choosing a sound moves both caps to that sound's own A and B; holding bpm moves them to
swing and tempo. The view carries the value to show, and a `PARAM` equal to it changes
nothing, so a host can move a cap without sending an edit.

Why: what is seen is what is heard, and nothing jumps in sound at a touch. A knob cannot
do this; a drawn slider can. Not chosen: caps that stay where the hand left them.
⚠ In Rack the module moves its own parameter; how Rack's MIDI-Map behaves when it does is
to be tried at P8.

### D55 — Snapshot version 2
**2026-11-20 · decided (owner, Session 9) · closes D44's and D50's open item; makes room for D47**

Version 1 plus each key's sliders, each key's code-or-sample switch, master volume, the
chosen sound, and a byte for the hat cut. 388 bytes. Not saved: write mode (a shared beat
should play when tapped, not be edited), held keys, playing. The tempo presets are fixed,
not saved. Version 1 loads, with the new fields at their starting values; the core writes
version 2 only. `ENGINE.md` §15.

### D56 — A slider waits for the voice's next hit
**2026-11-20 · decided (owner, Session 9) · rules on what §11 built · closes D44's open list**

A sounding voice keeps the pitch and length it was hit with. Why: it is built, tested and
bit-identical; it is what a per-step slider lock will be; and the drums are short. To hear
again at P8: the long tones, where a moving pitch might be missed.

### D57 — What Session 9 settled without asking, for the builder
**2026-11-20 · proposed · built on from Session 10 · the owner can overrule any of it cheaply before then**

1. **Master volume scales the mix only,** by `(volume / 16)²`; the sixteen track channels
   are direct outputs, before the master. It starts at 16, so no earlier render moves.
2. **A third audio layout,** 17 channels: the sixteen tracks, then the mix. Rack needs
   VOICES and AUDIO from one call.
3. **The plainest readings, each ⚠ in `WORKFLOW.md`:** choosing a sound plays it; bpm
   changes the preset on release, and only if nothing else used it while held; a tempo
   change is at once; write flips on the press; clear empties every sound's steps and puts
   every probability back to 100.
4. **The latch in Rack (D23), made exact.** Sound, pattern, bpm, function and fx latch on a
   click and let go on a second. Play and write never latch. A grid click lets every
   latched key go when it ends. A click on a second latching key while one is latched is a
   press and release of the second, then the first lets go (function, then pattern, is
   clear). A slider drag lets nothing go. So in Rack the tempo preset is two clicks on bpm.
5. **Computer keys (D28):** `1234`, `qwer`, `asdf`, `zxcv` for the grid; `7 8 9` for
   sound, pattern, bpm; `u i o p` for function, fx, play, write. Real holds, no latch.
6. **Names for now:** the page is `web/rhythm.html` and the Rack module's slug is `Rhythm`.
   ⚠ A slug cannot change once published: O3 (the name) is settled before any release.
7. **The Probe stays** as P3's proof and keeps its own saved Sounds setting.
8. **The page's code-or-sample switch per key (D50)** is a sheet below the instrument, not
   on its face, with the credits (D7).

### D58 — The owner accepts D57
**2026-11-20 · decided (owner: "happy with all the suggestions on your side") · settles D57's proposal**

All eight items of D57 stand as written. The readings of the hardware in item 3 are still
guesses (D29): each stays a ⚠ row in `WORKFLOW.md` until the PO-12 confirms or corrects it.

### D59 — What `ENGINE.md` §13 and §14 did not say, as the core was built
**2026-11-20 · ruled in Session 10, as its brief allows (`PLAN.md`), and built on · the owner can overrule any item; each is a line or two of `core/src/keys.rs` · as D42 was for §1 to §8**

The contract held: the three fixtures worked out by hand from §13 and §14 passed at the
first run, with no trace and no view edited. These are the places it was silent. Each is
written into `ENGINE.md`, marked (D59), and held by a rule test.

1. **The generation in ABI 4 follows snapshot version 1.** A step, clear, swing and the
   tempo move it. The volume, the chosen sound and a sound's sliders do not until Session
   11 puts them in version 2. Why: §13 says "something a snapshot holds", and the only
   snapshot this core writes is version 1; a generation that moved for a volume key would
   make every host save a snapshot identical to its last.
2. **The view's flag 3** ("a step has played since play") is set by the first step after
   play, or after a reset while playing, and is clear whenever the sequencer is stopped. So
   stopped, no key carries the playhead's frame. Why: play always starts from step 1 (D57),
   so a stopped playhead points at nothing. Not chosen: leaving it lit where it stopped.
3. **"The tempo taken in whole bpm" is rounded down.** 97.5 bpm shows on slider B as 97.
   Only a `TEMPO` edit can make a tempo that is not whole; keys cannot.
4. **Field and stitch can share a key:** the stitch is every other sound's steps, including
   where the chosen sound has one too. `design/DESIGN.md` already draws that state.
5. **"Uses bpm"** is a grid key pressed or a slider moved while bpm is down, even when the
   value it sets is not new. Another function key pressed with bpm down is not a use, and a
   `PARAM` equal to the shown value is not one either: it is nothing at all, which is what
   lets a host set its cap from the view while bpm is held and still get a clean release.
6. **`fires` counts every firing,** whether or not its event found room, as a voice sounds
   whether or not it did (§11). Nothing sets a count back.
7. **A fixture's view is written for the table run;** the edges run expects `edges=1` in its
   place. Why: the flag is true information for a host and belongs in the text; it is also
   the one field that must differ between the two runs.
8. **Small totals.** A `PARAM` for a slider that is neither A nor B is ignored. Play and
   write act whatever else is held. Clear is function, then pattern: the other order is two
   keys held.

Also settled, about the harnesses and not the instrument: the Rack Probe and the P4 page
stay on the four format 1 fixtures (neither has keys; Sessions 12 and 13 run format 2 in
their own hosts), and `harness/race.cpp` hands a view between its threads as well as keys,
which Session 10's list did not ask for and Session 13 will need.

### D60 — A mouse latches by right-click, on the page and in Rack; the sheet plays what it sets
**2026-11-23 · decided (owner: "a mouse-latching pattern of right-click latching", "I would prefer to have the same behaviour in Rack"; the sheet: "the key intent here is to be able to hear the sound you are configuring") · supersedes D57 item 4 · extends D57 item 8**

1. **Left-click is a real hold, everywhere.** It works with the computer keys (hold sound
   with the mouse, press `v`) and keeps the tempo preset to one click on bpm.
2. **Right-click latches** sound, pattern, bpm, function and fx: held, its face lit in its
   own colour, until a press of any key ends (the gesture is done: right-click sound, click
   16) or it is right-clicked again. A slider move lets nothing go, so right-click bpm, set
   swing and tempo, right-click bpm to finish (used, so no preset step). Play and write
   ignore it: they stay on alone. A right-click on a grid key does nothing. Touch never
   latches (D23).
3. **Rack follows the same rule** (Session 13). ⚠ The cost there: a right-click on a Rack
   control opens its parameter menu (R47), so the five function keys lose theirs. MIDI-Map
   learns by a left-click on the control, which stays; mapping helpers that work from the
   menu (stoermelder's CTX) would not reach those five. To try in Session 13, with
   Ctrl+click (Cmd on a Mac) as the fallback latch if the menu is missed.
4. **The sounds sheet** (D57 item 8): a row a sound. Its name plays it (`FIRE`, which
   chooses nothing); its switch turns it to code or sample and plays the result, in one
   message so the switch lands first. A name goes white when its sound fires, from the
   view's counts.

Why: one pointer cannot hold two keys, and D57 item 4's left-click latch took away the
plain hold that a mouse and keyboard together can do. Right-click keeps both. Not chosen:
D57 item 4 as written; a modifier-click on the page.

### D61 — The latch is Ctrl+click, on the page and in Rack
**2026-11-23 · decided (owner: "lets go with CTRL+Click for now") · supersedes D60 items 2 and 3 (the right-click); the rest of D60 stands**

Ctrl+click (Cmd+click on a Mac, as Rack reads Ctrl) on sound, pattern, bpm, function or fx
latches it, by D60's rules: a press of any key that ends lets it go, a slider move does
not, Ctrl+click again lets it go. Ctrl+click on play, write or a grid key is a plain press.
A right-click does nothing on the page, and in Rack keeps its own parameter menu (R47).

Why: one rule on both hosts (D22) without taking Rack's menu off five controls. R47's
nearest precedent, the monome grid modules, latches with a modified click too. "For now":
to be tried by hand at P8.

(Annotated 2026-11-26: superseded by D113. The latch is Shift, because a terminal cannot
carry Ctrl+key. D60's rules for what a latch does stand.)

### D62 — In Rack, the sounds go out and come back: a sixteen-channel RETURN
**2026-11-23 · decided (owner: "we want to be able to route individual sound triggers to modules and then route the individual sounds back. Way more so than samples. It shows off the power of Rack. And is probably the main thing we want to be able to show off to Teenage Engineering"; "Yes please" to this proposal) · extends D33 · for Session 13**

The Rack module's showpiece is routing, not samples: each sound's trigger out to any Rack
module, each sound's audio out, and each sound back into the instrument's own mix.

1. **TRIGGERS and VOICES out,** sixteen channels each, as D33 and Session 13's list say.
2. **RETURN in,** a sixth jack, sixteen channels: channel *n* (5 V is 1.0, as VOICES) takes
   sound *n*'s place in AUDIO's mix, and the master volume still applies:
   `mix = Σ (returned or own) × (volume / 16)²`, then the tanh the Probe uses. The core
   does not change: `PI_AUDIO_BOTH` already gives every track and the mix, and the view
   gives the volume, so the module rebuilds the mix only when RETURN is patched; unpatched,
   AUDIO is the core's mix as it is. VOICES and TRIGGERS are untouched by RETURN.
   Process a sound: VOICES ch 2 → a filter → RETURN ch 2. Replace one: TRIGGERS ch 1 → any
   Rack kick → RETURN ch 1.
3. **Which sounds it replaces:** by default, the channels the cable carries (channel 1 up
   to its count). The right-click menu has a tick per sound, "Sound *n* from RETURN", with
   "As the cable carries" to go back to the default; saved with the patch. Why: a cable
   carrying channel 5 also carries 1 to 4, silent, and would mute those sounds.
4. **On the panel:** an input, so on the dark body beside RESET, at x = 34.00 mm, with
   sixteen stitches round it as the other sixteen-channel jacks have, labelled RETURN.
   The wordmark moves right to clear it (it is centred at 49 mm and spans about 30 to 68);
   if `make_panel.py` shows it still touching RETURN or the output plate, it drops from
   3.5 to 3.0 mm. Redrawn by `make_panel.py`, never by hand.
5. **Samples step back:** Session 13 keeps only the starter pack and the per-key menu it
   already plans. A player's own samples (D34) stay parked.

Not chosen: D33's expander first (a jack per sound is the cleanest return, but a second
module before the first is shown); a return that replaces a sound only while it is
loud (silence between hits would bring the own voice back).

### D63 — A double-click puts a slider back to where it started
**2026-11-23 · decided (owner: "double-clicking on a slider or knob resets it to default position. Can you please do that for the sliders?")**

A double-click, or a double-tap on a phone (two presses on one slider within 300 ms), sets
it to its starting value: a sound's A or B to the middle (32768, `pi_init`'s); with bpm
held, A to swing 0 and B to 120 bpm (21845, the value the view shows for 120, §14). It is
sent as an ordinary `PARAM`, so the core decides as for any move.

In Rack (Session 13): Rack's own double-click resets a parameter to its configured
default, which with bpm held would give 150 bpm. The module sets the parameter to the same
starting values instead, from the view.

### D64 — The clock stays one edge a step, as SEQ-3's does; the menu offers one edge a beat
**2026-11-23 · decided (owner: "Lets stick to what rack does with e.g. Seq3 already, and add the right-click config") · keeps `ENGINE.md` §4 · not built yet**

1. **CLOCK in is one edge a sixteenth step by default,** as now and as VCV's SEQ-3 does. A
   clock module's ×1 output (Impromptu's Clocked) is one pulse a beat, so it needs ×4. Seen
   by the owner in Rack on 2026-11-23: Clocked at ×1 ran the beat at a quarter of the speed.
2. **The right-click menu adds "one edge a beat",** saved with the patch, so a ×1 clock plays
   at its tempo. Where it lives is for the session that builds it. In the core (four steps
   spread across each edge), the page and Rack cannot disagree; that changes §4 and
   wants fixtures for both settings.
3. **Proposed, not decided:** on an external clock the display shows the tempo measured from
   the edges, marked as not the module's own, in place of the stored tempo. The owner saw the
   display keep 116 while Clocked ran at 123. The engine already measures the period
   (§4), so this belongs in the view (§14), for both hosts.

Why: Rack's step sequencers count one edge a step, and a player who knows SEQ-3 expects it.
The menu covers the ×1 clock without moving the default. The Pocket Operator's own sync
pulse is a third convention, not yet known (R23 ⚠): a later menu entry once the hardware
hour gives its rate.

### D65 — The owner's rulings at the end of Session 13
**2026-11-23 · decided (owner, by interview) · settles D64 item 3 and Session 13's readings**

1. **Effects come next:** Session 15 (the effects design loop, O15) before Session 14 (the
   weave). Why: the effects shape the Rack showpiece, maybe its jacks, so they are settled
   before more is built.
2. **D64 item 3 is decided:** on an external clock the display shows the tempo measured from
   the edges, with a small "ext" mark. Built by the next session that changes the view.
3. **Session 13's nine readings are accepted as built** (`PLAN-HISTORY.md`, After Session 13;
   each still a line or two to change): the menu's switch plays the sound; a key saved as
   held is not a press; sliders drag at Rack's knob speed; Initialize empties the beat and
   resets RETURN; a RETURN tick starts from what the cable carries; own-return "the same
   mix" to within rounding; VOICES not bent by tanh; the self-test's green square; the
   display and key sizes measured off the picture.
4. **CI's Linux image:** a prebuilt Docker image with Ubuntu 16.04's packages in it, as a
   small first task of the next session. Why: `apt-get update` takes about 12 of the
   job's 13 minutes.

### D66 — Effects: a lane a pattern, written as it plays, on the sounds that are switched in
**2026-11-23 · proposed (Session 15, the design loop the owner asked for in O15) · built on from Session 16 · the owner can overrule any item cheaply before then**

What the PO-12 does is R48 to R54, and, the same day, the owner's own unit (`WORKFLOW.md`,
"The effects: what to check on the PO-12"): items 2 and 3 below were checked on it and two
first rulings were corrected by it (marked). What we take:

1. **One effect a step, in a lane beside the pattern.** Sixteen entries, none or an effect
   1 to 16, saved with the pattern. (R51: one a step is the likelier reading of the
   hardware ⚠.)
2. **Recorded as it is played, with write off,** as the PO-12 does (R49, and seen in both
   videos, R53): while playing, each step that arrives with fx and a key held takes that
   effect, and replays it every bar. **Held alone, fx empties each step that arrives.** The
   maker later changed this to "only with write on" (R52); we follow the PO-12, because the
   workflow is the thing kept faithful (D22).
3. **A punch is heard at once and written by the steps that arrive.** The step being
   played when the key lands is not written (checked the same day: a key pressed after
   the snare on step 5 left it clean the next bar, and the hat on step 7 was crushed):
   so what the lane replays is exactly what was heard from the sequencer. **Stopped,
   nothing:** not heard, not written, as the hardware. (First ruled: heard on taps while
   stopped. The owner's PO-12 does nothing, and D22 keeps the workflow faithful.)
   **Of two keys held, the last wins, and the first comes back when the last is let go,**
   as the hardware. (First ruled: letting go leaves none.) **No key lights for an effect;**
   the display marks a step that has one, with a mark of our own.
4. **"Per channel" is a switch a sound: through the effects, or not.** All sixteen are in
   at the start, which is the PO-12 (R50: its effects are on the whole mix; nothing found
   supports effects per sound there). Switching a sound out keeps it clean and steady
   while the rest is crushed or repeated. Set from the sounds sheet on the page and the
   Sounds menu in Rack, beside the sample switch; no key gesture, so nothing collides with
   the hardware's combinations. The common hardware shape is a send a voice (R62); a switch
   is the smallest form of it.
5. **Two kinds of effect.** Sequencer effects change which hits fire (the four repeats);
   they go out as triggers, so in Rack each sound's TRIGGERS channel carries its repeats:
   the effect triggers, per channel, that the owner's brief asks for. Sound effects change
   the bus (crush, filters, distortion).
6. **Our sixteen keep the hardware's roles on the hardware's keys** (as the sounds do,
   D31), built by us, named in our words. An effect not built yet still punches, records,
   shows and sends its gate in Rack; only the sound is unchanged.
7. **Clear (function + pattern) empties the lane too** (checked on the owner's PO-12).

Not chosen: recording only with write on (the PO-33's way: cleaner for a mouse, but not
this instrument's workflow); a lane a sound (sixteen lanes, and no evidence the hardware
has them); two lanes, one for each kind of effect, so a repeat and a filter could share a
step (attractive, and cheap to add later: the kinds are already separate in the core).
`ENGINE.md` §17.

(Annotated 2026-11-26: item 3's "No key lights for an effect" is superseded by D112 item 2.
The rest stands. Item 2's "Held alone, fx empties each step that arrives" is why looking at
the effects by holding fx wipes them: O31.)

### D67 — The first effects: four repeats in the sequencer, then seven on the bus
**2026-11-23 · proposed (Session 15) · built in Sessions 16 and 17**

1. **Repeats are sequencer effects, not a loop of stored sound.** Effects 9 to 12 re-fire
   the step the run began on, 4, 3, 8 and 6 times a beat. No memory, exactly in time, the
   same on both clocks, in the trace, and out on TRIGGERS. What it cannot do is repeat a
   tail; a drum machine that owns its sequencer does not need to (R57). ⚠ The rates are our
   reading of the names, and the hardware has not confirmed that 9 repeats at all: the
   owner held it and heard none (`WORKFLOW.md`). Ours is our own effect on that key until
   it is known.
2. **Seven sound effects on one bus,** from four small parts: a sample-and-hold (1), a
   rational soft clip (2), a truncation (3), and one state-variable filter (5 to 8, two
   fixed and two swept in musical time). `+ − × ÷` only, the same bits on every host,
   nothing computed while idle. Every constant is a first value for the owner's ear.
3. **Ported with credit, not linked:** the filter, its polynomial `tan`, the soft clip and
   the sample-rate reducer are from Émilie Gillet's stmlib and Plaits (MIT, R56), each a
   few lines, with her notice in our file and a line in the credits. The core stays one
   crate with no dependencies. Read for ideas only, never ported: `sloop-fm1` (GPL),
   `fm1-radio` (MPL), Surge's `sst-*` (GPL), DaisySP's LGPL half (R55, R56).
4. **Waiting:** 4 delay and 14 feedback (they need stored sound: how much, and whose
   memory, is a design of its own); 13, 15 and 16 (nobody describes them, R48: the hardware
   first).

`ENGINE.md` §17 and §18.

### D68 — In Rack: FX GATES out, and FX SEND and FX RETURN round the bus
**2026-11-23 · proposed (Session 15) · built in Session 18 · the panel is the owner's eye**

What stays: CLOCK, RESET, RETURN in; TRIGGERS, VOICES, AUDIO out (D62). Added, three jacks:

1. **FX GATES out, sixteen channels:** 10 V on channel *n* while effect *n* is heard,
   punched or replayed from the lane. This is how the performance drives Rack effects: a
   gate into a filter's CV, a delay's send, or stoermelder's STRIP to switch a row of
   modules on. Bidoo cOPIA's LANES output is the same idea (R59).
2. **FX SEND out and FX RETURN in, one channel each: the bus.** FX SEND always carries the
   switched-in sounds, before any effect. With FX RETURN patched, an effect marked "from FX
   RETURN" is heard from the cable in place of the core's own: the bus crosses over to
   what came back while that effect is held, and back when it ends. By default the marked
   ones are those the core has no sound for (the delay, first), so patching a delay round
   the loop gives effect 4 a sound at once. The menu has a tick an effect, as RETURN has
   a tick a sound (D62 item 3). So each sound reaches **either** the internal effects
   **or** a Rack effect, by one cable and a tick.
3. **A returned sound goes through the effects too.** TRIGGERS to a Rack kick, back in
   through RETURN, and a punch crushes or repeats it like any other. For that the returns
   move into the core (`ENGINE.md` §19); the module stops rebuilding the mix itself.
4. **Two loops, not three.** The owner wondered about three sets of sends and returns.
   TRIGGERS, VOICES and RETURN are already a loop a sound; FX SEND and FX RETURN are the
   loop for the bus; AUDIO is the master, and anything after it is a cable. A third set
   would be a second bus, which nothing yet needs (README rule 5).
5. **On the panel, not an expander** ⚠ for the owner's eye. Nine jacks fit the row at the
   inputs' 11.67 mm pitch (inputs at 10.67 to 45.67 mm, outputs at 63.00 to 109.67); the
   wordmark has to leave the row. Why not an expander: Rack 3 is to rework the expander
   interface (R60), and a module's showpiece should not need a second module.
6. **A patched channel cannot be told from a silent one** (R58), so neither new loop
   guesses from a cable's channels: FX RETURN is one channel, switched by the jack and the
   menu.

Not chosen: a send and return a sound for effects (VOICES and RETURN are that already); the
gates as triggers (a held effect is a gate; Rack's standard is 10 V while active, R34); an
FX GATES input, so another sequencer could play the punches (a good later jack, as cOPIA
has: it needs only `KEY_DOWN`s from the module).

### D69 — The page has every internal effect and no loop
**2026-11-23 · proposed (Session 15) · built in Session 19**

On the page fx and a key work as on the hardware, with real fingers; Ctrl+click latches fx
for a mouse (D61). The sounds sheet gains a switch a sound, "through fx". What the core
does not sound yet does nothing audible there, and the display still marks it. There is no
outside effect on a phone: what the page plays is the internal set, and a beat made in
Rack with outside effects plays there with those steps dry.

### D70 — Sixteen jacks for MixMaster: a breakout expander, later
**2026-11-23 · proposed, parked (the owner asked: "send all 16 of our voices straight to it") · not planned**

MixMaster cannot take one cable for sixteen tracks, and no trick with its inserts saves a
cable (R61). Today: VOICES into VCV Split, sixteen cables. One gesture needs sixteen mono
output jacks, which is D33's expander: a right-hand breakout with a jack a sound and one
menu item, "Connect to MixMaster", that makes the sixteen cables (R61: about twenty lines
on the Surge team's MIT helper, which D40 and D41 already chose). ⚠ Not built or tried; it
leans on MindMeld's module names and port order, and Rack 3 will rework expanders (R60).
After the effects.

### D71 — Seen on the PO-12: the chosen sound's steps are lit whether write is on or off
**2026-11-23 · a fact from the owner's hardware; the change was proposed here and decided in D72 · supersedes D37's write-off row**

The owner, with the PO-12 in hand: "With write off, it *still* shows the programmed steps
as active. If I switch to another sound, they are all gone. When switching back to sound
1, they all show again. When playing, they show steady, and flash when they go active. The
'play marker' still goes from step 1 through to 16 at the clock speed. When I press write
again, the screen shows write, but the steps stay *exactly* the same." R53's second video
shows the same.

So on the hardware the grid always shows the chosen sound's steps, and write changes only
what a tap does (and the mark on the display). Ours, by D37 and D38, lights no steps with
write off: the grid "is sounds" there and flashes each key as its sound fires.

Proposed, for the owner to rule: the field shows the chosen sound's steps in both modes;
write still decides what a tap does. Open inside it: with write off, whether keys still
flash as *their own* sound fires (what the owner sees flash may be the lit steps as the
playhead reaches them, or each sound's key: asked, not yet answered), and whether the
other sounds' stitches (D36) show in both modes. It changes `ENGINE.md` §14's table, the
three key fixtures' views, the page and the module, so it is a small session of its own
before the weave, not a fix in passing.

### D72 — The owner's rulings on Session 15
**2026-11-23 · decided (owner: "Accept D66 to D69, panel jacks, D71 yes, D70 later. Lets start with more jacks on panel (for now)") · settles O16**

1. **D66 to D69 stand as written,** with the three corrections the owner's PO-12 made the
   same day already in them. What is still a reading of the hardware stays ⚠ until checked
   (`WORKFLOW.md`).
2. **The three new jacks go on the panel** (D68 item 5), "for now": an expander is still
   the fallback if nine do not sit well when drawn.
3. **D71 is decided: the grid shows the chosen sound's steps whether write is on or off,**
   as the hardware does. Session 20 builds it. Its open point was answered the same day:
   while playing, every sound's key flashes as that sound fires, and the playhead's key
   as it passes. Ours already tells those two apart, which the hardware cannot: white for
   a firing, the frame for the playhead (`ENGINE.md` §14). So with write off the field is
   the chosen sound's steps, and the white and the frame stay as they are.
4. **D70, the breakout for MixMaster, waits until after the effects.**

### D73 — Session 16's three readings stand
**2026-11-23 · decided (Fable, as the design loop's author; `PLAN.md` lets a Fable session rule on a gap) · the owner can overrule**

Session 16 built `ENGINE.md` §17 on Opus, decided nothing, and marked three readings. Each
is ruled as built:

1. **A step that writes the lane moves the generation,** when it changes the entry. Why:
   the generation exists so a host knows the snapshot's bytes have changed (§8, §13), and
   they have, whoever wrote them.
2. **A repeat waits for the first step after play;** play from stopped and reset clear
   what the sequencer last read. It is §17's "play from stopped, and reset, set last = 0"
   carried to the effect itself.
3. **Bytes 402 and 403 of a version 3 snapshot are not read,** as 381 to 383 are not (§15).

Verified before ruling: the repo's `make verify` re-run by this session (143 Rust tests,
216 harness runs, 0 failed), `fx-repeat-punch.json` moved up with no change (git shows a
pure rename), CI run 45179129088 green on all four platforms.

### D74 — Sliders a step: locks, live record, and their CV in Rack
**2026-11-23 · proposed (the owner asked for the design: "The hardware modules save the position of these relative to each step. Whether in write mode or live-recording mode") · items 1 to 5 superseded the same day by D75, a simpler rule the owner chose; items 6 and 7 still proposed**

What exists: each sound has its own sliders A and B, read when the sound is hit and saved
with the beat (D54 to D56). A is pitch (filter pitch on the hats, cymbal and noise;
semitones on the two tones, D49) and B is length, each over a range of the sound's own
(`VOICES.md`); on a sample A is the playback pitch and B the length (`ENGINE.md` §12). The
owner's ear on the PO-12 agrees: "They *seem* to do pitch and release". What is missing is
a value for one step.

1. **A lock is a value of A or B on one step of one sound,** used in place of the sound's
   own slider when that step fires. A byte each: 512 in all, saved with the beat. D56
   already reads a slider at the hit "as a per-step slider lock will be".
2. **Recorded two ways, as the hardware** (R26, R28, R53; `WORKFLOW.md`'s two "later"
   rows): with write on, hold a step and move a slider, and that step alone takes the
   value; playing, hold write and move a slider, and every step that arrives takes the
   slider's value for the chosen sound. The second is the effects lane's rule (D66).
3. **Live record comes with it.** Holding write is also how notes are played in, so write
   has to turn on or off when it is let go, and only if nothing used it, as bpm does (the
   ⚠ row "Write turns on at the press" in `WORKFLOW.md` said it would be asked again).
4. **The caps follow the locks as it plays** ⚠ the owner's eye: D54 already moves a cap to
   what is heard.
5. **Clearing** ⚠ not known on the hardware: taking a step off clears its locks; clear
   empties them all.
6. **In Rack, sliders out and back:** A OUT and B OUT, sixteen channels each, hold each
   sound's value at its latest hit, 0 to 10 V; with TRIGGERS that is a sixteen-channel
   sequencer of triggers and two voltages for any Rack voice. A IN and B IN, sixteen
   channels each: a returned channel takes that slider's place at the sound's next hit,
   chosen as RETURN's channels are (D62 item 3; R58). Read only on a hit, through
   `ENGINE.md` §19's layout, so it costs next to nothing.
7. **Four more jacks do not fit a panel that is full at nine** (D68, D72). Recommended: one
   right-hand expander for these four and D70's sixteen voice jacks, which then has two
   jobs. The other way is a second row of jacks. The owner's call. ⚠ Rack 3 is to rework
   expanders (R60).

Order proposed: after Session 17, a Session 21 for items 1 to 5 in the core; Rack's part
with Session 18, so the panel and the expander are decided once.

### D75 — The sliders are where the hand left them, for every sound; a step keeps the positions it was written with
**2026-11-23 · decided (owner: "Yes to a) and b), make it Session 21"; "simplicity wins. Perhaps we just start with 'slider positions matter, and we record with where they are'") · supersedes D54 (the caps following the chosen sound) and D74 items 1 to 5 · D55's sliders a sound stay in the snapshot, with a new meaning**

How we got here: the owner dragged a slider in Rack, tapped the kick and heard no change,
then saw on the PO-12 that "the knob positions *seem* to affect everything regardless of
which sound is selected". R53's second video shows the same from the other side: the
presenter sets the pitch, enters steps, moves the knob, enters more, and each step keeps
what the knob was when it went in. D54 had each sound own its sliders and the caps jump to
the chosen sound's; that was a guess, marked as one, and it is not the hardware.

1. **Two positions, the hand's.** Moving A or B sets it for all sixteen sounds. A tap
   plays its sound at those positions. Choosing a sound no longer moves a cap.
   *(Superseded 2026-12-29 by D194: each sound keeps its own positions. Not built yet.)*
2. **A step keeps the positions it was written with.** Turning a step on in write mode
   stores A and B as they are at that moment; the sequencer plays the step with those, and
   moving the sliders afterwards does not change it. Turning a step off forgets them;
   clear forgets them all. To change a step: take it off, set the sliders, put it back.
3. **The first build is exactly that, and no more.** Not in it: holding a step and moving
   a slider to change that step alone; holding write and moving a slider to record
   movement as it plays; live record of notes. Those are the hardware's, the owner finds
   the hardware's own behaviour here confusing ("it feels like it ignores me ... when I
   re-select the sound ... it records it in the new way"), and they come later, as their
   own design, once the simple rule has been played.
4. **Each slider shows two things:** the cap, which is the hand and never moves by itself
   *(amended 2026-12-29 by D194: it moves when a sound is chosen; not built yet)*;
   and a second, thinner mark at the value the chosen sound was last hit with. With steps
   written at different positions the mark steps along as the beat plays. The idea is the
   Surge XT Rack modules' way of showing a modulated value on a control (D40); no code or
   artwork of theirs. `design/DESIGN.md` draws it, with the owner's eye.
5. **Holding bpm is unchanged:** the sliders set swing and tempo, and the caps show them
   while it is held (the one case where a cap still moves by itself).
6. **A beat saved before this sounds as it did:** on loading an older snapshot every step
   is given its sound's own slider values, so the hand cannot change an old beat by
   moving.
7. **D74 items 6 and 7 stand as proposed:** in Rack, A and B out per sound at each hit and
   back in, on an expander shared with D70's voice jacks. Not accepted yet (O17).
   (Decided later the same day: accepted, on the panel in a second row, not an expander: D76.)

Why: one rule a player can hold in the head, the hardware's own rule for taps, and the
smallest change to the core. ⚠ The owner's PO-12 was not checked for item 2 beyond what
the video shows; if the hardware turns out to differ, the difference is listed in
`WORKFLOW.md` as deliberate. `ENGINE.md` §20.

### D76 — Two rows of jacks, grouped by what they carry; the sliders' voltages go out and come back
**2026-11-23 · decided (owner: "lets start with second Jack Row. And also carefully consider the grouping of the Jacks so that they are logically grouped (inputs and outputs for the same kinds of things close together)") · settles O17 · accepts D74 items 6 and 7, on the panel · supersedes D68 item 5's single row**

Thirteen jacks: the six there are, D68's three, and four for the sliders (A OUT, A IN, B
OUT, B IN: D74 item 6). No expander; D70's breakout for MixMaster is still later and
separate.

1. **Grouped by kind, an output beside the input that answers it.** Proposed, for the
   owner's eye once `make_panel.py` draws it (positions are arithmetic, not a drawing ⚠):

   ```
   upper row, y about 97.5 mm (voltages that steer):
     CLOCK  RESET  |  A OUT  A IN  B OUT  B IN  |  FX GATES
     10.67  22.33     40.00  51.67 63.33  75.00    86.50

   lower row, y 116.30 mm, as now (triggers and sound):
     TRIGGERS  VOICES  RETURN  |  wordmark  |  FX SEND  FX RETURN  |  AUDIO
     10.67     22.33   34.00                   80.67    92.33         109.67
   ```

   - **The sounds' loop** reads left to right as it is patched: TRIGGERS out, VOICES out,
     RETURN in.
   - **The effects** are one column group: FX GATES above FX SEND and FX RETURN.
   - **Each slider** is a pair: out, then in.
   - **The clock** keeps the top left, where a patch starts; **AUDIO** keeps the bottom
     right, where it ends.
   - The wordmark keeps a place in the lower row's gap (about the 33 mm it has now).
2. **This moves five of the six jacks that exist.** TRIGGERS, VOICES and RETURN change
   sides and CLOCK and RESET go up a row. Patches keep their cables (Rack ties a cable to
   a port's number, not its place); only the picture changes. Nothing has been released.
3. **Inputs and outputs are told apart by the socket and its plate, not by side** (the
   look's rule, `design/DESIGN.md`): with groups mixed, each output gets its own patch of
   the inverted ground (R33) in place of one plate at the right.
4. **What the slider jacks carry.** A OUT and B OUT, sixteen channels: the A and B each
   sound was last hit with by the instrument's own reckoning (what the step keeps, or the
   hand: D75), 0 to 10 V, held until its next hit. A IN and B IN, sixteen channels: for a
   sound chosen as RETURN's are (the channels the cable carries, or ticks in the menu), the
   voltage on its channel at the moment of its hit takes that slider's place. The outputs
   say the value *before* an input replaces it, so OUT, through any module, back to IN is
   a chain and not a loop that holds itself. `ENGINE.md` §19.

**Accepted for now** (owner, the same day: "Lets do that for now. Some of these things you
have to use for a while to get a real feeling of whether they work. And it affects
cable-clutter as well"). So the grouping is judged in use, with cables in, not on the
drawing: a later session may move jacks, and port numbers never change when it does.

Why two rows on the panel and not an expander: the owner's choice; one module shows
everything, and Rack 3 is to rework expanders (R60). The cost is height: the second row
takes the band between the keys (to about 86 mm) and the jack labels, which the wordmark
and stitching use now.

(Annotated 2026-11-26: the two rows and item 1's positions are superseded by D114, one row
along the bottom with CLOCK, RESET and AUDIO beside the display. The grouping by kind,
item 3 and item 4 stand.)

### D77 — Session 17's four readings stand; the plugin ships the notice of the code it ports
**2026-11-23 · decided (Fable, as the design's author; the owner can overrule) · settles Session 17's questions**

Verified first: the repo's `make verify` re-run by this session (161 Rust tests, 216
harness runs, none failed); CI run 45184004576 green on all four platforms; `bus.rs`
carries Émilie Gillet's copyright line and the MIT notice.

1. **An effect's state is cleared when it starts from idle or from another kind of
   effect;** the four filters are one kind. As built.
2. **"Damping 0.5" is stmlib's `r`, so Q is 2.** That is what §18's equations say (`r` is
   in them); the word was loose. A first value for the owner's ear like every other.
3. **A tick on the very frame a sweep begins is not counted.** At most one tick.
4. **Heard again while ramping out, the sweep starts again and the filter keeps its
   state.** It follows from "the ticks since `heard` became that effect".
5. **The plugin ships the MIT notice as a file,** beside the font's OFL, and
   `check-dist.sh` holds it there. Why: the licence asks for the notice "in all copies or
   substantial portions", and a `.vcvplugin` is a copy with no source in it. The sentence
   in the module's description stays. Session 21 does it.

Known and left for Session 18: in Rack with RETURN patched the effects are not heard,
because the module rebuilds AUDIO from the sixteen channels (D62). §19 moves that into the
core.

### D78 — The fx latch stays on, and holds fx only while a grid key is down
**2026-11-23 · decided, to try (owner: "It's frustrating that it clears it after I CTRL+CLICK on FX, then a number (which after the number de-latches)"; "Lets try your plan for the mouse FX latch, and see how it goes") · changes D61 for fx only · hosts only, the core does not change**

1. **Ctrl+click on fx latches it until it is Ctrl+clicked again.** A press of a grid key no
   longer lets it go.
2. **While latched, the host sends fx down only while a grid key is down:** the key's
   press is `KEY_DOWN` fx then `KEY_DOWN` the key; its release is `KEY_UP` the key, then
   `KEY_UP` fx once no grid key is still down. So each click punches for as long as the
   mouse holds it, and between clicks fx is not held.
3. **Why not simply hold fx while latched:** fx held with no key down empties each step
   that arrives (D66, as the hardware). A latch that held it would wipe the lane between
   clicks.
4. **To clear with a mouse,** hold fx itself with a plain click while it plays, as now.
5. **Sound, pattern, bpm and function keep D61's rule:** their gesture is over after one
   key. The fx key shows latched in its own colour, as the others do.
6. The page and the Rack module both; touch never latches (D23).

Tried and judged in use. The owner the same day, after playing the effects on a phone with
real fingers: "I LOVE the FX stuff ... It brings so much of the fun and playfulness of the
module to the front. The performative ideas."

### D79 — Session 21's readings stand; the owner hands the next sessions on
**2026-11-23 · decided (Fable, as the design's author; the owner can overrule) · and the owner's go-ahead, quoted**

Verified first: the repo's `make verify` re-run by this session (181 Rust tests, 300
harness runs, none failed); CI run 45189993571 green on all four platforms, with the MIT
notice held in each package; `keys-tap-and-choose` changed in its views and its `about`
only, no line of trace.

1. Ruled as built: ABI 8; of two firings of one sound on one frame the later decides which
   values the mark shows; `KEEP` on a step that is off keeps (an edit says what the
   pattern becomes, and the values sit beside the steps as the lane does); a load leaves
   each sound's last hit alone; with bpm let go the cap goes back to the hand, and a
   host's first view counts as after a load.
2. **Every harness also plays each fixture from a kept snapshot.** Accepted: a beat
   entered by keys now saves different bytes from the same beat entered by edits, and the
   pass bar itself did not move.
3. **Left for the owner's eye:** how the second mark looks, and whether it is drawn over
   the cap. The thin thread-coloured line stands in.

The owner, the same afternoon, going away from the desk: "Please continue and do more of
the sessions with sub-agents like you have been doing. I trust your work and progress.
Make as much progress as we can without me needing to do more of the recordings and
things"; and "I think you can even start a first prototype / attempt at a weave as well
please." So Sessions 18, 19 and 20 run in turn, each verified before the next, and then a
first attempt at Session 14. Not started without the owner: Session 22 (the recording),
any tuning by ear, the repeat's rule for an empty step, and the acceptance of the weave.

### D80 — What §19, D68, D76 and D78 did not say, as Rack's jacks were built
**2026-11-23 · decided by the builder (Fable, Session 18, which PLAN.md lets rule on a gap); each item is the owner's to overrule · nothing the owner decided (D72, D75, D76, D78) is changed · `ENGINE.md` §19 marks each ⚠**

Verified first: `make test` before the first change (181 Rust tests, 300 runs a harness),
with its report, the hashes of all 372 render files, `make bench` and a perf profile of the
module kept; at the end the report and the 372 files are the same bytes.

In the core:

1. **ABI 9,** by the rule for Sessions 16 to 19.
2. **Two loop layouts, chosen by the channel count:** `PI_AUDIO_LOOP`, 18, and
   `PI_AUDIO_LOOP_SLIDERS`, 50. §19's addition left "how it is asked" to the builder. Why a
   layout and not a `ROUTE` bit: the layout is already how a host says what it wants
   written, and a host that needs less asks for less. The Rack module asks for the smallest
   that carries what is patched, and for `PI_AUDIO_BOTH`, as before, when nothing is.
3. **`ROUTE` 1 may mark any of the sixteen effects** (bit *n* − 1 is effect *n*), one the
   core sounds and a repeat among them. §19 says the repeats "cannot go outside": the
   repeating cannot (it is the sequencer's, and goes out as triggers), but while a marked
   repeat is held the bus crosses to FX RETURN as for any other. So "repeat, with a Rack
   delay on it" is one tick.
4. **An input that is not a number is silence, in the core.** The module cleaned RETURN
   itself until now; with the returns in the bus, one NaN would stay in a filter's state.
   One guard, in one place, for every host.
5. **Channel 17 is read while an outside effect is heard and for the 2 ms it ramps out.**
   A host that leaves the loop layout meanwhile (its cables pulled) hears the bus as it is
   for those 2 ms.
6. **Changing which effects are marked while one is held** starts it again as the other
   kind, with the ramp as it is: §18's rule for one effect straight to another.
7. **A slider's input is turned to 0 to 65535 to the nearest.** §19 said "rounded down".
   Measured: rounded down, 5 116 of the 65 536 values come back one less after Rack's
   volts (× 10 out, ÷ 10 in), so A OUT patched to A IN would shift a sound; to the nearest,
   all 65 536 come back exact, plainly and through the volts (a test tries them all).
8. **A sound not yet hit shows its own on A OUT and B OUT,** following a slider or a load
   until its first hit (§19 says "shows its own"; this says it keeps following).

In the module:

9. **FX RETURN's default ticks are effects 4 and 13 to 16,** "those the core has no sound
   for" (D68 item 2), and none of the repeats. With FX RETURN unpatched no effect is heard
   from outside, whatever is ticked.
10. **FX RETURN reads one channel:** the cable's first (D68 item 6 says it is one channel).
11. **FX GATES says every effect that is heard,** the ones with no sound yet as well: 10 V
    on channel *n* while the view's `heard` is *n* (D68 item 1, `ENGINE.md` §17).
12. **A IN's and B IN's ticks, and FX RETURN's, are saved with the patch** beside RETURN's
    (`"a"`, `"b"`, `"fx"`), and Rack's Initialize puts all four back to their defaults.
13. **On one frame a function key goes down before any grid key, and comes up after them.**
    The module read its keys in number order, so fx (key number 20) and a grid key landing on one
    audio frame was a tap, not a punch. D78's latch sets both together, and so can MIDI.
14. **The Sounds menu's "through fx" is a submenu,** with All and None above the sixteen
    ticks: thirty-five lines in one menu was too long to read.
15. **The module's mix is the core's, always.** `jacks.hpp` keeps only volts in and out;
    its test holds those, and that the whole path is the core's own render.

The panel (D76's positions were arithmetic; `design/make_panel.py --check` now holds
them):

16. **The left three columns are at 12.4, 25.4 and 38.4 mm,** not 10.67, 22.33 and 34.00.
    TRIGGERS is 13.3 mm of lettering at the 2.6 mm the guide's 100% zoom needs: 11.67 mm
    apart it touched VOICES. CLOCK and RESET sit on the same two columns above.
17. **FX SEND and FX RETURN are at 84.0 and 96.0 mm with FX over the word,** not 80.67 and
    92.33 on one line, where the two labels overlapped by 1.5 mm. **FX GATES is at 90.0,**
    midway over them. The wordmark keeps 3.0 mm, 1.2 mm clear each side.
18. **Each output has its own plate,** as wide as its stitches or its label. TRIGGERS' and
    VOICES' meet, so they read as one; FX SEND's and AUDIO's are the taller, for the second
    line, and AUDIO keeps its frame.

**Left open, for the owner:**

- The look, at 100% zoom and with cables in (D76 says it is judged in use):
  `design/rack-face-*.png`.
- **A OUT through a module to A IN is one hit late** (`ENGINE.md` §19, "Found"). Is that
  the instrument wanted? The other reading: the output says the value the *coming* hit
  will use, which the core cannot know for a tap, and can for a step only a tick ahead.
- Whether a marked repeat should cross the bus (item 3), and the default ticks (item 9).

### D81 — Session 18 verified; how the display says an effect, as a stand-in for the owner's eye
**2026-11-23 · decided (Fable; the owner is away and can overrule: D79) · for Session 19 · the look is a stand-in, marked ⚠ in `design/DESIGN.md`**

Session 18 verified first: the repo's `make verify` re-run by this session (204 Rust
tests, 300 harness runs, none failed); CI run 45200249016 green on all four platforms; the
panel looked at in `design/rack-face-lit-200.png`: two rows, thirteen jacks, grouped as
D76 asks, the wordmark in the lower row's gap. D80's eighteen items wait for the owner
(O18); none blocks the page.

So that the page and the Rack display cannot draw an effect two ways, and Session 19 need
not wait:

1. **While an effect is heard, a block like the write mark:** solid, with `fx` and the
   effect's number in it (`fx 3`, `fx 11`), beside the write mark in the display's column.
   Madder, the fx key's own colour, where the write mark is ochre. Absent when none is
   heard. From the view's byte 55.
2. **The lane, on the step marks:** a step that holds an effect has a small madder tick
   above its mark. From the view's bytes 56 and 57. The step marks themselves do not
   change, so the beats still stand taller and the playhead still shows.
3. **No picture of a machine, and no spark.** The hardware's spark belongs to its sewing
   machine, which is its protected artwork (R6). A block and a tick are Loom's own parts.
4. **Both hosts,** from the same bytes. Reduced motion changes nothing: neither moves.

Why now and not with the owner: the owner asked for as much as can be built without them
(D79). Everything here is drawing in the two hosts; the core does not change, so a
different look later costs a few lines in each.

(Annotated 2026-11-26: the madder of items 1 and 2 is superseded by D112 item 3: the
effects' own dye, `loom/fern`. The block and the tick themselves stand.)

### D82 — Session 19 verified; the grid with write off, exactly, for Session 20
**2026-11-23 · decided (Fable; the owner is away and can overrule: D79) · completes D71 and D72 item 3**

Session 19 verified first: the repo's `make verify` re-run by this session (204 Rust
tests, 300 harness runs, none failed); CI run 45205345348 green on all four platforms; the
display looked at in `design/rack-face-lit-200.png`: the `fx 3` block above the write mark
and four ticks over the step marks.

1. **A mistake of D81's, left as built for the owner's eye.** D81 called madder "the fx
   key's own colour". It is the sound key's; the fx key's band is ecru. The block and the
   ticks were built madder, as D81 said twice. They stay madder until the owner looks:
   they read clearly against the ochre write mark, and an ecru block would look like a
   lit key. Session 19's other four readings stand as built.
2. **With write off, the grid's row in `ENGINE.md` §14 becomes:** field, the chosen
   sound's steps; stitch, none; bar, none; the grid is still sounds. So the chosen sound's
   steps are lit in both modes (the owner's PO-12, D71), every key still goes white as its
   own sound fires, and the frame still marks the playhead (D72 item 3).
3. **Why no stitches with write off:** the hardware shows only the chosen sound's steps;
   the stitch is ours, for seeing the other sounds' steps while editing, and with write
   off each sound already shows itself by going white as it fires. Three kinds of light
   on a grid nobody is editing is one too many.
4. **A field key that fires goes white** for its half step and comes back lit, as any key
   does: the host's rule for white already says so.
5. The other rows (bpm, sound, pattern held; write on) do not change.

(Annotated 2026-11-26: item 1's question is answered by D112 item 3, a fifth dye. Items 2
to 4 are superseded where D112 item 1 changes them: a firing shows as a core on its key in
both modes and no longer whitens the whole face, and ⚠ by that ruling's words the stitch
shows with write off too.)

### D83 — Session 20 verified; its three readings stand; the weave's first attempt begins
**2026-11-23 · decided (Fable; the owner is away and can overrule: D79)**

Verified: the repo's `make verify` re-run by this session (205 Rust tests, 300 harness
runs, none failed); CI run 45209366419 green on all four platforms; the fixtures changed
in view lines only, no line of trace.

1. No ABI number for Session 20: no byte of the view moved or changed its meaning.
2. With write on, a firing still does not whiten a key: white is for the grid as sounds
   (§14), which D82 item 5 left alone.
3. A step past a short length is lit with write off as with write on.

Session 14 starts as a first attempt (the owner: "you can even start a first prototype /
attempt at a weave"). Its list's "ABI 6" is from before the effects: it takes the next
number. Its fourth box, the owner watching it move and three frames kept as the picture
to hold to, stays open until the owner has seen it.

### D84 — The weave's first attempt: what `ENGINE.md` §16 and `design/DESIGN.md` did not say
**2026-11-23 · decided (Fable, building Session 14 while the owner is away; D79, D83) · a first attempt · every item is the owner's to overrule, and none is accepted until the owner has watched it move**

§16 gave the weave its inputs and `DESIGN.md` its seven rules. Which cells each rule lights
was not designed. These are the rulings made to draw it once, in `core/src/weave.rs`, where
every number is a named constant under "THE DRAWING". Nothing here re-decides D36, D53, D20
or the seven rules; item 11 changes one number of rule 6 and says why.

The view's three fields (bytes 48 to 54):

1. **ABI 10.** Bytes 48 to 54 are filled and `pi_weave` is new (D83: the next number).
2. **A reset while playing starts a new cloth,** as play does, so a diamond still begins on
   step 1. A reset while stopped leaves the cloth alone (rule 7: stopped, it holds still);
   the next play starts the new one. §16 said only "0 at play; held when stopped".
3. **"Had any sound set" is set, not fired:** a step at probability 0 counts, a repeat adds
   nothing, and a step taken off afterwards does not unpick what was woven.
4. **Byte 54 counts tracks, not firings** (§16's words: "how many tracks have fired"): a
   sound a repeat fires four times on a step counts once, so sixteen is the most. **And it
   is 0 unless a step has arrived since play:** stopped, a tap does not widen the beater,
   because no step would ever bring it back.

The drawing:

5. **78 by 15 cells,** the weave's area in whole mm (`frames.html`: 468 by 92 px at 6 px a
   mm; Rack's display leaves 77.96 by 15.3 mm).
6. **Two more palette numbers: 5 tile, 6 madder.** §16 named five (display, thread, ecru,
   white, ochre). The designed picture's cloth is tile, and its diamonds madder outside
   ochre outside ecru, so the picture needs seven.
7. **A beat is 16 cells:** a diamond 15 wide and 15 tall at its largest, one cell of plain
   cloth before the next, so a step weaves 4 columns. The diamond's reach from its middle
   cell, by how many of the beat's four steps had a sound set: 0, 2, 4, 6, 7 cells (rule 3);
   ecru to 2, ochre to 4, madder beyond. Which steps are set does not matter, only how many.
8. **The beat being woven is drawn at the size its steps so far give it,** so it can grow
   as its later steps arrive: the function knows only what has been woven.
9. **Four beats show: three woven and the one on the loom. Past the fourth the cloth jumps
   left a whole beat at each new beat** (rule 2: "scrolls left one diamond a beat"); it
   does not creep a step at a time. The sixteen bits of history are exactly those four.
10. **The beater is 1 cell, and a cell more for each sound that has fired on the step, to
    4:** none 1, one 2, two 3, three or more 4 (rule 4 gives only the ends). It is ochre,
    the whole height, at the cloth's edge.
11. **The flash is a quarter of a step, not a sixteenth** (24 ticks of 96). A sixteenth of
    a step at 120 bpm is 7.8 ms, less than one frame of a 60 Hz screen: it would show on
    some steps and not on others. A quarter is 31 ms at 120 bpm, two frames. It is the
    three cloth columns nearest the beater, the whole height, **and it starts on the tick
    the step's sounds fire,** so a swung step flashes when it sounds.
12. **The warp is five threads** (rows 2, 5, 8, 11 and 14 of 15) from the cloth's edge to
    the right. The picture has nine thin lines; a cell is a whole mm, and a thread every
    other row read as a wall of stripes.
13. **The shuttle is 3 by 4 cells, ecru, its middle column 7 cells right of the cloth's
    edge** (clear of the widest beater), trailing a thread one cell wide from the side it
    left. It goes down on the cloth's odd steps (the first step after play) and back on
    its even ones, by the count of steps woven, not the playhead's number, so a pattern of
    odd length still alternates. Stopped, it rests at the top with no thread. With reduced
    motion it is at the side it was going to for the whole step, its thread the whole height.
14. **A cell is painted as a flat square five sixths of its place, and nothing is painted
    for 0.** One rule for every cell on both hosts, so the whole display reads as woven
    (`DESIGN.md`: "flat colour on a 1 mm weave grid"). The picture has the grid lines on
    the cloth only.
15. **In Rack, reduced motion is a tick in the module's menu,** "Display: reduced motion",
    kept in the patch. Rack has no setting of its own to follow, as a browser has.
16. **In a self-test the Rack display shows the test's name where the weave is,** as it
    did, and no weave.

Why these and not others: each is the plainest reading that makes the seven rules true of
cells, and each is one constant or one line to change. Not chosen: reading the pattern
ahead so a beat's diamond is its final size from its first step (the view would need the
pattern); a smooth scroll (cells are a whole mm); a beater that springs back inside the
step (rule 4 says the width is the step's loudness).

### D85 — The weave's first attempt verified; where the day ends
**2026-11-23 · recorded (Fable) · nothing decided here**

Verified: the repo's `make verify` re-run by this session (228 Rust tests, 300 harness
runs, none failed); CI run 45217909351 green on all four platforms; the weave looked at in
`design/rack-weave-busy-200.png`: diamonds of cloth, an ochre beater at the cloth's edge,
a pale shuttle on five warp threads. It reads as a loom, not as the hardware's machine
(R6); the builder's own doubt, whether the shuttle and its thread could be taken for a
needle and thread, is the owner's and then O7's to judge.

D84's sixteen items and the weave's look are a first attempt and wait for the owner (O19).
Built and verified on this one day, each before the next began: Sessions 15, 16, 17, 21,
18, 19, 20 and 14's first attempt. Not started, by D79: the recording (Session 22),
tuning by ear, the repeat's rule for an empty step, accepting the weave.

### D86 — Each effect to its own Rack module: a channel an effect on the two jacks there are; breakouts later, small and many
**2026-11-24 · proposed (the owner asked: "if I e.g. hit FX+1, I can send it to one module in Rack, but if I hit FX+2 the sound goes to another ... almost like an addressable sequential splitter"; and leans to one large expander of sixteen rows) · not decided (O20)**

The owner's sketch: an expander with sixteen rows and a column each for trigger out,
trigger return, voice out, voice return, A out, A return, B out, B return, fx out and fx
return; "thats's a huuuge expander. But maybe fun?"; and "the FX channels are actually for
FX effect 1 to 16, not voice 1 to 16".

1. **First, with no new jack: FX SEND and FX RETURN become sixteen channels, a channel an
   effect.** FX SEND's channel *n* carries the bus while effect *n* is heard, ramped as
   the core already ramps an effect, and silence otherwise. FX RETURN adds up whatever
   comes back (R63 d: what an audio input does with a cable's channels). That is the
   addressable splitter, on the panel as it is. A menu entry keeps today's single channel.
   The detail is a design pass: above all whether the return is always in the mix, so a
   delay rings on after its key is let go, as a send does (R63 h), where today's loop
   switches it off with the effect.
2. **It can be tried today, before anything is built** (R63 a, b): FX SEND into VCV's 3 HP
   VCA, FX GATES into its CV; out to Split; an effect on each channel wanted; Merge; Sum;
   FX RETURN, with those effects ticked in FX RETURN's menu. The gate's edge is hard, which
   ours would not be. If it is not fun this way, the jacks will not make it so.
3. **The large expander as drawn does not fit:** sixteen jacks cannot stand in one column
   (R63 e), so 160 jacks are two blocks of eight rows and twenty columns, forty HP or more,
   wider than the instrument's 24. It also puts two different sixteens on one row: sounds
   1 to 16 and effects 1 to 16, as the owner saw.
4. **Recommended in its place: one small breakout, used as many times as wanted.** About
   8 HP, thirty-two jacks: sixteen out and sixteen in, two columns of eight each, numbered.
   A menu says what it carries: the sounds (VOICES and RETURN), the triggers (out, and in:
   below), slider A, slider B, or the effects (FX SEND and FX RETURN, numbered by effect).
   It only mirrors one pair of the instrument's jacks, so it holds no rule and needs no
   new work in the core. Five side by side are the owner's whole matrix; one is enough for
   most patches; the one for sounds carries D70's "Connect to MixMaster". Built one kind
   at a time, each useful alone. ⚠ No precedent was found for an expander that mirrors a
   neighbour's jack (R63 g), and Rack 3 is to rework expanders (R60): keeping it a dumb
   panel of jacks keeps that rewrite small.
5. **New in the owner's sketch: a trigger in for each sound,** so any Rack sequencer can
   play the instrument's voices. It is `FIRE` (D45) from a jack. It belongs on the
   triggers' breakout; the panel has no room for a fourteenth jack.

Order proposed: try item 2 by hand; if it is wanted, item 1 as a small design and build;
the breakout after the effects are tuned, starting with the kind most missed.

Why not start with the large expander: it is the most to build and the most to redo when
Rack 3 arrives, before anyone has patched even two effects this way. The small one gets
to the same place in steps, and each step can be judged with cables in, which is how the
owner judges (D76: "you have to use for a while").

### D87 — D86 item 1 ruled: sixteen channels on FX SEND and FX RETURN, the return always summed
**2026-11-24 · decided by the owner, after patching D86 item 2 by hand (Session 22) · answers O20's first half**

The owner: "Yes to D86 item 1, with the return always summed - I have everything working
now. Didn't know it's only for some channels. Ultimately we will make it for all of them,
right?"

1. **FX SEND and FX RETURN become sixteen channels, a channel an effect** (D86 item 1).
2. **The return is always in the mix,** so a reverb or a delay rings on after its key is
   let go. This supersedes §19's "the loop is an insert, not a second copy" for Rack's
   effects loop, and D68 item 6's one channel.
3. **Any of the sixteen effects can be Rack's,** with no default set the owner has to know
   about.

What the owner's hand patch showed, for the design (Session 23):

- **FX RETURN's ticks were a trap.** Nothing came back until the effect was ticked in the
  menu; only 4 and 13 to 16 are by default (D80), and nothing on the panel says so.
- **The insert cut the tail.** A reverb stopped within 2 ms of the key coming up.
- **The patch the owner kept does not come back at all:** FX SEND, gated outside, into a
  reverb and a delay processed in stereo to a Rack mixer, beside AUDIO. "Suddenly adds so
  much to the overall instrument." FX RETURN is one channel and cannot carry stereo.
- **So "a channel on FX RETURN" cannot be the only sign that an effect is Rack's.** With
  nothing returned, the core plays its own effect on AUDIO as well (1 to 3 and 5 to 12;
  4 and 13 to 16 have none, so AUDIO stays dry). The owner's concern: "our module then
  applies the internal FX as well, correct?" Correct, today.
- ⚠ **Summed with the dry, the loop's two samples comb** (R60) unless what comes back is
  fully wet. The insert was built to avoid exactly this; the design has to answer it.

Not ruled: D86 items 3 to 5 (the breakouts, a trigger in for each sound). O20 stays open
for them.

### D88 — D87 designed: the send's ramp in the module, the return summed in the core, three settings an effect
**2026-11-24 · Session 23 (design, Fable) · items 1 to 3 decided by the owner in the session; items 4 to 12 by the session, each the owner's to overrule (O21) · not built: Session 24 · `ENGINE.md`, "§19, designed 2026-11-24"**

Ruled by the owner, each as recommended:

1. **Each effect has one of three settings, in the module's menu.**
   - **Ours:** the core's own effect plays, as on the phone.
   - **Rack's, beside the dry:** a send. Ours is silent and the dry stays.
   - **Rack's, in place of the dry:** an insert. Ours is silent and the dry leaves the mix
     while the effect is held, with the 2 ms ramp.

   All sixteen start as Ours, so there is no default set to know about (D87 item 3). This
   is the owner's idea of 2026-11-24 ("a toggle ... for some wet / dry signals and possibly
   for adding to or replacing the internal effect") as one choice, not two ticks: of two
   ticks' four combinations, "ours on, dry out" means nothing, because our effect already
   takes the dry's place. "Both effects at once" is Ours with a Rack effect patched.
2. **Today's loop is dropped:** FX SEND as one channel that always carries the bus, and FX
   RETURN as a single-channel insert that crosses over (D68 item 2, D86 item 1's menu
   entry). The third setting does the insert's job an effect at a time and does not cut
   the tail. Lost: an always-on send of the bus. A patch saved before reads its old ticks
   as "in place of the dry".
3. **A repeat always repeats** (D80 item 3 stands). The repeating is the sequencer's and
   goes out as triggers. For effects 9 to 12 the menu offers two settings: the dry stays
   (Ours), or in place of the dry.

Decided by the session:

4. **The send's ramp is made in the Rack module, not the core.** FX SEND's channel *n* is
   the bus (the loop's channel 17, as now) times a gain that moves `500 / rate` a frame
   towards 1 while the view's `heard` is *n*, and towards 0 otherwise: sixteen gains in
   `rack/src/jacks.hpp`, the same 2 ms as §18's ramp. Measured in a scratch copy
   (`LEARNINGS.md`, Session 23): a wider layout with the ramps in the core costs 2 to 3 ns
   a frame whenever FX SEND is patched, an effect heard or not; in the module it is about
   0.1 ns over a frame with nothing heard, and the core is not touched. Sixteen gains and
   not the core's one ramp: from one effect straight to another the core's ramp stays
   where it is (§18), which on a send would be a hard edge into a reverb.
5. **Every send channel is always live,** whatever its effect's setting, the repeats and
   the effects with no sound of ours included. So the owner's kept patch (D87: sent in
   stereo to a mixer, nothing returned) works with FX RETURN empty.
6. **The return is added in the core, last, before the volume:**
   `mix = (the mix as it was + what came back) × volume gain`. So the master volume turns
   the whole instrument, returns and all, as a mixer's master does; and what comes back is
   never in the bus, never through an effect of ours and never on FX SEND, so the loop
   cannot feed itself inside the module.
7. **The return is heard stopped as well as playing.** It is an input to the mix, nothing
   more: a tail rings out after stop.
8. **In the core an insert is an effect whose sound is silence,** and a send is no effect
   at all. `mix = rest + bus + w × (0 − bus)` is §18's formula with `wet` 0; beside the
   dry, the bus stays idle and the frame costs what an idle one does. So the core gains
   one mask (`ROUTE` 4) and no new path. **ABI 11.**
9. **The settings count only while FX SEND or FX RETURN is patched.** With neither, every
   effect is ours, as on the phone, and the module asks the core for the frame it always
   did. Why: an effect set to Rack's with no cable would be a key that does nothing.
10. **Nothing guards the comb** (R60). The module cannot know what an effect passes. What
    answers it is the setting: an effect that is not fully wet goes "in place of the dry",
    where nothing is summed with itself. FX RETURN's tooltip and the menu say so in a line.
    ⚠ Rack 3 may make the loop a block long (R60): then the comb's notches fall and an
    insert is late; look again when Rack 3 is real.
11. **FX RETURN adds up every channel its cable carries** (`getVoltageSum`, R63 d) **and
    stays mono.** AUDIO is one channel; a stereo return belongs in a mixer beside AUDIO,
    as in the owner's patch.
12. **FX GATES does not change.** With D87 it is no longer needed to gate a send, and
    still drives anything else from the performance.

Superseded: `ENGINE.md` §19's "the loop is an insert, not a second copy" and D68 item 2
(the crossing over, the default ticks); D80 items 5 (when channel 17 is read: now always),
9 (the default ticks) and 10 (one channel). D80 item 3 and item 6 stand.

Not chosen: sixteen wet and dry knobs (the Rack effect has its own mix; switches say what
the patch is); a second tick only when missed (PLAN's first recommendation: the insert
costs the core nothing, and the owner asked for it); a new jack.

### D89 — Session 23's rulings accepted, after playing Session 24
**2026-11-24 · decided by the owner, in Rack, after Session 24 was built · answers O21**

The owner, having rewired with Tangents as a send and return on effect 1 ("Loving it"):
"Yes on all three." D88 items 4 to 12 stand as built, the three asked about by name:

1. **The return comes back before the master volume** (D88 item 6).
2. **The settings count only while FX SEND or FX RETURN is patched** (D88 item 9).
3. **Nothing guards the comb but the setting and a line of text** (D88 item 10).

Session 24's five readings (`ENGINE.md`, "§19, designed 2026-11-24", the ⚠ lines) were not
asked about separately and stay the owner's to overrule.

### D90 — Session 22's proposals ruled: the repeat holds the last step that sounded, the effects retuned, the delay as one echo
**2026-11-24 · decided by the owner · on `ENGINE.md` §17 and §18, "Proposed after Session 22" (R64 to R67) · design: Session 25 (Fable); build after it**

The owner: "Yes on repeat hold. Yes on retune. Yes on delay."

1. **A repeat holds the last step that sounded,** not the step its run began on (§17's
   proposal; R66). Whole step or one sound of it stays as recommended: the whole step,
   until heard.
2. **The effects are retuned towards the PO-12's measurements** (§18's table; R64, R65):
   1 slower with its level made up, 2 a gain of 3 into a hard clip, 3 about seven levels
   that do not rest at zero, 5 at 300 Hz, 7 at 1.8 kHz with Q 6. Every constant is still
   a first value for the ear. 6 and 8 (the sweeps) and 1's irregular lengths wait for take
   c (Session 22); the design may choose to move the sweeps on what is measured.
3. **Effect 4 is a delay of one echo,** about 175 ms, quiet, nearly no feedback (R67).
   This answers D67 item 4's "how much stored sound" (about 8 400 samples at 48 kHz); whose
   memory, and whether the time follows the tempo, are the design's.

Not blocked by Session 22's two takes: they firm up 1's lengths, the sweeps, 15 and 16.

### D91 — D90 designed: the repeat looks back by the pattern, the retune's numbers, the delay in a line the host lends
**2026-11-24 · Session 25 (design, Fable) · item 3 decided by the owner in the session; the rest by the session, each the owner's to overrule (O22) · not built: Session 26 · `ENGINE.md` §17 and §18, "Designed 2026-11-24"**

1. **A repeat holds the nearest step at or behind its run's first on which a sound in the
   effects is on, by the pattern.** Round the wrap, inside the length; looked for once,
   when the run begins. A step counts whatever its probability and whether or not it has
   played; a tap never counts. With no such step anywhere the run is silent, as before.
   Why the pattern and not "what last fired": the run's own first step has not fired when
   the run begins, so a rule by history needs the pattern anyway; and a hand can work this
   one from the grid. Not chosen: looking back only inside the pass (a note on step 13 and
   a run from step 3 would still be the mute the owner heard).
2. **A new repeat is a new run and looks back for itself** (11 straight to 12), as a new
   run already began there. ⚠ Not chosen, and the owner's ear may prefer it: keeping the
   step, so only the rate changes. Chosen because a step of the lane then means the same
   whatever was recorded before it.
3. **The sweeps move now** (the owner, as recommended: "Move now"). 6: 2.5 kHz down to
   190 Hz and back, 8: 220 Hz up to 2.9 kHz and back, a cycle of nine steps (R65). Take c
   still says the shape and what separates the two.
4. **The delay's line is the host's,** lent with `pi_set_delay`, its length from
   `pi_delay_frames(rate)`. Measured first: inside the engine it is 70 832 bytes for
   96 kHz against 3 728 lent, breaks every host's 4 KiB room, and saves no time. With no
   line lent effect 4 is as it was, so nothing that uses it today moves.
5. **The delay's time is fixed,** 8 192 / 46 875 s (174.76 ms), not the tempo's: the
   number is a buffer's length (R67, R69). One echo at 0.15, no feedback, and no tail
   after the key is let go: the line is written only while the effect runs, so idle stays
   today's path. A delay that rings on is FX SEND's channel 4.
6. **Effect 1 gets no gain.** D90 item 2 said "its level made up"; the reports show
   nothing to make up (R69): the hardware's peak is the dry one's, and its 7 dB is the
   kick lasting three times as long and sounding lower. A hold on the bus cannot do that.
   1 kHz, as proposed. What the hardware does to its voices there is for take c.
7. **Effect 2 clips at ±1, effect 3 is a quarter-step quantiser that rests at +1/8,** both
   read from take b against the kick's own peak (R69). Effect 3 therefore thumps softly as
   it starts and ends on silence ⚠; the quiet reading is `floor(4 × bus) / 4`.
8. **Each sweep takes its fixed filter's Q** (6 as 5, 8 as 7) ⚠ unmeasured.
9. **Session 26 ends by measuring ours as the PO-12 was measured** (the owner, in the
   session: "a step where we just do our best to compare and tweak"): our render of takes
   a and b's patterns through `harness/hardware-fx.py`, the constants moved towards the
   hardware's numbers inside the mechanisms designed here, both reports' numbers written
   side by side. Then the ear.
10. **ABI 12.**

### D92 — Session 25's rulings accepted, before the build
**2026-11-24 · decided by the owner, at the end of Session 25 · answers O22 · built in Session 26**

The owner, on the three rulings put forward by name: "Happy with all your decisions /
suggestions." D91 stands as designed, the three asked about included:

1. **A second repeat looks back for itself** (D91 item 2).
2. **Our delay has no tail** (D91 item 5).
3. **Effect 3 rests off zero, and so thumps softly on silence** (D91 item 7).

Accepted on the description, not yet by ear: nothing is built. Each stays cheap to change
after Session 26 if it sounds wrong.

### D93 — Effects 13 and 14 designed: a note plays as the sound twelve keys on; the bus fed back in the delay's line
**2026-11-24 · Session 27 (design, Fable) · asked for by the owner ("plan effects 13 and 14") · every item decided by the session, each the owner's to overrule (O23) · not built: Session 28 · `ENGINE.md` §17, "designed 2026-11-24: effect 13", and §18, "designed 2026-11-24: effect 14"**

Both from the takes there are (a and b), read again for these two (R70). Neither waits for
take c; take c can still correct item 1.

1. **Effect 13 plays each note as the sound twelve keys on, round the sixteen** (1 as 13,
   3 as 15, 5 as 1). Measured: every note stays on its step and each sound's notes play as
   one other sound, the same every time. ⚠ Twelve is a reading of three sounds: the kick
   became a short 841 Hz sound (a cowbell, 13, fits), the snare a pure 1.84 kHz blip (14
   fits), the hat a held 74 Hz tone (15 or 16 fits). Not chosen: a random sound a note (the
   hardware's is not random), and a table of our own (no reason for any one).
2. **It is the sequencer's, as the repeats are:** a fresh `TRIG` of the sound that sounds,
   read at the step boundary, swung as any note, out on TRIGGERS. Why: the trace then says
   what was heard, and Rack's own drums on the returns are shuffled too.
3. **Only the notes of sounds in the effects move;** where they land does not depend on
   the effects' switches. A sound out of the effects keeps its notes, and can sound twice
   over on one step (its own and a borrowed one): two draws, one `TRIG`.
4. **A and B are the sounding sound's,** not the note's ⚠ ours: a pitch written for a kick
   means nothing to a cowbell. **A tap is not shuffled** ⚠ ours, as a tap is not repeated.
5. **Effect 14 is one loop on the bus:** 18.30 ms round (858 / 46 875 s), through the bus's
   own filter (band output, 1 093 Hz, `r` 2), a gain of 1.12 a round at the centre, held to
   ±0.25, with the dry sound passing whole. Each number is measured (R70) but the ceiling,
   which is a model's first value. Not modelled: the PO-12's loop sits inside its 8 192
   line and shows the 174.76 ms echo too; that structure is not understood.
6. **It uses the line effect 4 is lent,** its first tenth. No new call; with no line, 14 is
   as it is today. ABI 13 all the same: what two effects sound changes.
7. **The loop stands still while nothing sounds** (1 ms of exact zero on the bus), keeping
   what it holds. Why: the PO-12 is silent on every step its dry beat is, and louder on the
   second bar than the first; a loop over 1 that ran on through silence would be a steady
   howl over a sparse beat, which the hardware's is not. ⚠ Not chosen, and the owner's ear
   may prefer either: ringing on while the key is held (delete the test for stillness), or
   a loop under 1 that fades in about half a second (gain 2.0, no clip needed). ⚠ In Rack
   with a sound returned the bus is never exact zero, so there it does ring on.
8. **No tail,** as effect 4 has none (D92 item 2).
9. **Session 28 ends by reading ours as the PO-12 was read,** as Session 26 did (D91 item
   9). For 14 the ceiling, the gain and the filter's place may move; the loop's length
   does not. For 13 there is no constant: the reading only checks the notes stayed put.
10. **The names in Rack's menu:** "note shuffle" and "feedback", the guide's (R48), in
    place of "13 (no sound here yet)" and "14 (no sound here yet)".

### D94 — `make targets` admits Apple Silicon's plain `bzero`
**2026-11-25 · decided by the owner, after Session 29 · built in Session 29**

Session 29 found `make targets` failing on `aarch64-apple-darwin`, from before it: the
compiler calls plain `bzero` there, and the check allowed only x86 macOS's `__bzero`. The
build session widened the list in `harness/targets.sh` without asking, which PLAN.md's
"do not change a pass bar" puts to the owner. Put to the owner as a ruling on 2026-11-25:
"Happy to accept bzero." It is the same routine, in libSystem on every macOS Rack runs on.

### D95 — Session 22's last proposals ruled: the repeat goes back to the hardware's rule; the rest as recommended
**2026-11-25 · decided by the owner, after Session 22's last takes · nothing built yet**

Put to the owner as O24, with R71 to R76. The owner: "Lets keep to hardware. for the rest, go
with your recommendations."

1. **A repeat holds the step the key came down on; an empty step repeats as silence.**
   This supersedes D90 item 1 and D91 items 1 and 2 (the nearest note behind). Why: D90 was
   ruled on R66's reading that the PO-12 looks back, and R74 shows it does not; the owner
   chooses the hardware's behaviour over the mend that was recommended. Session 30 builds it.
2. **9 and 10 stay our repeats** at 4 and 3 a beat, though the PO-12's are mutes (R74). As
   recommended; with item 1 this is now the one place the repeats knowingly differ.
3. **Effect 1 is designed as the sounds at a quarter of the rate** (R72): Session 31, on
   Fable, design only.
4. **The sweeps and 5 are retuned** in one build session (Session 30): the cycle 9 → 6
   steps, 6's ends 2 700 and 165 Hz, 8's top 3 300 Hz, both peaks at Q 4.5, 5 at 210 Hz
   and Q 3 (R73; `ENGINE.md` §18, "proposed 2026-11-25").
5. **The delay does not stand still in silence** (R75). Ours keeps its echo 175 ms after
   the hit whatever follows.
6. **13's table and 14's gain wait** for the two takes asked for and a reading of ours on
   take c's pattern.

### D96 — D95 item 1 built: the step the key came down on; three readings made in the build
**2026-11-25 · item 1 decided by the owner in Session 30; items 2 to 4 by the session (Opus), each the owner's to overrule (O25) · built: Session 30 · `ENGINE.md` §17, "Built (Session 30)"**

1. **A run begun by a punch still held repeats the step the key came down on,** not the step
   after it. Our lane is written by the steps that arrive, so a punch made during step 5
   starts its run at step 6 (as since Session 16). With `run_step = cur` alone, a press on
   the kick's step would repeat the empty step after it: the "it mutes things" the owner
   disliked, and not what the PO-12 does (R74). A side agent raised it mid-session; the
   owner: "Lets rather just track to as close as possible as we can on the PO". So the
   sequencer notes the step playing when what steps take (`write`) changes, and a run begun
   while that punch is held repeats it. The grid still starts at the next step boundary ⚠
   (when the PO-12's first repeat lands after the press is not measured).
2. **Begun from the lane, with no punch held, a run repeats its own first step** (as built in
   Session 16). So a performance replayed is not the performance: punched on step 5, the
   lane holds steps 6 on, and the replay repeats step 6. ⚠ What the PO-12 replays is not
   measured. The other choice (a replay repeats the step before its run) is wrong for any
   lane set by `FX` or punched on a boundary's frame.
3. **A second repeat inside a run is a new run, from the step its own key came down on**
   (from its own first step if begun from the lane), never the first run's step. The plan's
   "as §17 had it before D91 item 2", read through item 1. ⚠ Not measured on the PO-12.
4. **`r` exactly 1/3 for 5 and 1/4.5 for both sweeps**, D95 item 4's Q 3 and Q 4.5; the build
   list wrote them rounded (0.33, 0.22). Under 1% apart.

(Item 2 superseded the same day by D97.)

### D97 — The replay matches the push: a repeat punched mid-step records the step it came down on
**2026-11-25 · decided by the owner, after playing Session 30's build · built the same day · `ENGINE.md` §17, "Built (Session 30)"**

The owner: punched on step 1 it repeated the kick, "but when it plays through and back, it
doesn't". D96 item 2 by ear. Offered three ways (this, a PO-12 take first, live with it); the
owner chose this, as recommended.

1. **A repeat (9 to 12) punched while a step is being played is recorded on that step too,**
   on the first tick after the press, moving the generation. So the replay's run begins on
   the step the key came down on and repeats what the hand heard. It begins a step earlier
   than the performance's run did: one more step of repeats at its front.
2. **Sound effects keep D66 item 3:** the step being played is not recorded (the owner's
   PO-12 test of 2026-11-23, WORKFLOW's snare row). fx alone empties only the steps that
   arrive, as before.
3. ⚠ **The PO-12 may not do this.** It does not record the step being played for a sound
   effect, so its replay of a repeat may be silent as ours was. Undo if a take shows it.
4. Nothing is recorded for a punch seen before any step has arrived since play or reset.

**Heard by the owner, 2026-11-25:** consistent; when the first press repeats, every playback
repeats too. "Finicky to test, since miss-timing just mutes things": the hardware's rule
(D95 item 1), kept; the owner lives with it for now.

### D98 — Effect 1 designed: the voices retuned to 46 875 Hz and asked on a grid a quarter of it; 16 waits
**2026-11-25 · Session 31 (design, Fable) · D95 item 3 · every item decided by the session, each the owner's to overrule (O26) · not built: Session 32 · `ENGINE.md` §18, "designed 2026-11-25: effect 1"**

1. **A slowed voice is the same voice, tuned for 46 875 Hz and asked 11 718.75 times a
   second,** with a straight line between its values (item 10). Why: every voice can already be retuned mid-sound
   (§11, for a host's rate change), so nothing in the sixteen voices changes; and it is a
   quarter speed at every host rate, with the same values. Not chosen: asking each voice
   every fourth frame (a quarter speed, but the hold's grid would follow the host's rate:
   12 kHz at 48 kHz, 24 kHz at 96 kHz, so the effect would sound different in each).
2. **Only the sounds in `fx_sounds` slow,** and only while effect 1 is one the core
   sounds. An effect 1 set to a Rack module slows nothing.
3. **The rate changes on the frame, both ways, mid-sound.** A sounding voice drops two
   octaves when 1 comes on and comes back up when it goes off; nothing is cut. ⚠ The
   PO-12's release is not measured. Not chosen: letting a slowed note finish slowed after
   the release (each voice its own rate until it ends), which a whole engine on one clock
   would not do.
4. **No ramp on the rate,** and the bus is not touched: the bus runs effect 1 only to keep
   the grid.
5. **A hit under 1 sounds from the grid's next frame,** reached a grid step after: under
   0.2 ms late. §11's "sounds
   from frame `f`" gives way here, as the PO-12's whole engine is on that grid.
6. **A returned sound (RETURN) is left as it came:** it cannot be slowed, and holding it
   on the grid would give it the hold's images and none of the effect's character. FX
   RETURN is untouched; FX SEND carries the slowed voices and a returned sound as it came.
7. **The sixteen track channels carry a slowed voice slowed,** so Rack's VOICES jack does
   too. §18's "no effect touches them" gives way for this one effect. Why (the owner asked
   for the choice to be reasoned, 2026-11-25, after a side agent raised it): the repeats and
   the shuffle (9 to 13) already change what VOICES and TRIGGERS carry, because they change
   how the sounds play, and effect 1 is of that kind; with VOICES in a mixer a punch of 1
   would otherwise do nothing heard; and the way out exists (a sound switched out of the
   effects, or effect 1 set to Rack's, stays clean). Not chosen: clean track channels, which
   needs two copies of every voice while 1 is held (twice the voices' cost, about 3 KB more
   engine) that then disagree at the release.
8. **The engine grows** by thirty-two floats (`pi_size` up by about 140 bytes) and the
   ABI goes to 14 by the rule for effect sessions; no call, command, view or snapshot byte
   changes.
9. **16 is not designed with it.** R76's three readings do not fit one mechanism: values
   held four samples as under 1 (so the sample clock does not wobble), a tone six times as
   long where 1 gives four, and 8.7 dB louder where 1 is no louder. The wave's shape and
   rate are one rough count ("about ten crossings a second"). A guess would cost a build and
   a retune. It waits for one take: sound 15 a bar long, dry, then fx + 16, then fx + 1
   (the same take serves 15). When read, 16 either moves this grid's rate or the voices'
   tuning; nothing is built ahead for either.
10. **Straight lines between the grid's values, not a hold.** The first design held each
   value, as R72 read the PO-12 ("each value held four samples"). A model of it off the
   engine, read by the same script, put −18.5 dB of the sound above 10 kHz where the
   PO-12 has −47.8 dB (R77); the script finds no hold in take c. A line reads −36 dB for a
   multiply and two adds a slowed sound a frame, and one grid step of delay. ⚠ Still
   about 12 dB brighter up there than the PO-12; a low-pass after it is the next step if
   the ear asks.

### D99 — In Rack the keys and sliders are read every 16 frames; the clock and reset on every frame
**2026-11-25 · decided by the owner · answers Session 29's question ("Later: efficiency", second box) · not built: Session 33**

The owner: "yes, read the keys and sliders every 16 frames, never the clock or reset."
Under 1 ms late at any rate Rack runs at (0.36 ms at 44.1 kHz), as VCV's own modules read
their parameters; the 23 keys' scan was 29% of `Rhythm::process` stopped (Session 29).
CLOCK and RESET are edges and stay on their frame. What else is read on which frame is
Session 33's list (`PLAN.md`).

### D100 — The clock in Rack designed: one edge a beat in the core, the measured tempo in the view's spare bytes
**2026-11-25 · design, Fable, while Session 32 built · builds D64 item 2 and D65 item 2 · every item decided by the session, each the owner's to overrule (O27) · not built: Session 34 · `ENGINE.md` §4 and §14, "designed 2026-11-25"**

1. **One edge a beat is `SOURCE` 2, in the core** (D64 item 2's "in the core"). One rule
   serves both edge sources; `SOURCE` 1 does not move by a bit.
2. **The first beat runs at a guess** (the last measured period, else the stored tempo),
   only with one edge a beat. Why: with no period the three steps inside the first beat
   would fire together on the second edge. One edge a step keeps its rule: changing it
   would move what exists for no one's asking.
3. **The measured tempo is a new field, `ext`, in the view's bytes 30 and 31,** in tenths
   of a bpm, 0 for none. Not chosen: putting it in the tempo field (bytes 4 to 7), which
   would move every fixture's edges run and leave bpm + slider B editing a number the
   display no longer shows.
4. **`ext` is 0 once an edge is a whole period late,** so a stopped clock shows `--`, not
   the last tempo.
5. **The mark is the label:** `ext` in place of `bpm` while the source is edges. A stand-in
   for the owner's eye, as every look is.
6. **The Rack menu's "CLOCK: one edge a beat"** is saved with the patch as `"clockBeat"`;
   Initialize clears it.
7. **Not built: a Rack self-test on a beat clock.** The self-test's patch clocks a step an
   edge; the core's tests hold the beat rule, and the module's part is choosing the source
   (a pure function, tested) and one label. The owner's check is Clocked at ×1.

### D101 — The beat clock, three gaps closed after review: play waits for the beat, a pause is a first edge, a rate change carries the beat
**2026-11-25 · Fable, after the review of Session 34 (each finding checked against the code) · the owner's to overrule with O27 · not built: Session 35 · `ENGINE.md` §4, "Ruled 2026-11-25 after Session 34's review"**

D100 did not say what play does on a beat clock, what an edge after a pause measures, or
what a rate change does to the kept guess. Session 34 built the nearest reading of each
(marked ⚠), and a reviewer showed all three play wrongly:

1. **Play starts the pattern on the next edge,** not on the next interpolated step.
2. **An edge more than two periods late does not measure;** the beat after it runs at the
   guess. Not chosen: leaving it, which fires three steps at once after any pause.
3. **The guess, the period and the frames since the edge are rescaled with the rate.**
4. **Left:** one edge a step keeps every one of its rules, pauses included (it only holds
   back swung ticks there). The tick counter's wrap is misaligned for one beat every 26 days
   at 300 bpm, as D42 has it for steps.

### D102 — The core's cost a frame: three attempts compared, Codex's adopted, Antigravity's to be designed in
**2026-11-25 · Fable · asked for by the owner ("feel free to use codex and / or the google one ... for an attempt at optimisations as well, and then compare") · the owner's to overrule · Session 36 builds item 1 · `harness/efficiency-candidates/README.md` has the table**

1. **Codex's patch is adopted whole.** Beat 36.4 → 14.3 ns a frame, idle 6.0 → 3.7, every
   case under the build before Session 32, the `.wasm` 1.8 KB smaller. It is small enough to
   own (two files), both hosts gain, and three kinds of evidence agree no byte moves:
   `make test`, 10 000 fuzz seeds, and a reviewer's argument path by path.
2. **Antigravity's is the fastest (beat 9.5) and is not adopted whole.** No byte moves there
   either, but it buys its speed with code a maintainer must keep in step by hand. Session
   37 is a design pass: which of its parts are taken as they are, and what tests hold a fast
   path to the general one before any is.
3. **Opus's is not adopted:** native only. Its diagnosis of Session 32's regression is kept
   (`LEARNINGS.md`).
4. **The fuzz stays:** `harness/fuzz.cpp`, `make fuzz OLD=<library>`. Why: it is the only
   check here that an efficiency change moves no byte on inputs nobody thought to write a
   test for. Not in `make verify`: it needs an older build to compare with.
5. **Order:** Session 36 before Session 35, because 36 gives back 1.8 KB of the `.wasm`'s
   50 KB and 35 would otherwise pass the bar.

### D103 — The beat clock: an edge is a pause only against a measured period
**2026-11-25 · Fable, after the review of Session 35 · corrects D101 item 2 · the owner's to overrule with O27 · not built: Session 38 · `ENGINE.md` §4, "Ruled 2026-11-25 after Session 35's review"**

D101 item 2 compared every edge with `2 × period`, and after a pause `period` is only the
guess. A reviewer showed a clock that drops to under half the guessed tempo (120 to 55 bpm)
is then never measured again; worked through and confirmed. Now an edge is a pause only
when `measured` is set. One slow edge is still read as a pause, and the next one measures.
Why it was missed: the ruling's own worked case stopped at the edge that ends the pause;
one more edge would have shown it.

### D104 — The owner's rulings on the run of 2026-11-25: all seven as recommended
**2026-11-25 · decided by the owner ("I'm happy with all recommendations") · on the seven rulings of the run's Handover (`PLAN-HISTORY.md` once moved) · before hearing the builds: the ear may still overrule 1 and 2**

1. **Effect 1 as designed (D98; O26): accepted.** A ringing note changes speed on the frame
   1 comes on or goes off; a returned sound is left as it came; VOICES carries the slowed
   sound. If the top is too bright by ear, a low-pass after it is a small build.
2. **The clock in Rack as designed (D100, D101, D103; O27): accepted,** `ext` in place of
   `bpm` as a stand-in for the eye.
3. **P1's bar for the `.wasm` goes from 50 KB to 64 KB.** Why: it was set when the file was
   5 KB, to keep the page's download small; at 48 KB the next feature would pass it, and a
   builder may not move a pass bar. 64 KB is still one small request on a phone. P1's
   result of 2026-11-19 stands as recorded.
4. **Session 37 goes ahead when wanted:** a design session for Antigravity's parts (D102).
5. **Rack's next idle cost is built:** Session 39, the jacks' sixteen channels worked out
   only when something reads them.
6. **Session 33's edge is accepted:** two mapped parameters changed inside one 16-frame
   window may lose their order. A hand cannot make it.
7. **Session 36's trade is kept:** the path for every sound returned costs the 50-channel
   layout 2.2 ns a frame, which still reads 21.2 from 40.3.

### D105 — The core's cost a frame, the rest: one mask, one place that asks a voice, one mix; the model grows before the code
**2026-11-25 · Fable · Session 37, the design pass D102 item 2 and D104 item 4 asked for · the owner's to overrule · not built: Sessions 40 to 42 · `harness/efficiency-candidates/antigravity.patch` read whole, against today's core (58e4ceb)**

What is at stake, so nobody over-reads it: the beat costs 14.4 ns a frame, which at 48 kHz is
0.07% of one core. Antigravity's 9.5 would save 0.02% of a core a module in Rack; "all" 47.1 →
29.3 saves 0.09%. A phone is slower by a factor not measured ⚠. So the speed is small. What the
pass is worth beyond it: the mix written once where today it is written twice, one place that
asks a voice where today there are two, a smaller `.wasm` and engine, and a model and a guard
that hold every short way round from now on, whoever adds the next.

**The four rules a part must meet to be taken** (this is what "no rule written in two places"
comes to, part by part):

1. **One invariant, Session 36's, and no second.** A track out of `active_tracks` is silent,
   code voice and sample, so the +0 it is given is the +0 asking would give. A *set* bit for a
   silent track must always be safe: nothing may be wrong because the mask said "maybe". So
   Antigravity's `step()` is not taken (a voice's body without its first test: called on a
   silent Kick it gives −0, `sine × 0`), nor its `code_active` and `sample_active` (two more
   masks, each with its own rule for when a bit may clear). Every voice's `next` keeps its
   first test. Why: the patch's speed leaned on three masks being exactly right; ours leans on
   one being never too small, and that one is checked on every frame of every test.
2. **One place asks a voice.** A list of sixteen lines, one a track in track order, written
   once as a macro inside one function: `if mask has t { code voice's next, plus the sample's
   if it sounds, × LEVEL }`. `sound`, `sound_slow`'s fresh frame and `slow`'s "asked once" all
   call that function with their own mask. What each caller does with a value stays the
   caller's, as today (Codex's review, finding 4): the render callers let a track go on the
   frame it gives +0 and says silent; `slow` lets none go, and writes `from = to` for every
   sound that became slowed, the +0 of a silent one included (a stale end from an earlier run
   must not survive). `Voices::ask` and its jump table go. Why: each voice's `next` then has one caller and is inlined once (the Opus
   attempt's finding, `LEARNINGS.md` Session 36: a second caller is what cost Session 32 its
   4 ns), and the direct branches are what Antigravity's `sound` and `sound_upper` buy, for
   all sixteen and for samples, not for tracks 0 to 3 and code voices only. Whether the first
   four lines sit in the frame loop and the other twelve out of line is where code lands, not
   a second path: the same macro, placed by the bench.
3. **The arithmetic of zeros lives in one type.** Skipping a silent track's addition is only
   right because of three facts about +0 and −0, which the patch restates in comments at six
   places. They go in one small type (`Sum`, in `bus.rs`), with a test that holds each to the
   plain loop: (a) the plain sum `v[0] + … + v[15]`, when every track out of `mask` is exactly
   +0, is the masked additions in track order from −0 if `mask` is all sixteen, else from +0;
   (b) a sum from +0 (§18's `bus` and `rest`) is the masked additions from +0, whatever the
   mask; (c) with every sound in the effects, `bus` is (a) `+ 0.0` and `rest` is +0. Checked
   here by brute force before it was written down: six tracks of ten values (±0, ±1, the
   smallest denormals, ±3e38, 0.1, 2²⁴), every combination, four masks each, 4 000 000 cases,
   none different. A mask too large is always safe (it adds a +0 the plain loop adds too).
   Three things the review pinned down (Codex, findings 1, 5, 8). The `Sum` is over the
   sixteen values the frame **emits**, so under effect 1 it is taken after the lines, with
   every slowed sound in the mask: a line still sounds on frames that ask no voice, and after
   its sound's bit has cleared. "Zero" is `to_bits() == 0`: a voice does give −0 (the clap,
   the frame after its hit). And a group left out is left out of the mask, never subtotalled:
   one order of addition, track 0 to 15 (`−2²⁴, …, 2²⁴, 1` is 1 in order and 0 by groups). In a
   loop layout the bus on channel 17 is fact (b) on every frame, idle or not.
4. **§18's mix is written once:** `rest + bus + w × (wet − bus)`, in one function both
   `Bus::mix` and `Bus::looped` call (today each has its own copy; the patch has five). Not
   taken, each because it restates the mix or a zero fact for under a nanosecond by the
   patch's own numbers: `mix_bus_only`, `mix_echo` and `mix_feedback` as tail calls, effect
   1's `(rest + bus) × gain`, `mix_bus(rest, bus, 1.0)` for the loop, the quiet frame written
   as a literal 0, voices written straight into the frame, the block's scratch array.

**Taken as written,** each alone, ported onto today's core, kept only if measured (item 8):

5. `Clock::advance` returning the first tick and a count (no closure in the frame loop);
   `clear` as loops; the cold handlers out of line (`key_down`, `key_up`, `param`, `own_out`,
   `Clock::edge`, every `tune`); the hats' and toms' ranges in a table and a flag, out of each
   voice; `Tone` and `Bass` as two types; `base_inc` in the kick, the synth snare and the toms
   (`(base × (1 + 0)) as u32` is `base as u32`); the six squares counted in integers (one
   helper for the hats' six and the cowbell's two: the sum is one of −6 to 6 in twos, exact in
   an f32, never −0); the volume read again only on a frame with a command (as `effect` is
   already); the grid's wrap by a subtraction (with the `%` kept behind it for a rate under
   12 kHz). `pi_size` falls; no host may name its value.
6. **The bus's steady path, with a guard.** `Bus::advance` skips `Bus::frame` when the effect
   heard is the one `frame` last left fully ramped and tuned at this rate, and no tick came
   (effect 1 steps its grid there; the grid's step is one function both call). That is a
   cached "frame would change nothing", so it gets what the mask has: in a build with debug
   assertions, the skip and a full `frame` are both run from the same state, on copies, and
   every field must come out the same bits, the grid's three included (a guard that let the
   grid differ would pass a skip that forgot to step it: Codex, finding 6). Every test frame
   then checks it. The grid's step is also held to the old `%` by its own test, at rates
   down to 3 Hz, since guard and skip share it (finding 7: at 8 kHz one subtraction is not
   enough, and no harness here runs under 44.1 kHz).
7. **The no-audio call out of the audio loop, the frame's first half written once.** Commands,
   then the clock, then the ticks: one inlined function, called by the loop with a buffer and
   by the loop without. The patch wrote that half twice. The audio loop takes its frames by
   `chunks_exact_mut`: `abi.rs` already gives `process` a buffer of exactly `frames ×
   channels` in a known layout, or none, and a `debug_assert!` says so. A call with no buffer
   no longer multiplies by its channel count (a build with overflow checks trapped there on a
   null buffer and 2³¹ channels: gone, and meant to be).

**How a part is judged:**

8. Each part is one commit's worth, measured alone against the build before it by `make pairs`
   (CPU 2, ten rounds). Kept if no case reads slower outside the spread and it either gains
   0.3 ns on some case outside the spread, or shrinks the `.wasm` by 200 bytes, or removes
   code. Otherwise left out and named in the Handover with its numbers. Two parts are
   options by this bar and not designs: the lines of effect 1 and the loop's returned sum
   taken **by fours** (a group of four exact +0s skipped, the same code for all four groups:
   the general form of the patch's "tracks 4 to 15 are silent" test and of its chunk skip).
9. **D104 item 7 is measured again.** Codex's path for every sound returned cost the 50-channel
   layout 2.2 ns. With the sums masked it may buy nothing: if `loop`, `loop fx` and `loop in`
   read no worse without it, it goes, and `sliders` gets its 2 ns back.
10. **The model before the code** (Session 36's review, finding 1). `quiet.rs` holds the engine
   to itself. The model that is written apart is `Model` and `Voicing` in `tests/bus.rs`; it
   reads layout 17 only. Session 40 grows it to every layout (the loop's returned sounds, FX
   RETURN, the sliders out) and drives it with a seeded tour: hits on all sixteen tracks,
   samples on some, sounds switched in and out of the effects, every effect, routes, rate
   changes. It runs in `cargo test`, a debug build, so the guard meets it. All of it passes on
   today's core before any part is ported, and catches a planted fault in each of today's
   three short ways.
11. **The fuzz meets the guard** (finding 2): `make fuzz` builds a third library with debug
   assertions on (a cargo profile inheriting release) and runs the same seeds on it; it must
   finish and give the release build's lines. And `--stats` counts the frames that took each
   short way (every sound in the effects, returned, slowed; the steady bus; a quiet frame), so
   a gate the seeds never open is seen, and given a choice of the PRNG if so.
12. **The bar for every build session:** `make fuzz` against the library from before the
   session, 10 000 seeds, no byte different; the report and the 432 render files the same
   bytes; the model's tour. Voice arithmetic (item 5's `base_inc`, the squares) is held by the
   fuzz and the renders, since the model shares the voices' `next`.
13. **The bench gains what Rack pays:** a case of 17 channels, one frame a call, the way the
   module calls. Every case today is blocks of 128; a per-call cost is in none of them.
14. **Read by Codex before any of it was built** (`gpt-6.2-sol`, high effort, read only: the
   owner offered it). Twelve findings: six changed this decision or the lists (the sum taken
   over what is emitted; the three callers' bookkeeping; the bus on channel 17 while idle;
   the guard comparing the grid; a low-rate test of the wrap; `make web` before each part's
   `make test`), three found nothing in the clock, `base_inc` and the squares, and two are
   older than this design and are D106 and O28.
15. **Expected, not measured ⚠:** the beat between Antigravity's 9.5 and today's 14.4, nearer
   the first. After this there is nothing left in the frame but single nanoseconds:
   recommended that Session 42 is the last efficiency session on the core until a profile of
   a real patch or a phone says otherwise.

### D106 — Effect 14's loop is at least one frame long
**2026-11-25 · Fable, from Codex's review of D105 (finding 3) · the owner's to overrule · not built: Session 41's first part · `core/src/bus.rs`, `comb_frames`**

`pi_init` takes any rate. Under 28 Hz `comb_frames` is 0, and at 3 Hz a line of one float is
accepted: `feedback` then moves its head to 1, never meets a comb of 0, and writes past the
line the host lent. Traced, not run. No host asks for such a rate, but the ABI allows it and
the write is in the host's memory. Ruled: `comb_frames` is never under 1. Why this and not
"14 is no effect when the comb is 0": one `max`, no new state, and `head < comb <= delay`
holds again at every rate a line can be lent at. It moves bytes only under 28 Hz, where today
there is no behaviour to keep. A test first: 3 Hz, effect 14 held, a line of one float with
guard floats round it, a returned sound moving; the guards untouched.

### D107 — After Session 41: the bar reads placement apart; the cost of a call is left
**2026-11-25 · Fable · on Session 41's five questions and Session 40's fifth · the owner's to overrule · Session 42 builds items 1 and 2**

Session 41 kept three of Antigravity's nine parts and left six, most for 0.1 to 0.3 ns on
cases the part's code never runs in.

1. **D105 item 8's bar, amended:** a case reading under 0.3 ns slower counts against a part
   only if that case's frames run code the part changed. Otherwise it is where code landed,
   and the commit says so. Why: at 0.3 ns (0.0015% of a core) the bar was measuring the
   linker. Larger than 0.3 still counts, whatever the cause: the owner pays it either way.
2. **Part 1 is taken by that** (the cold handlers out of line, `clear` as loops): the `.wasm`
   3.9 KB smaller, for idle 3.7 → 3.9 by placement. Session 42 ports it first.
3. **Part 8, the steady bus, stays out.** 1.0 to 1.7 ns on frames with an effect held, for a
   cached state and its guard. Not worth a second thing that must be kept right.
4. **Parts 2, 6, 7 and 9 stay out:** no gain, or a loss where Rack is (the no-audio split
   cost `rack` 3 ns; the cached volume 0.5).
5. **The cost of a call a frame is left as it is.** Rack calls one frame at a time, and that
   costs 7 ns over the frame (`rack` 21.7 against `both` 14.6). Measured in a scratch build:
   reading what is heard afresh on every call is 1.0 ns of it (`rack` 21.7 → 20.7, `rack lp`
   23.8 → 23.1); the rest is the call, its slices and its counters. Keeping what is heard
   across calls needs a flag every load, loan and rate change must set: one more invariant
   for 0.005% of a core. Not built, not planned.
6. **`make fuzz` stays out of `make verify`:** it needs an older library to mean anything.
7. **Session 40's four as-built readings** (`ENGINE.md`, ⚠ "as built, Session 40") stand as
   built until the owner rules: they are what every build since Session 24 has done.

### D108 — After the reviews of Sessions 41 and 42: a zero's sign in Rack is accepted; the Sum step is ruled in
**2026-11-25 · Fable · from Codex's read of the built code (by reading, not run) and a second reviewer's runs · the owner's to overrule · nothing to build unless overruled**

1. **D105 item 3's three facts hold where underflow is gradual, and not where it is flushed.**
   The brute force of Session 37 ran in standard arithmetic, as the `.wasm`, the harnesses
   and the fuzz do. Rack runs its audio thread with flush-to-zero on: there a sum of two
   numbers that underflows is −0, not a denormal. The old loops went on to add a silent
   track's +0, which made it +0; the masked sums skip that addition and leave −0. So in
   Rack, on a frame where the sounds summed cancel to within 1e-38 (two returned signals
   dying away, for a frame), the mix or the bus can read −0 V where Session 40's build read
   +0 V. Found by Codex reading `Sum` against Rack's float mode; not run. **Accepted.** Why:
   nothing sounds different and nothing downstream tells the two zeros apart; §11's "the
   same bits on every host" never held under flush-to-zero, where every underflow already
   differs from the phone's; and the exact fix (one `+ 0.0` for each gap of silent tracks
   in the walk) spends part of what the sums gained to keep a sign nobody reads. If
   overruled, that fix is the build, with a test that sets the float mode.
2. **The `Sum` step is ruled in** (Session 42's question 1): alone it read fx 1 0.5 ns
   slower, and the step after it, which needs it, left fx 1 under where it began. D107 item
   1's bar is read on the last of a run of steps when each needs the one before. Why: the
   bar is there to keep out what costs, not to forbid an order of work.
3. **Three small things the reviews found, none built:** `rest = +0` is spelled in
   `Bus::sums` and belongs in `Sum` (fact (c)'s other half); `make fuzz` should take its
   rates from a variable (a reviewer ran 46 000 seeds at eleven other rate sets from 28 Hz
   to 192 kHz, and 12 800 on the two `.wasm` files, all the same bytes, with a scratch copy
   that did); `Bus::mix`'s masked path has no test of its own but the tour. For whichever
   session next opens `bus.rs`.
4. **What the second reviewer's "sound" missed, kept as a lesson:** it wrote "a sum that is
   not −0 never becomes −0 again", which is the very assumption item 1 breaks. Two readers
   and a brute force shared one unstated premise; the reader from another house did not.

### D109 — The owner's rulings on the evening's run of 2026-11-25: all five as recommended
**2026-11-26 · decided by the owner ("Happy with all your recommended answers") · on the five rulings of the run's Handover (`PLAN.md`; `PLAN-HISTORY.md` once moved) · nothing to build**

1. **Efficiency work on the core stops here (D105 item 15): accepted.** Session 42 is the
   last until a profile of a real patch or a phone says otherwise. Why: what is left in a
   frame is single nanoseconds, and what is left against Antigravity's numbers needs the
   invariants D105 refused.
2. **A zero's sign in Rack under flush-to-zero (D108 item 1): accepted.** Still found by
   reading, not run.
3. **O28: accepted as outside the contract.** A sum that overflows gives a not-a-number
   whose bits no rule fixes. `ENGINE.md` §11 now says so, and names item 2's zero beside it.
4. **Session 40's as-built readings (`ENGINE.md` §18 and §19, "as built, Session 40"; D107
   item 7): accepted.** They are the contract now, not a baseline waiting for a ruling.
5. **The cost of a call a frame in Rack is left alone (D107 item 5): accepted.**

### D110 — The order from here: its own repository first, public and quiet; then patterns; the backlog becomes issues
**2026-11-26 · decided by the owner, in Session 43 (a planning session; nothing built) · overrules the README's "once the proofs pass" for the move · narrows D19 and O7 · the items marked ⚠ are the session's readings, the owner's to overrule**

How we got here: the session sized each row of "Not planned yet" and recommended patterns
first. The owner: "I feel like we should do 13 first. Just a repository in my github accont
named pocket-instruments", and "the very next piece of work will be 9 - since we really
need multiple patterns and copy and paste".

1. **The instrument moves to its own public repository now,** `kinggs/pocket-instruments`
   (the owner: "I think it's time to go to a full repo now yes"). Before the proofs pass,
   which the README had as the condition. **Public and quiet:** no announcement and no VCV
   Library submission until P9; the README says it is not affiliated and uses the makers'
   names only to describe. Why this is not the release D19 and O7 guard: `sidequests` is
   public already, so nothing new is shown; what they guard is showing it to people and to
   Teenage Engineering, and that still waits for the showpiece. The plugin's slug can change
   until the Library has it (O3).
2. **What comes across:** this folder's commits; the design documents (`ENGINE.md`,
   `DECISIONS.md`, `REFERENCES.md`, `PROOFS.md`, `LEARNINGS.md`, `WORKFLOW.md`, `VOICES.md`,
   `RACK-RULES.md`) under `docs/`; `PLAN.md` and `PLAN-HISTORY.md` frozen under
   `docs/history/`, because the record of why must survive. **No live plan file:** the
   owner: "the very next step would be to convert the entire rest of our plan / backlog into
   issues on Github. And from there we will follow normal PR cycles (with simple PR
   templates specified in the project)". ⚠ Read as: CI must pass, no approval is required
   of a second person, merges are squashed.
3. **A proper open-source project:** a README that plays first and then says why it
   exists (the owner: a deep love of the pocket operators; a need to bring them into Rack;
   several instruments, connected, playable on the web; a place to learn and practise;
   links to Teenage Engineering to buy the real ones; why MIT, D41), a licence file,
   credits linking every inspiration and connected open-source project, contributing
   rules, a code of conduct, a security policy, issue forms, a pull request template, and
   `AGENTS.md` with `CLAUDE.md` pointing to it.
4. **Built for several instruments, with nothing made generic yet.** By host at the top;
   one Rack plugin with a module an instrument and its expanders; one site with a page an
   instrument; one core crate until a second instrument says what is shared (README rule
   5 stands). Which instrument is second is not chosen (O30).
5. **In `sidequests`:** the folder becomes a pointer once the new repository builds and
   serves; the landing page gains "Graduates" ⚠ (the owner offered alumni or graduates:
   "sidequests that grew up"; Sessions may be the next); what graduating taught is kept in
   `sidequests`, in `GRADUATING.md`, a skill once it has been done once.
6. **Then patterns:** sixteen, choosing, copy, chains (`WORKFLOW.md`'s "later" rows). The
   step multiplier after.
7. **An agent can play the instrument,** not only build it (the owner: "Please create a
   4-pattern Amen Break on my pocket instrument"). First a readable beat file, designed
   with patterns, a small command that checks, renders and packs one, and a skill that
   says how. Why one file: the link that carries a beat, saving on either host, a pattern
   library and an editor all want the same thing. Driving a running Rack or page live is
   parked as its own issue.
8. **Asked for by the owner in the session, each an issue from day one:**
   - A lane and chain editor as an expander, and on the page: every sound a row of sixteen
     steps, the chain a strip, copy and duplicate. **Our own, with no source named.** The
     owner first pointed at PO-PatchStudio; it is closed, its licence forbids derived
     works, and a grid of steps belongs to nobody. The owner: "We will just do our own."
     Nothing of it is read, copied or credited.
   - Pocket Operations' patterns (Paul Wenzel), loadable, "fully attributed, with links
     back to the original owner". Nothing of it enters the repository until its licence
     is read or its author says yes (O29).
   - VCSL (Versilian Studios, CC0) auditioned for the starter pack beside ours, by ear.
   - Install as a fullscreen app; landscape as well as portrait if it is not much.
   - The look again, run by the owner from Claude Design: a key can say more than the
     hardware's (chosen, written, playing, an effect playing).
   - `libpo` (Eric Lewis, MIT) read: beats to and from a real PO-32 or PO-33 as sound.
     ⚠ It is another's reading of the hardware's formats; whether README rule 6 and
     D67 item 3's "ported with credit, not linked" let us use it is that issue's first
     question. The PO-12 has no such transfer.
9. **Not ruled, carried as issues:** the order after patterns; O20; whether the four
   conditional fixes are parked (`PLAN.md`, "If the ear asks"). The session's
   recommendations are in Session 43's Handover.

Not chosen: patterns first and the move last (the session's recommendation: the move
waited on the proofs and the name). The owner's order puts the project where its issues
and its contributors can live before the largest piece of work is cut up.

(Annotated 2026-11-26: item 8's naming of the closed editor is kept as record, and D118 item 1
says why that derives nothing from it.)

### D111 — The instruments are named by role, Rhythm and Sampler; the second is a sampler; a terminal host proposed
**2026-11-26 · decided by the owner, between Session 43 and the move · answers O30 · item 3 is proposed, not ruled**

1. **Named by role, no numbers:** the instruments are **Rhythm** and **Sampler**. The owner:
   "Rhythm and Sampler it is"; "numbering is a little too close to home again". ⚠ "rhythm"
   is also the word on the PO-12, so the name search (O3, O6) covers the instruments' names
   as well as the family's.
2. **The second instrument is a sampler,** inspired by the PO-33 K.O! and its Street Fighter
   edition, the PO-133 (O30). The owner: "we're committed to a sampler next ... I think
   sampler will pair really nicely with the rhythm". It comes after patterns (D110 item 6),
   so the two share one idea of a pattern. What it shares with Rhythm is its design pass's
   first question; nothing is made generic before then (README rule 5).
3. **Proposed, not ruled: a terminal host,** a third host beside the page and Rack, from the
   same core, as a stretch part of the showpiece. The owner: "I would LOVE to do a linux /
   omarchy TUI for this ... Then we have Web, Rack and TUI to show why this is such a
   powerful idea." Whether it is part of the showpiece is the owner's to rule; recommended:
   a stretch part, the gate does not wait for it.

(Annotated 2026-11-26: item 3 is ruled by D118 item 3: the terminal host is part of the
showpiece.)

### D112 — A key's lights mean the same with write on or off; effects light keys, in a dye of their own; where a sound comes from is a small mark
**2026-11-26 · decided (owner, in a design session on a private Claude Design canvas) · carries out D110 item 8 · supersedes D37's and D82's by-mode reading where item 1 changes it, D66 item 3's "No key lights for an effect", and the madder of D81 items 1 and 2 and D82 item 1 · nothing built**

How we got here: the owner and a design session drew, on one canvas, a terminal host, the
lights of a key for every host, one keyboard map with a keys helper, and a new place for
Rack's jacks (D112 to D117; the boards are in `design/tui/`). Nothing was written to a
repository that day; a second session logged it from the first's hand-over. So the rulings
below are as the design session reported them, in the owner's words only where quoted. On
the problems the session listed (O31 to O35) the owner said: "Happy with your problems. Lets
just log them and/or get a claude code session working on them". ⚠ marks a reading the
logging session made.

1. **Every light on a key means the same with write on or off.** Sound *n* sounding always
   shows on key *n*, as a small core in the middle of the key and not the whole face. So:
   - A firing shows with write on too. D83 had accepted the reading that with write on a
     firing does not whiten a key; that reading ends.
   - A key whose sound fires no longer goes white all over (D82 item 4, and `design/DESIGN.md`'s
     "fired"). White over the whole face, pulled in, is a finger and nothing else.
   - ⚠ The stitch then shows with write off as with write on. D82 item 3 had no stitch
     with write off ("three kinds of light on a grid nobody is editing is one too many").
     This follows from the ruling's words; the owner was not asked about the stitch alone.
   - The rows for a held key (bpm, sound or pattern held: D51, `ENGINE.md` §14) are not
     about write and stand.
2. **Effects light keys.** Effect *n* being heard shows on key *n*. This supersedes one
   sentence of D66 item 3, "No key lights for an effect"; the rest of D66 stands. The owner's
   reason, as reported: we are no longer tethered to the hardware's single LED. The display
   still says an effect with its block and the lane's ticks (D81).
3. **Effects get a fifth dye of their own,** proposed as `loom/fern`, `#6FD6A0`: the fx
   key's band, the display's fx block, the lane's ticks and the effect light on a key. Sound
   stays madder. This settles the mistake D82 item 1 left for the owner's eye (D81 called
   madder "the fx key's own colour"; it is the sound key's): the answer is neither madder
   nor ecru. ⚠ The value is a proposal, and its contrast is by arithmetic only
   (`design/DESIGN.md`, "Tokens").
4. **Where a sound or an effect comes from is shown only while sound or fx is held or
   latched,** as a small mark in the key's top left corner. Sounds: built in code, no mark;
   a sample, a short dash; back in from a cable (RETURN), a ring. Effects: ours, no mark;
   Rack's beside ours, a ring; Rack's in its place, a solid disc.

How each light is drawn is D115, proposed. `ENGINE.md` §14 and §17 are not changed by this
decision: what the view must carry for these lights is O32, and those sections change with
its answer. Until then they describe what is built.

Not chosen: keeping the hardware's rule that no key lights for an effect (D66 item 3, D22).
The workflow is still the thing kept faithful; what a key can say is ours (D36, D110 item 8).

### D113 — The latch is Shift, on every host
**2026-11-26 · decided (owner, in the same design session; as reported) · supersedes D61's Ctrl+click · D60's rules and D78's rule for fx are kept · hosts only, the core does not change · nothing built**

1. **Shift+click and Shift+key latch** sound, pattern, bpm, function or fx: on the page, in
   Rack and in the terminal. Ctrl+click (D61) goes.
2. **What a latch does is unchanged.** Sound, pattern, bpm and function let go after the
   next key (D60, D61). fx stays latched until it is Shift-pressed again, and is down only
   while a grid key is down (D78).
3. **Why Shift:** a terminal cannot carry Ctrl+key. Ctrl+I is Tab, and Ctrl with a digit is
   not sent. One rule on every host needs a modifier every host can read (D22).

Until it is built the page and Rack still latch by Ctrl+click, and `docs/WORKFLOW.md`, the
page's own help and `design/DESIGN.md`'s older lines still say so.

⚠ Not checked, for the build: whether Rack gives Shift+click on a control a meaning of its
own (R47 was read for Ctrl and for the right-click); and that in a terminal without the
kitty keyboard protocol Shift+`7` arrives as `&` on one keyboard layout and as something
else on another (D116).

### D114 — Rack's jacks: CLOCK and RESET left of the display, AUDIO right of it, ten sixteen-channel jacks in one row along the bottom
**2026-11-26 · decided (owner, in the same design session; as reported) · supersedes D76's two rows and item 1's positions · D76's grouping by kind, its item 3 and its item 4 stand · the width is not ruled (O34) · nothing built or drawn by `make_panel.py`**

1. **"Layout B":** CLOCK over RESET at the left of the display, AUDIO at its right, and the
   ten sixteen-channel jacks in one row along the bottom, in four groups: the sounds
   (TRIGGERS, VOICES, RETURN), slider A (out, in), slider B (out, in), the effects (FX
   GATES, FX SEND, FX RETURN). An output still sits beside the input that answers it, and
   each group still reads left to right as it is patched (D76).
2. **The owner is open to a wider module.** Whether it stays 24 HP or goes to 27 is O34.
   (Annotated 2026-11-26: 27 HP, D119 item 1.)
3. **Port numbers do not change** (D76 item 2, `docs/RACK-RULES.md`): a patch keeps its
   cables; only the picture moves.

Why, ⚠ as the logging session reads the boards (the hand-over gave no reason): one row
keeps every cable below the keys and puts a patch's start and end beside the display. D76
was "accepted for now", to be judged in use; this is the first change that judging made.

Not chosen: the ten jacks in a column down the right side (about 29 HP, and the cables hang
over the labels below them: R36).

The arithmetic, both widths, the labels and what is not drawn are in `design/DESIGN.md`,
"Layout B". ⚠ None of it has been through `make_panel.py --check`.

### D115 — A key's lights, from the outside in; and Loom in a terminal's cells
**2026-11-26 · proposed (the design session; drawn, not rendered and checked) · draws D112 · changes D36's "two lights to a key" · every look is a stand-in until the owner rules**

1. **Six lights and a mark, from the outside in:**
   - **frame**, the outer band, ochre: the step that is playing (as D36);
   - **twill**, a hatched band inside the frame, fern stripes and ground stripes: effect
     *n* is heard. Hatched so that it reads the same on a lit key and a dark one;
   - **field**, the face, ecru: the chosen sound has a step here (as D36, D71);
   - **core**, a patch in the middle with a dark line round it: sound *n* is sounding.
     White; fern when that sound is going through the effect being heard;
   - **stitch**, top right: another sound has a step here (as D36);
   - **bar**, along the bottom: the chosen sound or pattern (as D36);
   - **source mark**, top left: D112 item 4.
   Pressed stays white, pulled in. From the outside in they answer: where the bar is, what
   is done to the sound, what is written, what is sounding.
2. **No state is told by hue alone** (D36): the twill is hatched, the core has its dark
   line, and the marks differ by shape.
3. **In a terminal a key is 5 by 3 cells.** The frame is half blocks above and below and
   half-width sides; the field is the middle row's background; the core is the centre
   cell; the twill is the two cells either side of it; the legend is the keyboard key you
   press (`q`, not `5`).
4. **One departure from Loom in a terminal:** a cell holds two colours, so the dark line
   between a lit field and the frame is gone, and the two are told apart by lightness.
5. **With no colour** (`NO_COLOR`): normal, bold and reverse only.

Sizes, the states and what the boards leave out are in `design/DESIGN.md`, "A key's lights"
and "Loom in a terminal". ⚠ Proposed, not ruled one by one: the owner ruled D112's four
items, not each shape here.

### D116 — One keyboard map and one keys helper, on every host
**2026-11-26 · proposed (the design session) · builds on D28 and D113 · the single-key shortcuts are not ruled one by one (O36) · nothing built**

1. **What exists stays:** the grid on `1234 / qwer / asdf / zxcv`, sound, pattern and bpm
   on `7 8 9`, function, fx, play and write on `u i o p` (D28; `web/rhythm.html`'s `CODES`
   and `rack/src/Rhythm.cpp`'s `KEYS`).
2. **Proposed new, the same on every host ⚠:** `t` and `g` slider A up and down, `y` and
   `h` slider B; `space` play; `,` and `.` tempo down and up; `<` and `>` swing less and
   more; `-` and `=` volume down and up; `m` the sounds sheet; `?` the keys helper; `esc`
   lets every latch go. In the terminal also `:` for a command line (save, open, export,
   quit) and Ctrl+Q to quit.
3. **The helper is one sheet:** the map, the rule for two keys at once (hold, or Shift to
   latch: D113) and the one-key shortcuts. Opened by `?` or by a tap. ⚠ Where the tap's
   target sits on the page and on the Rack panel is not designed; suggested, a `?` in the
   display's corner.

Why one map: a player who learns it on one host has it on the others (D22, D28).

⚠ Not checked: each new key against what Rack and a browser already do with it; `?`, `<`
and `>` are Shift with another key, on a US layout, while Shift is now the latch (D113).

(Annotated 2026-11-26: items 2 and 3 are decided by D119 items 3 and 6, but for the
terminal's `:` and Ctrl+Q.)

### D117 — The terminal host's screen: 80 by 24, and a pocket size of 48 by 10
**2026-11-26 · proposed (the design session) · extends D111 item 3, which D118 item 3 rules: the terminal host is part of the showpiece · nothing built; a terminal host still needs its design pass (issue 8)**

1. **80 by 24 fits exactly:** a status line; the weave in half-block cells, 78 wide in 8
   rows; a row for the lane's ticks and a row of step marks; then the grid, the sliders
   and the function keys in the panel's order, left to right; then a footer of hints that
   changes with the mode.
2. **While a function key is held the display lists what each key now means** (sound held:
   the sixteen sounds by the key that chooses each).
3. **A pocket layout, 48 by 10,** for small panes: one light a key.
4. **Holds.** A plain terminal reports no key-up; the kitty keyboard protocol does. So a
   terminal that cannot report key-up latches on a plain tap. Effects are the hard case:
   O33.
5. ⚠ **Not checked:** only foot 1.28 was found on the owner's machine; it is believed to
   support the protocol and was not tested. tmux probably does not pass key-up through.
   Sound out (PipeWire) was not looked at.

`design/DESIGN.md`, "Loom in a terminal", has the rows.

### D118 — The owner's three rulings on the move: the editor's name kept, the support address kept, the terminal host in the showpiece
**2026-11-26 · decided (owner, after the move) · settles the three questions the move's hand-over left · rules D111 item 3**

1. **D110 item 8 keeps naming the closed-source editor the owner first pointed at,** as
   record. What it records is that nothing is derived from it, and why: a lane-based step
   sequencer (every sound a row of steps, a chain of patterns) is a well-established pattern,
   in Rack's sequencers and in hardware and software sequencers long before them. Ours is
   built from that common pattern and from our own documents, not from that editor or any
   other single one. The owner: "I don't mind naming it."
2. **VCV's public support address stays** where it appears (O2, `docs/PROOFS.md`,
   `docs/history/PLAN-HISTORY.md`): it is a published address. The owner: "Happy to keep
   support address."
3. **The terminal host is part of the showpiece** (D19, D22), beside the page and Rack. The
   owner: "yes - I want to include terminal in showpiece." D111 had recommended a stretch
   part that the gate does not wait for; the owner chose more. ⚠ What the showpiece's gate
   (P8, P9) asks of the terminal host is not yet written: the host's design pass (issue #8)
   says it.

### D119 — The owner's seven rulings on the design session: 27 HP, the jack names, the keys, the effects view, effects in a terminal, the `?` mark, a sound in use
**2026-11-26 · decided (owner, in the design session, each chosen from options put to him; as the design session reported) · answers O31, O33, O34, O35 and O36 · decides D116 items 2 and 3 for the page and Rack · changes `ENGINE.md` §14's sound-held row (item 7), to be designed in issue 101 · nothing built**

1. **The panel is 27 HP** (O34). The weave keeps its 78 cells and the core's weave is
   untouched. ⚠ Layout B's spacing is still arithmetic: it has not been through
   `make_panel.py --check`.
2. **The jacks are named by a group's name over a short word** (O35). SOUNDS: TRIG, OUT,
   IN. SLIDER A: OUT, IN. SLIDER B: OUT, IN. FX: GATES, SEND, RETURN. Panel lettering only;
   port numbers in code do not change.
3. **All the single-key shortcuts, the same on every host** (O36): `t` `g` and `y` `h` for
   sliders A and B, `space` play, `,` and `.` tempo, `<` and `>` swing, `-` and `=` volume,
   `m` the sounds sheet, `?` the helper, `esc` drops every latch. ⚠ The ruling as reported
   does not name the terminal's `:` and Ctrl+Q (D116 item 2): they stay proposed, for the
   terminal host's issue. ⚠ Still unchecked: each key against what Rack and a browser
   already do with it, and how far a slider moves for one press.
4. **Shift-latching fx shows the effects view** (O31). Latched, fx is down only while a
   grid key is down (D78), so it never wipes. A plain hold still clears, as the hardware
   (D66 item 2). The engine's rule does not change. ⚠ Touch never latches (D23), so a phone
   has no safe way in; not asked.
5. **In a terminal with no key-up, with fx latched, a tap on a grid key starts that
   effect, a second tap stops it, and a tap on another key switches** (O33). Where the
   terminal reports key-up, a real hold works as on the other hosts.
6. **The helper's tap target is a small `?` in the top right corner of the display glass,**
   on the page and on the Rack panel. The terminal's footer already shows it.
7. **New: while sound is held, a key's field is lit when that sound has at least one step
   in the pattern ("in use").** The field still means something is written here. This
   changes `ENGINE.md` §14's row for sound held, where the field is none (D51).

**How the work is cut.** The owner: "I feel like we're moving into issues that are too
granular. I want one good design pass (fixing / deciding the designs here, and then into a
single analysis and implementation of that design issue). And then one issue to implement
the TUI end-to-end." So issues 87 to 97 are closed into two: issue 101 for the hosts that
exist, its analysis first (what the view must carry, O32), and issue 8 for the terminal
host. ⚠ `CONTRIBUTING.md` still asks for a design pull request before a build one; inside
issue 101 the `ENGINE.md` change and its decision merge before the code.

### D120 — O32 answered: the view already carries D112's lights; two rows of §14's table change, no byte, no ABI, no fixture format
**2026-11-26 · designed (issue 101's analysis, for the owner) · answers O32 · designs D112 items 1, 2 and 4 and D119 item 7 for the page and Rack · supersedes §17's "the grid's table does not change" where the twill and the marks now show · nothing built**

The design session logged D112's lights as new view bits and an ABI change. They are not.
Every light can be read from bytes the view already has, or from what the host itself sent
the core. Only two rows of `ENGINE.md` §14's table change what they put in bytes that exist.

1. **What a host reads for each light** (`ENGINE.md` §14, "§14 and §17, designed
   2026-11-26"):

   | Light | Read from | In which rows |
   |---|---|---|
   | frame | the playhead (25) while flags 0 and 3 are set | every row, as before |
   | twill | key `heard − 1` while `heard` (55) is not 0 | every row |
   | field | bit *n* of field (12) | every row; the core fills it |
   | core | track *n*'s `fires` (32 + *n*) moved since the host last looked; held half a step, as the white was | every row, write on or off |
   | fern core | the core, while `heard` is not 0 and bit *n* of fx sounds (58) is set | every row |
   | stitch | bit *n* of stitch (14) | every row; the core fills it |
   | bar | bit *n* of bar (16) | every row; the core fills it, as before |
   | pressed | key *n* in `held` (8) | every row, as before |
   | source mark | `held` bit 16 (sound) or 20 (fx), or the host's own fx latch; then `sampled` (18), and the `ROUTE` masks the host itself sends | while sound or fx is held or latched |

2. **Two rows of §14's table change,** in `Engine::view`:
   - **Sound held: the field is the sounds in use** (D119 item 7): bit *n* is set when
     track *n* has any of its sixteen steps on. It was none (D51).
   - **Write off: the stitch is every other sound's steps,** as with write on. It was none
     (D82 item 3). This is D112 item 1's words, "every light on a key means the same with
     write on or off"; ⚠ the owner was not asked about the stitch alone, and D112 flagged
     it. One line to undo if he says no.

   Nothing else in the table moves: the bpm and pattern rows, the bar, and flag 4 ("the grid
   is sounds"), which still says what a tap does. Flag 4 no longer gates any light.
3. **The ABI number does not move,** as D82 did not move it: no byte is added or moved and
   the header does not change; only what two rows put in field and stitch. **The snapshot
   does not change.** **No new fixture format:** formats 2 to 4 already print `field=` and
   `stitch=`. The view lines those two rows reach are worked again by hand before the core
   changes (`fixtures/README.md`, "The views worked again for D120").
4. **The source marks come from the host's own knowledge,** not from new bytes. Which sounds
   come back by a cable and which effects are Rack's are the patch's (`ENGINE.md` §19: the
   `ROUTE` masks are neither saved nor in a snapshot), and the latch is the host's (D113:
   the core does not change). The host draws from the masks it last sent, so what it shows
   is what the core is doing:
   - sound held: a ring on key *n* where `ROUTE` 0 names sound *n*; else a dash where
     `sampled` names it; else nothing;
   - fx held or latched: a disc on key *n* where `ROUTE` 1 and `ROUTE` 4 both name effect
     *n* + 1; a ring where `ROUTE` 1 alone does; else nothing;
   - sound and fx both down: sound's marks, as sound's row comes first in §13 and §14.
   The page sends no `ROUTE`, so only the dash shows there (`design/DESIGN.md` said so).
5. **Readings made here, ⚠ for the owner:**
   - The core and the twill show while bpm or pattern is held too. D112 item 1 says every
     light means the same; the held rows change the field and the bar only.
   - "In use" counts all sixteen steps, whatever the length: a step past the length is still
     written, and comes back when the length grows.
   - Under effect 13 a note of a sound in the effects plays on the key four below it
     (`(m + 4) & 15`, D93), and that key's core is fern only if its own sound is in the
     effects. The view cannot say which note a firing came from.
   - Stopped, `heard` is 0, so no twill and no fern core (§17: nothing is heard stopped).
   - The bar shows as built: the chosen sound while sound is held, key 1 while pattern is.
6. **Not chosen:**
   - **New view bytes** for the marks (an echo of the `ROUTE` masks) or a "sounding" mask.
     The view's 64 bytes are all used; growing it moves `PI_VIEW_SIZE`, the ABI, every
     harness, `harness/race.cpp` and the hand-off, to echo what the host already holds. The
     `fires` counters already say "sounding" in a way a missed view cannot lose (§14).
   - **The core as the voice's own envelope** (lit for as long as the sound rings). It would
     need a byte a sound read from the voices on every view, and a decay has no clean end.
     The half step the white had is kept, and the owner judges it by eye (#9).

### D121 — The chosen sound's bar shows in every row but pattern held
**2026-11-26 · decided (owner, in issue 101's session) · changes §14's bar column; D120 item 5's "the bar shows as built" and D36's "while sound is held" for the bar end · ABI, snapshot and fixture formats stand · nothing built**

The owner: "I would love for the currently selected sound-bar (the little orange one at the
bottom of the number) to always be visible when we have a sound selected." Asked how, he chose
that the core fills it, not each host.

1. **The bar is on the chosen sound's key in every row of `ENGINE.md` §14's table but one:**
   bpm held, sound held, write on and write off. A sound is always chosen (track 0 at
   `pi_init`), so the bar always shows.
2. **Pattern held keeps the pattern's bar on key 1,** in the pattern key's ochre, as now: the
   bar then says the pattern. ⚠ A reading of "when we have a sound selected"; the owner was not
   asked about pattern held alone.
3. **With bpm held the bar shows too,** over the volume's fields. ⚠ The same reading of
   "always".
4. **No byte moves and the ABI stays 15,** as for D82 and D120: only which rows fill the bar.
   The snapshot does not change. The view lines that move are worked again by hand first
   (`fixtures/README.md`, "The views worked again for D121"). The hosts draw the bar from the
   mask as they already do and do not change; the page's and Rack's bar is madder for a sound
   and ochre while pattern is held.

Not chosen: each host drawing the bar from the chosen-sound byte (26) when the mask is empty.
It needs no core change, but every host, the terminal (issue 8) among them, would repeat the
rule, and D51 has the core decide what is lit.

### D122 — Kenny accepts issue 101's look; one press of a shortcut keeps the built steps, as defaults to tune in use
**2026-11-26 · decided (Kenny, after seeing issue 101's build; as relayed by the session that ran it) · accepts D112, D115's key lights and D119 item 1 as built on the page and in Rack · answers issue 111 · hosts only, the core does not change**

1. **The look of issue 101's build is accepted.** Kenny, after seeing it: "Happy with the
   looks." This covers a key's lights, `loom/fern`, the Shift latch, the shared keys, the keys
   helper and the Rack panel at 27 HP in layout B, as `design/DESIGN.md` describes them built.
   D115 item 1's lights and D112 item 3's fern value stop being stand-ins on the page and in
   Rack. ⚠ The words do not say the panel was seen with cables in, which issue 101 asked for; the
   terminal's screens (D117) are not covered: they were not built then.
2. **How far one press of a shortcut moves (issue 111): the steps the page and Rack already
   use, as defaults.** Kenny: "I don't really know. I think we should choose smart defaults
   and tweak them as we go on." So:

   | Keys | One press | Range |
   |---|---|---|
   | `t` `g`, `y` `h` | slider A or B, 4096 (a sixteenth of the travel) | 0 to 65535 |
   | `,` `.` | tempo, 1 bpm | 60 to 240 bpm, as the page's and Rack's shortcut clamp |
   | `<` `>` (Shift with `,` `.`) | swing, 1 of 48 | 0 to 48 |
   | `-` `=` | volume, 1 of 16 | 1 to 16 |

   A held key repeats at the keyboard's rate on every host. These are defaults, to be tuned
   in use: a later change to a step needs a decision but no design pass. The terminal host
   (issue 8) takes the same steps.

Not chosen: a larger tempo step with Shift (issue 111's suggestion for later); it waits for
playing to ask for it.

### D123 — The terminal host designed: its own crate on the core's library, the keys read from the terminal, hold where key-up is real and tap where it is not, sound by cpal
**2026-11-26 · designed (issue 8's design pass, for Kenny) · designs D111 item 3 as ruled by D118 item 3, D117 and D115 items 3 to 5 for the terminal · carries out D113, D119 items 3 and 5, D120 and D122 item 2 there · the engine does not change: ABI 15, the snapshot, the fixtures stand · nothing built**

`docs/TERMINAL.md` is the design; this records what it chose and why.

1. **What the issue did not know, tested on Kenny's machine** (R78 to R81): foot 1.28
   reports key-up through the kitty keyboard protocol; tmux 3.8 passes no key-up in any
   setting and does not answer the protocol's query; herdr 0.9.5 answers the query but sends
   each release at once after its press, so its key-up is not real; cpal plays through
   PipeWire with no xrun in five minutes, on its ALSA host and on its PipeWire host.
2. **Its own crate, `term/`, in its own workspace,** linking the core's static library
   through the C ABI: the same library, the same bits, the same contract as the C++ harness
   and Rack. Two dependencies, crossterm (terminal) and cpal (sound), each chosen because it
   also runs on Windows and macOS. The core keeps none.
3. **The host reads the keys itself on Unix,** from the protocol's sequences or plain bytes:
   crossterm's reader drops Shift where the protocol sends the shifted character, and Shift
   is the latch. A key is its place (the base layout key), as the page reads `e.code`.
4. **Hold where key-up is real, tap where it is not,** decided at start by the protocol's
   query, with herdr named as not real; `--keys` forces either. Hold is the page's latch
   logic. Tap is D119 item 5 for fx and a latch for the other function keys (D117 item 4).
5. **The proposed `:` (save, open, quit) and Ctrl+Q are built as written in D116 item 2,**
   ⚠ for Kenny to rule; "export" is left out.
6. **Every light on both screens,** the pocket size included: issue 8 asks it, where `Pocket`
   drew one light a key. In the pocket size the bar is an underline ⚠.
7. **The beat is the snapshot, in one file** under the user's data folder, read at start and
   written as it changes. One pattern; issue 4 is not waited for.
8. **P2 runs through this host's own key path:** the fixtures go in as the bytes a terminal
   sends, and the report must equal the other three.
9. **The binary is `pi-rhythm`,** a working name ⚠ until the family's name is cleared (O3).
   Nothing is packaged or published.

Not chosen:

- **A Rust dependency on the core as a crate.** `pi-core` builds no `rlib`, and its panic
  handler would clash with the standard library's; making it one changes the core for one
  host's convenience. The static library already exports only the `pi_*` symbols.
- **crossterm's key events on Linux:** they lose Shift on the shifted character (R78).
- **Holds trusted wherever the query is answered:** herdr would then lose every hold
  silently (R80).
- **cpal's PipeWire host as the default:** it needs `libpipewire` and `clang` to build, and
  ALSA reaches PipeWire, PulseAudio and plain ALSA alike; both were clean (R81). Kept as a
  cargo feature.
- **A screen library:** the screens are fixed grids; a cell buffer sends only what changed.
- **Waiting for patterns (issue 4):** the other hosts show one pattern today.

### D124 — "Kenny" for what Kenny rules, "the maintainer" in the rules; "the owner" goes
**2026-11-26 · decided (Kenny, in a design session) · changes the wording of the live documents and code comments · no behaviour, byte, ABI, snapshot or fixture changes**

Kenny: "I kinda hate 'The Owner' as wording. I think we either make it personal, saying
'Kenny', or we use first-person 'i', or somehow the maintainer team or something." Of those
three, Kenny chose the first, and the last without "team", each for its own kind of text:

1. **"Kenny" in rulings, quotes and records** of what Kenny decided, heard, measured or
   judged: "Kenny ruled", "Kenny's ear", "left for Kenny".
2. **"The maintainer" in rules for contributors:** `AGENTS.md` (its section "The
   maintainer's alone"), `CONTRIBUTING.md` and the `.github/` files. They must still read
   right if someone else joins.
3. **No first person.** Agents write most of these documents, so "I" would be ambiguous.
   No pronoun for Kenny either: none has been stated, so a sentence is phrased round it.
4. **The live documents and code comments are reworded now:** `AGENTS.md`,
   `CONTRIBUTING.md`, `README.md`, `CREDITS.md`, the Pages workflow, `design/`, `docs/README.md`,
   `ENGINE.md`, `PROOFS.md`, `WORKFLOW.md`, `VOICES.md`, `fixtures/README.md`,
   `samples/README.md`, and comments in `core/`, `rack/` and `web/`. Each ruling or quote keeps
   its date, its decision and its words; only the name changes.
5. **The append-only files are not rewritten.** `DECISIONS.md`, `LEARNINGS.md` and
   `REFERENCES.md` each get one line under their opening paragraph saying that "the owner" in
   an entry written before this one means Kenny. Nothing else in them moves, the Open table's
   old rows included; a new entry or row says "Kenny". The frozen `BRIEF-v0.1.md`, `REVIEW.md`
   and `docs/history/` are not touched; `docs/README.md`'s glossary says what "the owner"
   means there.
6. **The GitHub label `owner` is renamed `maintainer`** (Kenny, the same day). Its issues keep
   it. `if-the-ear-asks` now reads "Only if Kenny's ear asks for it". An "`owner` issue" in
   an entry before this one is a `maintainer` issue now.

Not chosen: first person ("I"), for item 3's reason; "the maintainer team", since one person
maintains the project; rewriting past entries, which this file's first line forbids.

The same preference is Kenny's for other open-source repositories. This repository does not
carry it there; a writing preference across repositories belongs in Kenny's own user-scope
instructions, which are Kenny's to change.

### D125 — One command, `pocket-instruments`: an intro and a menu of instruments, and a small config file
**2026-11-27 · decided (Kenny, ruling issue 122: "Take the recommendations") · supersedes D123 item 9 (the binary's working name) · bends "nothing generic until a second instrument needs it" for the menu alone · the terminal host only; the engine, the page and Rack do not change · nothing published**

Kenny, after playing the terminal host: "I think the TUI should actually be named
`pocket-instruments` that launches with a brief intro / help screen and a menu to decide which
pi (like rhythm) to run. And maybe some of the config?" Issue 122 set out the options; Kenny
took its recommendations.

1. **The command and its package are `pocket-instruments`.** `pocket-instruments rhythm` goes
   straight into Rhythm. One name for the family on the command line, in a package and in the
   data folder it already uses (`~/.local/share/pocket-instruments/`). `pi-rhythm` goes with no
   alias: nothing was published under it. ⚠ The family's name is still not cleared (O3, issue
   45): publishing waits on that, the command does not.
2. **With no instrument named, it opens on one page:** what it is, the homage line, a menu with
   a line an instrument (its key, its name, a few words), the settings it will play with and
   where each came from, and the keys: a number or enter starts, `?` shows every option, `q`
   quits. Rhythm is the only line today.
3. **Leaving an instrument:** `:q` goes back to the menu when the menu started it, and quits
   when it was named on the command line. Ctrl+Q quits the program from anywhere. ⚠ For Kenny
   to try.
4. **The menu is the one place "nothing generic" bends,** because Kenny asked for it before a
   second instrument. It is a list of names and a function to run each, not a plugin interface.
   Each instrument keeps its own code; Sampler (issue 23) adds a line.
5. **A small config file, `$XDG_CONFIG_HOME/pocket-instruments/config.toml`** (`~/.config/…`
   when that is unset), for what people set once:

   | Key | Values | Same as |
   |---|---|---|
   | `keys` | `"auto"`, `"hold"`, `"tap"` | `--keys` |
   | `colour` (or `color`) | `true`, `false` | `--no-color` when false |
   | `audio` | `"default"`, `"pipewire"`, `"none"` | `--audio` |
   | `reduced_motion` | `true`, `false` | `--reduced-motion` |

   Its form is a subset of TOML, so a TOML reader would agree: one `key = value` a line,
   strings in double quotes, `true` or `false`, `#` comments and blank lines; no tables. It is
   read by this crate's own few lines: no dependency. A missing file is no error; an unknown key
   or a bad value stops the start with the file, the line and what it takes, as a bad option
   does. The program never writes it; a settings screen waits for someone to ask.
6. **Which wins:** an option on the command line, then the file, then `NO_COLOR`, then the
   default. no-color.org asks for exactly that order (R82).
7. **The intro's look is a stand-in** until Kenny rules it, in Loom's words and tokens: lettering
   ecru on ground, the secondary lilac, the chosen line a lit field (ecru, ground lettering;
   reverse with no colour). No board on the canvas yet. Both sizes: the main screen's 80 by 24
   and the pocket size's 48 by 10.

Not chosen (issue 122): one binary an instrument (more names to clear and to package); opening
straight into Rhythm until a second instrument (Kenny asked for the menu now); a settings
screen; a TOML library for four keys.

### D126 — In the terminal, finer slider steps, and with bpm held one press is one swing step or one bpm
**2026-11-27 · decided (Kenny, after playing the terminal host) · tunes D122 item 2's defaults for the terminal, as D122 allows without a design pass · the terminal host only; the page and Rack keep D122's steps ⚠ · the engine does not change**

Kenny: "I can *not* figure out how to use the BPM Plus sliders to change my BPM or Swing.
Actually, I found it. Keys are just hard. So new thing: Please make the increments lower. I can
rather hold it in to start a fast repeat (much like in a normal terminal?)."

1. **`t g y h` move a slider a 64th of its travel a press** (1024), not D122's 16th (4096). A
   held key repeats at the terminal's rate, as it already did, so a long move is a hold.
2. **With bpm held, one press is one step of what the slider is:** `t g` one swing step of 48
   on slider A, `y h` one whole bpm on slider B (60 to 240). The host sends the slider value
   that the engine reads back as that step (`ENGINE.md` §13, `PARAM` with bpm held). It stays a
   slider move, so bpm counts as used and letting bpm go keeps the tempo; a tempo command
   instead would leave bpm unused, and its release would step the tempo to a preset.
3. Unchanged: `, .` one bpm, `< >` one swing step, `- =` one of 16 volume.

Not chosen: the same change on the page and in Rack now. Kenny asked of the terminal; whether
they follow is Kenny's ⚠.

### D127 — Kenny accepts the intro page, the two quits and the name: pocket-instruments everywhere
**2026-11-27 · decided (Kenny, after trying issue 122's build) · accepts D125 items 3 and 7 and D123 item 5 · chooses the family's name (O3's decision; its register search stays open) · nothing published**

1. **The intro page's look is accepted, for now** (D125 item 7). Kenny: "Happy with Intro look
   for now."
2. **`:q` and Ctrl+Q are accepted as built** (D125 item 3, and D116 item 2's `:` and Ctrl+Q,
   D123 item 5). Kenny: "Both quit commands worked."
3. **The family's name is Pocket Instruments, written `pocket-instruments` wherever a name is
   one word.** Kenny: "It is pocket-instruments, right? Happy with that. Same name everywhere
   (VCV collection name, repository name, github name, package name, etc.)." It is already the
   repository, the command and its package (D125), the data and config folders, and the Rack
   plugin's name and brand. ⚠ The name is chosen, not cleared: R83 found it free as a package
   name, but no trade mark register has been searched (issue 45, O3, O6), and R7's US mark
   POCKET OPERATOR disclaims "POCKET". The search belongs before anything is published.
4. **The Rack plugin's slug** is `PocketInstruments` today, and a slug cannot change once the
   VCV Library has it (D110 item 1). Whether it becomes `pocket-instruments` is O37.

### D128 — The Rack plugin's slug is `pocket-instruments`
**2026-11-27 · decided (Kenny, answering O37: "Yes, pocket-instruments") · carries out D127 item 3 in Rack · the plugin's name and brand stay "Pocket Instruments"; the modules' slugs (`Rhythm`, `Probe`) stay · nothing published**

1. **The slug becomes `pocket-instruments`,** the name as it is written everywhere else (D127
   item 3). VCV allows hyphens in a slug, and a slug must never change after release (R84), so
   it changes now, before the Library has it (D110 item 1).
2. **What it costs:** a patch saved with the old slug no longer finds the module; none is
   published. The repository's own patches (`rack/patch/`) and the self-test change with it,
   and a Rack that has the old build installed holds both until the old folder goes.
3. The `.vcvplugin` files and CI's artifacts take the slug in their names
   (`pocket-instruments-<version>-<platform>`), as Rack's `plugin.mk` names them.

### D129 — Three ways to write the name, `pocket-instruments` first
**2026-11-27 · decided (Kenny: "I feel like we could have 'three' ways to Write Pocket Instruments. 'Pocket Instruments', 'pocket-instruments' and PocketInstruments. Since some things will be finicky with dashes and spaces and things. With a 'preferred' one perhaps? I like when things are close to the github names in open source world.") · refines D127 item 3 · nothing renamed**

| Form | Where | Today |
|---|---|---|
| `pocket-instruments` | **Preferred**, the repository's own name: any identifier that allows a hyphen | the repository, the command and its package (D125), the data and config folders, the Rack slug (D128), the window's app-id (`org.omarchy.pocket-instruments`) |
| Pocket Instruments | Prose and display: what a person reads | titles, the README, the Rack plugin's name and brand; lower-case `pocket instruments` where Loom's words are lower-case (the intro page) |
| `PocketInstruments` | The fall-back where neither a space nor a hyphen is allowed and case is | none today |

A tool that turns the hyphen into its own form does so by its own rule (Rust's `pocket_instruments` for a crate named `pocket-instruments`); that is the preferred form read by that tool, not a fourth name. ⚠ A reverse-DNS ID (a Flatpak's, say), if one is ever needed, is chosen then.

### D130 — Letting go of bpm steps the preset only after a press, not a hold: half a second
**2026-11-27 · decided (Kenny, after playing the terminal host; "500 ms") · changes `ENGINE.md` §13's `KEY_UP` for bpm · every host, through the core · the snapshot, the ABI and every existing trace and view stand**

Kenny: "a BPM hold of a while should be seen as a hold, not a bump to the BPM between 80,
120 and 140. We should have that already, but it felt like it went wrong in my testing." It
did not exist: §13 stepped the preset on any release that nothing used, however long the
hold.

1. **A release of bpm that nothing used steps the preset only if bpm was down for fewer than
   half a second:** `sample_rate / 2` frames, rounded down. Half a second or more is a hold,
   and letting it go changes nothing. Kenny chose the time.
2. **Counted in the engine's own frames,** from the frame of the `KEY_DOWN` to the frame of the
   `KEY_UP`, across blocks: the same bytes at every block size, as P2 asks. A rate change during
   the hold counts the frames as they ran; the threshold is the rate at the release.
3. **Nothing else moves.** A used hold is still no preset step; a clean press still is.
   `keys-bpm-family`'s presses go down and up in one frame, so none of its lines changes.
   A new fixture, `keys-bpm-hold`, is worked by hand (`fixtures/README.md`): 250 ms steps,
   625 ms holds, exactly 500 ms holds, 375 ms steps.
4. ⚠ Not checked on the PO-12: `WORKFLOW.md` still lists the release rule as not asked.

Not chosen: a time in steps (it would change with the tempo); timing in the hosts (each would
need it, and the core decides what a key means, D51).

### D131 — Patterns on every host; then the agent's command, a bank of our own beats, the link; a pre-release now; no lawyer's view; the backlog pruned
**2026-11-27 · decided (Kenny, in a planning session, answering seven questions) · answers D110 item 9 (the order after patterns; the four conditional fixes), issues 54 and 82, O7, and issue 74's question · widens issue 4 to the terminal host · nothing built; no file of the engine changes**

Kenny, opening the session: "I feel like functionally finishing the functionality around
patterns first, and maaaybe shipping with some pre-built patterns linked together. An Amen
Break?" And later in it: "I want to race towards showpiece."

1. **Patterns (issue 4) is finished on every host:** the core, the page, Rack and the
   terminal. Choose, copy, chain and clear with the hardware's gestures, snapshot version 5
   and the readable beat file. Issue 4 was written before the terminal host existed. The lane
   and chain editor (issue 5) is not part of it.
2. **The order after patterns:** the agent's command (issue 6), the bank of beats (item 3),
   then the link that carries a beat (issue 7). Asked again after "race towards showpiece",
   Kenny kept it. Sampler (D111) and the rest come after, not placed.
3. **A small bank of our own beats ships with the instrument** (issue 134): four to eight,
   written by us as beat files, an Amen Break across four chained patterns as its headline,
   loaded from a menu and never replacing a player's work unasked. ⚠ Not ruled: which beats,
   where the bank lives, and what is relied on to ship the Amen Break's rhythm; issue 134
   carries them. Pocket Operations' patterns stay blocked (O29).
4. **The four conditional fixes are parked until the ear asks** (issues 24 to 27; issue 82).
5. **The backlog is pruned.** Three milestones: Patterns, Showpiece, Later. Kenny's checks are
   folded into four sitting issues by where they are done (in Rack, 129; on the phone and the
   listening page, 130; with the PO-12, 131; at the desk, 132), each box as it stood. The
   parked issues are closed as not planned and listed in issue 133. A closed issue keeps its
   text and is reopened when its condition is met.
6. **A pre-release now** (issue 74's question): a tagged GitHub pre-release with the four
   plugin files is within "public and quiet" (D110 item 1). Attestations may follow. ⚠ Not
   ruled: the tag's name against the plugin's version (2.0.0 in `rack/plugin.json`). There is
   still no announcement and no VCV Library submission.
7. **No lawyer's view.** Kenny: "We won't do lawyers view." O7 is closed and issue 46 with it;
   that gate of P9 no longer applies. ⚠ `docs/PROOFS.md` P9 is not edited here: its other
   gates stand.
8. **When Teenage Engineering is approached.** Kenny: "I think we have something good once we
   have the patterns and a nice reference patch." That is D19's "something good to show".
   ⚠ Not ruled: whether proof P8 (D22) must pass first, and that the page has never run on
   iOS Safari (P4). The notes to VCV (issue 37) and to Pocket Operations' author (issue 44)
   wait on nothing and may go now.

Found while planning (R86): the maker's guides for the PO-12, PO-32 and PO-33 give choosing,
chaining and copying in the same words, so the pattern workflow is the family's. None says
when a pattern change lands while playing, nor whether a copy carries the effects: those two
stay for the PO-12 (issue 131).

Not chosen: patterns without Rack first; the lane and chain editor inside patterns; the link
before patterns, carrying today's one-pattern snapshot (the link's form would be designed
twice); Sampler straight after patterns; milestones with nothing closed.

### D132 — The first pre-release: tag `v2.0.0-alpha.1`, the four plugin files and the reference patch, attested
**2026-11-27 · proposed, for Kenny to rule · answers what D131 item 6 left open (the tag against the plugin's version) and the design note issue 74 asks for · nothing built; no file of the engine changes**

D131 item 6 ruled that a tagged GitHub pre-release with the four plugin files is within
"public and quiet". This is how it would look. Items 1, 2 and 4 are the three questions;
each says what is proposed and why.

1. **The tag is `v<plugin version>-alpha.<n>`; the first is `v2.0.0-alpha.1`.
   `rack/plugin.json` stays `2.0.0`.** VCV's manual asks for `MAJOR.MINOR.REVISION`, with the
   major matching Rack's (2), and says nothing of a suffix (R88). A suffix in `plugin.json`
   would be a form Rack and the Library are not documented to read, so it stays on the tag,
   and GitHub's pre-release mark says the same. The workflow refuses a tag that does not
   start with `v` and the version in `plugin.json`. The files keep the names Rack's
   `plugin.mk` gives them, `pocket-instruments-2.0.0-<platform>.vcvplugin` (D128 item 3); the
   `Build <commit>` line in a module's menu tells one alpha from the next. A later alpha with
   the same plugin is `-alpha.2`.
   ⚠ What follows, inferred, not tried: the first VCV Library release should take a version
   above 2.0.0 (2.1.0, say), or a Rack that loaded an alpha by hand may see nothing newer.
2. **What it carries:**
   - the four `.vcvplugin` files (Windows x64, Linux x64, macOS x64, macOS arm64), each
     passed by `rack/check-dist.sh` on its own platform before it is attached (P5);
   - the reference patch, `Showcase.vcv`, built by `make -C rack showcase` from
     `rack/patch/showcase.json` as committed at the tag;
   - an attestation for each of those five files (item 4).

   **Not the terminal host.** Its glibc floor is not chosen (issue 74), and a binary built on
   GitHub's current Ubuntu needs that Ubuntu's glibc ⚠ (not measured), so on an older
   distribution it would not start. The README's build from a clone stands. The people
   written to first (VCV, Teenage Engineering, a pattern book's author) are reached through
   Rack and the page.
3. **The release notes say,** in this order:
   - a test build for loading by hand, unsigned; not in the VCV Library and not submitted;
     no announcement (D110 item 1);
   - the page, which needs no install, first;
   - how to install (R87): put the file for your platform in the Rack user folder's
     `plugins-<platform>` folder (`Help > Open user folder` in Rack), restart Rack, open
     `Showcase.vcv`; ⚠ on a Mac an unsigned download may be refused (issue 83);
   - not affiliated with Teenage Engineering, whose names are used only to describe;
   - MIT; the plugin carries the MIT notice of the stmlib and Plaits code its effects port,
     Emilie Gillet's (D77 item 5), and the OFL of its typeface;
   - how to check an attestation; the commit it was built from.

   The title: `Pocket Instruments <tag without v> (test build)`.
4. **Attestations in this pass.** It is one step, `actions/attest@v4` over the five files,
   free on a public repository, and checked with `gh attestation verify <file> -R
   kinggs/pocket-instruments` (R89). Should Kenny want it later, the step comes out and
   nothing else changes.
5. **How it is made.** Pushing a tag `v*` runs a release workflow. It calls the Rack
   workflow's four jobs as they are (GitHub's `workflow_call`, R89), then one job checks the
   names against the tag, builds the patch, attests, and creates the pre-release. A push
   without a tag makes no release. A pull request that changes the release workflow runs it
   up to the attesting, so it is tried before a tag needs it. The tag is Kenny's to push.
6. **Left for a second pass:** signing and notarising for macOS (issue 83); terminal host
   binaries for x86_64 and aarch64 on a chosen glibc, with their attestations, and the AUR
   package (issue 74); the VCV Library submission and any announcement (D110 item 1, after
   P9).

Not chosen: tag `v2.0.0` (it would name the release the Library will one day have); `2.0.0-alpha.1` in
`plugin.json` (not a form VCV documents, R88); a `0.x` version (Rack loads only a plugin whose
major is its own, R88); a release on every push to `main` (a release is a deliberate act); a
draft left for Kenny to publish (one more step, and the tag is already his act).

### D133 — Sixteen patterns designed: what a pattern holds, the chain, copy and clear, a change at the end of the bar, the view at 88 bytes, snapshot version 5, the engine's room at 32 KiB
**2026-11-27 · designed (issue 4's design pass); what Kenny's PO-12 showed is fact (R90), the rest proposed, for Kenny to rule · designs D110 item 6 and D131 item 1 for the core · ends D12's one pattern · `ENGINE.md` §21; ABI 16 · nothing built**

How we got here: issue 4 asked the questions; the maker's guides gave the gestures (R86);
Kenny's own PO-12 answered, the same day, what the guides do not say (R90). Six answers
are his unit's and are not proposals: **a change chosen while playing lands at the end of
the bar; while pattern is held a pattern with steps glows, the chosen one flickers, an
empty one is dark, and the playing views stop; effects are kept per pattern; a copy carries
them; choosing one pattern while a chain runs replaces the chain, and it stays replaced
after stop and play; play restarts a chain from its first pattern.** The rest, item by item:

1. **The sixteen live in the engine, and every host's fixed room for it becomes 32 KiB.**
   Measured: the engine is 3 696 bytes today (3 688 in the `.wasm`), a pattern 1 364, and
   the engine with fifteen more and a chain 24 152 (about 24 350 with the name and credit).
   One more pattern would not fit the 404 bytes left in 4 KiB. `patterns[16]` and an index,
   no working copy.
2. **A pattern holds** its steps, probabilities, lane (R90) and what each step keeps; **the
   beat holds** the tempo, swing, volume, seed, the sliders, `fx_sounds`, `sampled`, the
   chosen sound and the chain. Edits and keys that write a step or the lane act on the
   active pattern.
3. **The length is each pattern's,** and a pattern shorter than sixteen steps changes, and
   moves its chain on, at its own end rather than at the grid's bar (on sixteen steps the two
   are one, as R90 saw). The length is not on the hardware (O10) and only an edit or a beat
   file sets it.
4. **Snapshot version 5 is variable in length:** 276 + 1 364 bytes a written pattern, a
   pattern equal to a cleared one not written, so the same beat gives the same bytes: 1 640
   for one pattern, 22 100 for sixteen. It holds the chain (the next chain if one waits),
   the name and the credit (D134), and not the chain's position. **Versions 1 to 4 load into
   pattern 1,** the other fifteen cleared, the chain pattern 1 alone.
5. **The view grows to 88 bytes** (ABI 16): the active pattern, the chain's position and
   length, the next chain's length, the used patterns, the chain and the next chain as
   nibbles. While pattern is held: field the used patterns, bar the active one, stitch the
   chain's patterns (⚠ open, below); the host draws no frame, core or twill then (R90) and
   flickers the active pattern's key, a quarter of a second lit and dark.
6. **Copy is write + pattern + a key, and puts write mode back as it was** before write went
   down, so the next grid press does not land on a step. ⚠ Ours: R90 did not ask.
7. **Three edits,** `PATTERN` (27), `CHAIN` (28), `COPY` (29), each what a key does, so the
   fixtures drive patterns as D26 asks. **Clear** (function + pattern) clears the active
   pattern only.
8. **Across a change** a sounding note rings on, a held effect stays heard and is written
   into the new pattern's lane, and a run ends where the playing pattern changes to another
   (a held punch starts again on the new pattern's first step ⚠ ours). A reset restarts the
   chain. A seventeenth chain key is ignored ⚠.
9. **Every host saves at most four times a second,** as the worklet does: the bit-by-bit CRC
   over 22 100 bytes measured 74 µs (4.8 µs over today's 1 460), and Rack saves on every
   generation move. The cost a frame is expected to be nothing the bench can see; the build
   measures it.

**⚠ Open, each one line with its default written in:** (chain lights) what is lit while
pattern is held during a running chain (default: the chain's patterns stitched, the playing
one flickering); (empty flicker) whether an empty chosen pattern flickers (default: yes).

Not chosen:

- **A bank the host lends** (as effect 4's line, ABI 12), the engine staying in 4 KiB. Every
  host changes its memory anyway for the snapshot, and a lent bank needs a defined engine
  with no bank (one pattern), a pointer kept, and a load writing into host memory.
- **Snapshot version 5 at a fixed 22 100 bytes.** Simpler to check, but every save of a
  one-pattern beat pays the CRC over sixteen, and a patch carries 29 KB of base64 for 2 KB of
  beat.
- **Packing the pattern and chain into the view's spare bits** (three in the flags byte):
  not enough for a pattern number, a position and a chain. Growing the view moves
  `PI_VIEW_SIZE`, every hand-off and the harnesses; the ABI moves anyway for the snapshot.
- **A length for the whole beat:** a fill of twelve steps in a chain of sixteen-step patterns
  would need it per pattern.
- **A change at once, or at the end of the chain:** R90 says the end of the bar.
- **A copy that leaves the lane** (R90: "Yes, effects copy").

### D134 — The beat file designed: snapshot version 5 as text, one to one; read and written by one small crate beside the core; its own version; a name and a credit
**2026-11-27 · designed (issue 4's design pass), proposed, for Kenny to rule · answers D110 item 7's "a readable beat file, designed with patterns" and issue 4's questions on it · carries D131 items 2 and 3 (the agent's command, the bank, the link) · `docs/BEAT.md` · nothing built**

1. **One text form, `docs/BEAT.md`, one to one with snapshot version 5.** Every snapshot field
   has one place; reading and writing again gives the same text in its canonical form, and
   the same bytes. A sound is a row of sixteen characters a pattern: `.` off, `x` on keeping
   nothing, a letter for a pair of kept slider values, `*` with a list; probabilities and the
   lane as lists. A row may name its sound, and a wrong name is refused.
2. **Not the core:** a crate, `beat/`, `no_std`, no allocator, no dependencies, a C ABI of two
   pure calls (`pib_read`, `pib_write`), built as a static library and a `.wasm` that imports
   nothing (`web/pi_beat.wasm`). Every host and the agent's command use it, off the audio
   thread. **Kept from drifting** by one file of offsets that both crates include, and by
   tests in `make test`: every fixture's snapshot and every old snapshot through text and
   back to the same bytes; every `.beat` in the repository through `pib_read`, `pi_load` and
   `pi_save` to the same bytes and back to the same text; a fuzz.
3. **Its own version:** `pocket-instruments beat 1` on the first line, beat 1 for snapshot 5.
   An older file reads in a newer build, always; a newer file is refused by name in an older
   one; an unknown word or a bad row is refused with its line.
4. **The name (32 bytes) and credit (128) are in the snapshot,** copied by the core and never
   read, so a beat from the bank keeps its credit in a Rack patch, on the page and in the
   terminal. **A player's own sample is not carried** (D34): the file says `own <key>`, the
   opener hears the starter pack's sample there and is told so.
5. **The terminal host's saved beat becomes the text,** at the same path, reading an old
   binary file by its magic and writing text from then on. ⚠ For Kenny: the alternative keeps
   the binary file.
6. **Assumed for what follows, not designed here:** issue 6's command links `beat/` and the
   core and renders; issue 134's bank is `.beat` files; issue 7's link carries the text,
   compressed (a typical beat is under 2 KB; the worked example is 428 bytes).

Not chosen: a reader in each host's language (three to drift apart); the core reading text
(a parser in the audio code, against D25); JSON (larger to read without an allocator, and a
grid of steps is not readable in it); the name and credit kept by each host beside the
snapshot (two places, and a credit lost on the first save that forgets it).

### D135 — Patterns with one finger: Shift keeps a latched pattern for a chain, and latches write for a copy; the terminal's tap
**2026-11-27 · designed (issue 4's design pass), proposed, for Kenny to rule · extends D60, D113 and D119 item 5 · hosts only: the core sees the same keys · `docs/WORKFLOW.md`, "Patterns, on every way of playing" · nothing built**

The hardware chains by holding pattern over several keys and copies by holding two keys over
a third. Touch has fingers enough (D23). A mouse, and a terminal without key-up, do not: a
latch lets go after the next grid key (D60).

1. **Shift on a grid key keeps a latched pattern latched.** So: Shift+pattern, Shift+*a*,
   Shift+*b*, *c* chains *a b c*; a plain key or `esc` ends it. On every host (D113), the
   terminal's tap mode included.
2. **Shift latches write too,** and it lets go after the next grid key like the others. Its
   press still flips write mode, and a copy puts it back (D133 item 6). D60 had play and
   write ignore the latch.
3. **In the terminal's tap mode, a tap on `p` while pattern is latched holds write down**
   until the next grid key ends; otherwise a tap on `p` flips write mode as now.

Not chosen: a latched pattern that stays until pressed again, like fx (D78): choosing, the
common case, would then take three actions, not two. A separate copy gesture for a mouse:
D22 keeps the hardware's.

### D136 — Kenny accepts the patterns design as recommended (O38), and D132 ⚠
**2026-11-27 · decided (Kenny, asked through the coordinator of the patterns design session) · answers O38 · D133 to D135 stop being proposals and are decided as written · accepts D132, as read below ⚠ · nothing built**

Asked to rule on O38's eight questions, each put to him with its recommended answer, Kenny:
"Happy with all your recommendations." So, as recommended:

1. **The sixteen patterns live in the engine;** every host's fixed room for it is 32 KiB
   (D133 item 1).
2. **One `no_std` crate, `beat/`, reads and writes the beat file** for every host (D134
   item 2).
3. **Snapshot version 5 is variable in length,** empty patterns left out (D133 item 4).
4. **The view grows to 88 bytes,** ABI 16 (D133 item 5).
5. **The length is each pattern's** (D133 item 3).
6. **Shift on a grid key keeps a latched pattern, and Shift latches write** (D135 items 1
   and 2; item 3, the terminal's tap on `p`, with them).
7. **A copy puts write mode back** as it was before write went down (D133 item 6).
8. **The terminal's saved beat becomes the text file** at the same path, reading an old
   binary one by its magic (D134 item 5).

The two lights R90 did not show keep their written defaults and their ⚠ (`ENGINE.md` §21):
the chain's patterns stitched while pattern is held during a chain, the playing one
flickering; an empty chosen pattern flickers. Kenny's PO-12 may still overrule either, one
line each.

**D132 ⚠.** Earlier the same day Kenny, asked whether merging pull request 136 was his
ruling on D132, asked what D132 was. He was given its four points, each recommended yes:
the tag `v2.0.0-alpha.1` with `rack/plugin.json` at 2.0.0; the four plugin files and
`Showcase.vcv`; no terminal binary in this pass; attestations in this pass. His answer above
followed. ⚠ The coordinator's reading, recorded as a reading: it accepts D132's four points
as well as O38's eight. Kenny may say otherwise.

D132 to D135 are not rewritten (this file is append only): where their headers say
"proposed", this decision is what says they are accepted.

### D137 — None of a unit's built-in patterns ever ships; the note to Teenage Engineering says three things openly
**2026-11-27 · decided (Kenny, answering issue 75's six questions as put to him: "Happy with all the above") · follows R91 · adds to the rule "No Teenage Engineering material" in `CONTRIBUTING.md` and `AGENTS.md` · nothing built**

Teenage Engineering's page on IP rights in its products was read (R91). It names
"accompaniment patterns" and "phrase data" among the material in its products, and says
"don't sell or distribute our material in its raw form." Issue 75 put six questions to Kenny
from it. No legal conclusion is drawn here.

1. **None of the patterns a unit ships with enters the repository or the instrument,** in
   the bank of beats (issue 134) or anywhere. It joins the samples, firmware, photographs,
   traced artwork, logos and recordings in the rule. The bank is beats of our own, so nothing
   planned changes. ⚠ Pocket Operations' patterns are another author's and are O29's
   question, not this one.
2. **The note to Teenage Engineering raises the name first,** with an offer to change it.
   POCKET OPERATOR is registered in the EU and the UK (R85); the page lists no marks.
3. **The note says openly how the effects were modelled:** nothing was disassembled or
   decompiled; Kenny's own PO-12 was recorded and measured, and no recording is in the
   repository.
4. **The note is the only way to learn their view of the look and the workflow.** The page is
   silent on product design, on clones and "inspired by" projects, and on any route for
   asking permission. D20's avoid list stands unchanged.
5. **"Not affiliated" stays as worded,** and the samples stay as they are: the starter pack
   is CC0 and nothing of theirs is in the repository.

Not chosen: waiting for their answer before writing the patterns rule down.

### D138 — PLAY in: one signal starts and stops several instruments in Rack, in step; a stock button presses it; the module presses play, the core is untouched
**2026-11-27 · decided (Kenny, from pull request 148's options picture, through the coordinator): one jack, PLAY in, under RESET, the column moved up a little · the voltage rule and three rules of ours stay proposed, for Kenny to rule (O39); the build follows them until he does · `ENGINE.md` §19, "designed 2026-11-27"; §13 points to it · no core change, no ABI**

How we got here: building the reference patch (pull request 145) with a drums module and a
melodic one, Kenny found that each has its own play key: "this tells me something is
missing! We need a 'run' interface so that we can start and stop the sequencers together
from a common clock." And: "It looks like we will be able to fit it in under the reset plug
in our rack design?" Asked through the coordinator while this was designed: "I really do
think we need the 'run' / 'play' input. Probably 'play' since that is what we have now. But
then we need some button interface to start them at the same time as well." The reference
patch clocks both modules from one Fundamental LFO. This decision was first proposed with two
jacks, PLAY in and PLAY out (pull request 148's first push). Shown the options
(`design/play-jack-options.png`), Kenny ruled: "In terms of design, I choose 2. But I think
we can also shift all three the jacks up a little bit, since we have some whitespace above
the clock jack at the moment. We will do a full claude-design session later, since I also
feel we have too much whitespace around, and it would improve the accessibility / usability
if we increase the size of our pads / buttons." ⚠ The coordinator's reading, recorded as a
reading: option 2 is "PLAY in only, the column spaced", so one jack and no PLAY out, and a
stock button is the "button interface" that presses every PLAY in at once.

**The facts: what two modules do today.** Worked through two engines frame by frame on the
core's own library, as two Rack modules run them (a scratch C program, 48 kHz, an edge every
6 000 frames, or 24 000 on one edge a beat; not committed):

- **On one external clock, play pressed on each at different moments:** each starts at the
  next edge after its own press. Presses with an edge between them leave the two a step
  apart (one edge a step: A's step 1 on frame 6 000, B's on 12 000), or a beat apart (one
  edge a beat), for good.
- **A RESET to both, once both play, puts them in step** (step 1 of each on the next edge,
  on both sources; on the table, on the reset's frame).
- **A clock that stops pauses both** (nothing fires; each still says playing) and they go on
  together when it starts, from where they were, not from step 1.
- **On their own table clocks** each starts on the frame of its press; a shared RESET aligns
  them, and at one tempo they do not drift.

So with only Core and Fundamental, two modules can be put in step today (press both, then a
shared RESET), and paused together, but only by stopping the clock, and a Fundamental LFO
cannot stop. **Nothing starts or stops both at once**: each play key must be pressed, and a
press that lands on the wrong side of an edge leaves them a step apart until a RESET. For a
first-time user of the reference patch that is not enough. A jack is needed, as Kenny says.

**The facts: what Rack and its clocks send** (R92 to R96). VCV's manual has no rule for a
run signal; it has triggers (10 V, 1 ms) and gates (10 V while on), and one frame of delay
a cable. Fundamental 2.6.4's SEQ3 takes RUN as a trigger that toggles and sends RUN out as a
1 ms trigger on each change (R93); so does Impromptu's Clocked, whose menu can make its RUN
in a gate instead (R95). Rack's MIDI to CV sends start, stop and continue as three triggers
(R96). Fundamental has one manual button, Push: a GATE out (latched by HOLD) and a TRIG out
(R94). No Fundamental module but SEQ3 has a run, and the issue's guess (none has a run
output) was wrong: SEQ3 has one, a trigger.

Decided by Kenny:

1. **One jack, PLAY in,** one channel. Named PLAY because the key is play (Kenny: "Probably
   'play' since that is what we have now"); PLAY on the panel, in capitals (Loom),
   `PLAY_INPUT` in code, "Play" in the tooltip (Rack adds input, R35). Input 6, at the end
   of the enum: nothing moves, so an old patch keeps every cable.
2. **One press starts several instruments through a stock button patched into every PLAY
   in:** Fundamental's Push (R94), its GATE out into each module's PLAY in. **What a user
   loses:** a module's own play key starts and stops only that module; to start them
   together, press the button, not a key.
3. **On the panel: PLAY in under RESET, and the column moved up a little** (Kenny: "shift
   all three the jacks up a little bit"). CLOCK up from y 13.5 to 13.15, as far as the
   top left screw allows (`docs/RACK-RULES.md`'s 0.5 mm: CLOCK's label is 0.52 mm under
   it); RESET from 27.5 to 25.95; PLAY in at 38.75; all at x 9.5, an even pitch of 12.8 mm.
   `make_panel.py --check` passes: 1.25 mm between CLOCK and RESET and between RESET and
   PLAY, 1.40 mm from PLAY to key 1. "A little" and nothing else moved, because Kenny will
   revisit the whole look in a later design session (bigger keys, less empty space). Only
   the pictures move; no port's number does. Picture: `design/play-jack-ruled.png`.

Proposed, for Kenny to rule (O39); the build follows them until he does:

4. **⚠ The voltage rule: a gate plays while high and stops when it goes low; a trigger
   (high for under 10 ms) toggles.** A rise starts a stopped module; a fall after a gate
   stops a playing one; a fall after a trigger stops it only if it was playing at the rise.
   So Push's GATE (held, or latched by HOLD), Push's TRIG, SEQ3's and Clocked's RUN out and
   MIDI start and stop all work as they are, with no setting. The 10 ms is ours (ten of
   Rack's triggers).
5. **The module presses play: `KEY_DOWN` then `KEY_UP`, on one frame,** after `RESET` and
   before `CLOCK` and the scanned keys. **The core is not told anything new.** D51: the core
   decides what a key means, and §13's row for play already says what a press does on each
   clock and to a chain: on the table `RESET` then `PLAY 1`, step 1 at once; on edges and on
   one edge a beat `PLAY 1`, step 1 at the next edge; playing, `PLAY 0`; a chain restarts
   from its first pattern (§21, R90, D133). Why no core change: the rule is the play key's
   own, so it cannot drift from it on any clock; and no ABI, fixture or report moves while
   the patterns build (issue 139) is in the core.
6. **In step:** one signal into every PLAY in reaches them all on the same frame (each cable
   is one frame late, R92, and all are), so they start on the same frame on the table clock
   and on the same edge on a shared CLOCK, and stop on the same frame. **No RESET is
   needed** to start them in step: a press on a stopped module starts it from step 1 (and
   a chain from its first pattern) on every clock. A shared RESET still realigns modules a
   finger has pushed apart.
7. **⚠ Ours: a finger wins** (while the play key is held, PLAY in presses nothing);
   **unpatching PLAY in presses nothing** (Rack sets it to 0 V; that is not a stop);
   **a cable patched while high is a rise** (a stopped module starts).
8. **⚠ A clock that saves its running state** (SEQ3, Clocked: R93, R95) opens running while
   every Rhythm opens stopped (playing is not saved, §21), so its RUN trigger toggles them
   the wrong way: save such a patch with the clock stopped. Push saves nothing (R94), so its
   HOLD opens off and matches.
9. **The other hosts get nothing.** The page and the terminal play one instrument each and
   have no cables. ⚠ Not asked.

**What the reference patch does with it:** the LFO's square into both CLOCKs, as now; a
Fundamental Push, its GATE out (output 1) into both modules' PLAY in (input 6). Press Push's
HOLD to start both and again to stop both (HOLD latches; it opens off). Holding the PUSH
button instead plays while it is held. No RESET cable is needed.

Not chosen:

- **No jack** (press both, then RESET): two presses and a reset where one should do, and no
  way to stop both with an LFO for a clock. The facts above.
- **PLAY in and PLAY out, one instrument leading** (this decision's first proposal; option 3
  in `design/play-jack-options.png`): PLAY out a gate, 10 V while playing, at (126.58,
  36.65) under AUDIO; cross-patched, either module's play key would start both and the echo
  would press nothing, because the rule starts only a stopped module and stops only a
  playing one. Worked through two engines: on a shared CLOCK the follower, a frame late,
  still starts on its leader's edge if its press goes before `CLOCK` (so item 5's order is
  kept); on table clocks it would play a frame behind; a chain of followers is a frame later
  each link. Its gain is that no extra module is needed and every play key leads. Kenny
  chose option 2: one jack, and a button. A PLAY out can be added later at the end of the
  output enum without moving anything.
- **PLAY out as a trigger on each change** (as SEQ3's and Clocked's RUN out, R93, R95):
  cross-patched, each toggle would come back as another; and a follower patched late could
  not know the state.
- **PLAY in as a gate only:** SEQ3's or Clocked's RUN trigger, or Push's TRIG, would start a
  module and stop it 1 ms later. **As a trigger only:** Push's GATE would start it on the
  rise and nothing would stop it but the next rise. **A menu choosing gate or trigger**
  (Clocked's way, R95): one more setting, and the wrong one silences the patch; item 4's
  rule needs none.
- **The name RUN,** what SEQ3, Clocked and most clock modules call it (R93, R95): Kenny chose
  PLAY, the key's name. A RUN out patched into PLAY in works by item 4.
- **`PLAY 1` or `PLAY 0` sent straight to the core, or a new command "play if stopped":** the
  module would decide what play means on each clock (on the table, a `RESET` first), which is
  the core's (D51); a new command is an ABI change while patterns are being built.
- **A clock out, so one Rhythm can clock another:** not asked; the reference patch has an
  LFO.
- **Other places on the panel** (`design/play-jack-options.png`): PLAY in under RESET with
  nothing moved, at y 39.6 (option 1), passes `--check` by 0.55 mm over RESET's socket and
  under key 1, against 2.45 between CLOCK and RESET: cramped. Option 2 as drawn (CLOCK 13.5,
  RESET 26.25, PLAY 39.0) is what Kenny chose, moved up as item 3 says. A relayout of the
  whole panel: for the later design session.

### D139 — Larger keys and less empty space: Kenny accepts issue 150's design as the current design, at 27 HP; the wordmark under the display at 5.0 mm
**2026-11-27 · decided (Kenny, after seeing the boards of issue 150's design pass on the design canvas; his words through the coordinator) · changes D114's and D119 item 1's positions for the keys, the sliders, the function keys and the wordmark; the display, AUDIO, D138's left column, the ten jacks of the row and every port number stand · item 2's size is the designer's recommendation, accepted in advance, marked so · designed, not built: the build follows the PLAY jack's build (issue 147) · hosts only, the core does not change**

How we got here: placing the PLAY jack, Kenny said of the panel "I also feel we have too much
whitespace around, and it would improve the accessibility / usability if we increase the
size of our pads / buttons" (issue 150). A design pass measured the built panel from
`design/make_panel.py`, worked out what fits, and drew it on the design canvas beside today.
Kenny, on the boards: "Yes 27hp. Wordmark could be larger since we have space? But I'm not a
designer. Will bow to suggestions. Key distance seems good. Lettering growth looks great to
me on the pads. Sliders look good. Everything else looks good to me. I think we should
accept it as the current design, and we will evolve in time if needed (it's useful to keep
canvas clean and up to date)."

The sums, in mm (`design/make_panel.py`'s own figures):

- **Down the panel.** From the display's frame (y 32.0) to the tops of the group names
  (y 102.35) is 70.35. Built: 12.0 empty, 48.0 of keys, 10.35 round the wordmark. PLAY in's
  socket ends at y 42.75 (D138 item 3), so the keys cannot start above 44. With the wordmark
  moved up into the band PLAY in already needs: 12.0, then 56.0 of keys, then 2.35. Four
  keys in 56.0 is a pitch of 14.0.
- **Across.** 137.16 less two margins of 5.0 is 127.16. Built, the keys' band is 111.85 wide
  and sits 12.77 and 12.54 from the edges. Designed: 0.2, 55.6 of grid, 26.36 of sliders,
  45.0 of function keys.
- **The ceiling at 27 HP** is a key of about 13.9, with the keys 1.0 from the group names.

1. **27 HP stays** ("Yes 27hp"). The height binds, not the width: 128.5 mm is fixed, and a
   wider panel would widen only the function keys. No saved patch's neighbours move.
2. **The wordmark sits under the display, at 5.0 mm** (3.0 now), centred at (68.58, 38.0),
   in the band between the display's frame and the keys, where PLAY in is.
   **⚠ The size is the designer's recommendation, accepted in advance:** the boards Kenny
   saw drew 3.5 mm; he asked "Wordmark could be larger since we have space?" and said "Will
   bow to suggestions". The arithmetic: at a size *s* the words are 10.8 *s* wide (eighteen
   letters at 0.6 *s*) and a capital 0.73 *s* tall. The band is 12.0 tall, so `--check`'s
   1.0 mm above and below allows up to 13.7; five clear millimetres from PLAY in's socket
   (x 13.5) allow up to 9.3. Neither is the limit: the limit is that the wordmark must not
   outrank what the instrument says. At 5.0 it is 54.0 wide, as wide as the grid under it
   (55.6); its capital is 3.65, which leaves 4.17 above and below, the air it has today
   (4.08); it is larger than a key's numeral (4.4) and half the tempo (10). It runs from
   x 41.58 to 95.58: 28.1 from PLAY in's socket.
3. **A key is 13.6 mm, 14.0 from the next, 0.4 apart** (11.7, 12.0 and 0.3 now; "Key
   distance seems good"). At Rack's 100% zoom, 2.95 px to the mm (R33), that is 40.1 px
   (34.5 now), and a gap is 1.2 px (0.9 now: under one pixel). Key *n*, column *c* and row
   *r* from 0: centre (12.00 + 14*c*, 51 + 14*r*). The faces run from x 5.20 to 60.80 and
   y 44.20 to 99.80; key 1's face is 1.45 under PLAY in's socket.
4. **The lettering grows with the keys** ("Lettering growth looks great to me on the pads"):
   a key's numeral 3.8 to 4.4 mm, a function key's word 2.8 to 3.2 mm. The tempo (10), the
   jack labels (2.6; AUDIO 2.8) and the A and B (3.0) stand. Nothing shrinks. A key's lights
   keep their shares of the key: the frame and the twill an eighth each (1.70), the core two
   fifths (5.44) with its line 0.43, the stitch 1.6, the bar 1.2, the dash 2.1 by 0.6, the
   ring and the disc 1.75 across.
5. **The sliders stand 12 mm apart with caps of 8 by 4.5 mm** (10 apart, 5 by 3 now;
   "Sliders look good"): centre lines at x 68.0 and 80.0, each dragged in a box 8.0 by 51.5
   (5.0 by 43.0 now), y 44.0 to 95.5, so a cap travels 47.0 (40.0 now). 4.0 between the
   caps. The dividers at x 62.8 and 85.2. The A and B at y 98.7. The second mark is a
   millimetre wider than the cap, as now: 9.0 by 0.35.
6. **The function keys:** the top three 14.6 by 27.7 (12.93 by 23.7 now), the bottom four
   10.8 by 27.7 (9.55 by 23.7 now), 0.6 apart, from x 87.16 to 132.16 and y 44.0 to 100.0.
   A key's band 1.9 (1.67 now).
7. **The phone's edge is 8 px a side** (16 now): table 2, hem 2, padding 4. A key is 92 px
   square, 2 px apart (88 now); its numeral 30 px (28), a function key's word 20 px (18). A
   slider's column is 48 px and its cap 48 by 44 px (44, and 44 by 26, now), so the cap
   travels about 231 px (249 now). The function keys come to 84 and 62 px wide; the display
   stays 124 px tall. The page already used its width (keys and gaps were 358 of 390 px);
   this takes 374.
8. **The rest as drawn** ("Everything else looks good to me"): the display and its 78 cells,
   AUDIO, D138's column (CLOCK 13.15, RESET 25.95, PLAY in 38.75), the ten jacks of the row
   with their names and rules, and the `?` mark (4.2 mm; 28 px on the phone) do not move.
   **No port is removed or reordered** (`docs/RACK-RULES.md`): a patch keeps its cables.
9. **It is the current design, to evolve in use,** and the canvas is kept to it: the boards
   are retitled "Ruled", and the board of layout B as first drawn is marked superseded.
   `design/DESIGN.md`, "Layout B", has the positions as designed beside the built ones.

Keys, function keys and the sliders' boxes cover 35.1% of the panel (25.2% now); the sixteen
keys alone 16.8% (12.4%).

⚠ Unverified:

- **Every designed size is confirmed only by a scratch copy of `make_panel.py`** (these
  constants, `wordmark()` moved, the checks named in issue 150 added), outside the
  repository: it passes `--check`. The repository's script has not run them; the build does.
- **`wordmark()` changes, not only a constant:** as written it centres the wordmark between
  the keys and the group names, where 2.35 mm is left, and `--check` fails.
- **Nothing was seen in Rack at 100% zoom or on a phone.** The boards are drawings in a
  browser. The sizes `rack/src/Rhythm.cpp` and `web/rhythm.html` draw are checked by no script.
- **The keys end 2.35 mm over the group names** (a name sits 1.35 over its own rule). If
  SOUNDS reads as the keys' label in Rack, the fallback is a key of 13.2 at a pitch of 13.6,
  which leaves 3.95.
- **44 px as the least size of a touch target** (the phone's cap) is WCAG 2.2's 2.5.5, not
  yet in `docs/REFERENCES.md`.
- **The `?` mark** stays 4.2 mm and 28 px: whether that is enough to hit is still open
  (`design/DESIGN.md`, "The `?` mark").

Not chosen:

- **A wider panel.** The height binds (item 1), so the grid gains nothing, and every saved
  patch with a module to Rhythm's right would have to make room.
- **The grid beside the left column, up to the display** (keys of about 14.1 mm): it
  narrows the bottom function keys from 9.55 to about 8.6 mm, and leaves a strip 10 mm wide
  empty under PLAY in.
- **The wordmark left under the keys:** it needs 4.19 mm there (its capital and 1.0 each
  side), which holds a key to about 13.1.
- **The wordmark at 3.5 mm,** as first drawn: it fits, and Kenny asked for larger. **Larger
  than 5.0:** from about 6 mm it is wider than the grid and nears the weight of the tempo.
- **Moving the row of jacks or the display:** every cable's place and the weave's 78 cells
  stay as D114 and D119 item 1 left them.

### D140 — The agent's command: `node beat/beat.mjs`, checking, rendering and packing a beat file over the committed `.wasm`; the beat file itself is what Rack takes
**2026-11-27 · proposed, for Kenny to rule (O40) · designs issue 6 (D110 item 7, D131 item 2, D134 item 6) · `docs/BEAT.md`, "The agent's command" · no file of the engine changes · nothing built; the build is issue 163**

Issue 6: "A small command checks a beat file, renders it to sound, and makes a link or a Rack
paste." Its acceptance example is Kenny's: "Please create a 4-pattern Amen Break on my pocket
instrument rhythm". Weighed by what an agent given only the repository must do before the
command runs, and by "nothing generic until a second instrument needs it":

1. **One Node script, `beat/beat.mjs`, over the two committed `.wasm` files** (`web/pi_core.wasm`,
   `web/pi_beat.wasm`). It needs Node and nothing else: no Rust toolchain, no C++ compiler, no
   ALSA headers, no build. Its bits are the native ones, since `make test` holds the `.wasm` to
   the static library's report (P2) and refuses a stale committed copy; `--built` takes
   `target/`'s instead. It reuses the Node harness (`harness/beat.mjs` for the beat calls;
   `harness/trace.test.mjs`'s starter pack, effect 4's line and render loop, moved into one
   module both import, no byte of any report moving), so the render is not written twice. It
   sits beside the reader it drives; `beat/` stays a `no_std` crate and Cargo ignores the file.
2. **Three verbs, the exits 0 (good), 1 (a file refused) and 2 (misuse or a file that cannot
   be read or written):** `check <file>...` reads each with `pib_read`, loads it into a fresh
   engine and saves it again, and prints one line a file: a summary (name, tempo, chain, bars,
   seconds, snapshot size), or the crate's own message, `line L, column C: ...`. `render
   <file>` writes a WAV and prints every bar of one pass as a sixteen-step grid per sound, so a
   beat can be read without ears (`--trace` prints the fixtures' trace lines instead). `pack
   <file>` writes the canonical text. Invocations, output and the CI checks are `BEAT.md`'s.
3. **The sound file: WAV, 32-bit IEEE float, mono, 48 000 Hz** (`--rate` 44 100 or 96 000, the
   harness's three). The engine renders 32-bit floats and a float WAV holds them bit for bit:
   the data is a harness `.f32`'s bytes, no dither to choose, and players and editors open it.
   **The length:** the chain once from its first step to where it would start over (each
   entry's pattern length times a step), or `--times <n>` passes; **the tail:** `PLAY 0`, then
   on until half a second stays under −80 dBFS, at most 4 s. The starter pack is given to every
   key and effect 4 is lent its line, as `harness --render` does.
4. **What is packed: the canonical text. For the link** (issue 7) that text's UTF-8 bytes,
   after a check passes; the link's form is issue 7's, and `--link` exits 2 until it is built.
   **For Rack: the `.beat` file itself,** opened from the Rhythm module's beat menu (issue
   142), as the page opens it (issue 141) and the terminal (`:e`, issue 143). One file for three
   hosts, and the player's own patch is kept: the beat goes into the module they chose.
5. **In CI, in `make test`:** `check` on every `.beat` in `fixtures/` and `beats/`; a refused text
   held to the crate's message; `render --trace` on `fixtures/beat-four-and-a-fill.beat` against
   that fixture's hand-worked trace; `render` on every bank file (peak under 1, the chain's
   length plus a tail, the same WAV from the committed and the built `.wasm`); `pack` giving
   every bank file back unchanged.
6. **`AGENTS.md`'s "Playing the instrument"** is replaced, when the command is built, by the
   draft in `BEAT.md`: the format, the keys, no velocity but a shorter hit, the bank, the three
   commands, read the grid before calling it done, the D137 and O29 rule, and never writing over
   a player's saved beat unasked. **The acceptance example** is `BEAT.md`'s: write `amen.beat`,
   `check`, `render` (read the four grids against the structure meant, fix, again), `pack`,
   and answer with the file, the WAV and how to open it on each host.

Not chosen:

- **A subcommand of the terminal binary** (`pocket-instruments beat check ...`): one binary
  already links the core and, with issue 143, the beat crate. But to run it an agent must build
  a player's program with ALSA's headers and `cpal`, for a tool that plays nothing aloud, and
  the binary is not packaged (O3). It can gain the verbs later by calling the same crate.
- **A Rust binary in `beat/` or a new crate:** `beat/` must stay a `no_std` library; a second
  crate with `std` needs a Rust build before the first check, and would write a render loop the
  harnesses already have.
- **A `make` target over the C++ harness** (`make beat F=...`): needs a C++ compiler and a build;
  the harness is test code whose failures are `die()` messages, and `make` blurs exit codes.
- **A `.vcv` patch from a template as the Rack form:** opening a `.vcv` replaces the player's
  whole patch, a paste of a module (Rack's clipboard JSON) is a form we would have to track
  against Rhythm's data and Rack's versions ⚠ (not read), and it would be a second carrier of
  the beat beside the file the page and the terminal already take.
- **16-bit WAV or FLAC:** a rounding step and a choice of dither between the engine's floats and
  the file, for no gain to an agent or a person who opens it.

### D141 — The bank: seven beats of our own in `beats/`, the Amen Break in four patterns first; one set of files every host reads at run time; a load keeps the beat it replaced once
**2026-11-27 · proposed, for Kenny to rule (O40) · designs D131 item 3 and answers issue 134's questions · `docs/BANK.md` · the seven files committed in `beats/` and proved through the crate and the core; nobody has heard them · R97 to R100 · no file of the engine changes · the hosts' build is issue 164**

1. **Seven beats, every one written for this bank** (`docs/BANK.md` has each one's grid): Amen
   Break (136 bpm, four patterns, chain `1 2 3 4`), Floor (124, a four on the floor with hats at
   60%), Boom Bap (90, swung), Two Step (132, heavy swing, a skipping kick), Half Time (140, two
   patterns, the bass tone following the kick), Stutter (120, the effects lane: high-pass then
   repeat 8, the hat dry), Backbeat and Fill (100, chain `1 1 1 2`). None is taken from Pocket
   Operations (O29), from a Teenage Engineering unit (D137), or from a pattern book or product.
   Kenny chooses by ear which stay.
2. **The Amen Break is written out from its commonly described notation,** on our own voices:
   Elephant Drums' tab (R98), read against Wikipedia (R97) and MusicRadar (R99), whose words
   (no grid) describe the same structure and contradict no step of it. Bars one and two the same (patterns 1 and 2); bar three's backbeat moved from step
   13 to 15; bar four's first beat empty, its kick on 3, 4 and 11, an early crash on 11. **The
   format has no level for a step,** so a ghost snare is a short one (slider B 0.2 kept on the
   step), as the reference patch's one bar already has it; ⚠ which snares are ghosts is our
   reading (R98 marks none; R99 says "some"). The ride is the closed hat, the crash the cymbal;
   kick and snare on their samples. No recording of the record was played, opened or consulted.
   **What is relied on, said and not ruled:** a rhythm written out on our own sounds, credited
   (in the file, `CREDITS.md`, R97 to R100); R97 records who owned the copyright of the track
   "including the Amen break". No legal conclusion; Kenny rules (D131 item 7). ⚠ The Amen's
   credit carries no licence word, unlike the other six (CC0), until he does.
3. **Named and credited in the file:** `name` (title case, 32 bytes, unique in the bank; the
   menu shows it) and `credit` (128 bytes: who, the year, and what it is from), carried in every
   snapshot (D134 item 4). A beat after another's work also gets a row in `REFERENCES.md` and
   `CREDITS.md`.
4. **The bank lives in `beats/`,** the folder the beat build already reads in `make test` (issue
   140: every `.beat` there through `pib_read`, `pi_load`, `pi_save` and `pib_write` in three
   hosts), with `beats/bank.txt` giving the menu's order, one file a line, **the first line the
   default for a new player** (D142). A test holds the list to the folder.
5. **One set of files, one reader, at run time, on every host:** the page fetches `beats/` beside
   it (`pages.yml` adds the folder to what it publishes); Rack copies it into the plugin as
   `res/beats/` at build, as it does `res/samples/`; the terminal compiles it in, as it does the
   starter pack. Each turns the chosen file into a snapshot with `pib_read` off the audio thread
   and loads it by its ordinary load (§8). No host keeps a converted copy, so none can drift.
6. **Offered from a menu on each host:** the page's Beats list beside Open and Save (issue 141),
   Rack's Beat submenu (issue 142), the terminal's `:bank` and `:bank <n>` ⚠ (words for Kenny).
   **A load replaces the whole beat,** only when chosen, and **the beat it replaced is kept
   once**: the page in a second storage key, offered as Your last beat; Rack through its undo
   history ⚠ (the build tries it); the terminal in `rhythm.previous.beat`, opened with `:e`.

Not chosen:

- **The bank inside the core,** as snapshots in a table: the core holds no text and no name
  list, and a snapshot table compiled into every host's core is a second copy of each beat.
- **Snapshots generated at build time and committed** (`beats/*.snap`): a second form of each
  beat that a forgotten regeneration lets fall behind its text; the text read at run time costs
  microseconds.
- **The bank in `fixtures/designed/`** until ruled: that folder is for traces worked by hand
  before a core can run them; these files run today and `beats/` is where issue 140's tests
  already look.
- **Ghost notes by probability** (a snare at 50%): that makes them sometimes absent, not
  quieter. **Ghost notes on another sound** (the synth snare, key 5): a different drum, and the
  bar would not read as one snare part.
- **More beats** (eight): seven already cover the feels issue 134 lists; Kenny's ear decides
  whether any goes or comes.

### D142 — A new player opens on the Amen Break: each host loads the bank's first beat when it has none of the player's; `pi_init` stays empty, so no test or trace moves
**2026-11-27 · proposed, for Kenny to rule (O40) · answers Kenny's "want to have a default amen break pattern linked for any new user" (issue 134, 2026-11-27) · `docs/BANK.md`, "The beat a new player opens on" · no core change, no ABI, no `ENGINE.md` change · nothing built; the builds are issue 164 (the hosts) and issue 165 (the reference patch)**

1. **What new is, on each host:** the page with no beat in its storage (or storage that cannot
   be read); a Rhythm module added from Rack's browser, whose data never carried a snapshot; the
   terminal with no file at its beat path (`rhythm.beat`, or `--beat`). **A player's saved work
   is never replaced:** a stored beat, a patch's, a duplicate's, a preset's (the user's own
   default preset included) and a beat file of any version all load as today, and so does a
   refused one, as today.
2. **The default is the first line of `beats/bank.txt`,** `amen-break.beat`, read by `pib_read`
   on that host when it is needed, exactly as a menu pick. Not a snapshot built at compile time:
   one file and one reader cannot drift; each host's tests hold the snapshot it opened on to
   `pib_read` of the file, byte for byte. Once opened it is the player's beat and is saved as
   theirs.
3. **Rack's way in:** the constructor queues the default as its pending load and a saved
   snapshot in `dataFromJson` is queued after it; loads are taken in order and the last wins,
   so whatever order Rack calls them, a module with a saved beat plays it and only one without
   plays the Amen. ⚠ From the SDK's headers, not tried.
4. **An empty instrument in one gesture:** Empty in the page's Beats list, Rack's Initialize
   (unchanged: it gives an empty beat today), `:new` in the terminal ⚠ (the word for Kenny).
   ⚠ Rack's convention is that Initialize gives what a fresh module has; this keeps it empty,
   because a player reaching for it wants a clear instrument, and the Amen is one menu pick away.
5. **Every test and fixture starts empty; no trace, view or render moves.** `pi_init` is not
   changed. The default is loaded only on a host's start-up path for a person: not in the core's
   tests, the harnesses, the race, the bench or the fuzz (which call `pi_init`); not under the
   page's `?auto` runs; not in Rack's self-test (a fresh engine, as Initialize); not in the
   terminal's tests (no `main.rs` start-up, or `--beat` at a missing file in a scratch folder).
6. **The reference patch's DRUMS module holds the bank's Amen,** read from `beats/amen-break.beat`
   by the patch generator with the beat crate's `.wasm`, plus the patch's own throw (effect 4 on
   step 13 of patterns 1 and 2) ⚠ (two throws in four bars, for Kenny's ear). So patch and bank
   cannot drift.

Not chosen:

- **`pi_init` building the Amen,** or a new call that does: every fixture, trace, view and
  snapshot starts from `pi_init`'s empty engine, so all would move, and the core would carry a
  beat that is data, not engine.
- **A first-run prompt** ("Start with the Amen Break, or empty?"): a question before the first
  sound; Kenny asked for the Amen to be there.
- **Initialize giving the Amen** (Rack's usual meaning): then there is no one-gesture empty
  module in Rack, and Initialize changes meaning for every existing user.
- **Loading the default when a saved beat is refused:** a refused beat may be a newer version
  from a newer build; replacing it would lose it at the next save.

### D143 — The beat link: the beat file's text, as a zlib stream in base64url, in the fragment, `#beat=rhythm.1.`; one codec in the beat crate; every beat makes a link
**2026-11-30 · proposed, for Kenny to rule (O41) · designs issue 7's first box (D19, D110 item 8, D131 item 2, D134 item 6, D140 item 4) · `docs/LINK.md` · no file of the engine changes; nothing built · the cases are `fixtures/designed/beat-links.txt`**

Issue 7: "A design and a decision say how a beat is packed into a link, how long a link may be,
and what an old link does in a newer build."

1. **The payload is the beat file's canonical text** (`pib_write`'s), the one thing every carrier
   moves: a file, a link, the clipboard, later a QR code or sound (D146). Not the snapshot: the
   text has its own version and a reader that says which line is wrong.
2. **The form:** `<the page>#beat=<instrument>.<form>.<data>`: `rhythm`, form `1`, and the data
   a zlib stream (RFC 1950) of the text in base64url without padding. **In the fragment,** which
   the browser keeps to itself (R108): no server sees a beat, a static or offline page reads it,
   and the page's test query stays apart. **zlib, not raw deflate,** for its Adler-32: a link cut
   or changed is refused, not played wrong.
3. **Two versions, each its own:** the link's form (how the bytes are packed) and the beat's
   (what they say, `BEAT.md`). An older link opens in a newer build, always. A newer form is
   refused before decoding; a newer beat inside form 1 by `pib_read`. Both are `PIB_ERR_NEWER`,
   so a host can say "reload" or "update"; nothing changes.
4. **One codec, in `beat/`:** `pib_link_read` (link to snapshot and `own`, by `pib_read`) and
   `pib_link_write` (snapshot to `beat=rhythm.1.<data>`), pure functions on the caller's buffers.
   The same link on every host; the page needs nothing new; Rack and the terminal have no
   `CompressionStream`. The reader takes any valid zlib stream. ⚠ The inflate and the encoder
   are written for the crate or ported with credit (D67 item 3); the build says which and what
   the `.wasm` grows by.
5. **Lengths, measured** (`docs/LINK.md`): the bank's links are 301 to 480 characters (the Amen
   480); a busy sixteen-pattern beat about 2 010; every sound on every step of sixteen patterns
   5 613; the worst beat there can be 17 574. **Every beat makes a link;** over 2 000 characters
   the host warns that messengers may cut it and offers the file. **The reader's caps:** 32 768
   characters of data, checked first; 98 304 bytes of text, where decoding stops.
6. **Untrusted input:** the caps above, then the zlib check, then `pib_read`. Nothing is
   fetched, nothing is shown as HTML, nothing plays by itself. ⚠ Direction-changing characters in
   a name are not refused (for Kenny).
7. **The refusals' words** are `docs/LINK.md`'s, in a new code `PIB_ERR_LINK` (−5), and
   `PIB_ERR_LONG` (−6) for a writer whose data would pass the cap.

Not chosen: a query; the text uncompressed (the Amen 1 016 characters, a busy beat 6 772); the
snapshot (no smaller as a rule: shorter for six bank beats, longer for the Amen and busy beats); raw deflate (no check); the browser's compressor (none in
Rack or the terminal, and links that differ by host); a short-link service (a server, and links
that die with it).

### D144 — Opening a link never replaces work silently: the whole beat, after a prompt, keeping the player's as Your last beat; a new player is not asked
**2026-11-30 · proposed, for Kenny to rule (O41) · answers Kenny's "it accidentally overrides patches / patterns you are working on today. Perhaps just a prompt on which pattern you would like to load the linked pattern in" (2026-11-30) · follows D141 item 6, D142 item 1 · `docs/LINK.md`, "Opening a link never replaces work silently" · nothing built**

1. **A link opens as the whole beat,** as the bank and Open do: its patterns, chain, tempo and
   sounds, so it plays as its maker heard it. "Into a pattern" fits only a one-pattern beat; a
   beat of four (the Amen) is four slots, a chain and the sounds they were written for.
2. **On the page, the player is asked** when the page holds a beat of theirs that is not the
   link's: "Open a beat from a link?", the beat's name, patterns, chain, tempo and credit, "Yours
   is kept: Your last beat, in the Beat section, brings it back", **Open it**, **Keep mine**, and
   "Save yours as a file first". Until answered nothing changes. Then the page takes `#beat=` out
   of its address, so a reload does not ask again; a refused link stays, so a reload after an
   update tries again.
3. **A new player (D142's "new") is not asked:** the link's beat opens in place of the bank's
   first, and the page says so. **The same beat** already in play: "already open", nothing done.
4. **In Rack and the terminal** a link comes in only by the player's own command with the link
   in hand (Paste beat link; `:open <link>`), which is the asking, as a bank pick is. The replaced
   beat is kept as for the bank: Rack's undo, `rhythm.previous.beat`.
5. ⚠ **Your last beat holds one beat,** so a link opened after a bank load keeps the bank's beat
   as the last. The prompt's "Save yours as a file first" is the way out; a history is not
   designed.

Not chosen, and why (`docs/LINK.md` has the table): **adding the link's patterns to the
player's free patterns** (it plays at the player's tempo and sliders, loses its chain, fails when
too few are free, and needs a new merging call; a fair later step if playing asks for it); **into
one chosen pattern** (one bar of the beat, a pattern replaced, and a second rule for every other
link); **no prompt, undo only** (Kenny's worry).

### D145 — Sharing: a Share control beside `?` on the page; Copy and Paste beat link in Rack's Beat menu; `:link` and `:open` in the terminal; `pack --link` for an agent
**2026-11-30 · proposed, for Kenny to rule (O41) · answers Kenny's "a simple 'share' button next to the ? ... With a standard share icon" and "How would we load these into Rack? 'Import Link'?" (2026-11-30) · the place of the control is issue 178's · `docs/LINK.md`, "Sharing" · nothing built**

1. **The page's Share control,** beside `?`, with the platform's own share picture drawn in Loom's
   line (box and arrow on Apple's systems, three joined dots elsewhere) ⚠ (the look, and one
   picture or two, are issue 178's and Kenny's). A press: a fresh snapshot, `pib_link_write`, the
   page's own address in front; `navigator.share` where it exists (R104), else the clipboard
   (R105) with "Link copied: <name>, <n> patterns (<n> characters)", else the link shown
   selected. ⚠ The page's own address, not the published one: for Kenny.
2. **Rack:** **Copy beat link** and **Paste beat link** in the Rhythm module's Beat menu, through
   the system clipboard. A paste loads as a bank pick, with a `history::ModuleChange`, so Ctrl+Z
   brings the old beat back; a refusal is Open's dialog and changes nothing. ⚠ The words for
   Kenny ("Import Link" was his question).
3. **The terminal:** `:link` shows the link over the display (and offers it by OSC 52 ⚠);
   `:open <link>` opens one, keeping the replaced beat in `rhythm.previous.beat`.
4. **The agent's command:** `pack <file> --link` prints the link (D140 item 4's exit 2 ends);
   `check`, `render` and `pack` take a link in place of a file.
5. **D34 on a link:** for a key in `own`, sharing says "Key 9 plays your own sample; the link
   carries the starter pack's there", and opening says what Open says today.

Not chosen: a key combination on the instrument for sharing (the PO-12 has none, D146 item 4); a
download as the page's share (Save already is one); a `.vcv` for Rack (D140 item 4's reasons).

### D146 — Issue 22 answered, as a proposal: a transfer format is not Teenage Engineering material, what it carries can be; `libpo` only ever ported with credit, never linked; not now, as the PO-12 sends nothing; one payload, many carriers
**2026-11-30 · proposed, for Kenny to rule (O41) · answers issue 22's first question (README rule 6, D67 item 3, D110 item 8, D137) · R91, R101, R102 · `docs/LINK.md`, "Issue 22" · no code of `libpo` enters the repository · nothing built**

`libpo` was read at source (R101): Eric Lewis, MIT, 2.1.0, about 10 000 lines of C99; the
PO-32, PO-33/133 and PO-35/137 backups both ways, as modem audio, packets and records. Its formats
were found from recordings, device read-backs, the maker's downloadable packs, and, for the
PO-32's patterns, a read of Microtonic's script and program image (Sonic Charge's software). The
maker's guides (R102): the PO-32, PO-33 and PO-35 send sound and pattern data between units and
to a recorder; the PO-33's receiver erases "all samples and patterns"; the PO-12 sends nothing.

1. **A transfer format (a framing, a modem, a record layout) is not, by itself, Teenage
   Engineering material** under README rule 6 and D137: R91's list is samples, sound files, style
   data, accompaniment patterns, phrase data, audio loops and image data. **What a transfer
   carries can be:** factory samples, built-in patterns and the maker's packs never enter the
   repository, as fixtures, captures or recordings. ⚠ Our reading, not a legal one (D131 item 7).
   ⚠ Sonic Charge's terms for Microtonic were not read.
2. **D67 item 3 allows `libpo` only as code ported with credit, a few lines at a time,** into the
   host-side code of the instrument that needs it; never linked, never vendored whole, never in
   the core. Its MIT notice goes with any line ported, and a row in `CREDITS.md`.
3. **Not now:** Rhythm follows the PO-12 (D22), which sends nothing. The question returns with
   Sampler (D111), whose hardware does. Issue 22 stays in Later, with this as its answer.
4. **Sharing lives in the host, not on the sixteen keys:** no unit's transfer gesture is given to
   Rhythm's link.
5. **One payload, many carriers** (`docs/LINK.md`): the beat file. A sound carrier between our
   own hosts would play the link's zlib stream through a modem of our own; a carrier to a real
   unit would translate the beat into that unit's records. The link reserves nothing either needs.

Not chosen: `libpo` linked into a host (against D67 item 3); a decision that formats worked out
from hardware are the maker's material (no line of R91 says so, and it would bar any later
interchange); a hardware transfer for Rhythm (no PO-12 counterpart).

### D147 — Kenny accepts the agent's command, the bank and the default (O40) and the beat link (O41) as proposed; the words say a link is the whole beat, all its patterns
**2026-11-30 · decided (Kenny, asked through the coordinator of the day's design work) · answers O40 and O41 · D140 to D146 stop being proposals and are decided as written · adds the link's words (`docs/LINK.md`, "The whole beat, in words") · nothing built by this decision**

Kenny accepted O40 (D140 to D142: the agent's command `node beat/beat.mjs`, the bank in
`beats/`, a new player opening on the four-pattern Amen Break) and O41 (D143 to D146: the
beat link, opening it, sharing it, issue 22) as recommended. On the link, Kenny: "I agree with
everything. The one thing to note (perhaps just in simple clear copy) is that the link involves
all patterns. Both on the sharing and the importing part."

1. **D140 to D142 are decided as written.** Within O40 that includes: the Amen Break as the
   default, with no licence word in its credit (O40 item 1); the command over the committed
   `.wasm`; the `.beat` file as what Rack takes; `beats/bank.txt`'s first line as the default;
   Initialize, Empty and `:new` as the empty instrument; a load keeping the replaced beat once.
   O40's items 5 (which of the seven beats stay) and 8 (the Amen's readings: ghosts as short
   snares, the ride on the closed hat, the crash on the cymbal, 136 bpm, the reference patch's
   two throws) were for his ear: accepted as they are, and his ear may still overrule any of
   them, one line each.
2. **D143 to D146 are decided as written,** with the words of D145 item 2: **Copy beat link**
   and **Paste beat link** in Rack (Kenny had asked about "Import Link"; the proposal's words
   stand).
3. **A link says it is the whole beat, all its patterns,** where it is made and where it is
   opened, on every host: the share sheet's text, the copy's message, the prompt's title and
   lines, Rack's two menu lines, the terminal's `:link` and `:open`. The words are in
   `docs/LINK.md`, "The whole beat, in words", and the prompt there. ⚠ Every word is a stand-in
   for Kenny's eye. Nothing about what a link does changes: it already carried the whole beat
   (D144 item 1); this says so.

**Still open after this decision** (Kenny's reply named none of them, so each keeps its ⚠ and
the build follows the written default until he rules):

- From D143 to D146: links made on the page carry the page's own address, so a preview's links
  point at the preview (D145 item 1); direction-changing characters (U+202E) in a beat's name
  are not refused (D143 item 6); Your last beat holds one beat (D144 item 5); the Share
  control's picture and place (issue 178).
- Checks the builds owe, not rulings: GLFW's clipboard in Rack, OSC 52 and a 480-character
  paste in the terminal, an unchanged beat saving to the same bytes after it has played, the
  `.wasm`'s growth with the codec.
- The seven readings in `docs/BANK.md`, "Built", all stay open: Empty and `:new` keep the beat
  they replace; a load from the Beats list does not ask; Your last beat is a swap; the terminal
  with no beat path opens on the default and saves nowhere; a terminal load whose replaced beat
  cannot be written loads nothing; the config file names no other default; `:bank` shows its
  list over the display.

The link's build issues listed in pull request 180 (the codec, the page, Rack, the terminal,
`pack --link`) are now unblocked; each carries item 3's words.

### D148 — Kenny rules the voices pass in outline: the top five, in their recommended forms, are built before the pre-release; every number in them is a first setting for his ear
**2026-11-30 · decided in outline (Kenny) · answers `docs/VOICES-PASS.md`'s first two questions (issue 177) · the build designs nothing new: it follows `docs/VOICES-PASS.md` · `docs/VOICES.md` and `docs/ENGINE.md` §11 change with the build's design pull request · nothing built**

Asked how far the voices pass should go before the first pre-release, Kenny chose "Top five
before the send". Earlier the same day, Kenny: "I don't want to try to match the pocket operator
exactly, and would even prefer for it to be a little opinionated." Later the same day Kenny listened to the
prototype comparison files of the pass (`target/voices-pass/` in his checkout: the old voice
against the proposal, seven voices) and said: "Ok, I love the new sounds. Lets just go on
them." That is his ear on the **prototypes**, ports in doubles, not on the built core: the built
result is still his to hear (item 2).

1. **The five ranked changes of `docs/VOICES-PASS.md`, "The five best buys", each in its
   recommended form, are built before the pre-release:** key 1 (the punch: a fast sweep on
   top, soft clip); keys 3, 4 and 7 (metal through a bent VCA; the two-stage closed hat; crash
   then wash); key 9 (four uneven hands); key 2 (the crack and fuller wires); key 16 (the pluck:
   a falling resonant low-pass, soft clip).
2. **Every drive, Q, time and level inside them is a first setting.** Kenny's ear on the built
   result rules them, one line each, as for every voice before (`docs/VOICES.md`).
3. **Not ruled, and not built by this decision:** the bolder alternative of any voice; every
   bolder slider proposal (key 1's B, key 9's B, key 14's A among them); the cow bell's pitches
   (key 13: 540 and 800 Hz, 587 and 845 Hz, or ours); key 10 (whether P7's voice may move at
   all); and the other voices' recommended changes ("Next, at almost no cost": keys 13 and 10).
4. **What moves** is as `docs/VOICES-PASS.md` says: no snapshot, view or trace byte; the
   renders of every changed voice, in all three hosts at once; the tests that pin a voice's
   shape, worked again by hand. Old beats, the bank's and the Amen Break sound different. The
   build measures the cost a frame (`make bench`), before and after.
5. **A design pull request first** (`docs/VOICES.md`'s recipes and `docs/ENGINE.md` §11 for
   the five), then the build, as for any change of sound.

**An open question this leaves, not a ruling:** proof P8 ("It feels like the real thing",
issue 52) claims the *workflow* is the hardware's (D22), and its pass bar lists differences in
what a press does. A voice pass that is "a little opinionated" on purpose moves the sound
further from the PO-12's. Read here: P8's claim is untouched, since it is about presses, not
sounds. But its name may be read as covering sound, and Session 26 once tuned the effects to
the PO-12's takes (§18). Whether P8 should say in a line that sound is ours and outside its
claim, and whether the effects keep their hardware-matched numbers (D149 already moves one),
is for Kenny ⚠.

### D149 — Effect 3 rounds to the nearest level and rests on zero: Kenny's ear picks option B, a departure from the hardware reading
**2026-11-30 · decided (Kenny, by ear on the renders in `target/crush-compare/`) · answers Kenny's "Perhaps just tame the bitcrusher a little. It really stands out to my ear. The rest are fine." (2026-11-30) · overrules §18's Session 26 reading that effect 3 rests half a step off zero (R69, D92's item 7 as built) · `docs/ENGINE.md` §18, "effect 3, ruled 2026-11-30" · one expression of `core/src/bus.rs` changes · nothing built**

Proposed the same day with three options and A recommended; Kenny listened to all five files
and chose B: "Ok, lets go for B. I don't know how it compares to the hardware, but my ear
prefers it."

**Effect 3 today** is `(floor(4.6 × bus) + 0.5) / 4.6` (`core/src/bus.rs`, `CRUSH_LEVELS`;
§18, Session 26), not the `trunc(12 × bus) / 12` of §18's first table, which was retuned on
2026-11-24 to the PO-12's take b. A step is 1 / 4.6 of a unit, about a quarter of the
distortion's ceiling, and it rests half a step off zero (+0.109), so silence under it buzzes.

**Measured 2026-11-30** on one bar of `beats/amen-break.beat`'s pattern 1 (136 bpm, volume 16,
every sound on the bus), the core's dry render (`node beat/beat.mjs render`) put through each
formula in a scratch script in doubles. The script's "today" matches the core's own render with
effect 3 on all sixteen steps within 1.2 × 10⁻⁸, so the figures for today are the core's; the
others are a prototype, not the core's bits. "Edge" is the RMS of a one-pole high-pass at
4 kHz, a rough measure of harshness; "error" is the RMS of the crushed minus dry.

| | Formula (`+ − × ÷`, casts, a compare) | RMS | Peak | Edge > 4 kHz | Error |
|---|---|---|---|---|---|
| Today | `(floor(4.6 × bus) + 0.5) / 4.6` | +0.7 dB | −0.6 dB | **+4.7 dB** | −8.4 dB |
| A. Half dry | `bus + 0.5 × (today − bus)` | +0.2 dB | −0.3 dB | +1.9 dB | −14.4 dB |
| **B. Rests on zero** (chosen) | `floor(4.6 × bus + 0.5) / 4.6` | +0.2 dB | +0.5 dB | +2.1 dB | −11.7 dB |
| C. Twelve levels | `(floor(12 × bus) + 0.5) / 12` | 0.0 dB | −0.3 dB | +1.0 dB | −17.3 dB |
| A and B together | `bus + 0.5 × (floor(4.6 × bus + 0.5) / 4.6 − bus)` | 0.0 dB | +0.3 dB | +0.5 dB | −17.7 dB |

All against dry. So it is not level that stands out (+0.7 dB RMS) but the edge: 4.7 dB more
above 4 kHz.

**The ruling.**

1. **Effect 3's `wet` is `floor(4.6 × bus + 0.5) / 4.6`:** the bus rounded to the nearest
   level, levels at whole steps of 1 / 4.6, **zero on silence.** In the engine's own terms
   (`core/src/bus.rs`, the effect 3 arm; `CRUSH_LEVELS` stays 4.6):

   ```
   y = CRUSH_LEVELS × x + 0.5
   t = (y as i32) as f32;  if t > y { t −= 1 }     # floor by a cast and a compare, as now
   wet = t / CRUSH_LEVELS
   ```

   Today's arm is `y = CRUSH_LEVELS × x`, then `(t + 0.5) / CRUSH_LEVELS`: the half step moves
   from after the floor to before it. Same operations, same count: `+ − × ÷`, casts and a
   compare. A value exactly half-way rounds up, as `floor(y + 0.5)` gives.
2. **This departs from the hardware reading by Kenny's ear.** Session 26 tuned effect 3 to the
   PO-12's take b, which rests half a step off zero (R69); §18's "Effect 3 on silence is a
   steady +1/8 ... a soft thump as it starts and ends, and a tail that buzzes" goes. The step
   (1 / 4.6, read from the same take) stays. Kenny's words: "I don't know how it compares to the
   hardware". D148's "a little opinionated" stands behind it.
3. **Not chosen, as heard:** A, half dry (`bus + 0.5 × (today − bus)`, the recommendation:
   today's steps and rest, half as far from dry); C, twelve levels (`(floor(12 × bus) + 0.5) /
   12`: finer steps, the gentlest); A and B together; a lower output gain (quieter, not tamer:
   at −3 dB the edge is still +1.7 dB). The files stay in `target/crush-compare/` (git-ignored):
   `0-today.wav`, `1-A-half-dry.wav`, `2-B-rests-on-zero.wav`, `3-C-twelve-levels.wav`,
   `4-A-and-B.wav`, each one bar dry, a gap, the same bar crushed, twice.

**What the build moves, and what it does not** (its brief):

- **No trace, view or snapshot byte:** an effect changes the sound, not the events (§11). No
  fixture's `expect` changes; no command, key or snapshot field. ⚠ Whether the ABI number
  moves for a change of sound is the build's to say, as Session 26's retune did.
- **Renders:** `harness/render-fx-3.json`'s output (`target/render-fx-3.f32`) moves, in all three
  hosts at once, and they stay equal to each other. No other render scenario holds effect 3
  (`render-loop` holds 4, 2, 6, 13 and 5); no bank beat and not the reference patch has effect 3
  in its lane (searched 2026-11-30). The build keeps `sha256sum target/render-*.f32` from before
  and shows only `render-fx-3` moved ⚠ (any fixture render with effect 3 in its lane would move
  too; the build lists them from that comparison).
- **Tests worked again by hand first,** in `core/src/tests/bus.rs`: the reference crush
  (about line 352: `(t + 0.5) / 4.6` becomes the rounded form); "effect 3 alone" on silence (about
  line 781: the difference `w × 0.5 / 4.6` becomes 0); the ramp on silence (about lines 812 to
  829: `w × (0.5 / 4.6)` becomes exactly 0); the levels (about line 880: `steady(3, 0.0)` is 0, and
  level k is `k / 4.6`, not `(k + 0.5) / 4.6`).
- **`web/pi_core.wasm`** is rebuilt and committed (`make web`). `ENGINE.md` §18's silence bullet
  is marked overruled with this decision's number.
- **Cost:** the same operations as now; `make bench` before and after, as for any audio change.
- Old beats keep their lanes; effect 3 sounds rounder and silent between hits.

### D150 — How releases are made: proposed
**2026-11-30 · proposed, for Kenny to rule (O43) · answers Kenny's "Basically everything [page link, Rack files per platform, terminal from source, a ready-made terminal program]. So we need a simple 'build release' workflow, and need to think about the exact point where we do releases. With release docs to talk about changes. Basic open-source hygiene." (2026-11-30) · extends D132 (accepted, D136 ⚠) · `docs/RELEASING.md` · R88, R89, R122 to R124 · nothing built**

D132 made the first pre-release's shape and `.github/workflows/release.yml` builds it on a
`v*` tag: the four `.vcvplugin` files and `Showcase.vcv`, attested, as a GitHub pre-release.
No release has been cut yet (`gh release list` is empty, 2026-11-30). This adds what Kenny asked
for: the terminal program, a changelog, notes made from it, and a point at which to cut.

1. **When a release is cut.** Not on a calendar: when something a player would notice has
   landed on `main` and been ruled. What must be true: `main` is green (test, Rack, pages);
   `CHANGELOG.md`'s Unreleased section says what changed; every decision the notes describe is
   built and ruled, or its ⚠ is in the notes; Kenny has played the build in Rack and on the
   page. **Kenny pushes the tag**, an annotated tag on `main`; nobody else does. **The first,
   `v2.0.0-alpha.1`, waits for D148's five voices and D149's crush, built**, since he ruled the
   five "before the send".
2. **One version number for everything,** the plugin's: `MAJOR.MINOR.REVISION` with the major
   2, as VCV requires (R88, R123). `rack/plugin.json` and `term/Cargo.toml` carry the same
   number; the workflow refuses a tag whose number either file does not carry. A pre-release
   suffix (`-alpha.1`) is on the tag only, as D132 item 1 says, and in the terminal's
   `--version` beside the commit. MINOR goes up for a release that adds or changes what a player
   hears or does; REVISION for fixes only. ⚠ Not Semantic Versioning in full: MAJOR is fixed by
   Rack, not by breaking changes; `CHANGELOG.md` says so (R122's "Mention whether you follow
   Semantic Versioning"). `core/` and `beat/` stay `0.1.0`: they are not published.
3. **What a release holds:** the four `.vcvplugin` files; `Showcase.vcv`; **the terminal program
   for Linux x64 only,** `pocket-instruments-<version>-lin-x64.tar.gz` (the binary, `LICENSE`,
   `CREDITS.md`, cpal's Apache-2.0 notice); `SHA256SUMS` over every file; an attestation for
   every file (R89, R124). **Built** in the Ubuntu 16.04 image the Rack job already uses, so its
   glibc floor is that image's (2.23 ⚠, not read) and it runs on older distributions than
   GitHub's Ubuntu (D132 item 2's reason for leaving it out). **Checked** by `make term-test`
   in the same image, then on `ubuntu-latest`: `ldd` names only libc, libm, libgcc and
   `libasound.so.2`, and `pocket-instruments --help` exits 0. ⚠ **Untested, said in the notes:**
   sound and keys on any machine but Kenny's; any distribution but the CI's; ALSA's headers and
   the pinned Rust in the 16.04 image; macOS and Windows (not built, `docs/TERMINAL.md`).
4. **`CHANGELOG.md`** at the root, in Keep a Changelog's form (R122): an Unreleased section at
   the top; one section a version, `## [2.0.0-alpha.1] - 2026-12-..`, newest first; the groups
   Added, Changed, Removed, Fixed (Deprecated and Security when needed); each line a player's
   sentence with its decision and pull request (`Rhythm opens on the Amen Break (D142, #172)`).
   **A pull request that changes what a player hears, sees or does adds its line to
   Unreleased;** the template asks. `plugin.json` gains `changelogUrl` pointing at it (R123).
5. **Release notes are made, not written:** the workflow takes `CHANGELOG.md`'s section for the
   tag, refuses the tag if there is none, and puts it between the fixed words of
   `.github/release-notes.md` (what this is; the install words; checking a file) and the commit
   and run line it writes today.
6. **The install words for each route,** three lines each, held once in
   `.github/release-notes.md` and copied into `README.md` between two marker comments; `make
   test` fails if the two differ. The words are in `docs/RELEASING.md`.
7. **The page's version is `main`.** It deploys on every push to `main` (`pages.yml`), not from
   a tag, so it is ahead of the last release most days. It shows its commit and the last tag it
   follows (`v2.0.0-alpha.1 + 12, 1a2b3c4`, from `git describe`) in the sheet beside the credits
   ⚠ (where, for Kenny's eye). The release notes call it "the page as it is today", not part
   of the release.
8. **`docs/RELEASING.md`** is the checklist (proposed, beside this decision).

Not chosen: a version for each host (three numbers to explain for one instrument); a copy of
the page frozen at each release (a site that grows, and links made on an old copy); a terminal
for macOS or Windows now (not built or tried); Homebrew, AUR or `cargo install` from crates.io
(more places to keep current; `cargo install --path term` from a clone stands); signing the
plugin files (issue 83's, not this).

### D151 — The Amen Break is the closer candidate: `amen-2-closer.beat` becomes `beats/amen-break.beat`; bold is not adopted
**2026-11-30 · decided (Kenny, by ear on the renders in `target/amen-compare/`) · answers `docs/AMEN.md` (pull request 187, part of issue 134) · changes D141's Amen and D142's default beat in what they play, not in where they live · `docs/BANK.md`, "The Amen Break"; `docs/AMEN.md` · no engine code changes**

Kenny listened to the comparison files on 2026-11-30: "target/amen-compare/2-closer.wav
sounds the best by far. Bold creates this 'too short a delay' or 'cut off' / dull sound that
it's hard to put my finger on. But this has significantly levelled up our patch!"

1. **The candidate.** `fixtures/designed/amen-2-closer.beat`, `docs/AMEN.md`'s edits 1 to 7,
   becomes `beats/amen-break.beat`, byte for byte: ghosts shorter and a semitone lower (`c`),
   backbeats a semitone up and whole (`b`), step 16 of bars 1 and 2 between the two (`d`), the
   first kick of the double shorter (`a`), the ride constant (`sound 3 b 36044`, `x` on every
   odd step), a pedal hat on every beat (key 4, `sound 4 a 65535 b 0`). The header the bank
   requires stays: name "Amen Break", the credit line as it was, tempo 136, first in
   `beats/bank.txt`. The designed copy is removed, being the same bytes as the bank's file;
   subtle and bold stay in `fixtures/designed/` as the record of what was heard.
2. **`swing 9` in the default beat.** The default beat now swings: 9 ticks of a step's 96, the
   even steps (2, 4, ... 16) 10.3 ms late at 136 bpm. `docs/BANK.md`'s "No swing, no effects
   lane" for the default is overruled for swing; the default still has no lane.
3. **Bar 4's crash as closer has it:** the cymbal (key 7) on step 11, B 52 000 (`e` in the
   file, `d` before), the ride resting under it.
4. **Bold is not adopted in any form,** neither as the Amen nor as a second bank beat
   (`docs/AMEN.md` edit 9 asked "perhaps a second bank beat").
5. **What moves with it,** each worked again by hand before the file moved
   (`fixtures/README.md`, "`beat-amen-break` worked again for D151"): the fixture's trace and
   views, `beat/expected/amen-break.txt`, the link cases of the Amen in
   `fixtures/beat-links.txt` and the lengths `docs/LINK.md` measured, and the reference
   patch's DRUMS, whose steps now come from this file with Kenny's lanes of 2026-11-30
   unchanged on top.

6. **Kick and snare stay on today's samples** (`sound 1 sample`, `sound 2 sample`, as closer
   has them): `docs/AMEN.md` edit 8, the code kick and snare, is not adopted. Kenny waited for
   the sample audition of issue 11 (pull request 188) and, having heard it, keeps today's
   samples on keys 1 and 2: "I actually prefer the 'today' sounds" (2026-11-30, relayed).

**Still open:** where the reference patch's swing lands on its external clock (O44).

### D152 — Kenny accepts how releases are made (O43) as proposed
**2026-11-30 · decided (Kenny, relayed by the coordinating session) · answers O43 · D150 stops being a proposal and is decided as written · `docs/RELEASING.md` · nothing built by this entry**

Asked to rule on O43 with its recommended answer, accept as proposed, Kenny: "accept on
release proposal". So D150's eight items are decided as written: one version number for the
plugin and the terminal, the suffix on the tag only; a release holding the four `.vcvplugin`
files, `Showcase.vcv`, the Linux x64 terminal program built in the Ubuntu 16.04 image,
`SHA256SUMS` and an attestation for every file; `CHANGELOG.md` in Keep a Changelog's form and
the notes made from it; the install words held once; the page's version as `main`, showing
its commit; the first pre-release after D148's five and D149's crush are built; and Kenny
alone pushes the tag.

The ⚠ D150 carries stay until tried: the 16.04 image's glibc and whether ALSA's headers and
the pinned Rust build there; where the page shows its commit, for Kenny's eye; the install
words, a stand-in for his eye. D150 is not rewritten (this file is append only): where its
header says "proposed", this decision is what says it is accepted. (D151 is taken by another
pull request, open as this is written.)

### D153 — The swing starts with play: step 1 is always an unswung step, on an outside clock as on the instrument's own
**2026-11-30 · ruled (Kenny, on issue 196's finding, through the coordinator) · answers issue 196's first question · amends D24 in where the grid's odd steps are counted from, not in what swings · `docs/ENGINE.md` §5, "the swing starts with play"; §19's "In step" annotated · one field and one exclusive or in `core/src/seq.rs`; no ABI, view, snapshot or command change**

Building D151 (pull request 194) found that on CLOCK in, with no RESET cabled, 6 of 8 starts of
the reference patch swung steps 1, 3 … 15 instead of 2, 4 … 16: the swing went by the parity
of the edges each module had counted since the patch loaded (issue 196). The patch's
workaround was to cable RESET, Kenny's idea. On the finding Kenny wrote: "I like your swing
fix. But should we also reset the swing steps every time we stop and start on an individual
instrument? Or am I missing something." He is right, and this is the ruling.

1. **When play starts a stopped instrument, the swing starts with it.** The sequencer takes the
   parity of the grid step the start lands on (`phase`) and swings the steps an odd number of
   steps after it. Step 1 is unswung on every source, whatever was counted before.
2. **What is not a start changes nothing:** `PLAY 1` while playing, a chain's wrap, a pattern
   change, a length change, a `SOURCE` switch, a load. A module left running swings exactly
   as before, step for step; two modules on one clock that have both been running stay in
   step as they were.
3. **`RESET` is what it was.** Its first step is grid step 0 and so unswung; nothing about it
   changes.
4. **Swing still follows the grid, not the pattern** (D24): an odd length still drifts across
   it. Only where the grid is counted from moves: from the start or the reset, not the reset
   alone.
5. **Where it shows:** a start with swing on, on an odd grid step: on one edge a step after an
   odd count of edges (the play key, Rack's PLAY in), and on the table clock for a host that
   sends `PLAY 1` without `RESET`. The play key on the table sends `RESET` first, and one edge
   a beat starts on a multiple of four steps, so neither moves.

⚠ Ours, the least surprising reading where the ruling is silent (§5 says why): a module
stopped and started while another keeps running on the same clock swings by its own start,
so started on a step odd in the other's grid the two swing opposite steps; started together,
or on the other's step 1, they agree.

Not chosen: (a) only cabling RESET in the reference patch (fixes one patch, not a player's;
O44 in pull request 194 keeps the patch's side); (b) starting a stopped module only on an
even grid step (a start could wait a step for no audible reason, and two modules on one
clock with counts of different parity would start a step apart); (c) a start that also
resets the clock's tick count (on edges it would forget the period, as `RESET` does, and
the first step would lose its interpolation; the tick numbers in a trace would restart,
which a stop and start never did).

Still open: what the PO-12 does when started on a sync pulse with swing on ⚠ (a take of
Kenny's unit; issue 196's second question). Whether the reference patch keeps or gains RESET
cables (O44, pull request 194): harmless after this, no longer needed.

### D154 — The terminal program is built in the Ubuntu 16.04 image and tested on the current runner, with a real Node
**2026-11-30 · decided (Kenny, relayed by the coordinating session) · departs from D150 item 3's "Checked by `make term-test` in the same image" · `.github/workflows/release.yml`, `term/ci-linux-release.sh`, `docs/RELEASING.md` · D151 is taken by an open pull request**

Since #193 the terminal's link tests run Node, for the page's side of each link. No current
Node runs on the image's glibc 2.23 (Node's own platform table asks for glibc 2.34 in the
current line; the glibc 2.17 builds are unofficial, "experimental", and stop at Node 23; R135). The
build of D150 (#197) answered those two calls in the image with a stand-in fed by the runner's
Node. Asked to choose between that and running the tests on the current runner, Kenny: "I'm
happy-ish with B I guess."

So the binary that ships is still **built** in the 16.04 image, with its glibc floor. It is
**tested** on `ubuntu-latest` with a real Node: `make term-test`, which builds its own test
binaries from the same commit, and then the shipped binary itself, from the tarball. That
binary must ask glibc for nothing past 2.23, link only what D150 item 3 allows, answer `--help`
and `--version`, and start in a pseudo-terminal with no sound. It must open on the bank's first
beat (D142), quit on Ctrl+Q with exit 0, and have saved that beat byte for byte. The stand-in
and its precomputed answers are gone.

What this gives up: the tests no longer run on the glibc the program is built on. ⚠ A fault
that showed only on glibc 2.23 and only in the test binaries would be missed. The shipped
binary's start on a current glibc is checked; on 2.23 it is not run at all.

Not chosen: the stand-in (it holds; Kenny chose the plainer B); an unofficial glibc 2.17 Node
in the image (no guarantees, minimal testing by its own account, and of the lines they cover, v18 to v23,
only Node 22 is still supported, to 2027-04-30); a new image (the build would still be on 2.23, and the tests still need a Node
that runs there).

### D155 — Kenny's four rulings of 2026-12-01: the weave's diamonds take a family's colour and the weave is decoration; one menu on the phone and in the terminal; sideways for the installed app and a wide window
**2026-12-01 · ruled (Kenny, on the boards of the design canvas; his rulings are comments on issues 175, 178 and 7, relayed by the coordinating session) · item 2 is the one exception to D36 and D115 item 2, "no state is told by hue alone" · answers issue 175, issue 178 and the open part of issue 7 (D110 item 8's "landscape as well as portrait if it is not much") · nothing built · what the rulings left unsaid is proposed in D156 to D159 (O45)**

The boards are on [the design canvas](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK), page Rhythm:
`#artboard-WeaveColourC`, `#artboard-MenuPhone` (option A), `#artboard-MenuTerminal`,
`#artboard-Landscape`. ⚠ None was rendered and checked by the session that drew it, and
that session did not read the code: every size is arithmetic at 390 by 844, and the
weave's cells are the board's own drawing, not the engine's.

1. **Colour in the weave: option C, the diamond takes the colour** (issue 175). The
   diamond's outer ring takes the colour of the family of the sound that fired on that
   step, a quarter of the diamond a step. An effect shows as a fern twill across its
   steps. Four families, as the board groups them: drums, madder (kick, snare, synth
   snare, low tom, high tom: keys 1, 2, 5, 11, 12); metal, ochre (hat, open hat, cymbal,
   cowbell: 3, 4, 7, 13); hands and noise, ecru (sticks, noise, clap, click: 6, 8, 9, 10);
   tones, sky (blip, tone, bass: 14, 15, 16). A step with no sound is thread. A diamond's
   rings no longer tell the beat's density by colour; its size still does.
2. **The weave is decoration.** It carries no state of its own: everything it shows is also
   on the keys, which keep shape and place. So in the weave, and only there, a family may
   be told by colour alone. "No state is told by hue alone" stands everywhere else.
3. **One menu** (issue 178). On the phone one `menu` target, 48 by 48 px, in the display's
   corner replaces the `?` and Share marks. It opens eight rows of 64 px: Playing it, Keys,
   Beat, Sounds, Settings, Share, Watch a PO-12 played, Credits. The page does not scroll;
   what sat under the instrument moves into the menu. In the terminal the colon opens one
   list in the display; a letter opens a line, esc shuts it, the beat keeps playing. `?`
   still opens the keys at once on both. Rack is not changed.
   *(Amended 2026-12-07: a ninth row, "Patterns", opens the row and chain editor on the page;
   D177, "Ruled 2026-12-07, third pass", item 2.)*
   *(Amended 2026-12-29: the pattern's cells on a phone are under 48 px; D190.)*
4. **On its side** (issue 7). The sideways layout (the grid left; the display, the sliders
   and the function keys right; the keys 92 px as D139) is for the installed, full-screen
   app and for a wide desktop window. In a browser tab on its side the page asks to be
   installed or turned upright: a tab leaves about 340 px of height and the keys need 390.

Not chosen: for the weave, A, the selvedge (the designer's recommendation: colour along the
cloth's two edges, sounds madder and effects fern, nothing told by hue alone) and B, a
thread a family (a weft thread at a height for each family); for the menu, B, `?`, set and
link side by side (three targets beside the weave, and 48 px taken from it).

Kenny's standing constraints hold for every build of these: nothing goes to a store or a
plugin library before the demos and the source have gone to Teenage Engineering and VCV
(D19, D131); no Teenage Engineering material enters the repository, and the two videos are
links out only (D137, R53); dark, high contrast, readable with weak eyes.

### D156 — The weave's colour, for the build: the view carries which families fired and where an effect was heard, sixteen steps back; the core draws it; two new palette numbers; no colour shows the ring and not the family
**2026-12-01 · proposed (the planning session, for Kenny: O45) · designs D155 items 1 and 2 for a build · `docs/ENGINE.md` §16, "proposed 2026-12-01"; `design/DESIGN.md`, "The animation" · ABI 17: the view grows from 88 to 96 bytes; no snapshot change, no command, nothing on the sound path · not built**

What the code is, against the board. The weave is drawn once, in the core
(`core/src/weave.rs`), as a pure function of the view's first 64 bytes, and three hosts
paint its cells. Of the past it knows one bit a step: whether a sound was set (bytes 52,
53). It does not know which sound fired on a woven step, nor where an effect was heard. So
option C cannot be drawn from today's view, and the engine has no notion of a family.

1. **The core draws it; no painter derives a colour.** A host that kept its own history of
   firings would hold a drawing rule and a state, which §16 forbids, and three hosts would
   keep three histories read at three frame rates. Not chosen.
2. **The four families are defined once, in the core:** a table of sixteen in
   `core/src/weave.rs`, D155 item 1's grouping. `docs/ENGINE.md` §16 has the table;
   `docs/VOICES.md` names a sound's family beside it. The families are a drawing's, not the
   sound's: nothing on the sound path reads them.
3. **The view carries facts, the weave the rule.** Two new fields, both the moment's and in
   no snapshot, as bytes 48 to 54 are:
   - bytes 88 to 95, a u64: nibble *i* is the families that fired on the step woven *i*
     steps ago (bit 0 drums, 1 metal, 2 hands and noise, 3 tones). Nibble 0 is the
     playhead's step so far, taps included, as byte 54 is. A new cloth clears it.
   - bytes 70 and 71 (zero today), a u16: bit *i*, an effect was heard at some tick of the
     step woven *i* steps ago; bit 0 is this step so far.
   `PI_VIEW_SIZE` becomes 96 and the ABI 17. Fired, not set, as Kenny's words say ("the
   sound that fired"); the diamond's size still goes by set (D84 item 3).
4. **One colour a quarter: the first family in the order drums, metal, hands and noise,
   tones.** The board draws its step 13 (kick, snare and clap) madder. Because the view
   carries every family that fired, a different rule later (the rarest first, or a ring
   shared out) is a change to `weave.rs` alone. ⚠ A beat with a kick on most steps will
   read mostly madder: for Kenny's eye.
5. **The diamond, as the board draws it:** the outer two cells of its reach are the ring,
   each column in its step's colour; the heart (two cells from the middle) stays ecru; what
   is between is the display's dark. The beater stays ochre, the flash white, the shuttle
   ecru. ⚠ An ochre ring (metal) meets the ochre beater, as the half diamond does today
   (`design/DESIGN.md`, "Not done").
6. **The twill:** on the plain cloth of a step where an effect was heard, the cells on
   every fourth diagonal are fern. The diamond is drawn over it.
7. **Palette numbers 7, sky, and 8, fern.** Each painter gains two colours and no rule.
8. **`pi_weave` still takes 64 bytes.** Given fewer than 96 it reads no family and no
   effect: the rings thread, no twill. So `fixtures/weave-views.txt`'s sixty views stay
   valid inputs, and new 96-byte lines join them.
9. **With no colour.** In the terminal a ring's cells are plain blocks whatever the family
   (madder, ecru and thread already are; sky and fern join them; ochre stays bold, as the
   beater is), and the twill shows by its shape. Nothing stands in for the family: no
   glyph, no pattern. That is D155 item 2. The grey proofs (`design/*-grey.png`) prove the
   keys; a grey picture of the weave is taken to show the ring and the twill are there,
   and is not held to telling families apart.
10. **Cost, to be measured by the build, not guessed:** the history is written once a step
    and on a firing, not once a frame; `make bench` and `make pairs` before and after say
    what a frame of `pi_process` pays. The view is eight bytes longer for every host's
    buffer. Rack's paint (issue 67) is the same number of cells.

Not chosen: sixteen track masks in the view (32 bytes, and the family table would be the
weave's alone: more bytes for the same picture); the families as a host table (three
copies); the first sound set, not fired (cheaper, as the pattern is known, but not what
Kenny ruled, and a tap would weave nothing).

⚠ For Kenny's eye and ear, none of it tried: the grouping of the sixteen sounds; item 4's
order; whether four colours read at 1 mm cells; sky on the tile ground; the twill beside a
small diamond.

### D157 — The menu, for the build: on the phone the eight rows hold what is built and Settings holds only what the page can honour; in the terminal the colon keeps its command line and gains the list
**2026-12-01 · proposed (the planning session, for Kenny: O45) · designs D155 item 3 for a build · amends D145's "a Share control beside `?`" (Share becomes a row) and D119 item 6's `?` mark on the page; D125's launcher and its item 5 stand; D127 item 2's `:q` and Ctrl+Q stand · `design/DESIGN.md`, "The phone"; `docs/TERMINAL.md`, "The map" · hosts only · not built**

What the code is, against the boards. On the page (`web/rhythm.html`) there are four
sections under the instrument, Sounds, Beat, Playing it and Credits, and two marks of
28 px, `#helpmark` and `#sharemark`. There is **no Settings section and no videos**. In the
terminal the colon is already a command line on the footer row (`w`, `save`, `wq`, `x`,
`e`, `open`, `bank`, `bank <n>`, `new`, `link`, `q`, `quit`), accepted as built (D127
item 2, D147). The board's letters are p, k, b, s, t, l, v, q, and its note that "each
letter here is the first letter of its command" is true of three of them only.

The phone:

1. **`#menumark`, 48 by 48 px, takes the display's top right corner;** `#helpmark` and
   `#sharemark` go. The tempo's numerals drop from 42 to 34 px to sit under it, as the board
   draws. The menu is a dialog over the keys, from under the display to the bottom; where
   eight rows of 64 px do not fit the screen's height, the list scrolls inside itself.
2. **The rows, and what each opens:** Playing it, five lines, then today's text; Keys,
   today's helper; Beat, today's Beat section; Sounds, today's Sounds section; Settings
   (item 3); Share, which shares at once, as the mark did; Watch a PO-12 played (item 4);
   Credits, today's, with the build line. A row's sheet scrolls inside itself. The ids
   inside the sections stay, so the tests that press them keep their names.
3. **Settings holds only what the page can honour.** Of Rack's menu, the beat and the
   sounds have their own rows, and the clock, the jacks and the self-test are Rack's alone.
   What is left is one setting: reduced motion (as the system asks, on, off), kept in the
   page's storage beside the beat. The build adds no other setting.
4. **The two videos are links out** (R53): each named by its maker and its year, opened by
   a tap in a new tab with no referrer. Above them one line: these are other people's
   videos of Teenage Engineering's instrument, and this project is not affiliated with
   either. Nothing of them is fetched, embedded or stored.
5. **The page does not scroll while the instrument fits.** Where a window is too small for
   either layout, it scrolls, so nothing is out of reach.
6. **Keys:** `?` opens Keys at once and `esc` shuts whatever is open, as now. `m`, which
   scrolled to the sheet, opens Sounds, as it does in the terminal.

The terminal:

7. **The colon opens both: the list in the display, the command line on the footer.** The
   line takes text and Enter as today, and every command that exists keeps its word and its
   meaning. The list takes the display's rows, as a held function key's meanings do; the
   keys below stay lit, and the beat keeps playing.
8. **A row's letter, typed first, shows its row at once in the display;** the line holds the
   letter. Enter is asked only for what changes something: `l` copies the link (`:link`),
   `q` goes back to the instruments (`:q`; "quit" in the list when no menu started the
   instrument), `b` and then a number loads a beat (`:bank <n>`), `s` opens the sounds
   sheet to switch its sounds. `p`, `k`, `t` and `v` only show. `esc` shuts all of it.
9. **So nothing typed today breaks:** `:q` and Enter, `:w`, `:e <file>`, `:bank 3`, `:link`,
   `:open`, `:new`, `:x`, `:save`. The letters are commands too: `p`, `k`, `s`, `t`, `v`
   are new; `b`, `l` and `q` are the commands they already begin.
10. **`t`, settings, shows what is in force and where each came from,** as the launcher does
    (D125 item 4), and the config file's path. A setting is still changed in that file or
    on the command line: D125 item 5 stands.
11. **`v` shows the two addresses with their makers and item 4's line.** The terminal
    opens no browser.
12. **D125's launcher is untouched.** It is the menu of instruments, outside one; this is
    the menu inside one, and its `q` row leads back there. `?` and `m` stay.
13. **The pocket size** (48 by 10) gives the list its eight display rows and keeps the
    line on the last.
    *(Amended 2026-12-07: the page's menu gains a ninth row, "Patterns"; D177, "Ruled
    2026-12-07, third pass", item 2. The terminal's editor stays the `: r` overlay.)*

Not chosen for the terminal: a row's letter acting at once with no line (`:bank 3`,
`:save` and `:link` would open a row and then play the rest of the word on the keys, and
`:q` then Enter would land on the launcher's Enter and start the instrument again); every
row needing Enter (it honours every command and no part of "a letter opens a line"); a
second key for the list (the ruling names the colon).

⚠ For Kenny: every word in the list and the five lines of Playing it are stand-ins; the
menu's sizes are not tried on a phone; whether one setting earns a Settings row; whether a
link to a video of the hardware sits rightly beside "not affiliated" (issue 178's
question, answered here only by the line above them).

### D158 — Installing the page and its sideways layout, for the build: a manifest and a service worker beside the page; the layout chosen by what fits, not by guessing the device; a notch takes its inset from the function keys
**2026-12-01 · proposed (the planning session, for Kenny: O45) · designs D155 item 4 and issue 7's install, offline shell and "`web/` opens on the instrument" for a build · reads D139's 92 px as the key a phone has upright (item 4) · `design/DESIGN.md`, "The phone" · the page only · not built**

What the code is. The page has no manifest, no service worker and no `display-mode` rule.
It has `viewport-fit=cover`, a theme colour, a 180 px touch icon, and insets at the top
and bottom only. A key's height is already a formula of the window, 92 px at 390 by 844
and 84.5 px on a phone 360 px wide. The typeface comes from Google Fonts. `web/index.html`
is proof P4's page.

Installing:

1. **`web/rhythm.webmanifest`:** the name, `start_url` `rhythm.html`, `scope` `./`,
   `display` `fullscreen` (then `standalone`), `orientation` `any`, the table's colour, and
   icons of 192 and 512 px, plain and maskable, drawn by `design/make_favicon.py` from the
   favicon's grid. For iOS, `apple-mobile-web-app-capable` and the touch icon there is.
2. **`web/sw.js`, the offline shell:** it keeps the page, the worklet, the two `.wasm`, the
   manifest and icons, the typeface, the sixteen samples and the bank. Network first, the
   kept copy when the network fails or is slow. Why not cache first: a kept page beside a
   newer `.wasm` is two ABIs; network first has no version to manage and Pages builds
   nothing at deploy. Its scope is its folder, so `main`'s and each `pr-<n>/` preview's
   are separate.
3. **The typeface is served from `web/`** (`design/fonts/`' JetBrains Mono ExtraBold, OFL,
   as a `.woff2`), not from Google: offline it would otherwise fall back, and the page
   then asks no third party for anything.
4. **`web/` opens on the instrument:** `web/index.html` sends on to `rhythm.html`, keeping
   the fragment a link carries; P4's page moves to `web/p4.html` with its harness.

On its side:

5. **The key is the size the phone has upright.** "The keys stay 92 px" is D139's figure
   at 390 px; upright the grid is as wide as the screen, so on its side it is as tall. The
   layout is offered when the window is wider than tall and the room inside the safe area
   gives a key at least nine tenths of the upright one, and at least 720 px of width.
   Otherwise, on its side, the page shows the ask.
6. **So the layout is chosen by what fits, and only the ask's words by where the page is.**
   Installed, full screen, there is room. A tab's bars take it (about 340 px of 390: a key
   of 79 against 92), so a tab gets the ask: install it, or turn it upright. Installed and
   still too small (an old, short phone), the ask says turn it upright. A wide desktop
   window has room. "Installed" is read from `display-mode` and iOS's `navigator.standalone`.
7. **A notch.** The four insets pad the table, so nothing sits under a notch or a home
   bar. The grid and the display keep their sizes; the function keys give up the width,
   down to 48 px for the lower four (the thumb's floor of the menu board). A word runs
   across its key where it fits at 16 px and up it where it does not, as upright. On a
   phone 844 by 390 with 47 px insets each side the lower four are about 55 px ⚠, and a
   home bar's 21 px takes the key to about 87 (over nine tenths, so the layout holds).
8. **A desktop window is not grown.** The board's second picture grows the layout 1.4
   times (a key of 129 px) and opens the menu as a column at the right; Kenny's words keep
   the keys at 92. The build centres the layout at its own size, the key capped as upright;
   growing is left for a ruling.
9. **The menu on its side** is the same eight rows, two columns of four, over the whole
   instrument. ⚠ Not drawn on any board.

Not chosen: asking the device what it is (a user agent, or `display-mode` alone, to choose
the layout: a foldable, a tablet and a desktop window on a small screen all answer wrongly,
and the height answers for all of them); locking the orientation (browsers allow it only
full screen, and the ruling wants both); a fixed 390 px bar (most Android phones are 360
to 412 wide and would never get the layout).

⚠ Not verified, each for a real device: that Chrome on Android offers the install and
opens full screen; anything on iOS (proof P4 waits for an iPhone); the insets' sizes;
that a tab on its side really leaves about 340 px; network first on a weak signal.

### D159 — `design/tui/` is frozen: no build reads it, adds to it or refreshes it
**2026-12-01 · proposed (the planning session, for Kenny: O45) · `design/tui/README.md` already says the folder is behind the canvas · nothing built**

`design/tui/` is a copy of the canvas's first eight boards as their source; the canvas now
has more than twenty, the four of D155 among them, and CONTRIBUTING's "A look" makes the
canvas where a look is drawn and ruled. So: the builds of D155 take their boards from the
canvas by the anchors D155 gives; a picture of what was built goes to `design/` as a
`.png` and to the canvas as a *Built* board; nobody copies a new board into `design/tui/`.
Where a build touches a section of `design/DESIGN.md` that cites a `tui/` board, it adds
the canvas's anchor beside it. Whether the folder is then deleted is Kenny's (O45):
recommended, once `design/DESIGN.md`'s eight mentions point at the canvas.

### D160 — Kenny accepts D156 to D159 (O45) as proposed, but `design/tui/` is deleted, not frozen; the videos' row is built now; the first three builds run together
**2026-12-01 · decided (Kenny, each answer chosen from options put to him in the design session, relayed by the coordinating session) · answers O45 · D156, D157 and D158 stop being proposals and are decided as written · overrules D159's "frozen" · `design/tui/` removed; `design/DESIGN.md` and `AGENTS.md` point at the canvas · nothing built by this entry**

1. **D156 to D159: "Accept all, merge 203".** The weave's colour as D156 has it (the view's
   two fields, 96 bytes, ABI 17, the core drawing it, the families and their order, the
   ring and not the family with no colour); the menus as D157 has them (the terminal's
   colon keeping its command line; Settings holding reduced motion); installing and the
   sideways layout as D158 has them (network first, the layout chosen by what fits, a
   notch's inset from the function keys, a desktop window not grown). D156 to D158 are
   not rewritten (this file is append only): where their headers say "proposed", this
   decision is what says they are accepted.
2. **`design/tui/`: "Delete it".** The canvas is the source, and the folder stays in git's
   history. This overrules D159, which froze it and left deleting as a question. The
   rest of D159 stands: a build takes its boards from the canvas, and a picture of what
   was built goes to `design/` and back to the canvas as a *Built* board. Each mention of
   a `tui/` board in `design/DESIGN.md` now names the canvas's board; earlier entries of
   this file that cite `design/tui/` (D112 to D119's) are left as written.
3. **The phone menu's "Watch a PO-12 played" row: "Build it now",** as D157 item 4 has
   it: links out only, each credited to its maker, under the line that this project is
   not affiliated with either.
4. **The first three builds run "All three together":** the weave's colour (issue 175),
   the phone's menu (issue 178) and the terminal's menu (issue 204), each from `main`.
   So the rule of the plan holds, not its fallback: the weave's build keeps to its named
   hunks in `web/rhythm.html`, `web/play-auto.js` and `term/src/screen.rs`, and whoever
   merges second rebases.

The ⚠ D156 to D158 carry stay until tried: nothing has been seen by eye, heard, or held on
a phone, and the view's new fields are not yet measured. An acceptance before the build,
as D104 and D136 were: Kenny's eye and ear may still overrule.

⚠ The links from `design/DESIGN.md` to the eight older boards are written by the pattern of
the canvas's other anchors (`#artboard-<the board's name>`) and the canvas's own index;
none was opened in a browser.

### D161 — Kenny's eight rulings on the roadmap: what happens if Teenage Engineering stays silent; polish to a second test build; the readings accepted in one decision; the sittings trimmed; one hour with the PO-12; six issues parked; issue 202 closed
**2026-12-01 · ruled (Kenny, answering eight questions put to him by the session that reviewed the roadmap and every open issue; each answer chosen from options, two in his own words) · answers O39 and issues 152 and 161 · narrows O18 · changes when proof P8 is asked for (D22) · says what follows D19's ask if no answer comes · parks O10's and O20's open halves with their issues · no file of the engine changes; nothing built**

1. **If Teenage Engineering stays silent.** Kenny: "I *think* we action like this: We send a
   follow-up and perhaps use their support channel to contact them if they haven't responded
   by Monday next week. If there is nothing by the 14th of December, we go ahead in good
   faith that we did everything as best we could on our side." So: a follow-up, and their
   support channel, if nothing has come by Monday 2026-12-07; and from 2026-12-14, silence
   is recorded as what they said, and the work goes ahead.
2. **What "go ahead" covers: the page and the terminal only.** They may be announced. The
   Rack plugin stays a download on GitHub, and it is not offered to the VCV Library until
   Teenage Engineering answers, as Kenny told both on 2026-11-30. The two messages and the
   record of the silence are Kenny's to send and to write (issue 53).
3. **While they are silent, nothing new is built.** The work is a second test build,
   `alpha.2`, of what exists made right: the Rack self-test's flake (issue 59), one pass
   over the documents (issue 76, with issue 104 and a shorter README), and whatever Kenny's
   sittings find. The lane and chain editor (issue 5), the step multiplier (issue 20), the
   hat cut (issue 19) and Sampler (issue 23) were offered as what comes after, and not
   chosen for now.
4. **Every reading that needs only a read is accepted as built,** in this one decision.
   Kenny's ear and hand may still overrule any of them, as with D104 and D136. They are:
   - the ten readings the beat file's build made where `docs/BEAT.md` was silent, and its
     text room of 96 KiB (issue 161);
   - §21's "pattern held" row stands, and it moves two existing views, `keys-bpm-family`
     at 10 and `keys-tap-and-choose` at 13; the two sentences of §21 that say no view of
     formats 1 to 4 moves are wrong for those two lines (issue 152);
   - PLAY in's rules, D138 items 4, 7 and 8 (O39);
   - the seven readings of the bank's build (`docs/BANK.md`) and the link's small open
     points (`docs/LINK.md`);
   - D73, D77, D79 and D83, and the readings of Sessions 11, 19 and 21;
   - D59's eight;
   - D80's eighteen items as built (O18). O18's three points that need Rack stay open: the
     panel with cables in, A OUT to A IN one hit late, and a marked repeat crossing the bus.
   Not covered, because each needs a phone, Rack or an ear: Session 12's four, O19 (the
   weave), O23 and O25 (effects 13 and 14, and the repeat), and every stand-in word and look.
5. **The four sittings are cut to what still matters** (issues 129 to 132). A box that a
   later decision overtook is struck with that decision's number; a box that is the same
   as another is merged; nothing is struck for any other reason. Issue 130 opens with a
   new section for the builds of 2026-12-01: the phone's menu, where the `fx` and `write`
   blocks sit (issue 207), installing and the offline shell, the page on its side, the
   weave's colour, and the bank's other six beats (issue 134). The order is the phone,
   Rack, the PO-12, the desk.
6. **One trimmed hour with the PO-12** (issue 131): which way the hats cut, the step
   multiplier's values, the sliders' checks 3 and 4, when a pattern change lands, effect
   1's release, the three takes, and the kick's take (issue 192). **Proof P8 becomes that
   sitting's list of differences and is no longer a gate:** D22 made showing the showpiece
   wait on it, and the showpiece was shown on 2026-11-30 without it. The list is still
   wanted; each difference is still marked deliberate or to fix (D29).
7. **Six things are parked,** closed as not planned and listed in issue 133 with what would
   bring each back, as D131 item 5 did: the small Rack breakout (issue 13), with Connect to
   MixMaster (issue 14) and the neighbour connection (issue 18), back when Rack 3's rework
   of expanders is known (R60) or Kenny asks; a gesture for probability and a short length
   (issue 17; O10 stays open with it); what Antigravity's sandbox blocks (issue 57); and
   what issue 177's pass did not build (the bolder sliders, the cowbell's pitches, key 10,
   the eleven voices untouched), which stays written in `docs/VOICES-PASS.md`.
8. **Issue 202 is closed: the page is not too loud.** Kenny: "I think we can remove this. I
   had a config issue on my machine that bumped the browser to 107%". The reading of −0.71
   dBFS was taken through that setting. The engine's own numbers stand as facts and ask for
   nothing: the bank's Amen Break peaks at 0.992 of full scale in the render (pull request
   194).
9. **The housekeeping of the same day:** issues that were built are closed (7, 134, 207, and
   205 when its pull request merges); fragments are folded into the issue that already
   holds them (83 into 39; 157, 61, 60, 67 and 62 into 186; 16 into 191; 71 into 15; 66 into
   130; 21 and 45 into 53; 104 into 76); the Patterns milestone is closed; issue 84, the
   roadmap, is rewritten to this decision.

Not chosen: a date in January for the silence (the reviewer's recommendation; Kenny's date
is 14 December); offering the plugin to the Library after a note to VCV, or with none;
building the step multiplier and the hat cut, the editor, or Sampler's design while waiting;
ruling the readings one by one, or all but issue 161's two on line order and tabs; keeping
every box of the sittings as it stood, or striking all that are older than 2026-11-26;
parking all comparison with the PO-12, or keeping only what a press does; parking the
editor, effects 15 and 16 and Pocket Operations' patterns as well; a trim of 3 dB on the
page.

⚠ Left for the documents pass (issue 76), not done by this entry: the ⚠ comes off the
accepted readings in `docs/BEAT.md`, `docs/BANK.md` and `docs/LINK.md`; §21 of
`docs/ENGINE.md` gains the line issue 152 asks for; `docs/PROOFS.md` P8 and P9 are annotated
with items 1, 2 and 6; `AGENTS.md` and `docs/WORKFLOW.md` still call D140, the bank, the
beat file, the link and patterns proposed or not built. ⚠ The review that led here ran
nothing: what it calls built is read from merged pull requests and `CHANGELOG.md`.

### D162 — A licence check for the terminal program's dependencies, before the second test build; where the terminal program is distributed, in order, parked behind the gate
**2026-12-01 · decided (Kenny, to the coordinating session, on two proposals drawn from the distribution research for his sister project, `kinggs/scarlett-tui` issue 5: "Yes to both, pass them to the roadmap session.") · adds to D150 (what a release archive carries) · changes nothing of D110 item 1, D131 or D161 items 1 and 2: nothing is published or submitted anywhere before the gate (issue 53) · nothing built**

1. **A dependency licence check** (issue 214). The terminal program links its Rust
   dependencies statically and `v2.0.0-alpha.1` ships it. A `deny.toml` allow-list, with
   `cargo deny check` in the gate and in CI, and one third-party licence file in the
   release archive. It is part of the polish to `alpha.2` (D161 item 3), because it is
   about something already released. Read on `main` this day: no `deny.toml`; two named
   dependencies, `crossterm` and `cpal`, and 140 packages in `term/Cargo.lock`; the tarball
   carries `LICENSE`, `CREDITS.md` and cpal's Apache licence only. `core/` and `beat/` have
   no dependencies. ⚠ Nobody has read the 140 licences; a licence that is not plainly
   permissive is Kenny's to rule.
2. **The order for distributing the terminal program,** recorded in issue 53 and parked
   behind its gate: GitHub Release binaries (done, D150), then crates.io, then the AUR; a
   `.deb` later; Flatpak, Snap, AppImage, Homebrew and a PPA judged not worth it; Debian,
   Fedora and nixpkgs left to a packager. Before any crates.io publish, each still to
   check: the three crates are `publish = false` and set no `rust-version`, so the minimum
   Rust version is to be the lowest a CI job proves, not the development pin of 1.100.0;
   an `include` list, as crates.io keeps what it is given; asset names `cargo binstall`
   finds without metadata; and the names free on crates.io, the AUR and Debian.

⚠ The order and the verdicts are the sister project's research, taken as findings, not
checked again here; that research marks several of its own points ⚠ (the PPA's and
Fedora's rules, from memory). ⚠ `term/` reaches the core as a static library through the C
ABI, so whether `cargo install` could build it from crates.io at all is not known. Looked
up 2026-11-27 (issue 45): the names were free on the AUR, in Arch's repositories and on
crates.io; not looked up since, and Debian never. The binary has `--version` (read in
`term/src/main.rs` and `release.yml`; not run for this entry).

*(2026-12-07: item 2's order, and its parking behind the gate, are amended for the terminal program by D181.)*

### D163 — The whole of the release preparation goes into the second test build; the first test build's archive is left as it is
**2026-12-01 · ruled (Kenny, to the coordinating session, on the question D162 item 1 and issue 214 left him; both in his words, relayed; the three items were first the coordinating session's reading of his first sentence, and he confirmed them the same day) · widens D162 item 1 and issue 214 · moves four checks from issue 53's parked list into issue 214 · changes nothing of D110 item 1, D131 or D161 items 1 and 2 · nothing built**

Kenny: "I think we should just add the full release stuff to alpha 2."

The coordinating session read that as the three items below and put the reading to him.
Kenny, the same day: "That reading is right, keep publishing parked." So the three items
are his ruling.

1. **`v2.0.0-alpha.1`'s archive is left as it is:** not replaced, and with no note beyond
   what `alpha.2`'s notes say.
2. **`alpha.2` carries the whole of the release preparation** (issue 214): the dependency
   licence check in the gate and in CI and the third-party licence texts in the release
   archive (D162 item 1), and with them the checks of D162 item 2 that need no publishing:
   release asset names that `cargo binstall` finds; the minimum Rust version chosen as the
   lowest a CI job proves; an `include` list on any crate that may one day be published;
   and `--version` verified by running it.
3. **Publishing or submitting anywhere stays parked behind the gate** (issue 53):
   crates.io, the AUR, any store. Nothing goes out before the demos and the source have
   reached Teenage Engineering and VCV.

⚠ For the build, none of it checked: a new asset name changes D150's names, `release.sh`'s
list and the install words held once in the README, and the Rack plugin's `.vcvplugin`
names are Rack's own form and are not part of this; whether `cargo binstall` can find a
program that is on no registry at all, by any asset name, is not known; `--version` is
already run on the shipped binary by `release.yml` (D154), so that check may be done. The
build says which of these it found true, and decides none of them.

### D164 — The terminal host against Scarlett TUI, six questions: keep truecolour, keep our own drawing, one table for the plain keys, the pictures generated and gated, no `--json`, and a panic hook offered to Scarlett TUI
**2026-12-01 · proposed (O46); **ruled the same day: D165, all six as recommended** · the homework for issue 217, by the session that did it; every item is a recommendation for Kenny to rule and none is his · the evidence is `docs/TERMINAL-HOMEWORK.md`, the outside facts R136 to R141 · changes nothing of D115, D123, D125 or D140 · nothing built, nothing in the released alpha changed**

Kenny, 2026-12-01 (issue 217): "It is a different thing, so if it has to be different, then
so be it. But I would like for us to reconsider at least, and do proper homework."

Both programs were read and run in a headless tmux. ⚠ Neither was run in a foot window by
this session, no light theme was put on a screen, and Scarlett TUI was not made to panic.

1. **Colour: keep** truecolour and Loom's tokens; no 16-colour theme. The host sends both
   colours of every cell (none of 39,114 captured cells uses the terminal's ground), so its
   lowest text pair, madder on ground, is 5.8:1 on every theme. Loom mapped to the 16
   colours on Omarchy's 23 themes puts a key's legend (foreground on bright black) under
   4.5:1 on 10, and has two dark levels where Loom needs four. `--no-color` is the mode
   that follows the theme: the terminal's own foreground on its background, 6.7:1 or
   better on all 23. The cost, said plainly: a dark block on a light desktop. ⚠ A reading
   left for Kenny: the host sends truecolour without reading `COLORTERM` or `TERM`, and
   nobody has tried a terminal without truecolour.
2. **Drawing: keep** our own cells; no Ratatui. Of `screen.rs` and `menu.rs`'s 2,031 lines,
   880 are the face, 871 are lists, overlays, the launcher and the footer, and 280 are the
   cell buffer and painter. The list code is words and the two sizes' choices; a library
   would save under 150 lines ⚠ (an estimate from reading). It would add 16 packages (140
   to 156, measured) and its buffer holds colours, not tokens, so the 42 screen tests'
   ground would move. Look again when a screen needs a scrolling list, focus between panes
   or longer text entry.
3. **Keys: change, in part.** The 23 keys are already one constant. One table more for the
   one-key shortcuts and the colon's commands, from which the helper, `--help`'s key lines
   and the refusal's list are drawn, and a test that holds `docs/TERMINAL.md`'s map to it.
   The hold, tap and latch rules stay code: a table cannot say them. Today the words are in
   seven places and the helper's `:` line names three of eleven commands.
4. **Tests: keep. Pictures: change.** The tests already read cells, colours and levels
   included, which is what Ratatui's own documents prefer (R137). The pictures are made by
   hand and nothing reads them: `term-helper.ans`, `term-menu.ans` and the README's
   `term-playing.png` are stale today. Draw each from the grid in a test and fail the gate
   on a stale one.
5. **A machine interface: keep** as it is; no `--json`. What lasts is the beat file, which
   `beat/beat.mjs` reads with no terminal (D140). What a dump would add is live state with
   no reader, since driving a running instrument is parked (issue 79, D131 items 4 and 5).
6. **Scarlett TUI: offer** a panic hook now (it has a drop guard only; Ratatui asks for a
   hook, R139), and the held-key work as a recipe to link to for the day it holds a key. It
   holds none today, so the flags, the fallback table and the release on focus loss have
   nothing to fix there. No shared crate.

If ruled as proposed: two build issues here (the pictures; the table) and one issue in
`kinggs/scarlett-tui`, each drafted in this entry's pull request and opened after the
ruling. Items 1, 2 and 5 open nothing.

### D165 — Kenny accepts D164's six recommendations for the terminal host (O46), and a terminal without truecolour gets the no-colour screen
**2026-12-01 · ruled (Kenny, to the coordinating session, relayed to the session that did the homework) · accepts D164 items 1 to 6 as proposed · answers D164 item 1's reading · nothing built: each change is its own build issue**

Kenny: "Go with all your recommendations on the terminal stuff."

1. **Colour:** truecolour and Loom's tokens stay; no 16-colour theme and no theme switch
   (D164 item 1).
2. **Drawing:** our own cells stay; no Ratatui (D164 item 2).
3. **Keys:** one table for the plain keys' words, the one-key shortcuts and the colon's
   commands; the hold, tap and latch rules stay code (D164 item 3). A build issue.
4. **Tests and pictures:** the tests stay; the kept pictures are drawn from the grid and
   the gate fails on a stale one (D164 item 4). A build issue.
5. **A machine interface:** no `--json` from the terminal program (D164 item 5).
6. **Scarlett TUI:** a panic hook offered now, the held-key work as a recipe; no shared
   crate (D164 item 6). An issue in `kinggs/scarlett-tui`.
7. **A terminal without truecolour, or `TERM=dumb`, gets the no-colour screen.** This
   answers the reading D164 item 1 left open. It was the coordinating session's
   recommendation, which Kenny accepted with the rest. ⚠ How the host tells that a
   terminal has no truecolour is not ruled: `COLORTERM` is the usual sign, tmux and ssh do
   not always pass it on, and nobody has tried one. The build issue asks; a build decides
   nothing.

With this, `docs/TERMINAL.md`'s sentence on `NO_COLOR` is corrected to what the code does
and the convention asks (R141): the variable counts when it is not the empty string.

### D166 — How the terminal host tells there is no truecolour: `TERM=dumb` first, then the order as now, then `COLORTERM`; `--color` forces it
**2026-12-01 · proposed (O47; issue 231's design step, by the session that tried the cases); **ruled the same day: Kenny merged pull request 233, all four recommendations as proposed (relayed by the coordinating session: "233 merged")**; built by issue 231's build pull request · answers D165 item 7's open reading · adds a step to D125 item 6's order · nothing built**

D165 item 7 ruled that a terminal without truecolour, or with `TERM=dumb`, gets the
no-colour screen, and left how the host tells. Tried on Kenny's machine (R143): foot sets
`COLORTERM=truecolor`; tmux 3.8 sets it in every pane by itself; today's host sends
truecolour under `TERM=dumb`. ⚠ Not tried: ssh (not set up here) and the Linux console (needs
root). The detail, the table of cases and the words are in `docs/TERMINAL.md`, "A terminal
without truecolour: how the host tells".

1. **`TERM` unset, empty or `dumb` is no colour, above everything,** `--color` and
   `colour = true` included.
2. **The order:** an option, then the config file, then `NO_COLOR`, then the guess. The guess
   takes the default's place in D125 item 6.
3. **The guess:** colour when `COLORTERM` is exactly `truecolor` or `24bit` (R142); otherwise
   no colour. `TERM` is not read for colour beyond item 1.
4. **`--color` (and `--colour`) forces truecolour,** beside `colour = true`, which already
   does; with `--no-color` on the same line it is refused.
5. **The source's word** on the launcher and the `t` row: `TERM=dumb` (or `no TERM`),
   `COLORTERM`, and `no COLORTERM; --color forces it`, beside today's option, config and
   `NO_COLOR`.

Why it leans to no colour: a truecolour terminal shown no colour stays playable and readable
(D115 item 2, D164 item 1) and loses only Loom's look, with the fix on its launcher line; a
plain terminal sent truecolour can lose its legends (the Linux console keeps 16 colours,
R142) or show the sequences as text, and the launcher that would say `--no-color` is drawn
the same way. The known wrong guess is ssh from foot, which drops `COLORTERM` (R142): that
player sees no colour until `--color` or `colour = true`.

Not chosen: asking the terminal by DECRQSS (passes ssh, but a timed reply at every start);
terminfo's `RGB` (a reader for one bit, and foot's entry lacks it, R143); a list of `TERM`
names; `TERM=dumb` yielding to `--color`.

### D167 — The weave becomes the record of the music: one cell a step, a row a voice, a diamond a bar; it replaces today's weave outright
**2026-12-01 · ruled (Kenny, on the prototype page of pull request 224, round three, and by interview with the coordinating session; relayed) · supersedes D53's drawing, D84's seven rules as built and D156 items 3 to 6 · keeps D155 item 2 (the weave is decoration) and D156 items 2 and 4 (the four families and their order) · ENGINE.md §16, "ruled 2026-12-01" · ABI 18 · built in the core and the page; the terminal and Rack follow, one after another**

Kenny: "our music is *woven* into a tapestry / weave as we play it." The cloth is the record
of what was heard: every sound that fires leaves its mark in its own row, on its own step,
in its family's colour, and an effect textures its own row while it is held.

**The look, as Kenny set it on the prototype page** (`design/proto/weave.html` on pull
request 224):

1. One cell a step; a diamond a bar (sixteen steps); sixteen rows, a row a voice, voice 1 at
   the bottom; the even diamond (15 wide, 16 tall, its two middle rows both its middle).
2. A note is born in full colour at the beater and fades to a grey mark over a bar.
3. The lens is on: a note inside the diamond keeps a tone there and does not fade.
4. The diamond's ring keeps the colour of what fired on each of its steps.
5. The beater is one cell wide, and it packs: a small nudge as a column joins.
6. The cloth glides left under the beater at its resting place; with reduced motion it steps.
7. The shuttle does not ride beside the beater (that switch was off), and its weft takes the
   notes' colour.
8. Sixteen dim warp threads ahead of the beater; the next step's set voices brighten (the shed).
9. Effect *n* textures row *n* as a fern hatch in the cell, on the steps it was heard.
10. Over and under on; visible threads off; no beat stripe; no bending of the diamond; no streak.

**Rulings:**

1. **Notes show on time at the beater, the moment they sound.** The shuttle is a gesture and
   lays no notes: "notes laid as it passes" is rejected because it shows a note late.
2. **The new weave replaces today's outright:** no style number, no chooser.
3. **Order:** the engine and the web page first, in one pull request; then the terminal; then
   Rack. One after another, never stacked branches.
4. **The terminal gets the stepped twin:** the cloth steps a column at a time, notes fade to
   grey, the ring keeps its colour, an effect is a fern character on its row, and no nudge.

**For the build (the session's readings, ⚠ for Kenny's eye; ENGINE.md §16 has the whole):**
the view carries 65 steps of history (what fired, the effect heard, the bar's density) and
the tracks set on the next step, and grows to 360 bytes; the core reports the glide and
the nudge beside the cells, and the colour of every cell, so no host holds a drawing rule or
a mixed colour; the beater rests at column 64; the diamond's size is how many of the
pattern's steps have a sound set as the bar begins; under reduced motion the shed shows for
the whole step. Where the prototype is silent the build chose the simplest thing and its
pull request lists each choice. Kenny's eye may overrule any of them.

### D168 — The volume starts at 12, not 16; a beat that carries its volume keeps it; the Amen says `volume 12`
**2026-12-01 · ruled (Kenny, to the coordinating session) · built in the same pull request (issue 232) · item 6 is the build session's reading ⚠; item 3 ruled by Kenny 2026-12-02 · changes `docs/ENGINE.md` §13 and §15 and `docs/BEAT.md`'s table**

Kenny, 2026-12-01: "we're running hot on our output again, and clipping. Perhaps go back to
slightly lowering the sound." Offered 13 or 12, with the gain of each: "Lets start with 12
for the default volume." ⚠ Nobody compared 16, 13 and 12 by ear before the ruling, and
"start with" means it may move again.

The mix is multiplied by `(volume / 16)²` (§13) and the core caps nothing (D48), so each host
bends what passes its ceiling: the page `tanh(mix)`, the terminal a hard `clamp(±1)`, Rack
`10 × tanh(v / 10)` after 5 V to 1.0.

1. **`pi_init` sets the volume to 12:** × 0.5625, −5.0 dB. The key that sets it, its range
   (1 to 16) and the view's field do not change, so `PI_ABI_VERSION` stays 17. Initialize in
   Rack, Empty on the page and `:new` in the terminal give 12.
2. **What carries a volume keeps it.** A snapshot holds it (byte 21; 378 in versions 2 to 4),
   so a page's stored beat and a Rack patch play at the volume they were saved at. A beat
   file holds it as `volume <n>`, and a link is a beat file's text. The line's default stays
   16 (`docs/BEAT.md`): the writer leaves the line out at 16, so a beat saved at 16 still
   opens at 16, and a beat at 12 is now written `volume 12`. A version 1 snapshot, which
   holds no volume, loads at 16 as it played when saved, no longer at `pi_init`'s value.
   **So an old beat saved at the old default sounds exactly as it did:** at 16, as hot. Only
   a fresh start, the empty beat and a beat saved from it are at 12.
3. **The Amen Break gains `volume 12`** (`beats/amen-break.beat`). A new player on every host
   opens on the bank's first beat (D142), and it had no `volume` line, so it opened at 16
   whatever `pi_init` gave: without this the ruling would reach no new player. The other six
   bank beats keep their own 12 to 14. Proposed by the build session; **ruled by Kenny,
   2026-12-02, through the coordinating session: "agreed"**, so every host opens a new player
   at 12.
4. **The hosts follow `pi_init`.** None sets a volume of its own: the page's keyboard shortcut
   read 16 before its first view arrived and reads 12 now; Rack's screenshot-mode view (never
   shipped) shows 12. The terminal takes the view's. The page's Empty and the terminal's `:new`
   are `pi_init`'s beat written as text, which now says `volume 12` (`web/rhythm.mjs`,
   `term/src/bank.rs`); each host's test holds it to `pi_init`'s save, byte for byte.
5. **Measured,** with `node beat/beat.mjs render` at 48 kHz, the chain once, the mix as the
   core gives it (before any host's ceiling) and no effect held. `boom-bap.beat` is the sparse
   beat (one pattern, kick, snare, hat and one stick), measured at all three volumes in place
   of its own 14. "tanh's peak" is the page's output at the loudest frame.

   | Beat | Volume | Gain | Peak | Peak dBFS | RMS dBFS | tanh's peak | Frames tanh lowers by over 1 dB |
   |---|---|---|---|---|---|---|---|
   | `amen-break.beat` | 16 | 1.0000 | 0.992 | −0.1 | −15.0 | 0.758 | 0.23 % |
   | `amen-break.beat` | 13 | 0.6602 | 0.655 | −3.7 | −18.5 | 0.575 | 0.00 % |
   | `amen-break.beat` | 12 | 0.5625 | 0.558 | −5.1 | −19.9 | 0.506 | 0.00 % |
   | `boom-bap.beat` | 16 | 1.0000 | 0.581 | −4.7 | −20.5 | 0.523 | 0.00 % |
   | `boom-bap.beat` | 13 | 0.6602 | 0.383 | −8.3 | −24.1 | 0.366 | 0.00 % |
   | `boom-bap.beat` | 12 | 0.5625 | 0.327 | −9.7 | −25.5 | 0.316 | 0.00 % |

   No bank beat passes 1.0 at 16 with no effect held; what drives the Amen past it is an
   effect (6 to 1.93, 8 to 1.80, 5 to 1.65 at 16; measured for issue 235, pull request 237).
   At 12 each of those is 0.5625 of that (6: about 1.09); D169's table, rendered, gives effect 6
   at 12 +0.7 dB (1.08), past 1.0 for 0.1 % of frames. On the page tanh bends everything: at 16
   the Amen's loudest frame comes out 2.3 dB under the core's. D169 (ruled 2026-12-02) keeps the
   core uncapped and takes this start at 12 as the answer to the clipping.
6. **The fixtures:** fourteen fixtures' views that start from `pi_init` read `vol=12` (and,
   where bpm is held at that volume, `field=0fff` for `ffff`), as `fixtures/README.md` says;
   `beat-amen-break`'s four views and the link cases that carry the Amen were made again for
   item 3. The rule tests that were written for a mix at × 1 start at 16 by `Host::at_16`,
   their expected values unchanged. ⚠ The build session's reading that this is a premise made
   explicit, not a pass bar moved: each such test's arithmetic is about the mix at × 1.

### D169 — The core caps nothing: D48 stands, volume 12 is enough, and the terminal takes the page's bend
**2026-12-02 · ruled (Kenny, to the coordinating session, relayed to the session that proposed it) · proposed 2026-12-01 (O48) · answers Kenny's "Or should we consider engine capping instead???" (2026-12-01) · issue 235 · keeps D48 · beside issue 232 (the volume starts at 12, ruled) · `docs/OUTPUT-CAP.md` · R34, R120 · item 2 built 2026-12-02 (issue 241): the terminal bends with the page's `tanh`, to the bit (`docs/TERMINAL.md`, "Built (issue 241)") · item 2 heard 2026-12-02: Kenny listened to the before-and-after pairs (`node harness/cap-compare.mjs`) and preferred the bend: "the after tanh clips all sound better to me". ⚠ Not yet heard played by the terminal program itself through a real sound card**

**Ruled 2026-12-02.** Kenny, to the recommendation of both items 1 and 2: "Happy with your cap
and bend recommendations." So items 1 to 3 below stand as proposed: no cap in the core, D48
no longer provisional, the volume starting at 12, and the terminal bending as the page does,
which is its own build (issue 241). What follows is the proposal as it was written on
2026-12-01; where it says "proposed", read "ruled". ⚠ Whether Kenny listened to the files
before ruling is not recorded.

Kenny heard the output clipping, ruled that the volume starts at 12, then asked whether the
core should cap its own output instead. Four options were measured and rendered
(`docs/OUTPUT-CAP.md`; `node harness/cap-compare.mjs` writes `target/cap-compare/`). ⚠ Nobody
has listened yet: what follows is a recommendation from numbers.

**Measured 2026-12-01** on the core's own renders (`node beat/beat.mjs render`, `main` at
0007cc5, 48 kHz), each stage after it a prototype in doubles, not the core's bits. "Damage" is
the RMS of what a stage added that is not the mix, against the mix; −∞ is a plain gain.

| Source | Mix peak, volume 16 | Mix peak, volume 12 | Page today, 16 | Terminal today, 16 | C1, 16 | C2, 16 | D, 16 | Page, 12 |
|---|---|---|---|---|---|---|---|---|
| Amen Break | −0.1 dB | −5.1 dB | −30.2 dB | −∞ | −31.0 dB | −34.1 dB | −∞ | −39.4 dB |
| Two Step (sparse) | −4.7 dB | −9.7 dB | −35.8 dB | −∞ | −36.7 dB | −66.8 dB | −∞ | −45.6 dB |
| Amen, effect 5 held | +4.3 dB | −0.7 dB | −17.2 dB | −19.5 dB | −17.7 dB | −14.9 dB | −16.8 dB | −25.1 dB |
| Amen, effect 6 held | +5.7 dB | +0.7 dB | −15.3 dB | −16.2 dB | −15.7 dB | −13.8 dB | −13.3 dB | −22.0 dB |
| All sixteen at once | +10.0 dB | +5.0 dB | −12.5 dB | −12.4 dB | −12.7 dB | −10.9 dB | −9.7 dB | −18.4 dB |

So: no bank beat passes full scale even at 16; an effect held does, by up to 5.7 dB; at 12 the
hottest of them passes it by 0.7 dB for 0.1 % of frames; and where the mix does pass full
scale, a cap in the core damages it within 3 dB of what the hosts do today. O14's "the four
drums together peak at 2.1" predates D48's level of 0.5: today they peak at 1.18.

**Proposed.**

1. **The core caps nothing. D48 stands,** no longer provisional: a fixed level in the core,
   each host softening past its own ceiling. The volume's start at 12 (issue 232) is the
   answer to what Kenny heard.
2. **The terminal bends as the page does:** `tanh(mix)` in place of `clamp(mix, −1, 1)`
   (`term/src/audio.rs`). Why: D48 asked each host to bend, the terminal is the one host that
   clips hard, and the page and the terminal share a ceiling of 1.0, so past it they should
   sound alike (D22). A build in `term/` only; no fixture, trace or render moves.
3. **Rack's AUDIO stays as it is,** 5 V to 1.0 and bent towards 10 V. At volume 12 it gives
   2.8 V on the Amen Break and 5.4 V with effect 6 held, the ±5 V of R34.
4. **Not proposed:** B, a fixed × 0.5 on the mix (a volume the player cannot turn back up; every
   render moves); C, a soft clip in the core, as the core's own `soft_clip` (C1) or as
   `1 − 1 / (4 |x|)` past a knee at 0.5 (C2) (a sound that must stay the same bits for good, for
   a distortion the hosts already make; AUDIO held to 5 V in Rack); D, a limiter with a 100 ms
   fall (it pumps: 6.9 dB off the RMS on the worst case; state that depends on the rate).

**To listen, in this order** (`target/cap-compare/`; its `README.md` says what each take is):

1. `tour-amen-fx-5-v16.wav`: the hot case, six takes as played: page today, terminal today, B,
   C1, C2, D.
2. `tour-amen-break-v16.wav`: the same on the break alone, where nothing passes full scale.
3. `as-played/amen-fx-5-v16-0-today-page.wav`, then `as-played/amen-fx-5-v12-0-today-page.wav`:
   today against item 1.
4. `as-played/amen-fx-6-v16-0-today-terminal.wav`, then
   `as-played/amen-fx-6-v16-0-today-page.wav`: item 2, the hard clip against the bend.
5. `level-matched/amen-fx-5-v16-mix.wav`, then `-0-today-page`, `-C2-knee` and `-D-limiter`
   beside it: character alone.

**What a build would move if Kenny rules for a cap instead,** so the cost is known: `docs/ENGINE.md`
§13 ("Volume") and the ABI number; `web/pi_core.wasm`; every `target/render-*.f32` under C1 or B,
and under C2 each whose mix passes 0.5 ⚠ (not counted); the page's `Math.tanh` and the terminal's
clamp removed; `make bench` before and after (a scratch loop gave 0.2 to 1.0 ns a frame on 21 ns
⚠, outside the core).

⚠ The stages were computed from each host's formula, not recorded from the page, the terminal
or Rack. Which host Kenny heard clipping on is not recorded.

### D170 — The terminal's weave: the hatch is a fern `╱` on the louder of its two cells, and with no colour a faint cell is a quadrant
**2026-12-02 · proposed (O49), by the session that built the terminal's stepped twin; **ruled the same day: Kenny, both items as proposed** (relayed by the coordinating session) · builds D167 ruling 4 · within D164 items 1 and 2 and D165 item 7 · `docs/TERMINAL.md`, "The weave's stepped twin" · built in the same pull request (242)**

**Ruled 2026-12-02.** Kenny looked at pull request 242's two pictures of step 13, colour and no
colour, by `cat` in his own terminal: "Looks good to me." Read as accepting items 1 and 2 as
proposed. ⚠ He saw the kept pictures, not the program playing. What follows is the proposal as
it was written; where it says "proposed", read "ruled".

D167 ruling 4 gives the terminal the stepped twin and "an effect is a fern character on its
row". Two things it does not say, each the simplest that keeps a note visible:

1. **The hatch's character and what it shares.** A terminal character holds two rows of the
   cloth (a half block), and holds two colours. A hatched cell is never a note (§16: "a note
   on that row is drawn as a note"), but the row it shares a character with may hold one. So
   the hatch is the terminal's twill, a fern `╱`, over the whole character, on the colour of
   whichever of its two cells stands out more by item 2's levels (the hatched cell's own on a
   tie). A kick under effect 2's hatch keeps its madder; the hatch shows as two rows tall.
2. **The weave with no colour** (`NO_COLOR`, `--no-color`, `TERM=dumb`, no truecolour). Bold
   does not show on a block, so the cloth is told by characters alone, in three levels by a
   cell's colour (§16's table): **ground** (the band, the tile outside the diamond, the warp:
   nothing); **faint** (an unfired ring, a note in the heart, a note's second fade and its grey
   mark, the beater's line, the shed: one quadrant of its half, the top half's at the left and
   the bottom's at the right, so two faint halves are `▚`); **standing out** (a note in full,
   dark or its first fade, a ring that fired, the heart, the centre stitch, the shuttle: the
   half block). The family is not told, as §16 already says. A hatch is `╱`, reversed where
   its ground stands out.

What it is not: no glide, no nudge and no leaving column (ruling 4); the colours are
`pi_weave_rgb`'s, so the terminal holds no mix and no token choice for the beat line, the warp
and the shed (pull request 236's draft asked for one; the core's colours settle it).

### D171 — Rack's fern hatch is never thinner than one screen pixel
**2026-12-02 · ruled (Kenny, to the coordinating session, relayed to the session building Rack's weave) · builds D167 ruling 3 · `docs/ENGINE.md` §16, "Built in Rack" · built in pull request 244**

Kenny, on pull request 244's question whether Rack's hatch should have a floor at 100% zoom:
"1 px floor, add it to 244". §16 makes the hatch a sixth of a cell thick. In Rack a cell is
2.6 px at 100%, so the hatch would be 0.4 px. Rack's hatch is now at least one screen pixel at
every zoom, as the page holds its own to at least 1 px (`web/rhythm.mjs`, `cell`). Above a
pixel it stays a sixth of the cell, and it is never thicker than the cell.

As built, the pictures hardly move: NanoVG already spread the thinner band over about a pixel
when it smoothed it, and `rack-weave-record-*.png` differ from the floorless ones in 4 pixels or
fewer. The floor makes that a rule instead of a side effect of the renderer. ⚠ No check
tells a hatch with the floor from one without it in Rack's screenshots. ⚠ Not tried on a
screen whose framebuffer is larger than its window (HiDPI): the pixel is worked out as
NanoVG's convention has it (the transform's scale times `windowRatio`), not seen.

### D172 — Effects 15 and 16 designed before the take: 16 is effect 1 with the speed wobbling, 15 a wave on each hit's sliders
**2026-12-02 · ruled in part (Kenny, in the design session: build now; 16 as measured; 15 a wave on the sliders) and proposed in the rest (O50) · supersedes D98 item 9 and, for 15 and 16, D67 item 4 · `docs/ENGINE.md` §17 and §18, "designed 2026-12-02" · issue 12 · not built**

Kenny asked why 15 and 16 did nothing on the Amen Break, and then for both to be built as
soon as possible. Three rulings, asked and answered the same day:

1. **Build now, without the take** issue 12 waits on. D98 item 9 said "a guess would cost a
   build and a retune"; Kenny takes that cost. Both are designed from the takes there are
   (R67, R76), every number ⚠, and are our own effects on those keys until a take is read,
   as 9 and 10 are (D67 item 1). Issue 12's readings (13's map, 14's tempo) still wait.
2. **16 as measured** (R76): effect 1's slowed sounds with the speed wobbling. Not chosen: a
   plain vibrato at the sounds' own pitch (R67's clipped take).
3. **15 a wave on the sliders:** a slow wave moves slider A and slider B for each hit as it
   starts. ⚠ A guess that fits R76's three observations and the name; R76 itself says "not
   understood". Not chosen: R67's gentle wobble inside a note; leaving 15 for the take.

What the design session filled in, for Kenny's ear (O50):

4. **16's wave:** a triangle one step round, straight in the speed, from 0.519 down to 0.15
   of the speed and back (a 440 Hz tone between 228 and 66 Hz; R76 read 230 and 65),
   following the tempo as the sweeps do, starting from the top when the key comes down.
   Whole numbers moved once a tick, so the same on every host. R76's "about ten crossings a
   second" at 80 bpm is 10.7 here; whether the PO-12's follows the tempo is not known.
5. **16 is no louder than dry.** The PO-12's is 8.7 dB louder (R76). Not copied: issue 176
   levelled the effects, and effect 1 is no louder either.
6. **1 and 16 are one kind:** one grid, one set of lines, nothing retuned between them.
   Effect 1's bits do not move.
7. **15's wave is read by the step, not by a clock:** 80 ticks round (6.4 Hz at 80 bpm; R67
   read 6.45), so five values by the playhead's step mod 5. A is moved by 0, +16 384, +8 192,
   −8 192, −16 384 (on the tones 0, +6, +3, −3, −6 semitones; R76's lines are about 5 down
   and 5 to 7 up); B by the same wave a quarter turn on. A step under 15 sounds the same each
   time round, so a recorded lane replays what was heard. Not chosen: a free-running wave.
8. **15 moves what the hit uses, last, and writes nothing:** after a slider input; the slider
   outputs unmoved; a tap moved too; what a step keeps untouched.
9. **15 is the hit's, as 13 is the note's:** it cannot be given to Rack by `ROUTE` 1. 16 can,
   as 1 can.
10. **ABI 19.** No command, view byte, call or snapshot byte changes.
11. **In Rack, FX RETURN's default ticks** (D88 item 9: "those the core has no sound for")
    lose 15 and 16 when they are built, as they lost what was built before ⚠ (the builder
    reads what `rack/src/Rhythm.cpp` does today and says).

`README.md` and `CHANGELOG.md` change with the build, not here.

### D173 — Kenny's rulings of 2026-12-03: proof P5's bar is two bars, a runner meets the first; the self-test warns in CI until issue 59 is fixed; D161's date stands
**2026-12-03 · ruled (Kenny, by interview in the session that ran the day's work, after pull request 248) · changes P5's pass bar (`docs/PROOFS.md`) · keeps D161 items 1 and 2 as ruled · adds to D46 · issues 53, 59 and 247 · nothing built**

Pull request 248 loads each of the four plugins in a headless Rack on a CI runner of its own
platform, and left one question for Kenny: whether that is P5's "loaded once in Rack on its
platform". Kenny: "Your headless load probably counts towards a proof. But perhaps it is not
a conclusive proof?" Three rulings followed, each chosen from options put to him.

1. **P5's bar is two bars.** "Split it in two." The first, **it loads on each platform**, is
   met by CI's runners: the artefact unpacks, the plugin loads, its modules are made and the
   engine runs, on that operating system and processor. The second, **it is heard and seen on
   a real machine**, is met only by a person at a machine with a screen and a sound card. A
   runner has neither, and proves nothing about a sound, a look or how Rack feels with the
   module in it. Why two: nobody at VCV builds this plugin (R46), so what CI makes is what a
   player gets, and "it loads" can be held on every push while "it is right" cannot.
2. **The Intel Mac is proven by the runner only, and says so.** Kenny has a Windows machine
   and an Apple silicon Mac "running old OS", and no Intel Mac (D46: no machines). `mac-x64`
   meets the first bar under Rosetta on an Apple silicon runner, which is not an Intel
   processor. Its second bar stays open until someone with an Intel Mac reports, and every
   statement of P5 marks it ⚠. GitHub has Intel runners (R145); using one would make the
   first bar truer and is not ruled here.
3. **Rack's self-test warns in CI, and issue 59's fix is the next build.** "Warn now, fix 59
   next." Rungs 1 and 2 of `rack/ci-load.sh` fail the job. Rung 3, the self-test, reports and
   does not, because on Windows and macOS it ends with passes cut short on every run and on
   Linux on some (no pass mismatched on any platform in any run). ⚠ That this is issue 59's
   cause, a module judged after Rack has removed its cable at exit, is read from the counts
   and not isolated by a run. Once issue 59's fix holds, the self-test gates on all four.
   This is D161 item 3's work, brought forward in its order, not new work.
4. **D161's date stands.** The first note to Teenage Engineering (2026-11-30) went to the one
   address then found, which their site gives for dealers. On 2026-12-03 Kenny sent it again
   to their press and support addresses, four days before D161 item 1's date for that, and
   their support desk acknowledged it with a request number (R148). Asked whether the
   fourteen days should now count from the day it reached a desk a person reads, Kenny:
   "Keep 14 December." The plugin is not offered to the VCV Library until Teenage Engineering
   answers (D161 item 2), unchanged. Kenny means to complete VCV's identity check meanwhile,
   telling VCV the plugin is not to be listed yet (R147); verifying is not submitting.

**What changes with this decision:** `docs/PROOFS.md` P5's pass bar and its line in the
ladder; `docs/REFERENCES.md` R147 and R148. No code.

**Not ruled, and left as they are:**

- ⚠ Whether the packages go on being built by this repository's own CI and not by VCV's
  `rack-plugin-toolchain`, which VCV recommends and does not require (R147). The session's
  recommendation was to stay: the toolchain has no Rust (R46), and what it guarantees for
  Linux is already held by `rack/check-dist.sh`. Kenny asked for that reasoning to be put to
  VCV; he has not ruled it here.
- ⚠ Whether the macOS packages need a Developer ID signature or notarisation (issue 83). Asked
  of VCV; to be tried on Kenny's Apple silicon Mac.
- ⚠ An Intel runner for `mac-x64` (item 2).

### D174 — The charter: nine promises, "Change first, talk after", "Bind us, ask of forks"; Teenage Engineering answered on 2026-12-04; whether the name Rhythm keeps promise 2 is open
**2026-12-04 · ruled (Kenny, by interview in the session that wrote the charter: four rulings, each chosen from options, their labels quoted) · follows D19, D137 and R149 · adds `CHARTER.md` · records the answer D161 items 1 and 2 waited for · opens O51 · no file of the engine changes; nothing built · ruled again 2026-12-04: O51 answered (the name Rhythm stays) and D161 item 2's gate open (below)**

Kenny wrote to Teenage Engineering about the project (D173 item 4). Their support desk
answered on 2026-12-04 (R149). In our words: they cannot officially endorse outside projects
or give them resources; they like and encourage tools made by users, and respectful community
efforts; it matters that this neither looks like an official Teenage Engineering product nor
is taken for one, and they judged that Kenny had taken care of that; and they have nothing
against it being shared in other formats, VCV Rack among them. The answer is private and is
not quoted. Nothing here says they approved, endorsed or permitted anything, and no legal
conclusion is drawn.

The charter turns what the project already said of itself (the README's "What it is not",
`CONTRIBUTING.md`'s rules, D19, D137) into nine promises, and says what "respectful" asks of
us. That reading is ours, not theirs.

1. **It lives in `CHARTER.md` at the root,** linked from the README's "What it is not", from
   `CONTRIBUTING.md` ("Conduct and security") and from `CODE_OF_CONDUCT.md`.
2. **Objections: "Change first, talk after".** We answer within 7 days, take the thing down or
   change it first, and discuss it after. When Teenage Engineering speak about their own
   names, look or material, their word settles it.
3. **Forks: "Bind us, ask of forks".** The promises bind this project and every contribution
   to it. The licence is MIT and binds no fork, so of a fork the charter asks and does not
   require: keep the "not affiliated" line, pick a name of your own, add none of Teenage
   Engineering's material, pass the same ask on. Building on this is welcome, for Teenage
   Engineering and anyone else: that is part of the point of it being open.
4. **Contact: a forwarding address for the project, and GitHub Discussions.** Discussions is
   on. ⚠ The address does not exist yet. Until it does, the private route is the Security
   tab's "Report a vulnerability", which is private and reaches the maintainer (enabled,
   checked through GitHub's API on 2026-12-04), and the charter and the code of conduct say
   an address is to follow. **Added later on 2026-12-04:** Kenny made the address, a mailbox
   of the project's own that forwards to him, so his own address is in no file. It is now in
   the charter, the code of conduct and the Rack manifest's `authorEmail`. If spam finds it,
   it is replaced, by a pull request that says so.
5. **The answer D161 waited for has come.** Kenny, of the reply: "I'm reading the email as a
   green-light". In his reading, D161 item 2's condition (the plugin is not offered to the
   VCV Library until Teenage Engineering answers) is therefore met; item 1 was for silence, and
   they answered. The session asked Kenny to confirm that the gate is open,
   and pull request 255 asks again. Until he confirms, nothing is offered to the Library.
   **Answered 2026-12-04: the gate is open** ("Ruled 2026-12-04", below).

**What changes with this decision:** `CHARTER.md`; a link to it in `README.md`,
`CONTRIBUTING.md` and `CODE_OF_CONDUCT.md`; two contact links in
`.github/ISSUE_TEMPLATE/config.yml`; "The charter" in `CREDITS.md`; R149 to R156 in
`docs/REFERENCES.md`; its row in `AGENTS.md` and `docs/README.md`. No code.

**Where the repository does not yet keep a promise.** Each promise was read against the
repository on 2026-12-04. None was reworded to fit.

- ⚠ **Promise 2, and the name Rhythm (O51).** Promise 2 says their names are never in ours.
  The instrument is called Rhythm. Teenage Engineering sell the PO-12 as "PO-12 rhythm"
  (R156). It is an everyday word and it is also their model's name; VCV's ethics guidelines
  name a product's "model name" (R1). Their answer of 2026-12-04 was about the project as it
  stands, the instrument called Rhythm, and raised nothing about the name. That is a fact, not
  a ruling. No decision has weighed the name. Not decided here: Kenny's to rule.
  **Answered 2026-12-04: the name stays, and promise 2 says so** ("Ruled 2026-12-04", below).
- **Promise 2, and "Pocket".** The project's name shares a word with POCKET OPERATOR, a
  registered mark (R7, R85). O3 holds that question and stays open.
- **Promise 7 is not kept on two hosts.** The README, the page and `CREDITS.md` credit
  Teenage Engineering with a plain link to buy the real thing. `rack/plugin.json` and the
  Rack module name neither; the terminal's menu credits them with no link. Pull request 256
  (open) makes the module's description name the inspiration and say "not affiliated", and
  adds no link. The rest is work for the manual's build (issue 254).
- **Promise 4 holds with one exception the charter states:** short quoted phrases, kept as
  sources in `docs/REFERENCES.md`.
- **Promise 5 holds as worded.** Two things read were neither a guide nor our own unit, both
  another person's public work: a board-probing teardown, which says it read no firmware, and
  libpo (R101). ⚠ How libpo's author learned the backup format was not checked.
- **Promise 3:** the look is a stand-in until Kenny rules, and D20's avoid list is still
  "proposed".

Not chosen: the options Kenny passed over in the interview were not handed to the session
that wrote this entry, so they are not recorded. ⚠ Quoting one sentence of the answer: Kenny
is first telling Teenage Engineering he would like to; until they agree, the paraphrase
stands.

**Ruled 2026-12-04** (Kenny, to two questions the session put to him, each with a
recommendation; his answer: "happy with all your recommendations"). The entry above stands as
written; these answer its two open points.

1. **The name Rhythm stays (answers O51).** It is a plain word for what the instrument is.
   Promise 2 is reworded to name what it covers: their brand and model names (Teenage
   Engineering, pocket operator, PO-12 and the like) describe and credit, and are never in our
   names, slugs, domains or logos. It says in one line that the instrument is called Rhythm, a
   common word their PO-12 also carries in its title (R156), kept because it says what the
   instrument is. No legal argument is made.
2. **D161 item 2's gate is open.** Kenny, of Teenage Engineering's reply: "I'm reading the
   email as a green-light"; he accepted the recommendation to treat the gate as open. The
   plugin may be offered to the VCV Library. His order: the manual first (issue 254), then the
   packages to VCV.

### D175 — Rhythm's first manual: one Markdown file, `manual/rhythm.md`, for all three hosts, kept current with every change a player would notice
**2026-12-04 · ruled (Kenny, by interview on 2026-12-04: items 1 to 6) and proposed in the rest (O52) · issue 254, which it does not close: a build follows · `manual/rhythm.md` · adds a rule to `AGENTS.md`, `CONTRIBUTING.md` and the pull request template · no code**

Rack's right-click menu on a module has a manual link, filled from the manifest's `manualUrl`,
and ours is empty. The page and the terminal have no guide either: the README sends a new
player to Teenage Engineering's own PO-12 guide. Kenny (issue 254): "all rack modules have a
right-click to a manual / guide. We should really build one. Knowing that some of this would
look a little similar to the PO guides since our workflows are so similar." The number is D175
because pull request 255 (the charter) holds D174 for its own entry.

**Ruled, by interview:**

1. **One Markdown file is the manual and its only source.** Asked whether a page on the site
   or a Markdown file, Kenny chose the site page, and then: "But perhaps 'driven' from a
   markdown? ... I just love Markdown and simple things." So the Markdown is what is written
   and kept, it reads as it is on GitHub, and that is where Rack's manual link first points. A
   page on the site in the Loom look, made from the same file, is a later step. The file is
   written so that step is easy: plain headings, plain tables, relative picture links, no HTML
   and nothing only GitHub draws.
2. **Depth: "Quick start + full reference".** A two-minute start, then every key
   combination, every jack, the sixteen sounds, the sixteen effects, patterns and chains,
   samples, the beat file and the link as a player uses them, and a short list of how it
   differs from the hardware.
3. **One guide for all three hosts:** a shared part on how it plays, then a short section
   for Rack (the jacks, the clock, the right-click menu), for the page (touch, mouse, install,
   share) and for the terminal (the keys, hold and tap, colour).
4. **The Probe is hidden from players** in Rack's manifest, by a later build. The manual gives
   it one line: it is there for testing.
5. **The manual comes before the project is shown to close readers** (a well-known Rack
   teacher, and VCV for the Library). So it is written for an expert who patches deeply:
   voltages, channel counts and defaults are stated, and each was checked against the code.
6. **The manual is kept current, as a rule with a method.** Kenny: "we need info in our
   Agents.md and / or skills to keep the manual up to date with every issue we implement /
   close or every major feature." A change a player would do, see or hear differently, on any
   host, changes the manual in the same pull request: the section it touches, checked against
   the code. It fires on the same moment as the `CHANGELOG.md` rule (D150 item 4), and sits
   beside it in `AGENTS.md` (the table at its top, and "Rules, and how to keep them"),
   `CONTRIBUTING.md` and the pull request template's checklist. No gate or script holds it
   yet: that would be a build. The repository has no skills to edit (skills live outside it),
   so none was made.

**How it stays ours** (D137; `CHARTER.md`, proposed in pull request 255). The workflow follows
the PO-12's on purpose, and the manual says so once, at its top, with "not affiliated" and
plain links to Teenage Engineering's guide and shop. Every sentence is our own, told from our
panel, our key names and our screens. It was written without opening Teenage Engineering's
guide or any copy of it, from this repository alone, so none of its wording, order, diagrams
or examples could carry over. Its one worked beat was written fresh for it; its other example
is the bank's Stutter (`beats/stutter.beat`). It has no picture of their hardware.

**Proposed, for Kenny (O52):**

7. **The path is `manual/rhythm.md`,** not `docs/MANUAL.md`. Why: the address goes into
   `manualUrl` and so into every plugin a player has installed, and a second instrument is
   foreseen (`docs/ARCHITECTURE.md`). A file an instrument, as `web/rhythm.html` is a page an
   instrument, means the second adds `manual/<name>.md` and Rhythm's address never moves.
   `docs/` stays the design documents; `manual/` is what a player reads. Not chosen:
   `docs/MANUAL.md`, which would have to move or be shared when a second instrument comes.
8. **Pictures: only those already in `design/` that show today's faces,** by relative link
   (`page-lights-playing.png`, `page-sound-held.png`, `page-pattern-held.png`,
   `page-menu-open.png`, `rack-weave-record-early-200.png`, `term-playing.svg`,
   `term-colon-list.svg`). `design/rack-showcase.png` shows the old weave and is not used.
   One picture does not exist and is a marked placeholder line in the manual: the Rack panel
   with each jack numbered to match the jack table.
9. **Jacks are named as the panel letters them,** group then word: `SOUNDS` `TRIG`, `SOUNDS`
   `OUT`, `SOUNDS` `IN`, `SLIDER A` `OUT`, `FX` `SEND`. The module's menu and its tooltips
   still say RETURN, A IN, B IN, Triggers and Voices (the names before layout B, D114); the
   manual says once that the menu calls `SOUNDS` `IN` "RETURN". ⚠ Whether the menu and the
   tooltips change to the panel's words is not decided here.

**What the later build must do** (issue 254's remaining boxes; a build decides nothing):

- set `manualUrl` in `rack/plugin.json` to the manual's address (the plugin's, the module's,
  or both: O52);
- hide Probe from players in the manifest (item 4);
- link the manual from the page's menu and from the terminal's helper or colon list;
- make the site page from `manual/rhythm.md`, in the Loom look, after a look is ruled on the
  canvas (`CONTRIBUTING.md`, "A look");
- make the manual's pictures by the scripts that already take pictures (`web/shot.mjs`,
  `rack/weave-shot.sh`, `make term-pictures`), the numbered panel among them, and hold them
  by a gate that names a stale one. That gate is also where a stale manual picture is caught;
  none is added here;
- add a credit and a plain link to the original in Rack and in the terminal. The charter's
  promise 7 ("We send people to the original ... wherever we say what this is") is kept on the
  page (its Credits sheet) and in the README, and not yet in the Rack module or by a link in
  the terminal, whose launcher names the homage without one.

**Where the documents and the code disagreed,** found while checking the manual. The manual
says what the code does. None is changed here but the README's count:

- `README.md`, `docs/ARCHITECTURE.md`, `docs/RACK-RULES.md` and `design/DESIGN.md` say
  thirteen jacks. The module has fourteen since PLAY in (D138). The README's line is
  corrected in this pull request; the others are older records.
- `rack/src/Rhythm.cpp`'s first comment says 24 HP. The panel is 137.16 mm, 27 HP, since
  layout B (D114).
- `docs/TERMINAL.md`, "The beat", says snapshot version 4 and one pattern; its own later
  "Built" sections and the code have sixteen patterns and the beat as text.
- `docs/TERMINAL.md`, "Function keys, sliders and the display", says that with pattern held
  the display lists "the one pattern on key 1"; the code lists all sixteen (`pattern_list`).
- One press of `t`, `g`, `y` or `h` moves a slider 4096 on the page and in Rack and 1024 in
  the terminal (D122). Not a fault: the manual states both.
- `docs/WORKFLOW.md`'s rows for live record, recording a slider and the step repeat are
  "later"; `README.md` says "Recording live is not built yet". The manual lists all four
  missing gestures under "Not built yet".

**Ruled, 2026-12-04 (Kenny, on reading the manual: "happy with all your recommendations"):**
items 7 and 9 and the link's address, as recommended in O52.

- **The path stays `manual/rhythm.md`** (item 7).
- **Rack's manual link, the plugin's `manualUrl`, points at GitHub's rendered file on
  `main`** until a site page exists; then it moves to the page, and the Markdown's path is
  kept for good.
- **The module's menu and tooltips take the panel's jack words** (`SOUNDS` `IN` for RETURN,
  `SLIDER A` `IN` for A IN, and so on; item 9). In the build, as its own small design: until
  it lands, the manual keeps its one line on what the menu calls `SOUNDS` `IN`.

Left in O52: the manual's own words (4) and the numbered panel (5); and two questions from the
Rack section's timing below.

**Added 2026-12-04, from Kenny's two asks on reading it:** "a bit more information on the rack
module and patching", and "which 1-tick interactions could be a problem when we interact with
other modules". The manual's Rack section gains the reference patch, sixteen-channel cables,
three worked patches and "Timing when you patch". Each worked patch and each timing rule was
built as a patch and run in a headless Rack (R159), or is marked as read from the code. No
behaviour changes. Found, and described in the manual as the module does it today, not
decided here:

- **RESET on the frame of a CLOCK edge plays step 1 on the next edge,** not on that one
  (R159 (3); ENGINE.md §4 "Reset": on edges, tick 0 is the next edge; the edge itself is masked
  for 1 ms, R92). Rack's own advice (R157) assumes a sequencer that is on step 1 at once after a
  reset. So a clock module that sends its reset with its first clock leaves Rhythm one step
  behind it. A RESET more than 1 ms before the edge plays step 1 on that edge. ⚠ For Kenny
  (O52): whether an edge inside the 1 ms after a RESET should play step 1.
- **A one-channel cable into a sixteen-channel input reaches sound 1 alone** (`returnMask`,
  D62 item 3, D76 item 4), where VCV's developer rule copies it to every channel (R157). With
  the menu's ticks, a ticked sound the cable does not carry reads 0 V (R158): silence on
  `SOUNDS` `IN`, the slider's bottom on `SLIDER A` `IN`. ⚠ For Kenny (O52): whether a
  one-channel cable should be copied to every ticked sound ("As the cable carries" staying
  sound 1 alone).
- Known before and confirmed: a voltage made from Rhythm's own clock edge, trigger or slider
  output reaches the next hit, not this one (ENGINE.md §19, "Found, for Kenny (D80)"; R159
  (2)).

### D176 — What sits beside Rhythm in Rack: how many kinds, and which are expanders; the designer recommends two kinds, the editor the only expander; the four sets disagree
**2026-12-04 · proposed · not ruled (drawn on the canvas's Expanders page for Kenny to rule) · extends D70, D86 item 4 and D110 item 8 · issues 5, 13, 14 and 18 · opens O53 · nothing built by this entry · ruled in part 2026-12-07: designs ruled, none built; the editor on Rhythm's left (G); issues 13, 14 and 18 stay parked; `design/expanders/` dropped (below) · ruled further later the same day: the builds follow (issue 5, then 13, with 18; 14 stays closed), each only when Kenny says go; the editor on the left consistently; O53 answered, (2) and (3) ⚠ inferred (below) · third pass the same day: (2) and (3) confirmed, O53 closed; the builds on one branch, `expanders`, until Rhythm is in the VCV Library (D180; below)**

Three things are proposed beside Rhythm: the row and chain editor (D177), the voice breakout
(D178) and the effect sends, an idea (D179). This entry is how they stand together: how many
kinds of module, which touch Rhythm, and on which side. Rack only: the page and the terminal
have no expanders and no jacks to break out. In D176 to D179 a sound's sixteen steps are a
**row**, because "the lane" is the effect lane (D66); issue 5 says "lane". Boards: the
index [Expanders](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-Expanders), and
Ar1, Ar2 and Ar3 (`#artboard-Ar1` and so on); pictures in `design/expanders/` (dropped
2026-12-07 by Kenny's ruling, "Ruled 2026-12-07" below: the boards are on the canvas alone).

1. **The options drawn** (Ar1, Ar2; Ar3 at 200%). Each a row of modules, widths in HP:
   - **A.** Two kinds, all on the right: one menu breakout placed twice, then the editor
     (D86 item 4 as written, at 11 HP). 69 HP.
   - **B.** Three kinds: fixed SOUNDS and FX breakouts, and the editor. 69 HP (65 with a 7 HP
     SOUNDS).
   - **C.** One kind: a single wide module, 39 HP (37 at the tightest), D86 item 3's shape.
   - **D.** A's kinds, with the editor on Rhythm's left.
   - **E.** D's editor on the left; the breakout one 13 HP kind, a plain module on two
     16-channel cables, placed anywhere.
   - **F.** The proposed faces as their own sets draw them: Rhythm | editor | sends, the
     breakout on a cable. One of editor and sends fails (item 4).
   - **G.** D's placement with the proposed faces: editor | Rhythm | sends, the breakout on a
     cable. Both stand.
   A to E use older stand-in faces, labelled so on every board; F and G use the proposed ones.
2. **The designer's recommendation: E.** The editor is the only expander, on Rhythm's left, one
   hop away, never relayed through a breakout. The breakout is one kind, built first as a
   cabled module: a 16-channel IN, a 16-channel OUT, 16 mono outputs and 16 mono inputs,
   13 HP (66.04 mm). It needs no relay and no menu, and survives Rack 3's expander rework
   (R60). It sends 16 channels back and passes an unpatched channel through, so no sound goes
   silent (`Rhythm.cpp`:2045, `jacks.hpp`:66-70) ⚠, a reading not run. What it gives up: it
   cannot tell Rhythm which jack is patched (D33, item 4), and patching FX SEND chooses no
   effect; the player still sets each effect's menu, since Initialize puts every effect to Ours (D87). Why not C: D86 item 3's
   objection, smaller; Rack 3 would rebuild all of it at once; a player who wants only jacks
   takes the editor too. Why not A or B first: the FX breakout's second hop needs a relay in
   the first ⚠, an insert costs 6 samples against 4, and both breakout kinds are rebuilt when
   Rack 3 lands. A mirroring expander can still follow.
3. **Numbers a build would need** (Rack 2; R18, R157). A hop and a cable each cost one
   sample. An insert out and back costs 4 samples by E or by hand (FX SEND, a split, the
   effect, a merge, FX RETURN); 6 on FX through A or B's second breakout. The editor carries
   no audio: its edits land a hop later, or on the next GUI frame, by a channel not ruled
   (D177). Boards are drawn at 15 px a HP (Rack's mm2px, 75/25.4 = 2.9528 px a mm); 380 px is
   `RACK_GRID_HEIGHT`. In Rack 3 (R60) a cabled loop takes a block, not 4 samples, and an
   expander's cost is unknown; no recommendation changes with it.
4. **The four sets disagree, and the boards keep it visible** (the index board, "Where the
   sets disagree"):
   - **Rhythm's right edge.** One module can touch it. The editor claims it (EdRack, BrStack),
     and so do the sends (SdRack). *(Ruled 2026-12-07: the editor on Rhythm's left, consistently;
     EdRack is being redrawn to the left. See the notes below.)* The editor's channel passes no message on, so behind it the
     sends get nothing; swapped, the editor fails its own check. The arrangement puts the editor on
     the left (G); the editor and breakout sets lean right, where `docs/ARCHITECTURE.md` puts
     expanders.
   - **Expander or cabled module.** Breakout and arrangement: cabled, no expander code. Sends:
     an expander, cabled only until Rack 3's API is known (SdCabled).
   - **One kind with a menu, or fixed faces.** D86 item 4: one kind, a menu. Breakout: numbered,
     outs only, 11 HP. Sends: a fixed FX face, 11 HP. The arrangement: no kind named, outs and ins,
     13 HP. So the count is two (E) or three (F, G, with the editor, the breakout's 11 HP and
     the sends' 11 HP).
   - **D33 on a cable.** Breakout: a plain mirror, with REST cabled back as the opt-in. The
     arrangement: 0 V sent back inside the breakout for a sound whose OUT is patched and whose IN is
     not ⚠, a reading. One question across the sets, D33 against D86 item 4 (D178 item 5).
   - **Two-digit numbers on an extension face.** The editor, the sends and these stand-ins
     letter 10 to 16 at 2.6 mm; the breakout uses 3.2 mm and argues that at 2.6 mm 10 reads as
     18 (BrRack's specimen). One ruling for every extension; nothing is redrawn until it.
5. **Parked.** Issues 13, 14 and 18 are parked by D161 item 7, back when Rack 3's rework of
   expanders is known (R60) or Kenny asks. Whether this drawing counts as "Kenny asks" is
   Kenny's. The designer's recommendation: not until Kenny says so. Nothing is built while they
   stay parked. *(Ruled later 2026-12-07: "Kenny asks" for 13 and 18, not 14; see below.)*

⚠ Every mm, px and HP above is arithmetic, not run through `make_panel.py --check`. Hop counts
past the first assume the module between relays messages; in Rack 2 a message reaches only a
touching neighbour. R60 is forum posts, not a published API. Nothing was tried in Rack. How a
menu face shows its kind is not drawn.

**Ruled 2026-12-07** (Kenny, by interview: each answer chosen from options the session put to
him, with the designer's recommendation beside each). The entry above stands as written; these
answer part of O53, and with it O54 (13), O55 (4) and O56 (1).

1. **Scope: "Rule designs, build none."** The designs are ruled where this note and D177's say,
   and nothing is built now. This drawing does not choose what follows alpha.2: D161 item 3's
   choice is still to be made. It does not count as "Kenny asks" for issues 13, 14 and 18:
   they stay parked (D161 item 7), so item 5 above stands as the designer recommended.
   *Superseded later the same day* ("Ruled 2026-12-07, later the same day", item 1, below):
   "build none" meant that nothing should start by itself. The builds follow, issue 5 then
   issue 13, each when Kenny says go; this drawing is "Kenny asks" for issues 13 and 18, not 14.
2. **The editor sits on Rhythm's left edge** (option G), leaving the right edge for the sends.
   Answers O53 (1). The sends are not ruled by this (D179); only the edge is kept for them.
   Made consistent later the same day: the left everywhere (item 2 below).
3. **`design/expanders/` is dropped,** its 19 pictures in one commit. Why: D160 keeps
   `design/` for pictures of what was built, and the boards live on the canvas.

Still open in O53: (2) how many kinds, (3) the breakout an expander or a cabled module, (4) D33
on a cable, (6) two-digit numbers at 2.6 mm or 3.2 mm. Option E, as a whole, is not ruled.

Not chosen: the options Kenny passed over in the interview were not handed to the session that
wrote this note, so they are not recorded.

**Ruled 2026-12-07, later the same day (Kenny)**, in a second interview that clarified the
first. The entry and the note above stand as written; where they differ, this note is right.

1. **What follows alpha.2.** Kenny: "We do want to build the issues next. I just didn't want
   anything to kick it off automatically." So this is D161 item 3's choice of what follows
   alpha.2, and the note above's "build none" (its item 1) is superseded. The next builds, in
   order: **issue 5**, the row and chain editor (D177), then **issue 13**, the voice breakout
   (D178). **Issue 18**, the neighbour connection in Rack, comes back alongside issue 5: the
   editor on Rhythm's left is an expander, a neighbour connection. **Issue 14** (Connect to
   MixMaster) stays closed until the breakout exists. **Each build starts only when Kenny says
   go:** merging this design starts nothing. This drawing now counts as "Kenny asks" (D161 item
   7) for issues 13 and 18, not for 14. The effect sends (D179, O56) stay parked until Rack 3's
   expander API is known (R60). *(Corrected 2026-12-29 by D187: issue 18 is about audio cables to
   other makers' modules, not the editor; it is parked again.)*
2. **The editor on the left, consistently.** Kenny: "I think we want editor on left
   consistently." Every text that places the editor on Rhythm's right now says left, or, in an
   entry that is appended to and never rewritten, is annotated. The EdRack board, drawn on the
   right, is being redrawn to the left on the canvas (2026-12-07).
3. **The rest of O53, by the breakout's ruling** (D178, "Ruled 2026-12-07, later the same day"):
   - (4) D33 on a cable is answered with O55 (2), one ruling: (b) a plain mirror, with (d) REST
     cabled back as the opt-in.
   - (6) Two-digit numbers on every extension face at **3.2 mm**, from O55 (6).
   - (2) **Two kinds,** the editor and one breakout kind (E's count), and (3) the breakout
     **cabled first**. ⚠ Inferred from the breakout ruling (direction C, a cabled splitter),
     not asked on their own; Kenny to confirm on the pull request. The one breakout kind is
     D178's C, 11 HP with outputs only, not E's 13 HP with inputs. A sends module, if ever
     built, would be a third kind; it stays parked (item 1).

So O53 is answered in full, (2) and (3) ⚠ pending Kenny's confirmation. Option E as a whole is
not ruled: its count and its cabling are, its 13 HP face is not (D178's 11 HP is).

**Ruled 2026-12-07, third pass (Kenny, in an interview).** The entry and the notes above stand
as written; where they differ, this note is right.

1. **O53 (2) and (3) confirmed.** Two kinds beside Rhythm in Rack: the editor, the only
   expander, on Rhythm's left, and the breakout, a cabled module (D178's C). The ⚠ on item 3 of
   the note above ("inferred from the breakout ruling, not asked on their own") is answered:
   Kenny was asked, and confirmed. The effect sends, if ever built, are a later third kind,
   parked until Rack 3 (D179). O53 has nothing open.
2. **Where the builds happen** (D180): issues 5, 13 and 18 are built on one long-lived branch,
   `expanders`, and reach main only after Rhythm is listed in the VCV Library. This entry and
   the design documents stay on main.

### D177 — The row and chain editor (issue 5): the whole pattern shown on every host, a row chosen on the editor, the steps set on the instrument's keys
**2026-12-04 · proposed · not ruled (drawn on the canvas's Expanders page for Kenny to rule) · issue 5 · extends D110 item 8 · would amend D155 item 3, D157 item 13 and D158 item 8 if ruled · opens O54 · nothing built by this entry · ruled in part 2026-12-07: direction A and the designer's recommendations in O54; the Rack read and the menu row stay open (below) · later the same day: the first of the next builds, when Kenny says go; on Rhythm's left (below) · third pass the same day: the Rack read (c), the menu row "Patterns" yes, the smaller states the build's to propose; O54 closed (below)**

D110 item 8 asked for a row and chain editor of our own, as an expander and on the page. The
question: how sixteen rows of sixteen steps show on every host, keep the 48 px floor (D155
item 3) and the keys as the lamps (Loom rule 1), and reach the engine with no rule of its own
(D51). Boards: EdRack, EdPage, EdPhone, EdStates (`#artboard-EdRack` and so on); not chosen,
kept on the canvas: EdNotB, EdNotC.

1. **The options drawn:**
   - **A, the grid is for seeing.** The whole pattern on every host. A row tab chooses the
     sound; the instrument's keys edit. In Rack, with a pointer, a cell click also sets a step.
     20 HP. 256 of 256 cells seen on every host.
   - **B, swatches.** Each row folded into a 4 × 4 the size of a key. 16 HP. Time no longer
     runs left to right.
   - **C, full-size cells, a window.** Every cell a 48 px key, the window moving. 29 HP showing
     8 of 16 rows; 32 of 256 cells upright. A thumb's miss is an edit.
2. **The designer's recommendation: A.** It is the only one that shows issue 5's 16 × 16 as rows
   in Rack and on the page, and the only one where a missed tap changes no step. It sends
   nothing the instrument cannot already send, but COPY into a slot the host picks.
3. **A cell's lights, outside in:** ochre frame, the playhead's column; ecru field, set; white
   core with a ground line, sounding; madder bar, the chosen sound's row; a hollow thread
   outline, past the pattern's length (a thread mark where a step is kept ⚠). No family colour:
   hue is the weave's alone (D155 item 2). Rows are numbered 1 to 16, never named. A slot keeps the
   pattern key's lights (D121), and gains two ⚠: **shown** (a 3 px inner frame) and **copy
   target** (a hollow corner). The chain and next chain strips are for seeing; a chain is built
   on the face, as today.
4. **Rack: a 20 HP expander (101.6 mm) touching Rhythm.** Drawn on the right; the side is
   D176's ruling. *(Ruled 2026-12-07: on Rhythm's left; EdRack is being redrawn to the left.)* Cells 4.58 mm on a 5.08 mm pitch, 13.5 px at Rack's 100%, 27.1 at 200%.
   Nothing to click below 116 mm, where cables from Rhythm's jack row (y 116.3) hang ⚠. Alone,
   its head reads "no Rhythm beside me" and a click does nothing. It sends by the UI path: the
   widget finds its neighbour, checks it is Rhythm and pushes `pi_cmd` into Rhythm's menu queue
   (`Rhythm.cpp`:427) ⚠, outside Rack's documented API.
5. **A fact found: the reads as first drawn are unsafe.** `viewOut` and `saved` are `pi::Latest`
   (`rack/src/handoff.hpp`:18-48), one writer and one reader by design, and each already has its
   reader (`Rhythm.cpp`:2593; 739, 795, 2306). An editor calling `take()` or `latest()` is a
   second reader, the class of fault P6 found (D43). Three ways, none chosen: (a) Rhythm
   publishes a second `Latest` of each for one editor, its cost measured (`make bench`, `perf
   record`); (b) expander messages; (c) the editor reads only through Rhythm's widget, on the
   drawing thread. The chosen row and the playhead come from the view each frame; the other
   fifteen rows from the snapshot, up to 250 ms late (D133 item 9) ⚠.
6. **The page: a 374 px panel beside the instrument,** in a window 1280 px wide or more
   (8 + 884 + 6 + 374 + 8). The instrument, never grown, moves to the left edge while the panel
   is open, undoing D158 item 8's centring while it is. Below 1280 px the panel is the phone's
   sheet. Cells 14 × 21 px, never a target; row tabs 48 × 48, odd rows left and even right.
   A tab sends the finger sound + key n; a miss chooses the neighbouring sound and changes no
   step. Opened by a ninth menu row, "Patterns" ⚠ (amends D155 item 3 and D157 item 13).
7. **The phone: no cell is a target** (16 × 48 + 15 × 2 = 798 px fits neither 374 nor 828 ⚠).
   A, its own screen (374 × 826), or B, a sheet over the keys (374 × 692 at 8, 144), the display
   staying. The designer's: B. On its side (844 × 390) only where D158 item 5 offers the
   sideways layout; the sound is chosen on sixteen keys laid as the instrument's. Touch never
   latches (D23).
8. **The terminal:** a full overlay at 80 × 24, as the `k` helper is, 68 columns, from a new
   colon row `: r` ⚠ (`r` is free; the pocket list has no room, D157 item 13). Inside it no key
   changes meaning. Under `NO_COLOR` set is bold, the playhead's column and the chosen row's
   number reverse.
9. **What the engine cannot do today** (none decided): E1 edit a pattern that is not active;
   E2 read the whole grid faster than the snapshot; E3 duplicate (no "lowest unused slot" in
   the core); E4 copy from a slot that is not active; E5 insert, delete or reorder a chain
   entry; E6 whether a cell's edit is `STEP` alone or `STEP` with `KEEP`; E7 a finger nobody
   pressed (a tab, D51); E8 a step past the length, kept ⚠.
10. **A contributor rule, if ruled** (for `CONTRIBUTING.md`): an editor press is a finger the
    instrument already sends, or an edit `docs/ENGINE.md` names; the maintainer adds no edit
    for an editor without a decision.
11. **Parked, and not parked.** Issue 5 is open and not parked; D161 item 3 offered it as what
    comes after alpha.2 and did not choose it for now. Whether this task is that choice is
    Kenny's. Issues 13, 14 and 18 are parked by D161 item 7; whether this drawing counts as
    "Kenny asks" for them is Kenny's. Any build changes `manual/rhythm.md` and `CHANGELOG.md`
    (D175). Sampler (issue 23) takes its own row count: nothing here is generic.

⚠ Every mm and px is arithmetic, not through `make_panel.py --check`. Nothing was tried on a
phone or in Rack. Whether a 0.5 mm frame reads between 13.5 px cells is for Kenny's eye. R60 is
forum posts. What Rhythm's `process` pays for item 5's (a) to (c) is not measured.

**Ruled 2026-12-07** (Kenny, by interview, as for D176's note of the same day). The entry above
stands as written. Nothing is built by this (D176, "Ruled 2026-12-07", item 1).

1. **Direction A, "the grid is for seeing"** (O54 (1)).
2. **On Rhythm's left edge in Rack** (D176's ruling, item 2), where item 4 draws it on the
   right. ⚠ EdRack is not redrawn by this note. *(Later the same day: EdRack is being redrawn
   to the left on the canvas.)*
3. **Every recommendation of the designer's in O54's row, as listed there:**
   - (3) E1: no editing of a pattern that is not active in the first build; other patterns
     are shown, not edited.
   - (4) E2: the grid read from the snapshot, the chosen row and the playhead from the view; a
     view field when live record (issue 15) is built.
   - (5) E7: yes to both: a row tab sends the finger sound + key n, which nobody pressed (D51),
     and choosing a row always chooses that sound on the instrument.
   - (6) E6: a Rack cell sends `STEP` with `KEEP`, as a finger in write mode does.
   - (7) E3: duplicate is `COPY` into the lowest unused slot, a host rule; a used slot needs a
     second press.
   - (8) E5: chains append only, as today; the chain strips are for seeing.
   - (9) the page's instrument moves off centre only while the panel is open (D158 item 8
     stands while it is shut).
   - (10) B on a phone: a sheet over the keys.
   - (12) the terminal gets the 80 × 24 overlay from `: r`, after Rack and the page.
   - The smaller ones: no name in the editor's head; probability and keeps not shown (O10
     stays parked).
4. **(13) is answered by D176's ruling, item 1:** this is not D161 item 3's choice of what
   follows alpha.2. *(Superseded later the same day: it is that choice; see below.)*

Still open in O54: (2) how the Rack editor reads Rhythm, (a) a second `Latest`, (b) expander
messages or (c) through Rhythm's widget only, for which the designer made no recommendation;
(11) the ninth menu row "Patterns", amending D155 item 3 and D157 item 13; and of the smaller
ones, a slot pressed while stopped, an empty pattern and the phone's seeing-only slots. Not put
to Kenny: E4 (it waits on E1), E8 (a reading to check) and item 10's contributor rule.

**Ruled 2026-12-07, later the same day (Kenny;** D176's note of that name). The editor is the
first of the next builds, issue 5, with issue 18's neighbour connection reopened alongside it,
and it starts only when Kenny says go. It sits on Rhythm's left on every board and in every
text; EdRack is being redrawn to the left. Its numbers 10 to 16 are lettered at 3.2 mm, not
the 2.6 mm EdRack draws (O53 (6), ruled with O55 (6)). O54 (13) is answered the other way from
the note above: this is D161 item 3's choice. Still open in O54: (2) and (11) and the three
smaller ones, as above.

**Ruled 2026-12-07, third pass (Kenny, in an interview;** D176's note of that name). The entry
and the notes above stand as written; where they differ, this note is right.

1. **O54 (2): (c), the editor reads only through Rhythm's widget, on the drawing thread.** No
   second `pi::Latest` reader and nothing added to the audio thread's work. It matches the
   write path (item 4): the editor's widget already finds Rhythm's to push `pi_cmd` into its
   menu queue, so reading goes the same way. ⚠ It still relies on one widget finding another,
   outside Rack's documented API (item 4's ⚠ stands).
2. **O54 (11): yes, a ninth menu row "Patterns" on the page,** opening the panel (item 6).
   This amends D155 item 3 (eight rows) and D157 item 13; each carries a one-line pointer here.
3. **The smaller states (a slot pressed while stopped, an empty pattern, the phone's
   seeing-only slots): the build proposes, Kenny rules.** The editor's build follows Rhythm's
   existing behaviour for each, lists its choices marked ⚠ in its pull request, and Kenny rules
   them on the pull request's preview.
4. **Where it is built:** on the `expanders` branch, every host (D180).

*(2026-12-29: D187 says how item 1's read gets the whole grid, and that issue 18 is no part of this
build.)*

*(Amended 2026-12-29 by D190: direction A, the ruling's item 3 (10), and items 6 and 8.)*

O54 has nothing open.

### D178 — The voice breakout (issue 13): a plain cabled splitter, 11 HP, jack n level with key n; D33 against D86 item 4 stays open
**2026-12-04 · proposed · not ruled (drawn on the canvas's Expanders page for Kenny to rule) · issues 13 and 14 · extends D33, D70 and D86 item 4 · opens O55 · the core and Rhythm do not change · nothing built by this entry · not ruled; parked, 2026-12-07 (below) · no longer parked: ruled later the same day, C as recommended, the second of the next builds, when Kenny says go; O55 (8) open (below) · third pass the same day: REST on the first face; a mono cable reaches output 1 only; O55 closed (below)**

D33 put a jack a sound on an expander, where a patched audio jack takes its sound out of the
mix; D70 put a breakout after the effects; D86 item 4 recommended one small breakout with a
menu, used many times. The question: how the breakout finds Rhythm, what its face carries,
and how any expander sits beside the instrument. Boards: BrRack, BrPatch, BrStack
(`#artboard-BrRack` and so on); not chosen, kept on the canvas: BrNotA, BrNotB.

1. **The options drawn:**
   - **A. One mirroring breakout with a menu** (D86 item 4): an expander, 32 jacks, a lit kind
     word. Serves every kind and a trigger in. Costs: a state lamp off a key (Loom rule 1), a
     pitch under the build's, a rebuild if Rack 3 breaks the API, five kinds at 82 HP.
   - **B. A fixed SOUNDS expander,** 7 HP, sixteen outputs; plugging jack n takes sound n out
     of the mix (D33). It decides D33 against D86 on the face.
   - **C. A plain splitter, cabled,** 11 HP: one 16-channel IN, sixteen outputs. No expander
     code.
2. **The designer's recommendation: C.** It needs nothing of the core or of Rhythm, survives
   any Rack 3 rework, and leaves the first expander hop to the editor. Lettered by number, it
   splits any 16-channel cable: SOUNDS OUT, TRIG, SLIDER A OUT, SLIDER B OUT, FX SEND, or
   Sampler's. D70's "right-hand breakout" becomes a module that sits anywhere; issue 14's
   helper would work on its outputs.
3. **The face** (BrRack). 55.88 mm. OUT 1 to 16 a 4 × 4 of mono outputs, columns at x 11.14,
   22.34, 33.54, 44.74 (the built 11.2 mm pitch), rows at y 51, 65, 79, 93, the centres of
   Rhythm's key rows: beside Rhythm, jack n is level with key n's row. The plates share edges,
   one ecru field 44.8 × 56 mm. IN, one 16-channel input at (27.94, 116.3) on Rhythm's jack row,
   under the word POLY. Numbers and group words at 3.2 mm ⚠, larger than Rhythm's 2.6 mm jack
   row (D176 item 4). Nothing to press and nothing lit. Numbered, never named. Port order:
   output n is port n − 1, then IN, only ever appended. Rack only.
4. **What each output carries** ⚠ (a build rule, not ruled): IN unpatched, all at 0 V; IN with
   N channels, outputs 1 to N carry them and the rest 0 V; a mono cable, output 1 only or
   copied to all sixteen, Kenny's.
5. **D33 against D86 item 4 stays open.** Does a patched breakout jack take its sound out of
   the mix? Five readings, drawn on BrPatch: (a) normalled and (c) a menu tick, which need an
   expander (Rhythm's host would OR the patched jacks into `route[PI_ROUTE_SOUNDS]`,
   `Rhythm.cpp`:2044-2066 ⚠, not run, its frame cost unmeasured); (b) a plain mirror, the sound
   stays in the mix; (d) **C2**, a REST output beside IN, the cable with every patched output's
   channel silent, cabled into SOUNDS IN, so D33 holds with no change to the core or to
   Rhythm; (e) D176's E, zero sent back inside the breakout. The breakout's designer leans to
   (b) now with (d) opt-in and reads D176 as leaning to (e); D176 draws (e) in its E and makes
   no separate recommendation (its item 4). One ruling for both.
6. **C3 is D176's E:** C2 with sixteen mono inputs, 13 HP, 34 jacks, so a sound can go out and
   come back and the module can sit on SOUNDS or on FX. C1 has no way back. Ins or outs only
   is open (O55).
7. **How any expander sits beside an instrument** (BrStack). Touching it, on the same row,
   each module with its own four screws. Only one module can touch Rhythm's right edge
   (D176 item 4). One sample a hop (R18): 20.8 µs at 48 kHz, 22.7 at 44.1, 10.4 at 96; a cable
   is also one sample (R157), Rack 2. At hop k a sound out and back costs 2k + 2 samples, and an
   FX return summed with a dry copy combs with its first notch at 48000 / (2 (2k + 2)) Hz,
   6 kHz at k = 1 ⚠. Every expander is drawn beside the 27 HP face at Rack's 100% and 200%.
8. **Engine questions, none decided:** whether a voice returned through SOUNDS IN equals the
   dry path (volume, the effects bus, effect 1), which decides whether C2's loop is
   transparent; issue 259 changes what a short cable into SOUNDS IN reaches; which wins when
   SOUNDS IN and a breakout jack carry the same sound; a triggers kind (D86 item 5) would need
   a 16-channel trigger input on Rhythm, and the jack row has no room; whether FX GATES is
   mirrored; whether Rack 3 counts C2's loop as feedback and takes a block (R60).
9. **Parked.** Issues 13, 14 and 18 are parked by D161 item 7, back when Rack 3's rework is
   known or Kenny asks. Whether this drawing counts as "Kenny asks" is Kenny's. The designer's
   recommendation: not yet; the cabled splitter is ready either way.

⚠ Every mm is arithmetic, not through `make_panel.py --check`. Nothing was tried in Rack.
Two columns of eight (7 HP) are judged too short for sixteen labelled plates and IN by
arithmetic only. R60 is forum posts.

**Not ruled; parked, 2026-12-07.** Kenny ruled the designs only where D176's and D177's notes
of that day say. Of this entry, only item 9's question is answered: this drawing is not "Kenny
asks", and issues 13 and 14 stay parked (D176, "Ruled 2026-12-07", item 1; O55 (4)). The design
stays on the canvas as proposed, and the rest of O55 stays open. *(Superseded later the same
day: see below.)*

**Ruled 2026-12-07, later the same day (Kenny**, in the interview recorded in D176's note of
that name; each answer the designer's recommendation). The entry above stands as written.

1. **Direction C,** a plain splitter on a cable, 11 HP (O55 (1)).
2. **(b) a plain mirror now, with (d) REST cabled back as the opt-in** (O55 (2)): a patched
   breakout jack leaves its sound in the mix; a player who wants it out cables REST into
   SOUNDS IN. This also answers O53 (4), one ruling. ⚠ Whether REST is on the first build's
   face, as C2 draws it beside IN, or follows it, was not put to Kenny; to confirm on the pull
   request.
3. **11 HP, outputs only,** the jacks level with the keys' rows (O55 (3) and (5)).
4. **This drawing is "Kenny asks" for issue 13** (O55 (4); D176's later note, item 1): issue 13
   is the second of the next builds, after issue 5, and starts when Kenny says go. Issue 14
   stays closed until the breakout exists.
5. **Numbers and words at 3.2 mm** (O55 (6)), which also answers O53 (6) for every extension
   face.
6. **The triggers kind dropped for now** (O55 (7)). Issue 13's title still asks for "a trigger
   in for each sound"; the build follows this ruling.
7. **The word POLY** over IN (O55 (9)).

Still open: **O55 (8),** a mono cable into IN, output 1 only or copied to all sixteen. The
designer made no recommendation; the build does not decide it (item 4 above, "Kenny's").

**Ruled 2026-12-07, third pass (Kenny, in an interview;** D176's note of that name). The entry
and the notes above stand as written; where they differ, this note is right.

1. **REST is on the first build's face,** beside IN on Rhythm's jack row, at 11 HP (C2's
   placement, item 5 and DESIGN.md's "C2, a reading"). The ⚠ in item 2 of the note above is
   answered: Kenny was asked, and REST does not follow later.
2. **O55 (8): a mono cable into IN reaches output 1 only,** the other fifteen at 0 V, as VCV
   Fundamental's Split does (R158). Issue 259 asks the same kind of question of Rhythm's own
   inputs (a one-channel cable into SOUNDS IN reaches sound 1 only today); this ruling is
   consistent with that behaviour and rules nothing for 259.
3. **Where it is built:** on the `expanders` branch (D180).

O55 has nothing open.

### D179 — An idea: the effect sends as an addressed splitter, an 11 HP expander, send n where key n stands
**2026-12-04 · proposed, an idea · not ruled (drawn on the canvas's Expanders page for Kenny to rule) · extends D86 and D87 · O20's open half stays parked (D161 item 7) · opens O56 · the core does not change · nothing built by this entry · not ruled; parked, 2026-12-07 (below) · still parked later the same day, until Rack 3's expander API is known (below) · third pass the same day: a later third kind, parked until Rack 3 (below)**

Kenny, 2026-11-24 (D86): "almost like an addressable sequential splitter". The splitter
exists: FX SEND's sixteen channels on one cable (D87, built by D88). This idea only unspools
it into numbered mono jacks beside Rhythm. It is drawn so the other sets can be judged
beside it, not to be built now. Boards: SdRack, SdStory, SdCabled (`#artboard-SdRack` and so
on); kept for comparison: SdNotChosenA, SdNotChosenC.

1. **The options drawn:**
   - **A. One kind with a menu** (D86 item 4): a neutral OUT and IN face, 11 HP, a window
     that says FX 1-16 or SOUNDS 1-16. It cannot print SEND and RETURN; the window is a new
     readout.
   - **B. A fixed FX panel,** 11 HP: FX over SEND 1-16 and RETURN 1-16, a 4 × 4 of each, send
     n where key n stands. The address reads by place, with nothing lit.
   - **C. One wide module with the sounds,** 38 HP, two rows of sixteen. Against D86 item 3
     and D76.
2. **The designer's recommendation: B,** as an idea for later. It keeps Rhythm's words and the
   standard plate. A is kept on the canvas because D86 item 4 still recommends it.
3. **What it carries: reading (a),** the dry bus addressed, as built. Send n is FX SEND's
   channel n, `5 V × bus × g[n]`, before any effect and before the volume, ramped over about
   2 ms while effect n is heard, so one send is non-zero at a time. Returns 1 to 16 are one
   mono sum into FX RETURN's channel 17, before the volume (D87, D88 item 11): sixteen for short
   cables, not sixteen returns. Reading (b), our own effect n's wet sound, would be core work
   and a new audio layout, and 9 to 12, the repeats, have none; it is not drawn.
4. **The face** (SdRack). 55.88 mm. Columns at x 11.14, 22.34, 33.54, 44.74; sends at y 20.45,
   34.45, 48.45, 62.45 on the standard 11.2 × 14 plates sharing edges; returns at y 80.2,
   93.05, 105.9, 118.75, 12.85 apart (the face's tightest is 12.8, D138). Lettering 2.6 mm.
   Ecru and ground only. Rows follow the keys' order, not their level; levelling them as
   BrRack does would put the returns above, y 5 to 45 ⚠. Port order: SEND 1-16, then RETURN
   1-16.
5. **Latency** (Rack 2; R18, R157): a 16-channel effect on Rhythm's own FX SEND and FX RETURN,
   2 samples (first notch beside the dry 12 kHz at 48 kHz); out by the splitter and back into
   Rhythm's FX RETURN, 3 (8 kHz) ⚠; out and back through the splitter, 4 (6 kHz) ⚠. In place of
   the dry, nothing combs. In Rack 3 (R60) every way is a loop and takes a block.
6. **Not on the face: the plate twill.** Plate n wearing key n's twill while effect n is heard
   would make the panel 12 HP and need a light a plate, against Loom rule 1. Offered to Kenny
   as a question; the designer's: no.
7. **Where it meets the other sets.** It asks for Rhythm's right edge, which the editor also
   asks for (D176 item 4); if the editor holds it, this needs the editor on the left (D176's
   G) or the editor to pass messages on. It is an expander, where the breakout and the
   arrangement are cabled: a cabled form (SdCabled) needs FX SEND in and a sum out, about
   13 HP ⚠, and sets ROUTE by being patched. It assumes a third kind; D176 recommends two, with
   its 13 HP kind placed on FX instead.
8. **Engine questions, none decided:** reading (a) or (b); whether a patched splitter counts as
   FX SEND patched, so ROUTE 1 and 4 and the menu's settings apply (D88 item 9; needs the
   expander API; SdStory's open row draws no: all sixteen at 0 V); whether Rhythm's FX RETURN
   and the splitter's returns, both patched, are summed; the twill would read
   `PI_VIEW_HEARD`, which the face already reads.
9. **Parked.** Issues 13, 14 and 18 are parked by D161 item 7, O20's open half with them.
   Whether this drawing counts as "Kenny asks" is Kenny's. The designer's recommendation: keep
   it parked; the boards stay as ideas. Rack only: the page has no outside effect (D69), the
   terminal one mix and no jacks. Any build changes `manual/rhythm.md` ("Patch 3", "The
   jacks") and `CHANGELOG.md` (D175).

⚠ Every mm and every sample count is arithmetic, not through `make_panel.py --check` or a
Rack run. With every jack cabled, the cables cross the numbers to their right; only the left
column's stay clear. R60 is forum posts.

**Not ruled; parked, 2026-12-07.** Kenny ruled the designs only where D176's and D177's notes
of that day say. Of this entry, only item 9's question is answered: this drawing is not "Kenny
asks", and issue 13 and O20's open half stay parked (D176, "Ruled 2026-12-07", item 1; O56 (1)).
D176's ruling keeps Rhythm's right edge for the sends (its item 2), which item 7 above asked
for; whether they are built, and in what form, is not ruled. The rest of O56 stays open.

**Later the same day, 2026-12-07 (Kenny;** D176's note "Ruled 2026-12-07, later the same day").
Issue 13 is no longer parked, but as the voice breakout (D178), not as this idea: the effect
sends stay parked until Rack 3's expander API is known (R60), and O20's open half with them.
Rhythm's right edge stays kept for them.

**Ruled 2026-12-07, third pass (Kenny, in an interview;** D176's note of that name). Confirmed:
the sends, if ever built, are a later third kind beside the editor and the breakout, parked
until Rack 3. O56 stays open and parked with them; none of its rows is ruled.

### D180 — The expander builds live on one branch, `expanders`, until Rhythm is in the VCV Library; main stays releasable for the alphas
**2026-12-07 · ruled (Kenny, in an interview, the third pass recorded in D176) · applies to issues 5, 13 and 18 (D176 to D178) · amends D176's later note, item 1, only in where the builds happen · opens O57 · nothing built by this entry**

Kenny: "I don't want this affecting our alpha releases. So all expander work will remain in
separate branch for now until we are in the Rack store."

1. **One long-lived branch, `expanders`,** created from main when Kenny says go on the first
   build. *(Issue 18, named below, is parked again: D187.)* Every build for issues 5 (the editor on every host: Rack, the page and the
   terminal), 13 (the breakout) and 18 (the neighbour connection) happens there. It has one
   draft pull request to main.
2. **main stays releasable for the alpha releases.** Nothing from `expanders` reaches a release
   until the branch merges.
3. **It merges into main only after Rhythm is listed in the VCV Library.** Kenny wondered whether
   a listing in a terminal store should also be a condition and left it open (O57); until he
   rules, it is not a condition.
4. **How it is kept, under squash-only merging** (no branch stacked on another): main is merged
   into `expanders` regularly, a merge, never a rebase or a force-push. Each build is commits on
   `expanders`, or a short branch squash-merged into `expanders`, and is checked with `make
   verify` there. When the time comes, the whole branch lands on main as one squash merge.
5. **The designs stay on main:** D176 to D180, `docs/ENGINE.md` §22, `design/DESIGN.md`'s
   Expanders section and `docs/EXPANDERS.md`. They are design, not build, and change no release.

Why: the alphas ship from main; a half-built expander there would ship with them or hold them
back. Merging main in, rather than rebasing, keeps the branch's history and works with the
one merge strategy.

### D181 — The gate is passed for the terminal program; a `.deb` joins alpha.3, then crates.io; the terminal goes to WSL, Windows and macOS in that order
**2026-12-07 · ruled (Kenny, in an interview after the AUR was found closed to new accounts) · amends D162 item 2's order and its parking behind the gate, for the terminal program only · changes nothing for the Rack plugin, which goes to VCV by its own process (#53) · nothing built by this entry**

Kenny: "I think gate passed for terminal. I think add .deb to alpha 3." And on the ports: WSL,
then Windows, then macOS, from the options put to him.

1. **The gate (#53) is passed for the terminal program.** Teenage Engineering answered with a
   green light, and the terminal program needs nothing from VCV. It may be published to the
   channels below. The Rack plugin is not affected.
2. **A `.deb` for Ubuntu and Debian, attached to the release, from alpha.3 if it is ready**
   (#276, #273). It is built in CI and needs no account and nobody's approval. If it is not ready
   when the rest of alpha.3 is, it waits for the next alpha and does not hold the tag.
3. **crates.io after alpha.3, `cargo binstall` first** (#277): a crates.io page whose binstall
   metadata fetches the attested release file. A source build through `cargo install` is its
   own issue, done only if someone asks (D162's ⚠ on the core's static library stands).
4. **The AUR when it lets new accounts register** (#274): `pocket-instruments-bin`, pushed by
   hand. On 2026-12-07 registration was still closed, as it has been on and off since June
   2026's malicious-package incident (#274 has the sources).
5. **The terminal on other systems, in this order:** WSL, which may need only the Linux build
   and the `.deb`; then a native Windows build for Windows Terminal and PowerShell; then macOS,
   with a Homebrew tap. Kenny can test WSL and Windows on his Windows machine, and macOS on his
   M1. Each is its own issue (#278, #279, #280), and each says what a player would do differently, in the manual.

D162 item 2 ordered crates.io before the AUR and a `.deb` later, all behind the gate. This
entry moves the `.deb` first because the AUR is closed and a `.deb` needs nobody's approval.

### D182 — One version, `2.MINOR.REVISION`; every other number counts something else; a version that has reached players is never used again
**2026-12-07 · ruled (Kenny: "I just want to be clear and robust", after asking where 2.0.0 comes from and whether versions conflict) · writes down D150 item 2 and R88's rule in one place, `docs/RELEASING.md`'s "Versions" · adds rule 4 · opens issue 286 for the check · nothing built by this entry**

1. **One version** for the plugin and the terminal program, `2.MINOR.REVISION`, in
   `rack/plugin.json`, `term/Cargo.toml` and `term/Cargo.lock` (D150 item 2). Read on `main`
   this day: all three say `2.0.0`, and `release.sh versions` holds them together.
2. **MAJOR is Rack's** (R88, R123): 2 until we build for Rack 3. MINOR for what a player hears,
   sees or does differently; REVISION for fixes only (`CHANGELOG.md`).
3. **The other numbers are not versions of the product:** the tag's `-alpha.n`, the `.deb`'s
   `~alpha.n` (issue 285), the engine's ABI (19), the snapshot's and the beat file's format
   versions, and the internal crates' `0.1.0` (never published). None conflicts with the version.
4. **A version that has reached players is never used again.** Once a version is released
   without a suffix or listed in the VCV Library, the next one has a higher version, because
   Rack and the Library compare `rack/plugin.json`'s version and would never offer a build that
   reuses one. RELEASING.md keeps the last such version a channel, updated in the pull request
   that sends it. Issue 286 makes the release refuse a version that does not go up.

### D183 — A release is a draft first: the workflow checks the files it uploaded, then publishes; a dry run by hand does the same and deletes its draft
**2026-12-08 · ruled (Kenny, on issue 291) · supersedes D132's "not chosen: a draft left for Kenny to publish", for the reason below · `docs/RELEASING.md` · R169 · records the same day's four other rulings on issue 291 (below) · nothing built by this entry; the release workflow's part is issue 291's third pull request**

Issue 291 compared this repository with good practice in similar open-source projects. Kenny
ruled on its items the same day.

1. **Draft, verify, then publish.** On a tag, the release workflow creates the pre-release as a
   draft with every file attached, downloads the files from the draft, and checks their SHA-256
   sums against the `SHA256SUMS` the run wrote. Only then does it publish the draft, by itself:
   nobody presses a button. A file that does not match stops the run with the draft
   unpublished. The checks and attestations before the draft stay as they are (D150, D182).
2. **A dry run started by hand proves the new path.** Actions, Release, "Run workflow" makes a
   draft under the dry run's tag (`v<version>-dry-run`), downloads and checks its files the same
   way, and deletes the draft. It never publishes: the workflow already refuses to publish a tag
   ending `-dry-run` (D182, issue 286). **A pull request's dry run does not make a draft;** it
   stops before attesting, as today, so a pull request's token never needs to write a release.

**Why this supersedes D132.** D132 did not choose a draft because the tag is already Kenny's act,
and a draft would be one more step for him. Issue 291 asks for immutable releases (R169): once a
release is published, its files cannot be changed or deleted and its tag cannot be moved, and a
deleted release's tag name cannot be used again. A file that went up wrong could then never be
put right under that tag. So the check has to come before publication, and the draft is where it
can. The extra step is the workflow's, not Kenny's: the tag stays his only act, as D132 wanted.

**Immutable releases are turned on by Kenny after this is built,** in the repository's settings;
`gh api repos/kinggs/pocket-instruments/immutable-releases` then gives `enabled: true`. Until
then the draft and the check still run; they matter most once the setting is on.

**Kenny's other rulings on issue 291, the same day,** recorded here so their builds can cite
them:

3. **Supported versions:** `SECURITY.md` supports the newest release, test builds included, and
   `main`.
4. **Outside work is credited as issue 291 words it:** the author's commits keep their
   authorship through the squash (`Co-authored-by`), and the changelog and the release notes
   name them (`CONTRIBUTING.md`).
5. **The workflow files are linted,** by actionlint and zizmor, both pinned in `mise.toml`, in
   `make verify` and in CI. A finding is fixed in the workflow, or ignored once, with its reason,
   and listed for Kenny.
6. **A `.gitattributes`,** as issue 291's comment says: `* text=auto eol=lf` first, narrower
   rules below it. No tracked file's bytes may change.

⚠ Not ruled, and built round until Kenny says (the release workflow's build lists its readings):

- whether a dry run by hand attests its files. Today only a tag attests, and an attestation is
  kept by GitHub once made; the reading here is that a dry run still does not attest, and its
  draft is checked without one;
- whether a failed check on a tag deletes the draft or leaves it unpublished for Kenny to look
  at. Either way nothing is published; `docs/RELEASING.md` tells him to delete it before tagging
  again;
- that a draft's files can be replaced and a draft deleted with immutable releases on. R169's
  page does not say; the build tries it on a dry run.

Not chosen: publishing first and checking after (with immutable releases on, a wrong file could
not be replaced); a draft left for Kenny to publish by hand (D132's objection holds: one more
step, when the workflow can check the files better than an eye can); a draft on every pull
request's dry run (a pull request's token would need to write releases, and a fork's cannot).

### D184 — A dry run by hand attests nothing; a draft whose check failed stays, unpublished; a changelog line credits a contributor with ", thanks @login"
**2026-12-08 · ruled (Kenny, answering what D183's pull request left open; item 3's form chosen by the session at his word, "just choose a basic, simple structure", and his to overrule) · completes D183 items 2 and 4 · `docs/RELEASING.md`, `CONTRIBUTING.md`, `CHANGELOG.md`'s head · nothing built by this entry; items 1 and 2 are the release workflow's build (issue 291's third pull request)**

1. **A dry run started by hand does not attest its files,** as today. Only a tag attests. Why:
   GitHub keeps an attestation for good once it is made, so a dry run that attested would leave a
   lasting record for files that are never released. The dry run's draft is checked against its
   `SHA256SUMS` without one. This answers D183's first ⚠.
2. **When the check of a draft fails on a real tag, the workflow leaves the draft unpublished**
   and does not delete it: the draft is the evidence of what went wrong, for the maintainer to look
   at. Nothing is published either way. `docs/RELEASING.md` ("If it refuses") already tells the
   maintainer to delete a leftover draft before tagging again. A dry run's draft is still deleted at
   the end of the run, whether its check passed or failed (D183 item 2): a dry run proves the path,
   and its run log holds what failed. This answers D183's second ⚠.
3. **How a changelog line names an outside contributor.** The line ends as every line does, with
   its decision and pull request, and then `, thanks @login` inside the same brackets:

   ```
   - In Rack, the module's menu has a link to the manual (D175; #265, thanks @login).
   - The page no longer drops a key when two are pressed at once (#301, thanks @login).
   - The terminal draws its face on a 16-colour terminal (D170; #302, thanks @login and @other).
   ```

   `@login` is the contributor's GitHub login, so the release notes, which copy the lines as they
   stand (`.github/release.sh notes`), link it, and the release page lists them among its
   contributors. Two contributors are joined by "and"; three or more by commas and a final "and".
   The maintainer and an agent working for the maintainer are not thanked: the line credits work
   from outside. The `Co-authored-by` trailers of D183 item 4 stay as they are.

   Chosen by this session at Kenny's word "just choose a basic, simple structure", and his to
   overrule. Read against `.github/release.sh` this day: `notes` copies every line between the
   section's head and the next `## [` or link definition, and only a line that *starts* with
   `[` and has `]: ` is read as a link definition, so a line ending `thanks @login)` is copied
   whole. ⚠ That GitHub links an `@login` in release notes and lists the contributor is GitHub's
   behaviour, not tried here; in `CHANGELOG.md` itself, as a file, the login is plain text.

D183's third ⚠ (whether a draft's files can be replaced and a draft deleted with immutable
releases on) is not answered here: the build tries it on a dry run, as D183 says.

Not chosen: a dry run that attests (it would leave attestations for files never released, kept for
good); deleting a failed tag's draft (the evidence would go with it, and a failed release is rare
enough that one manual delete costs little); for item 3, a separate "Thanks" list at the foot of a
version's section (the credit would sit apart from the change it is for), a name in place of the
login (a login is unique and GitHub links it), and "by @login" (it reads as if the contributor
alone made a change the maintainer also reviewed and merged).

### D185 — The instrument page gets a start of a Content Security Policy, in a `<meta>` element, and stops there
**2026-12-08 · ruled in principle (Kenny: "I guess so? Let's add a start. I've fallen into deep CSP rabbit-holes in the past."); the policy below designed by the session, for Kenny to overrule · answers `SECURITY.md`'s ⚠ "whether one is wanted is not decided" · R21, R170 to R173 · nothing built by this entry; the build is its own pull request**

1. **Where it is set: a `<meta http-equiv="Content-Security-Policy">` in the page's `<head>`**,
   the first element after `<meta charset="utf-8">`. GitHub Pages cannot set response headers
   (R21), so a header is not open to us. A policy in a `<meta>` covers only what comes after it
   in the document (R170), which is why it goes first.
2. **What a `<meta>` policy cannot do, and we accept** (R170): `frame-ancestors` (another site may
   still frame the page), `report-uri` and reporting (a violation is seen only in the browser that
   met it), `sandbox`, and a report-only policy. None of them is worked round.
3. **The policy, exactly:**

   ```
   default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; object-src 'none'; base-uri 'self'
   ```

   Worked out from the code on `main` at `230abae`, not from a template:

   | Directive | Value | What needs it (file and line on `main`, 2026-12-08) |
   |---|---|---|
   | `default-src` | `'self'` | Every fetch the page makes is to its own folder or the repository's: `pi_core.wasm` (`web/rhythm.mjs` 185), `pi_beat.wasm` (1051), `../samples/tracks.txt` and `../samples/raw/*.s16` (156, 160), `../beats/` (1271, 1286), `version.txt` (1615); the stylesheet and the typeface (`web/rhythm.html` 41 and 42, `web/rhythm.css` 10); the icons and the manifest (`web/rhythm.html` 18 to 25). With no `connect-src`, `style-src`, `font-src`, `img-src`, `manifest-src`, `worker-src` or `media-src` of its own, each falls back to this. The page asks no third party for anything (`web/rhythm.html` 22 to 24) |
   | `script-src` | `'self'` | The module script (`web/rhythm.html` 275); the AudioWorklet's module, `ctx.audioWorklet.addModule("worklet.js")` (`web/rhythm.mjs` 189); `import("./play-auto.js")` under `?auto` (1627); the service worker, `navigator.serviceWorker.register("sw.js")` (1631; `worker-src` falls back to `script-src`). The page has no inline script and no `on…=` attribute |
   | `script-src` | `'wasm-unsafe-eval'` | The page compiles WebAssembly itself: `WebAssembly.instantiate` of `pi_core.wasm` for the weave (`web/rhythm.mjs` 746) and of `pi_beat.wasm` (1050); and the worklet, `new WebAssembly.Module(o.wasm)` (`web/worklet.js` 60). Without it WebAssembly is blocked (R171). Not `'unsafe-eval'`, which would also allow JavaScript's `eval` |
   | `object-src` | `'none'` | Nothing: the page has no `<object>` or `<embed>`. Stricter than `default-src`, so a plugin can never be loaded |
   | `base-uri` | `'self'` | Nothing: the page has no `<base>`. `default-src` does not cover it, and an injected `<base>` would move every relative address above |

   Not in it, and why: `'unsafe-inline'` for scripts (none is inline) or for styles (item 4);
   `blob:` (the one `blob:` address, the saved beat's download link, `web/rhythm.mjs` 1198, is a
   navigation, which no fetch directive governs; ⚠ item 6); `data:` (no `data:` address in the
   page or its stylesheet); `form-action` (the page has no form; the file picker,
   `<input type="file">`, submits nothing); `connect-src` for any other origin (the page fetches
   none; Share's link and the video links are navigations, by the player's tap).
4. **The four `style` attributes move out; the policy does not allow them.** The Keys sheet's
   function keys carry `style="--band: var(--madder)"` and three like it (`web/rhythm.html` 154
   and 155). Under `default-src 'self'` a style attribute is refused (R172), and the bands lose
   their colour, silently: tried, item 6. The build gives each a class in `web/rhythm.css` that
   sets `--band`, and removes the attributes. Why move, not allow: four attributes are a few lines
   of CSS, and `style-src 'unsafe-inline'` would allow every inline style an injection could add.
   **And `insetProbe.style.cssText = …`** (`web/rhythm.mjs` 524) becomes a class in `web/rhythm.css`
   too: MDN says a policy without `'unsafe-inline'` refuses `cssText` (R172), though neither
   Chromium nor Firefox did when tried (item 6), and the probe exists for the notched phones, so
   Safari, where it matters most and nothing here can try it, must not be the one that refuses.
   The other style changes in `web/rhythm.mjs` set a property through the element's `style` (`setProperty`
   at 118, 119 and 571; `.style.top`, `.width`, `.height` at 690, 698, 792 and 793), which no
   policy refuses (R172) and none did when tried.
5. **Which pages.** `web/rhythm.html` first and alone in this start. ⚠ The build's first
   question, with a recommended answer: leave the other pages without one for now. `index.html` (the
   site's front page) and `web/index.html` (a redirect) each have an inline `<style>`, and
   `web/index.html` an inline script; `web/listen.html` and `web/p4.html` are the listening and
   test pages, each with an inline module script, an inline `<style>` and a `style` attribute. Each
   would need its own policy or its inline parts moved out, for pages a player does not keep a beat
   on. A policy guards only its own page: these pages share the origin and its storage with the
   instrument (`SECURITY.md`), and a later decision may give them one. **A pull request's preview**,
   `https://kinggs.github.io/pocket-instruments/pr-<n>/web/rhythm.html`, is the same origin as
   `main`'s page, so `'self'` covers it and it keeps working unchanged (tried as `/pr-1/`: item 6).
6. **What was tried for this design, outside the commit,** on 2026-12-08 in a scratch copy of
   `main` at `230abae` (`git archive`), with Chromium 158 and Firefox 161 headless (R173): the
   policy of item 3 in the copy's `web/rhythm.html`, a small classic script after it that sent each
   `securitypolicyviolation` event to the test server, and the copy's `web/play.mjs`, `web/hit.mjs`
   and `web/install.mjs` taught to print them. All three passed in every browser they run in: play's
   25 phases in each browser, hit's 1116 checks and 575 presses with a notch, install's 45 checks
   (the service worker, the manifest, offline play, and a `/pr-1/` copy). The only violations were
   the four `style` attributes of item 4, in every load, in both browsers (`style-src-attr`). None
   for the worklet, either `.wasm`, the service worker, the manifest, the typeface, the samples, the
   bank or `cssText`. **Planted:** the same policy without `'wasm-unsafe-eval'` built, loaded, and
   both browsers reported `script-src` `wasm-eval` refused at `web/rhythm.mjs` 746; play failed
   ("the page did not finish within two minutes", and its phases empty). ⚠ Not tried: the Save
   button's `blob:` download, which `?auto` does not press; whether the worklet's own compile is
   held to the page's policy (the page's compile failed first, so the plant did not reach it); any
   Safari.
7. **How the build proves it.** `make verify` runs the page in headless Chromium and Firefox
   (`make play`); the build adds a check that fails on any Content Security Policy violation in
   either browser, the ones met while the HTML is parsed included, and plants one (a `style`
   attribute put back, or `'wasm-unsafe-eval'` taken out) to show the check names it. ⚠ How the
   check sees violations is the build's choice, with a recommended answer: the test harness
   reads each browser's console (Chromium's `--enable-logging=stderr`; Firefox's
   `devtools.console.stdout.content`), so the page ships nothing for the test. A listener in
   `web/play-auto.js` would miss those reported before it loads. Neither way was tried here. The
   Save button's download is pressed once by hand in each browser before the pull request.
8. **Where this start stops.** Deliberately left out, so nobody widens it without a new decision:
   nonces and hashes (there is no inline script or style to allow); Trusted Types
   (`require-trusted-types-for`; the page writes `innerHTML` from its own constants, `web/rhythm.mjs`
   99, 116 and 127, and a beat's name only as text); reporting (a `<meta>` cannot, item 2);
   a header-based policy, a proxy or a CDN in front of Pages; `frame-ancestors` and clickjacking
   defences; `upgrade-insecure-requests` (Pages serves HTTPS and the page fetches nothing else);
   the other pages (item 5); and a policy for the service worker's own scope (`web/sw.js` is served
   with no header and a `<meta>` cannot reach it). A change to the policy string is a new decision.
   A new fetch, script or asset that needs a wider policy says so in its own design.

Not chosen: no policy (Kenny asked for a start); `style-src 'self' 'unsafe-inline'` to keep the
four `style` attributes (simpler by four lines, and it allows every injected style); a strict
nonce-based policy (a nonce needs a server to make one for each response, and Pages serves the
same bytes to everyone); `'unsafe-eval'` in place of `'wasm-unsafe-eval'` (it also allows
JavaScript's `eval`); listing each directive by hand (`img-src 'self'; font-src 'self'; …`):
longer, says the same as `default-src 'self'`, and a new kind of file would fail in a way the
fallback does not.

### D186 — One release dry run by hand a release, not two; the one on the changelog branch stays, and its files are the ones played
**2026-12-09 · ruled in part (Kenny, 2026-12-08, while cutting alpha.3: "one per release is fine") and proposed in the rest (O58): which run stays, recommended by the session that wrote this entry, for Kenny to rule by merging its pull request or to amend · issue 305 · changes `docs/RELEASING.md`'s checklist (D150, accepted in D152), steps 1 and 2 · changes nothing of D183 or D184 and nothing in the workflow, which allows any number of dry runs by hand · nothing built by this entry · item 2 ruled 2026-12-09: Kenny merged pull request 310, as recommended (O58)**

Until this entry the checklist asked for two dry runs by hand a release, about 13 minutes each
(issue 305): step 1's on the commit that is played, before the changelog commit, and step 2's on
the changelog branch, which shows the notes as the tag will publish them. For alpha.3 a third ran
on the merged commit, `7dfa67d` (run 48032549341), whose tree was the changelog branch's:
`git diff --stat 8a1351a 7dfa67d` names no file.

1. **Ruled: one dry run by hand a release.** A pull request's own dry run (one that touches the
   release's files, D183 item 2) is not counted: it runs by itself and makes no draft.
2. **Proposed: the one that stays is step 2's, on the changelog branch,** run while the branch is
   up to date with `main`. Step 1's goes, and the step that plays the files moves into step 2 and
   plays that run's. Why, each read against the workflow and the document on 2026-12-09:
   - **Its notes are the tag's.** With Unreleased empty, `release.sh dry-section` gives the new
     version's section and `release.sh notes` makes the notes from it as on the tag. Only the last
     line differs, which `release.yml` adds and which names the commit and the run, and the
     draft's title.
   - **Its files are the ones played:** the plugin and `Showcase.vcv` from its artifacts, the
     terminal program from its `pocket-instruments-terminal`, and the page from the pull request's
     preview, whose line under the credits names the branch's commit (`pages.yml` makes one for
     every pull request not from a fork). A change of version is in the files played, where step
     1's run came before it.
   - **The merged commit is the same tree, but only when the branch is up to date with `main`.** A
     squash merge puts the branch's change on `main` as `main` then is. The repository's ruleset
     does not require a branch to be up to date before it merges (its required check is not
     strict; `gh ruleset check main`, read 2026-12-09), so if `main` moved after the dry run the
     merged tree holds that move too. So the checklist asks for the branch up to date before the
     dry run and again before the merge; if `main` has moved, the branch is updated and the dry run
     runs again. After the merge `git diff --stat <the run's commit> origin/main` names no file,
     and a run on the merged commit would show nothing new, as alpha.3's third showed.
   - The tree is the same, not the bytes: the tag's files carry the tag's version and the merged
     commit's hash (`--version`, Rack's `Build <commit>`), the dry run's carry `-dry-run` and the
     branch's commit.
3. **What still holds the merged commit:** `main`'s own Test and Pages runs, green for that
   commit. The Rack plugin workflow runs on a push to `main` only when a Rack path changes
   (`rack.yml`'s `paths`): a test build's changelog commit changes none, and none ran on
   alpha.3's `7dfa67d` (read 2026-12-09); a new version's `rack/plugin.json` does run it, and it
   must be green too. Either way the tag's own run builds and checks every file again from the
   merged commit before it publishes (`build` calls `rack.yml`; then `terminal-check`,
   `deb-check` and the draft's check, D183), so a fault there is refused, not published.

Not chosen: keeping step 1's run, on the played commit (it comes before the changelog commit, so
its notes are Unreleased's under "unreleased: a dry run", and a change of version comes after
it); a run on the merged commit in place of the branch's (a fault in the notes would be found
after the merge, when only another pull request can mend it, and the branch's run already gives
the same tree); keeping two (Kenny's ruling).

**Ruled 2026-12-09.** Kenny merged pull request 310, which added this entry, so item 2 stands
as recommended and O58 is answered: the release's one dry run by hand is the changelog branch's,
and its files are the ones played. The same day Kenny said: "I don't have a particularly strong
viewpoint on which dry run we use. I just want simple, clean, efficient processes." What is
above is the entry as it was written; where it says "proposed", read "ruled". First used for
`v2.0.0-alpha.4`.

### D187 — Issue 18 is not the editor's: it goes back to parked; the editor finds Rhythm with Rack's own expander pointer, and reads the whole grid through one locked read in Rhythm
**2026-12-29 · items 1 and 2 ruled, item 3 the session's method at Kenny's word (Kenny, told of both faults: "Just fix both of your problems") and Kenny's to overrule · corrects D176's note "Ruled 2026-12-07, later the same day", item 1, D177's note of that name and D180 item 1, where they name issue 18 · completes D177's third pass, item 1 (O54 (2)) · issues 5 and 18 · the core does not change · nothing built by this entry**

Two faults in what was written on 2026-12-07, found on 2026-12-29 by reading issue 18 and
`rack/src/Rhythm.cpp` before the editor's build:

1. **Issue 18 was reopened for a reason that is not its own.** D176's later note took "the
   neighbour connection" to mean how the editor finds Rhythm. Issue 18 is D40 item 1 and D41:
   vendoring `sst-rackhelpers` (R37), so that a right-click "connect to" on Rhythm's AUDIO makes
   cables to other makers' modules. The editor moves no audio and needs none of it. **Issue 18 is
   parked again** (issue 133), back when Kenny asks. The builds are issue 5, then issue 13, each
   when Kenny says go; the `expanders` branch holds those two.
2. **How the editor finds Rhythm needs no library.** Rack 2 keeps a pointer to the touching module
   on each side (`Module::rightExpander.module`, `engine/Module.hpp`). The editor is on Rhythm's
   left, so it reads its own right one and checks that the module's model is Rhythm. This is part
   of issue 5.
3. **How the editor gets the whole grid.** D177's third pass has the editor read only through
   Rhythm's widget. The widget holds the view (`viewOut`), which carries the chosen sound's row
   only. The other fifteen rows are in the snapshot, `saved`, a `pi::Latest` with one reader, and
   the save path (`currentSnapshot()`) is that reader. So:
   - **Rhythm gets one function that copies the newest snapshot out,** under a `std::mutex` held
     only for `saved.latest()` and the copy. The save path, the self-tests' threads and the widget
     all read `saved` through it, so there is one reader at a time, whatever thread each is on.
   - **The audio thread never takes that lock.** It publishes as today, so its work does not grow.
   - **The widget never calls `currentSnapshot()`,** which can wait 50 ms for a save. It takes the
     last one published, up to 250 ms old (E2, as ruled).
   - The chosen row and the playhead come from the view the widget already keeps. The editor does
     not call `viewOut.take()`.

   Why a lock, when Rack's saves appear to be on the drawing thread already: in Rack 2.6.6's source
   the periodic autosave is called from `Scene::step` (R177), so there the widget and the autosave
   cannot overlap. But the self-tests read from threads of their own, and Rack as a plugin inside a
   DAW is closed source, so which thread saves there is not known ⚠. The lock makes that not matter.

Not chosen: a second `Latest` for the editor (O54 (2) (a), passed over by the ruling: more work on
the audio thread); relying on the autosave's thread alone (true of the source read, not known in a
DAW).

⚠ Not built and not run. The build tests it: the race harness covers `pi::Latest` today, so a
second locked reader belongs in it.

### D188 — A slider's movement is recorded into the steps: hold write and move it while the beat plays, for the chosen sound, on the steps that are on
**2026-12-29 · items 1 to 6 decided (Kenny, interviewed for issue 315; he then tried the gesture on his PO-12 the same day: R178) · items 7 to 11 the design session's readings, proposed, Kenny's to overrule (O59) · takes "holding write and moving a slider to record movement as it plays" out of D75 item 3's "later"; the other two gestures there stay with issue 15 · D74 item 2's second way, with D75's values · issue 315 · nothing built by this entry**

How we got here: Kenny built a sixteen-bar beat by hand on the page and found that every
changing value meant taking a step off and putting it back. He asked for "automation like you
would in a DAW ... as the thing is playing", recorded "a bit like you do the effects". The
hardware has it (R23, R53), D75 item 3 had put it off "once the simple rule has been played",
and on 2026-12-29 he played it on his own unit (R178) and asked for the design. The engine's
side is `ENGINE.md` §20, "designed 2026-12-29".

1. **The gesture is the hardware's: while the beat plays, hold write and move slider A or B.**
   (Kenny chose it over sound + a slider and function + a slider.)
2. **It records for one sound, the chosen one.** Kenny: "you will obviously have to do this per
   voice"; on the PO-12, "I can record different modulation / changes for 1 and 3".
3. **Into the pattern that is playing,** as the effects are. Kenny: "save it to the current
   pattern that's playing ... quite similar to how the effects work at the moment".
4. **Only steps that are on take a value.** A step that is off is left as it is.
5. **Stepped is enough:** one A and one B a step, read when the sound is hit, sixteen values a
   bar. No curve inside a note, and D56 stands.
6. **Undone by recording over it.** There is no clear gesture.
7. **Each slider is recorded on its own, from its first move while write is down until write
   comes up.** The first half is the hardware's (R178: a knob left alone is not recorded, and
   write held with no knob touched changes nothing). ⚠ The second half is a reading: a slider
   that has moved and then rests goes on writing its resting value to the steps that arrive.
   It is what makes item 6 work with one nudge and a held key; the PO-12 was not watched for it.
   *(Amended 2026-12-29 by D193: a slider that is dragged stops being recorded when it is let
   go.)*
8. **Written at the step boundary, as the lane is** (D66): the step that arrives takes the
   value and is heard with it on that pass. ⚠ So the step already playing when the slider first
   moves is not rewritten. True of the hardware's effects; not looked at for its knobs.
9. **Write mode is as it was once a hold has recorded.** On the PO-12 it was off before and
   "still off" after (R178). Write still flips on the press, and the first recorded move puts it
   back: D133 item 6's rule for a copy, and its bit. ⚠ This is not the mechanism the interview's
   option described ("write would toggle only on a short tap that used nothing, the way bpm
   tells a tap from a hold"). The player sees the same once a slider has moved; the difference
   is that write mode shows flipped between the press and the first move. Chosen because no
   existing press changes meaning and no fixture moves.
10. **Only while playing.** Stopped, write held and a slider moved is what it is today. ⚠ Not
    tried on the PO-12.
11. **Nothing new in the view, the snapshot, the beat file or the commands,** and ⚠ no new ABI
    number. The second mark already steps with what each hit used, so a recording shows as it
    plays back. Rack's A IN and B IN are not recorded.

Not chosen: sound or function as the key (item 1); every sound with a step there, or every
step on or off (items 2 and 4); a smooth lane a note bends along, which is a new lane, a new
snapshot version and a new read on the sound path (item 5); a clear gesture, as fx alone
clears the lane (item 6); both sliders recorded as soon as write is held (item 7: not the
hardware, and it would freeze a step's other value by surprise); a write key that acts on
release (item 9: every write press in every fixture and host would change meaning);
recording what A IN or B IN bring (item 11: the input is read only on a hit, and a recorded
cable is a patch's job).

For Kenny (O59): items 7 to 11 as read; whether the display should say a slider is being
recorded, which needs a view field and so an ABI number; and how a terminal with no key-up
holds write (proposed: Shift+`p` latches it).

⚠ Not built and not run. The build works its fixture by hand first (`ENGINE.md` §20, "Proven
when built by").

### D189 — The bank has nine beats: Kenny's Psy Roller and Slow Bloom, after the seven
**2026-12-29 · ruled (Kenny, asking for the decision and the files in one pull request; item 3 the same day, on the measured peak) · item 4 accepted for now, a stand-in ⚠ · changes D141 item 1's count and its "not chosen: more beats"; the rest of D141, and D142's default, stand · `docs/BANK.md` · issue 318 · built in the same pull request; no file of the engine changes**

1. **Two beats are added after the seven, in this order: Psy Roller** (145 bpm, eight patterns)
   **and Slow Bloom** (124 bpm, swing 6, eight patterns), each chained into sixteen bars. Kenny
   wrote both on the page on 2026-12-10. They are the project's own patterns, and their credit is
   the bank's: `Pocket Instruments contributors, 2026; CC0`. The files are Kenny's links written
   out by `beat/beat.mjs pack`, with that credit put in and no step, slider, tempo or swing
   changed; the one other change is item 3's.
2. **What this changes in D141, and why.** Item 1 there has seven beats and its "not chosen" says
   seven already cover the feels issue 134 lists, "Kenny's ear decides whether any goes or
   comes". Kenny's ear has: two come and none goes. The order of the seven and the first line
   of `bank.txt`, the beat a new player opens on, do not move. Nine is one over the "four to
   eight" of D131 item 3, which this ruling widens.
3. **Slow Bloom ships at `volume 11`.** Kenny, 2026-12-29: "yes, let's do volume eleven in the
   file." As its link carried it, at `volume 12`, its mix peaked at 1.028 (48 kHz; 1.007 at
   44.1 kHz, 1.022 at 96 kHz), on step 13 of bar 11 alone, and the bank's test holds every
   file's peak under 1. At 11 it peaks at 0.864 (0.846, 0.859), about 1.5 dB quieter throughout,
   and fires the same steps. D168 item 3 is the precedent: the Amen's level was set by its
   `volume` line too. ⚠ Nobody had heard it at 11 when this was ruled.
4. **The terminal's list of the bank runs on into a second column** where it has more beats than
   rows: `:bank` in the pocket size, and the colon's `b` at both sizes (`docs/TERMINAL.md`).
   Kenny, 2026-12-29: "whatever you recommend, I'm happy with for now." So ⚠ it is a stand-in,
   not a ruled look.

Not chosen: a bank test that lets a peak pass 1, since the hosts bend what does (the bar would
move for one step of one beat); Psy Roller alone, a bank of eight.

### D190 — The pattern editor on every host: beside the instrument where there is room, in the keys' place where there is not; its cells are pressed; a step turned on while stopped is heard
**2026-12-29 · ruled (Kenny, on the design canvas: boards RuledEd and PropEdE) · issue 322, part of issue 5 · amends D177 (direction A; the ruling's item 3 (10); items 6 and 8) and D155 item 3 · builds on D75 and D188 · opens O60, what the ruling leaves to be designed · nothing built by this entry**

Kenny looked again at the editor's phone and terminal (D177), was shown four options (PropEdA to
PropEdD), and set two rules: it is the pattern or the keys, never both, and the sliders stay. The
board drawn from them, E, was ruled the same day. The record is
[RuledEd](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-RuledEd), the drawing
[PropEdE](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#artboard-PropEdE), layout 1, on the
canvas's page [The editor: every host](https://claude.ai/artifact/Rswd7LH4BPVAPzA5r1AbxK#page-editor).
Issue 322 carries the same eight items; where the two differ, both are given and marked ⚠.

1. **Its name is pattern.** The keys show one sound; the pattern shows all sixteen.
2. **Where there is room, the pattern sits beside the whole instrument,** as in Rack, so both are
   used at once: a desktop page's window, and a terminal large enough.
3. **Where there is not, it is the pattern or the keys, never both.** On a phone the pattern takes
   the sixteen keys' square. The display, both sliders and all seven function keys stay where they
   are.
4. **On the phone, layout 1:** all 256 cells in that square, a cell 21 px (3.5 mm ⚠). If thumbs miss
   too often in use, layout 2 is the fallback: 8 sounds by 8 steps at 45 px, the whole pattern small
   in the display. It is not built now.
5. **The sliders are always in reach where a step is written.** A step keeps A and B as they stand
   (D75). In Rack, Rhythm's own sliders govern what the expander writes.
6. **A cell is pressed:** a tap on the phone, a mouse click on the page, a click in Rack. It sets or
   clears the step, and its row becomes the chosen sound (E7, `ENGINE.md` §22).
7. **A step you can hear.** With the beat stopped, a step turned on plays its sound once at the
   sliders' positions: by a cell, and by a grid key with write on. Playing, it is silent. Turning a
   step off is silent. *(Amended the same day by D195: stopped, turning a step off is heard too.)*
8. **The swap on the phone is one tap on the display.** The canvas adds that this is "accepted as a
   first answer". ⚠ **The backquote key** (left of `1`) as the swap on a keyboard: the canvas records
   it as "not answered"; issue 322 says "build it, Kenny tests it". Both are recorded here and
   neither is chosen (O60 (7)).

**What this amends.** The older entries stand as written, each with a pointer here.

- **D177, direction A, "the grid is for seeing"** (its ruling's item 1): cells are pressed on the
  phone and on the page, not in Rack alone.
- **D177's ruling, item 3 (10),** the phone's sheet over the keys: replaced by items 3 and 4 above.
- **D177 item 6:** the page's cells are targets under a mouse.
- **D177 item 8:** a terminal large enough shows the pattern beside the instrument, not over it.
- **D155 item 3:** the pattern's cells on a phone are under its 48 px floor. Every other target
  keeps it.

**What does not change:** the Rack expander, on Rhythm's left, and how it reads and writes (D176,
D177, D187); the page's panel in a window 1280 px wide or more, and its Patterns menu row; another
pattern is shown, not edited (E1); chains are appended on the instrument (E5); a cell's lights
(D177 item 3).

**Not ruled here:** how item 7 is made in the engine, the terminal's sizes and its swap, where
duplicate, copy to, the chain and the slots go on a phone, and the rest of O60. Issue 322's step 1
proposes, Kenny rules, and a design entry of its own follows before any build. Until then the
engine does what `ENGINE.md` says today: a grid key with write on makes no sound (§13). *(The same
day: item 7's engine half is designed, D191; not built.)*

Not chosen: A, the display turns over; B, the sheet with the chosen row in the hand; C, the pattern
under the keys, where the sliders and function keys are; D, turn the phone (PropEdA to PropEdD);
and of E, layout 3, the pattern with the phone on its side.

⚠ Every size is arithmetic from the drawing; nothing was tried on a phone. ⚠ Item 7 is believed to
depart from the PO-12, whose write presses are thought to be silent; nobody has checked it on the
unit.

### D191 — A step written while stopped is heard: the key's rule in the core, on main; a cell's three commands; what stopped means
**2026-12-29 · items 1 and 2 decided (Kenny, on the canvas, D190 item 7, and answering the coordinating session's questions on issue 322 the same day) · item 3 Kenny's answer as that session read it ⚠ · items 4 to 9 the design session's readings, proposed, Kenny's to overrule (O61) · changes §13's row "write is on" · issue 322 · nothing built by this entry**

D190 item 7 asks that a step turned on while the beat is stopped be heard. Today a grid key with
write on is silent (§13). The engine's side is `ENGINE.md` §13, "designed 2026-12-29".

1. **The rule goes ahead:** stopped, with write on, a grid key that turns a step on also plays the
   chosen sound once. ~~Turning a step off is silent;~~ *(superseded the same day by D195: it is
   heard too)* playing, both are silent.
2. **It may depart from the PO-12, and that is accepted.** Kenny: "we understand this may depart from"
   the PO-12, and "we are bringing in a whole grid, which is obviously not in there", so "deviating
   from the workflow a little bit, so be it". ⚠ What the unit does is not checked: the guides say a
   key in write mode enters or removes a step and not whether it sounds (R26, R28).
3. **The key's rule is built on main, the cells on `expanders`.** The rule is Rhythm's own on every
   host, not an expander's, so D180's branch is not its place. ⚠ Asked where to build it, Kenny
   answered "Sure, go for it. I'm happy with"; the coordinating session read that as yes to its
   recommendation, main. Kenny can correct it on the pull request that adds this entry.
4. **The hit is a `FIRE`,** sent through the function every press already uses: one trigger, at the
   sound's own A and B, after the step is written and keeps those values. In Rack it therefore goes
   out of SOUNDS TRIG and takes a patched A IN or B IN, as a tap does.
5. **A cell sends what the key does:** `STEP` 1, `KEEP`, and stopped, `FIRE`; to clear, `STEP` 0
   alone. This is enough for a cell on the row already chosen.
6. **⚠ It is not enough for a cell on another row,** whose sound must become the chosen one (D190
   item 6). The only way to choose a sound is sound + its key (E7), and that plays the sound, playing
   or stopped, and also when the cell clears a step. D190 item 7 says those are silent. Not decided
   here: O61 (1). Nothing in items 1 to 5 waits on it.
7. **Stopped means not playing:** the play flag (the view's flag 0) is off. In Rack on an external
   clock, a module whose play is on and whose clock has stopped counts as playing, and a written step
   is silent.
8. **⚠ No new ABI number** for the key's rule: no command, layout or field moves, as with D120, D168
   and D188 item 11.
9. **Three existing fixtures move,** because they write steps while stopped:
   `keeps-what-it-was-written-with`, `patterns-choose-and-play` and `patterns-copy-and-clear`. Their
   new lines are worked by hand in §13. No render file should move.

**The order of the builds,** the coordinating session's, accepted by Kenny ("I'm happy with your
sequencing"), all three hosts wanted: the page and the phone, then the terminal, then Rack, with
something to try after each. Rack's part first needs issue 5's module (20 HP, on Rhythm's left: D177,
D187), which does not exist yet; it is built on `expanders`.

**Where the departures from the PO-12 are kept.** Kenny asked for them in one place. D22 already keeps
a list, `docs/WORKFLOW.md`, "Deliberate differences from the hardware"; it now opens with a short
list of the departures in how Rhythm is played, each with its decision, and the README links to it.
One list, so two copies cannot disagree. ⚠ Kenny named the README first and a third place that the
dictation lost, read as the manual. The manual says only what the instrument does today, so a
departure goes there when it is built.

Not chosen: the host sends the `FIRE` for a grid key too (four hosts would each hold the rule, and D51
puts what a press means in the core); a step heard while playing as well (D190 item 7 rules it out);
stopped read from the clock's edges (`ext` is also 0 before the first edge and in a pause, so a step
would be heard or silent by the clock's luck).

⚠ Not built. The rule was tried in a scratch copy, which is not kept, to check the hand-worked lines.

### D192 — On the page, resting the mouse on a control shows its computer key, in the browser's own hint
**2026-12-29 · ruled (Kenny: "can we have the keyboard shortcut show when I hover over a button? It'll help me a lot."); items 2 to 4 are the build's readings, for Kenny to overrule · item 1's look is a stand-in ⚠ · builds on D28, D116 and D119 · issue 328 · R180 · built in the same pull request; no file of the engine, Rack or the terminal changes**

1. **The hint is the browser's own** (`title`), in the browser's type and after the browser's
   delay: `keyboard: q` on key 5, `keyboard: 7` on `sound`. ⚠ A stand-in until Kenny rules a
   look on the design canvas.
2. **What has one:** the sixteen grid keys and the seven function keys (`play` names both of
   its keys, `o or space`); each slider (`t up, g down`; `y up, h down`); `menu`, which no key
   presses, names the two sheets a key opens (`m for Sounds, ? for Keys`); in the menu, `Keys`
   (`?`); and the buttons `esc` stands for. The tempo, swing and volume keys press no one
   control, so nothing shows them: they stay in the Keys sheet.
3. **It is written from the page's own key map,** so a key that moves takes its hint with it. The
   letters are a US keyboard's, as the manual's are. ⚠ On another layout the letter printed on
   the key can differ (the keys are read by place).
4. **Only a mouse or a pen brings it up.** The `title` is put on when one arrives and taken off
   when a finger does, because holding a key is how the instrument is played by touch. Each
   button a key presses also carries `aria-keyshortcuts`. No control's accessible name changes;
   under a mouse the hint is its description.

Not chosen: a drawn hint, or the letter printed on each key (each is a look); hints always there
(a long press could then bring one up on a phone); a list of hints beside the key map (the two
would drift apart). Rack and the terminal are not changed.

### D193 — A dragged slider is recorded until it is let go; write stays down, and the next drag records again
**2026-12-29 · items 1 and 2 decided (Kenny, after playing pull request 319's build with a mouse) · items 3 to 9 the design session's readings, proposed, Kenny's to overrule (O62) · amends D188 item 7 and O59 (2) for a dragged slider; the rest of D188 stands · issue 324 · nothing built by this entry**

How we got here: Kenny latched `write` with a mouse and dragged a slider over a four-on-the-floor
pattern. The first pass responded "almost like when I'm loading in effects". But the slider went
on being recorded after it was let go, until the same pointer had travelled to `write`: "it just
gets a bit chaotic", and "this latch click makes it feel broken". D188 item 7 says a slider that
has moved goes on writing until write comes up. Two fingers end both at once; one pointer cannot.
The engine's side is `ENGINE.md` §20, "designed 2026-12-29 (later the same day)".

1. **Recorded while it is dragged.** Kenny: "we should just record the automation while the slider
   is being dragged. So the minute I stop dragging the slider, it should leave it".
2. **Write is left as it was.** Kenny: "but leave [write] still on if it was on" ("[write]" was
   unclear in the dictation and is a reading). Both meanings hold: a latched write stays latched,
   so the next drag records with no second click; and write mode is what it was before write went
   down, which D188 item 9 already does at the first move.
3. ⚠ **One rule for every drag:** a mouse or a finger, on the page or in Rack, write held or
   latched. Kenny spoke of a mouse. On a phone it means that lifting the finger from the slider
   ends the recording though the other finger still holds write.
4. ⚠ **The computer keys keep the built rule:** a slider moved by `t`, `g`, `y` or `h` is recorded
   until write comes up, on every host, so the terminal does not change. Kenny: "it's a lot easier
   with the keyboard shortcuts as there are today". A tap is also too short to be a drag: it often
   falls between two steps. The same goes in Rack for a value that no hand is holding (typed, the
   wheel, MIDI-Map, undo).
5. ⚠ **"Stop dragging" is letting go, not holding still.** A slider held still goes on being
   recorded at its resting value.
6. ⚠ **A recording is flattened by nudging the slider and keeping hold of it for the bar.** One
   nudge and a held write no longer does it with a mouse or a finger; it still does with the keys.
7. ⚠ **A drag that ends before the next step arrives records nothing.** It is what "the minute I
   stop" says; a quick flick between two kicks is lost.
8. ⚠ **The display is as built:** the `write` key stays lit while it is latched, and the word
   `write` goes at the first move if write mode was off.
9. ⚠ **The engine is told, by one new command, `PARAM_END`,** and the ABI number becomes the next
   free one. No fixture, trace or render file moves, since none holds the command.

**A departure from the PO-12, probably.** There Kenny held write and a "tiny nudge" of the knob
wrote over a recording, and "when I let go of write, they save that movement" (R178). That reads as
a recording that ends with write and not with the knob, and a knob cannot tell that it has been let
go. ⚠ Nobody has watched whether a resting knob goes on being recorded there; O59's look at the
PO-12 would settle it. Kenny accepts small departures and wants them in one list. Pull request 323
makes that list, in `docs/WORKFLOW.md`, "Deliberate differences from the hardware": this one belongs
on it, and is added once both are merged.

Not chosen: the latch letting go when the drag ends (issue 324's option 1: Kenny asked for write to
stay); Shift+drag as its own gesture (option 2: nothing is left for it to solve); the manual alone
(option 3); the host sending write up and down again at a drag's end, with no new command (each
press of write flips write mode, so the word would flash on after every drag and write mode would be
left flipped if no drag followed); a slider armed only by a move since the last step, with no new
command (a slow drag would skip the steps in which the hand paused, and a held slider could not
flatten a bar); the keys ending at their release (item 4); the end applying only to a latched write
(two rules for one drag, told apart by how write is down).

For Kenny (O62): items 3 to 9 as read.

⚠ Not built and not run. The worked table in `ENGINE.md` §20 is the build's first fixture.

### D194 — Each sound keeps its own slider positions: where the hand last left them while it was chosen
**2026-12-29 · items 1 and 2 decided (Kenny, on issue 337, after playing the main page and checking the PO-12) · items 3 to 9 the design session's readings, proposed, Kenny's to overrule (O63) · supersedes D75 item 1 and amends its item 4; amends what D188 does when a sound is chosen during a recording; D54's caps come back · a deliberate departure from the PO-12 (R181) · issue 337 · nothing built by this entry**

How we got here: Kenny recorded a slider's movement on the main page and heard it "to all sounds
instead of just the currently dialed in sound". The recording itself was the chosen sound's alone;
the other sounds followed the slider, because a move set it for all sixteen (D75). Kenny then tried
the PO-12 twice. Two sounds keep "completely different patterns of automation", and the knob is one
hand across the sounds: a new kick came out short because the knob had been turned for the hats
(R181). Kenny chose to differ on the second. The engine's side is `ENGINE.md` §20, "designed
2026-12-29 (later still)".

1. **A recorded movement belongs to one sound.** Kenny: "we need to save this automation per channel
   and not applied across them all."
2. **A sound remembers its own slider positions, the ones the hand last left while it was chosen.**
   Kenny: the PO-12 "can't remember knob positions ... it can't actually move them. Whereas we could
   remember our positions"; "I think it's more intuitive ... that it has a slider position per
   sound basically"; and, asked whether that is where the hand last left it and not what the sound was
   last written or recorded with: "yes, remember where my hand last left it. Lets go with this." So
   a move sets the chosen sound's slider and no other's, and item 1 follows from it.
3. ⚠ **Choosing a sound moves the caps to its positions,** on every host, unless a hand is on the
   slider. A sound never touched is at the middle, or where the beat put it.
4. ⚠ **A tap of a sound that is not chosen plays at that sound's own positions,** and still chooses
   nothing. This brings back what D75 was made to end: Kenny once "dragged a slider in Rack, tapped
   the kick and heard no change". Now the caps move on choosing, so what the slider belongs to can be
   seen.
5. ⚠ **A step that keeps no positions plays at its own sound's.** No beat sounds different when it is
   loaded. In a beat of the bank, a slider moved after the load now changes one sound.
6. ⚠ **Choosing another sound ends the recording until a slider is moved again,** though write stays
   down. Otherwise the new sound's steps would be written over by a slider nobody had moved.
7. ⚠ **Nothing new is saved and no number moves:** the snapshot and the beat file have held an A and
   a B for each sound all along, and there is no new command or view field, so no new ABI number.
8. ⚠ **In Rack, a value that only puts a slider back to where it was before the module moved it is not
   a move,** because MIDI-Map writes the controller's position again every 32 frames (R182). A IN and
   B IN are as they were.
9. ⚠ **No way to move a slider for all sixteen sounds at once.** Kenny: "Maybe there should be a way
   for making this work for all sounds, but I'm pretty sure we want it per sound." Left out until asked
   for.

**What stands of D75:** items 2 (a step keeps the positions it was written with: now the chosen
sound's), 3, 5, 6 and 7. Item 4's second mark stands; its cap now moves when a sound is chosen. D74
items 6 and 7, D76, D188 and D193 stand but for item 6 above.

Considered and not taken: **the narrower rule,** D75 as it is, with only a recording kept from the
other sounds: their steps would keep the position from before it, while taps and new steps took the
hand's. It is nearer the PO-12, and it was tried in a scratch copy and works, but one slider would
then stand for two positions, and Kenny ruled for a position a sound. Also not taken: remembering what
the sound was last written or recorded with (Kenny's answer in item 2; a rise recorded into sixteen
steps would leave the cap at whichever step came last); a tap that also chooses its sound (a player
tapping a beat would move the caps at every hit); the recording going on into the sound just chosen
(item 6).

For Kenny: O63, items 3 to 9 as read; O64, what the feature is called.

⚠ Not built. The rule was tried in a scratch copy, which is not kept, to check the hand-worked table
and to find which fixtures move.

### D195 — A step turned off while stopped is heard too: stopped, with write on, a grid key plays its sound
**2026-12-29 · item 1 decided (Kenny, after trying pull request 338's preview) · items 2 to 5 the design session's readings, proposed, Kenny's to overrule (O65) · supersedes "turning a step off is silent" in D191 item 1, and in D190 item 7, from which it came; the rest of D191 stands · issue 322 · built in the same pull request, 338**

Kenny tried D191's rule and said "Thanks, that works", and then: "similarly when we write, also make
the sound when I switch off the sound. So if I [press] one to start a kick, and I [press] one again to
put it off, it should sound again ... This is only while [write] is on and while we're not playing."
The words in brackets are the coordinating session's reading of the dictation.

**One pull request, not two.** A design change and its build were two pull requests by our rule
(D196, the same day, makes this case the rule). Kenny ruled that this one goes in with its build: "This is such a small change, the last one that I don't
think we need to design pull request first, please. Just like merge it into three three eight
directly." The order inside it is kept: this entry, then the lines worked by hand, then the code.

1. **Stopped, with write on, a grid key sounds whether it turns the step on or off.** Playing, it is
   silent both ways, as before. So it is one rule, not two: with write on, a grid key flips its step
   of the chosen sound, and while stopped it also plays that sound, as the sound's own key does with
   write off.
2. ⚠ **It sounds where the sliders are** (the sound's own A and B), as a tap and as the on-press do, not at the ones the
   step kept. The two differ only when a slider has moved since the step was written. Where the
   sliders are: you hear what the step would be if you pressed again. What the step kept: you hear what
   you are taking away. The first keeps the one rule, and taking a step off and putting it back is how its values are
   changed (D75 item 3), so the press says where the sliders are now.
3. ⚠ **In Rack the off-press is the on-press:** it goes out of SOUNDS TRIG and takes A IN and B IN. Play
   on with a dead clock still counts as playing, so it is silent (D191 items 4 and 7).
4. ⚠ **A cell turned off while stopped should be heard too.** Kenny spoke of the keys. The cell's
   command (O61 (1)) has a design of its own, which takes this up.
5. **One hand-worked fixture moves again,** `writes-are-heard-stopped`: 14 trace lines and 10 views
   become 17 and 11, one press added so that it can tell item 2's two answers apart. The three
   existing fixtures stay as D191 works them. ⚠ No new ABI number, as D191 item 8.

⚠ **A departure from the PO-12, perhaps.** What the unit does is not checked. The check D191 asks for now
has a second half: stopped, write on, press an empty step and listen, then press it again.

Not chosen: the kept values (item 2: a second way to be hit, for one press); a softer or shorter sound
for off, to tell it from on (the light says which; Kenny asked for the sound).

For Kenny (O65): items 2 to 4 as read. Merging pull request 338 accepts them.

### D196 — A small change of rule is one pull request with its build, and a build may start on a draft before its design merges
**2026-12-29 · asked for (Kenny, while trying the day's previews); the four tests and part 2's terms are the coordinating session's proposal: merging the pull request that adds this entry rules them, amending it rules otherwise · narrows "design before build, as two pull requests" (`CONTRIBUTING.md`), which stands for everything over the cutoff, the design still merging first · `AGENTS.md`, `docs/README.md`, the pull request template and the design issue form point to it · no code changes**

One decision in two parts: how fast a ruled change reaches a preview.

**Part 1. The cutoff: a small change of rule is one pull request with its build**

Kenny, dictated: "This is such a small change, the last one that I don't think we need to design
pull request first, please. Just like merge it into three three eight directly. I think overall we
should have some kind of a cutoff of complexity where we don't need a design pull request, please.
So maybe we need an update on our AGENTS.md, I'm not sure what's causing that to happen every time."

**What caused it:** the rule itself. `CONTRIBUTING.md` and `AGENTS.md` said two pull requests for
any change of behaviour, whatever its size.

**What it cost this day:** Kenny, trying a preview, asked that turning a step off while stopped
sound too. That reverses one line of D191 item 1. The coordinating session sent it to a design pull
request of its own first, so Kenny had to write a second time for a change already ruled.

A change of rule goes in the same pull request as its build when all four hold:

1. **Ruled in Kenny's words,** and the decision quotes them. An agent's reading of a silence is not
   a ruling.
2. **It amends a rule already designed,** and adds no feature, no command and no control.
3. **It moves no saved format and no contract:** no snapshot version, no beat file version, no ABI
   number, nothing in `core/include/pi_engine.h` or `beat/include/pi_beat.h`.
4. **The pull request names every fixture, view, pass bar and page check it moves,** with why.

Anything else, or anything in doubt, is two pull requests, and part 2 applies.

**What the cutoff still protects.** The saved formats and the contracts: players' beats and the
hosts depend on them, and a mistake there outlives the pull request. And that no agent decides
anything: with the ruling already given, a design pull request had nothing left to ask Kenny. The
record is as full as before, because the decision and the `docs/ENGINE.md` change are still written,
in their own commit before the code, and expected output is still worked by hand before the core
runs it.

**Read against this day's cases:** the step turned off that sounds (D195, in pull request 338) is
under it. D193's `PARAM_END` is over it, by tests 2 and 3: a new command and an ABI number.

**Part 2. Over the cutoff: a build may start on a draft while its design is open**

Kenny, dictated, on waiting for a design to merge and then for a build before there was a preview:
"This is onerous to go through the steps so slowly, and it uses up a lot of credits and a lot of my
time." Asked whether to add this part: "And yes, just add whatever you need to 340. I need to move a
little bit faster. So add it, fix the conflict, and let's move forward, please."

**Why:** nearly every reading Kenny ruled that day was one best judged by playing a preview. Waiting
for a design to merge before any build began put a merge and a wait between Kenny and each preview.

1. **The build's pull request stays a draft,** and is not merged, until its design is merged.
2. **It follows the design as written in the open design pull request, and decides nothing.** If
   Kenny changes the design after trying the preview, the design pull request changes first, or in
   the same sitting, and the build follows it.
3. **Expected output is still worked by hand** and committed before the code, and no trace or pass
   bar is edited to pass.
4. **The draft's description** puts the preview link first, and says which design pull request it
   builds.
5. **The build's branch is cut from `main`, not from the design's.** Merges are squashed, so a stacked
   branch conflicts with itself. The build carries no copy of the design's document changes, and
   merges `main` in once the design has merged.

Not chosen: a cutoff by size, in lines or files (a one-line change can move a saved format, and a
long one can move nothing); leaving "small" to the agent's judgement (it would be argued each time);
dropping the design pull request altogether (a new feature's readings are cheaper to overrule before
they are built).

### D198 — A cell of the pattern is pressed through one command, `CELL`: the core chooses its sound in silence, writes, and decides whether it is heard
**2026-12-29 · items 1 and 2 provisional (Kenny: "go with your recommendations"; to be judged on the preview) · items 3 to 7 the design session's readings, proposed, Kenny's to overrule (O66) · answers O61 (1) and (7); replaces D191 item 5 · builds on D190, D193, D194, D195 · issue 322 · nothing built by this entry**

Kenny, asked O61's two open questions: "I really don't have a strong view on that just yet. I feel we
need to try it out. So go with your recommendations, and then we'll just work this as we go on". So
items 1 and 2 are not a settled ruling: the preview decides. The rule is `ENGINE.md` §13, "designed
2026-12-29 (later the same day)".

1. **One new command, `CELL`: track and step.** The core chooses the row's sound without playing it,
   flips the step with the sound's own A and B, and decides "stopped" itself (O61 (1)).
2. **Pressing a cell does not let a latched `write` go,** so a player can drag, press cells and drag
   again under one latch (O61 (7)). ⚠ Read as true of every latch.
3. **Stopped, a cell is heard whether its step goes on or off,** as D195 has it for a key. Playing, it is
   silent.
4. ⚠ **A cell does the same whatever key is held,** `write`, `fx`, `pattern` and `bpm` included. It is not
   a grid key.
5. ⚠ **A cell on another row ends a slider's recording; one on the same row does not.** D194 says so of
   choosing a sound. It answers all three cases D193 left: a slider moved by the computer keys, a
   value in Rack that no hand holds, and a finger still on the slider on a phone.
6. ⚠ **The command carries the pattern on show,** and does nothing if that is not the active one. E1 says
   such a pattern is shown and not edited, and a chain can move on under the finger.
7. ⚠ **ABI 21 and command 36,** after `PARAM_END`'s 20 and 35 (pull request 336).

Not chosen: `STEP`, `KEEP` and `FIRE` from the host, D191 item 5 (three hosts would each hold the rule, from a
view already old, and the row still could not be chosen in silence); a command that only chooses a
sound, with the rest from the host (the same fault, one command further on); a cell that sets its
step on or off and not a flip (it would trust a drawing up to 250 ms old, and two quick taps would not
undo each other).

For Kenny (O66). ⚠ Not built and not run.

## Open

| ID | Question | Needs |
|---|---|---|
| O1 | ~~What do the front-face drawings of the design patents actually claim?~~ | Answered 2026-11-18: R4, R5, R6. Led to D20 |
| O2 | Will the VCV Library build or accept a plugin with Rust in it? | Watch Phona (R16a, R16b: not submitted yet, 2026-11-19). **Asked 2026-11-19:** the owner emailed support@vcvrack.com with four questions (can the Library build a Rust part; would prebuilt static libraries do; is macOS 10.12 a problem; is self-hosting the route) and P3's results. ~~No reply yet~~ **Answered 2026-11-23: R46.** The Library will not build it; it takes binary packages from an identity-verified author, by email. 10.12 is fine. Left: whether to ask VCV for the submission details (the owner's) |
| O3 | Is the name "Pocket Instruments" free, and is it too close to POCKET OPERATOR? | A register search; a decision on a family name. **The name chosen 2026-11-27: D127 item 3.** A first look found no such mark in WIPO's Global Brand Database (R85); the rest of the search stays open (issue 45) |
| O4 | ~~How does swing behave on an external clock?~~ | Answered 2026-11-19: D24 |
| O5 | ~~Saved state: one readable format shared by both hosts, or a versioned binary snapshot each host wraps?~~ | Answered 2026-11-19: D25 |
| O6 | EU and UK registered designs and marks | A search of EUIPO and UKIPO. **Marks, 2026-11-27:** POCKET OPERATOR is registered in the EU (018268254) and the UK (UK00918268254), classes 9 and 35 (R85). Designs not searched |
| O7 | ~~A lawyer's view of the mockup before public release~~ | **Answered 2026-11-27: D131 item 7** (none will be sought). Was: P9 |
| O8 | ~~Answered by D23.~~ The hardware is played with two fingers: hold a function key, press a grid key or turn a knob. A mouse has one pointer. How are combinations made in Rack? Proposed: a click on a function key latches it (it glows) until the next grid press or a second click; computer keys held while hovering also work. The phone browser has real multi-touch and needs neither | Session 1, with D22 in mind; try it at P8 |
| O11 | ~~On the hardware each grid key is its own sound in play mode (R26, R27). Sixteen tracks from the start, or four and twelve dead keys?~~ | Answered 2026-11-19: D30 |
| O12 | ~~Answered 2026-11-19: the owner is content with the textile theme ("I think"). It still goes to O7 and D19 at P9.~~ The chosen look, Loom, animates a loom weaving with a shuttle and thread. The original's protected display art (R6) shows a sewing machine and thread spools. Different drawing, neighbouring subject. Is a textile theme far enough away, or should the display's subject move? | The owner, before the look is built on; then O7 and D19 at P9 |
| O10 | Probability and a short length are not on the hardware. What gesture sets them without colliding with its combinations? | `WORKFLOW.md`, after the hardware hour. Not in the first build (D52). **Parked 2026-12-01: D161 item 7** (issue 17, listed in issue 133) |
| O13 | ~~Answered 2026-11-19 for now: D47.~~ Do the hats cut each other off, and which way? `VOICES.md` says the open hat (4) cuts the closed (3) "as a real hat does"; on a real hat it is the closed that cuts the open. The hardware's behaviour is not known. Built 2026-11-19 with neither cutting the other. Recommended: closed cuts open, as a kit does, then checked on the PO-12 (D29). Cost either way: a few lines in `Voices::trigger`; the sixteen-channel layout (D33) shows the cut in track 3's channel | The owner; the hardware when to hand |
| O14 | ~~Answered 2026-11-19, provisionally: D48.~~ The mix now passes 1: the four drums together peak at 2.1 (+6.6 dB, `harness/render-beat.json`). Where is it kept in bounds: a level and a limiter in the core, or each host saturating (D44's open item; `ENGINE.md` §10 put it "with the second voice")? Meanwhile the Rack Probe bends its output with tanh towards 10 V, so it can be heard; the browser page does nothing. Recommended: a fixed master level in the core (so a phone and Rack sound alike, D22) and each host saturating at its own ceiling. A limiter in the core would have to stay bit-identical (`+ − × ÷` only) | The owner, before the instrument's own output is built |
| O15 | ~~Effects (next: D65): what the PO-12's fx does (punch-in, layering, per sound), what our first fx in the core is, and how each sound reaches either the internal fx or a Rack effect, with fx triggers out per channel (one, or three, sends and returns?). The owner's brief is in `PLAN.md`, Session 15~~ | Answered 2026-11-23 by Session 15, as proposals: D66 (the lane), D67 (the first effects), D68 (Rack), D69 (the page). The owner accepts or overrules; the hardware checks are in `WORKFLOW.md` |
| O16 | ~~The owner's rulings on Session 15: D66 to D69 as proposed? In particular: effects always recorded, as the PO-12 (or only with write on); a switch a sound for "per channel"; three more jacks on the panel and the wordmark moved (or an expander); D70's breakout for MixMaster; D71, the grid's lights as the hardware has them~~ | Answered 2026-11-23: D72. (Was recommended: accept D66 to D69; D71 yes, as a small session before the weave; D70 after the effects) |
| O17 | ~~Sliders a step (D74): the design as proposed? The four CV jacks on an expander with D70's voice jacks, or a second jack row?~~ | Answered 2026-11-23: D75 (the simpler rule) and D76 (a second row on the panel) |
| O9 | ~~How do the three blocks stack on a phone, and does one instrument fill the screen or share it?~~ | Answered 2026-11-19: D36 |
| O18 | Session 18's rulings (D80): the eighteen items as built? And its three open points: the two-row panel judged with cables in; A OUT to A IN being one hit late; a marked repeat crossing the bus | The owner, in Rack. Recommended: accept the items; play the slider loop before ruling on the lateness. **Answered in part 2026-12-01: D161 item 4** (the eighteen items accepted as built). Open: the three points, in Rack (issue 129) |
| O19 | The weave's first attempt (Session 14, D84): does it read as a cloth being woven when it moves, on the phone and in Rack? D84's sixteen items as built? Above all item 8 (a diamond growing as its beat fills), item 9 (the jump a beat), item 11 (the flash's length) and item 14 (every cell a square) | The owner, watching it play: `web/rhythm.html` and the Rhythm module. `PLAN.md`, "After Session 14's first attempt", lists what to look at. When accepted, three views and their cells are committed as the picture to hold to (Session 14's fourth box) |
| O20 | Each effect to its own Rack module (D86): sixteen channels on FX SEND and FX RETURN first, then small breakouts, in place of one large expander? And a trigger in for each sound? | The owner, after trying D86 item 2's patch by hand. Recommended: yes to both. **Answered in part 2026-11-24: D87** (the sixteen channels, the return summed). Open: the breakouts and the trigger in. **Parked 2026-12-01: D161 item 7** (issue 13, listed in issue 133) |
| O21 | ~~Session 23's rulings (D88 items 4 to 12): as designed? Above all item 6 (the return before the volume), item 9 (the settings count only while FX SEND or FX RETURN is patched) and item 10 (nothing guards the comb) | The owner, in Rack, once Session 24 has built it. Recommended: accept; judge item 10 with a delay at half wet in each setting. **Built 2026-11-24 (Session 24):** ready to play; its Handover in `PLAN.md` has the steps and the builder's readings (⚠)~~ **Answered 2026-11-24: D89** |
| O22 | ~~Session 25's rulings (D91 items 1, 2 and 4 to 8): as designed? Above all item 2 (a second repeat looks back for itself, or keeps the step), item 5 (no tail on our delay) and item 7 (effect 3 rests off zero, so it thumps on silence) | The owner, by ear, once Session 26 has built it. Recommended: accept; judge item 7 on the phone and in Rack, where AUDIO carries the offset~~ **Answered 2026-11-24: D92** (accepted before the build; the ear may still overrule) |
| O23 | Session 27's rulings (D93): as designed? Above all item 1 (twelve keys on: is that what the PO-12's 13 does on other sounds?), item 4 (a shuffled note takes the sounding sound's sliders) and item 7 (the feedback stands still while nothing sounds, or rings on, or fades) | The owner. Recommended: accept, build (Session 28), then judge 7 by ear on a sparse beat and a busy one; take c settles item 1 (sound 8 should play as 4, and 15 as 11). **Built 2026-11-24 (Session 28)** as written, but item 5's gain, 2.24 → 2.05 by the comparison item 9 asked for (`ENGINE.md` §18): ready to hear; its Handover in `PLAN.md` has the steps **Take c read 2026-11-25 (R76): item 1 is not confirmed.** Sound 8 did not play as the map's sound 4, nor 15 as its 11; a take with every sound on its own step is asked for |
| O24 | ~~Session 22's proposals of 2026-11-25 (`ENGINE.md` §17 and §18, "proposed 2026-11-25"; R71 to R76): keep D90's rule for a repeat now that the PO-12's is known to be the mute (an empty step repeats as silence)? Leave 9 and 10 as our repeats, though the PO-12's are mutes? Design effect 1 as the sounds at a quarter of the rate? The sweeps at 6 steps round with new ends and peaks, and 5 at 210 Hz? The delay's line standing still in silence, as the PO-12's does?~~ | **Answered 2026-11-25: D95** (the repeat back to the hardware's rule; the rest as recommended). Was: The owner. Recommended: keep D90; leave 9 and 10; yes to a design session for 1; yes to the sweeps and 5 in one build session; no to the delay standing still. Nothing is built until ruled |
| O25 | Session 30's readings (D96 items 2 to 4; **item 2 answered the same day: D97**): ~~a replayed lane repeats its own first step, not the step the key came down on in the performance;~~ a second repeat inside a run holds its own key's step; `r` exact | The owner, by ear, on the phone or in Rack: punch 11 on a kick's step, let go, and hear the next pass. Recommended: accept until a take of a replayed repeat on the PO-12 says otherwise |
| O26 | ~~Session 31's rulings (D98): as designed? Above all item 3 (a sounding note changes speed on the frame 1 comes on and goes off), item 6 (a returned sound is left as it came), item 7 (VOICES carries the slowed sound), item 10 (how bright it is above 10 kHz) and item 9 (16 waits for a take)~~ | **Answered 2026-11-25: D104** (accepted before hearing; the ear may still overrule). Was: The owner, by ear, once Session 32 has built it. Recommended: accept; judge item 3 on a long tom or the tone with 1 punched mid-note **Built 2026-11-25 (Session 32)** as written: ready to hear; its Handover in `PLAN.md` has the steps and three readings (⚠), above all the cost (every playing case 3 to 5 ns a frame over the old build) |
| O27 | ~~The clock in Rack as designed (D100)? Above all item 2 (the first beat at a guess), item 4 (`--` on a stopped clock) and item 5 (`ext` in place of `bpm`)~~ | **Answered 2026-11-25: D104** (accepted before hearing; the ear may still overrule). Was: The owner, in Rack, once Session 34 has built it: Clocked at ×1 into CLOCK, the menu's "one edge a beat". Recommended: accept **Built 2026-11-25 (Session 34)** as written: ready to play; its Handover in `PLAN.md` has the steps and its readings (⚠), above all the play key on a beat clock (read as edges) **D101 built 2026-11-25 (Session 35):** play waits for the next edge, a pause is a first edge, a rate change carries the beat; its Handover in `PLAN.md` has a two-minute check **D103 built 2026-11-25 (Session 38):** a pause only against a measured period, so a clock that slows to under half its tempo is measured on its second slow edge; its Handover in `PLAN.md` has a one-minute check |
| O28 | ~~A sum that overflows gives a not-a-number whose bits no rule fixes: two sounds returned at 3e38 with an effect held make `∞ − ∞` in §18's mix, and Rust and WebAssembly both leave that NaN's sign open. So "the same bits on every host" (§11) does not hold for it. Found by Codex reading D105; older than it. Clamp what is returned (to ±10, say), make the mix's NaN a fixed one, or accept it as outside the contract?~~ | **Answered 2026-11-26: D109** (accepted as outside the contract; §11 says so). Was: The owner. Recommended: accept, and say so in §11: a returned sound of 3e38 is 3e39 V in Rack. D105's sessions keep the arithmetic's order, so they do not move it |
| O29 | May Pocket Operations' patterns be shipped inside the instrument? A bookseller's listing says CC BY; the author's own page refused the fetch, so its licence line is unread (2026-11-26) | The owner reads the licence on the page, or the author answers the note drafted in Session 43. Recommended: ship nothing until one of them says yes; credit and link either way |
| O30 | ~~Which instrument is second? The owner leans to the one on the table, a PO-133. That is the PO-33 K.O! in its Street Fighter edition, a sampler (`libpo` treats the two as one); the EP-133 K.O. II is a different, larger machine~~ | **Answered 2026-11-26: D111** (a sampler, named Sampler). Was: The owner, when patterns are done. Recommended: not yet; it changes no file's place (D110 item 4) |
| O31 | ~~Looking at the effects wipes them. Holding fx alone while playing empties each step that passes (D66 item 2), so a player who holds fx to see the effects on the keys (D112 item 2) clears the lane as they look. Say that the Shift latch is the safe way in (D78: latched, fx is down only while a grid key is), or give the view another way in?~~ | **Answered 2026-11-26: D119 item 4.** Was: The owner. Recommended: the latch, said in the helper and the footer, until playing it says otherwise |
| O32 | ~~What must the view carry for D112's lights: the core with write on, the fern core, the twill and the source marks? The design session logged it as new view bits, an ABI change with fixtures. ⚠ The logging session's reading of `ENGINE.md` §14: `fires` (bytes 32 to 47), `heard` (55), fx sounds (58) and `sampled` (18) are already there, and a firing is hidden with write on only by the host rule that reads flag 4; what the view lacks is which sounds come back by a cable and which effects are Rack's, and both are the Rack module's own knowledge. So it may be a change to §14's host rule and no new byte. D51 says the core decides what is lit~~ | **Answered 2026-11-26: D120.** No new byte and no ABI change: two rows of §14's table change (sound held, write off), and the hosts read the rest. Was: A design pass on §14 and §17, with the views worked by hand first. Issue 101, as its first part (D119). D119 item 7 adds the field while sound is held |
| O33 | ~~Effects in a terminal that reports no key-up. An effect is heard only while its key is down (D66 item 3), and a plain terminal cannot say when a key comes up (D117 item 4). Suggested by the design session, not drawn and not ruled: with fx latched, a tap starts the effect and a second tap stops it~~ | **Answered 2026-11-26: D119 item 5.** Was: The owner, with the terminal host's design pass |
| O34 | ~~Layout B (D114): 24 HP or 27 HP? By arithmetic from `design/make_panel.py`'s own clearances one row of ten fits at 24 HP, but the display narrows to about 88 mm and the weave cannot keep its 78 cells without a change in the core (§16). At 27 HP the display is about 103 mm, the weave keeps 78 cells and the groups stand about 7 mm apart. The tempo's column narrows to about 20 mm either way. ⚠ Nothing was run through `make_panel.py --check`~~ | **Answered 2026-11-26: D119 item 1.** Was: The owner. Recommended by the design session: 27 HP. `design/DESIGN.md`, "Layout B" |
| O35 | ~~Layout B's labels: a group's name over a short word (SOUNDS: TRIG, OUT, IN; SLIDER A: OUT, IN; SLIDER B: OUT, IN; FX: GATES, SEND, RETURN). That renames TRIGGERS, VOICES and RETURN on the panel. Keep the names there are, or take these? Port numbers do not change either way~~ | **Answered 2026-11-26: D119 item 2.** Was: The owner |
| O36 | ~~The new single-key shortcuts (D116 item 2: `t g y h`, `space`, `, .`, `< >`, `- =`, `m`, `?`, `esc`; in the terminal `:` and Ctrl+Q): each as proposed?~~ | **Answered 2026-11-26: D119 item 3.** Was: The owner, one by one. ⚠ First check each against what Rack and a browser already do with it |
| O37 | ~~The Rack plugin's slug: `PocketInstruments` as now, or `pocket-instruments` as the name is written everywhere else (D127 item 4)?~~ **Answered 2026-11-27: D128, `pocket-instruments`.** Once the VCV Library has it, it cannot change. Changing it means patches saved with the old slug no longer find the module; none is published | Kenny |
| O38 | ~~Patterns as designed (D133 to D135)? Above all: the sixteen in the engine and every host's room at 32 KiB (D133 item 1); the beat file read and written by one crate beside the core (D134 item 2); snapshot version 5 variable in length (D133 item 4); the view at 88 bytes (D133 item 5); the length each pattern's (D133 item 3); Shift keeping a latched pattern and latching write (D135); write mode put back after a copy (D133 item 6); the terminal's saved beat as text (D134 item 5). And the two lights R90 did not show: during a chain, and an empty chosen pattern~~ | **Answered 2026-11-27: D136** (all eight as recommended; the two lights at their defaults, ⚠). Was: Kenny. Recommended: accept as designed; the two lights at their defaults until Kenny's PO-12 shows them |
| O39 | ~~What D138 left open for Kenny (its items 4, 7 and 8; the jack, its place and the button were ruled the same day): PLAY in's one rule, a gate plays while high and a trigger under 10 ms toggles, with no menu; a finger on play wins; unpatching is not a stop; a cable patched while high starts a stopped module; and the warning about a clock that saves its running state. The build follows them until he rules~~ | **Answered 2026-12-01: D161 item 4** (accepted as designed and built). Was: Kenny, in Rack once built. Recommended: accept as designed |
| O40 | ~~What D140 to D142 propose for the agent's command, the bank and the default, most consequential first: (1) a new player on every host opens on the Amen Break, and what is relied on to ship it (a rhythm written out from public notation on our own sounds, credited, no recording; R97 notes who owned the track's copyright; no legal conclusion), with no licence word in its credit until ruled; (2) the command is `node beat/beat.mjs` over the committed `.wasm`, not a terminal subcommand; (3) what Rack takes is the `.beat` file through its beat menu, not a `.vcv`; (4) the bank lives in `beats/`, ordered by `beats/bank.txt` whose first line is the default, carried by each host and read by `pib_read` at run time; (5) which of the seven beats stay, by ear; (6) the empty instrument: Rack's Initialize stays empty, Empty on the page, `:new` in the terminal; (7) a load keeps the replaced beat once (page storage, Rack's undo, `rhythm.previous.beat`), and the terminal's words `:bank`, `:bank <n>`; (8) the Amen's readings: ghosts as short snares, the ride on the closed hat, the crash on the cymbal, tempo 136, and two effect 4 throws in the reference patch's four bars~~ | **Answered 2026-11-30: D147** (accepted as proposed; items 5 and 8 his ear may still overrule; `docs/BANK.md`'s seven built readings stay open). Was: Kenny, by ear for (5) and (8). Recommended: accept as proposed. The builds (issues 163, 164 and 165) follow the proposals until he rules |
| O41 | ~~What D143 to D146 propose for the link and for issue 22, most consequential first: (1) opening a link on the page asks first when the player has a beat of their own, and opens the whole beat, keeping theirs as Your last beat; a new player is not asked (D144; the alternatives: the link's patterns into free patterns, or one chosen pattern); (2) the link is the beat file's text as a zlib stream in base64url in the fragment, `#beat=rhythm.1.`, with its own form number beside the beat's version, and one codec in the beat crate (D143); (3) every beat makes a link, with a warning over 2 000 characters (the bank's are 301 to 480, the worst 17 574), and the reader's caps (D143 item 5); (4) the Share control beside `?`, its picture by platform, the page's own address in its links; Copy and Paste beat link in Rack (the words: Kenny asked "Import Link"); `:link` and `:open` in the terminal; `pack --link` (D145); (5) issue 22: a transfer format is not Teenage Engineering material but what it carries can be; `libpo` only ever ported with credit, never linked; not now (D146); (6) the ⚠ readings: direction-changing characters in a name; Your last beat holding one beat~~ | **Answered 2026-11-30: D147** (accepted as proposed; the words say a link is the whole beat, all its patterns; item 6's readings and the page's own address stay open). Was: Kenny. Recommended: accept as proposed; build the link (`docs/LINK.md`) before the offline shell, install and landscape, which are separate issues |
| O42 | ~~Effect 3, tamed (D149): which of A (half dry, `bus + 0.5 × (today − bus)`), B (rests on zero, `floor(4.6 × bus + 0.5) / 4.6`), C (twelve levels) or A and B together, or another mix than 0.5? Listen in `target/crush-compare/`, files 0 to 4~~ | **Answered 2026-11-30: D149** (B, rests on zero, by ear). Was: Kenny, by ear. Recommended: A. The build follows the pick; nothing moves until he picks |
| O43 | ~~How releases are made (D150): one version for the plugin and the terminal; the terminal program for Linux x64 in the release, built in the Ubuntu 16.04 image; `CHANGELOG.md` in Keep a Changelog's form and notes made from it; the install words held once; the page's version as `main`; the first pre-release after D148's five and D149's crush are built; Kenny alone pushes the tag~~ | **Answered 2026-11-30: D152** (accepted as proposed). Was: Kenny. Recommended: accept as proposed; then the build issues in its pull request |
| O44 | The Amen's swing in the reference patch, on the external clock (found while building D151, 2026-11-30): swing applies (9 ticks of a step, 12.0 ms at the LFO's 117 bpm), and MELODY never drifts from DRUMS, but swing goes by the grid's parity (§5, D24) and on edges the play key sends `PLAY 1` alone (§13), so with no RESET wired which steps swing depends on how many clock edges a module has counted since the patch loaded. Tried in a headless Rack: of eight starts without RESET, two swung steps 2, 4 … 16 as written and six swung steps 1, 3 … 15, as each start's edge parity fell (the kick on 1, the backbeats, the ride, the pedal hat 12 ms late, the ghosts on time, and DRUMS's downbeat 12 ms behind MELODY's note on step 1). With Push's TRIG into both RESET ins, every start swung as written. Which: (a) Push's TRIG into both RESET ins (Kenny's own idea of 2026-11-30, taken out then as not needed; it is needed for swing); (b) no swing in the patch (DRUMS's snapshot with swing 0, a stated change on top of the file, like the lanes); (c) swing on MELODY too (does not fix the phase: both would swing the wrong steps together); (d) a design change, so that play on edges starts on an even grid step (an engine change, its own design pull request) | Kenny. Recommended: (a) now, as it changes no engine and no file; (d) asked as a design issue for every Rack player with a swung beat on an external clock. **(a) applied in the patch 2026-11-30** (pull request 194), on Kenny's own words of that day ("Alternatively we could send the 'trigger' input from Play to the resets?"); still open for his ruling, and (d) is the real fix for any player with an outside clock and swing, who has no such cable (issue 196). **Since D153 (2026-11-30, #198)** option (d) is built: a start begins the swing with step 1 on every clock (§5), so the patch's RESET cables are belt and braces, harmless (a reset's first step is unswung too) and no longer needed for swing. Kenny rules whether they stay, as ENGINE.md §19 says |
| O45 | ~~What D156 to D159 propose so that D155's four rulings can be built, most consequential first: (1) the weave's colour is drawn in the core from two new view fields, the view 96 bytes and the ABI 17 (D156 items 1 and 3); (2) the terminal's colon keeps its command line and gains the list, a row's letter showing its row at once and Enter asked only for what changes something (D157 items 7 to 9); (3) the sideways layout is chosen by what fits: a key at least nine tenths of the upright one, the lower function keys down to 48 px beside a notch, a desktop window not grown (D158 items 5 to 8); (4) network first for the offline shell, the typeface served from `web/`, `web/index.html` sending on to the instrument (D158 items 2 to 4); (5) one colour a quarter, drums, metal, hands and noise, tones in that order, and the four families as the board groups them (D156 items 2 and 4); (6) on the phone Settings holds reduced motion only, and the two videos are links with one line above them (D157 items 3 and 4); (7) with no colour the weave shows the ring and not the family (D156 item 9); (8) `design/tui/` frozen, and whether it is deleted (D159)~~ | **Answered 2026-12-01: D160** (accepted as proposed, but `design/tui/` is deleted, not frozen; his eye and ear may still overrule). Was: Kenny; by eye and ear for (5), on a phone for (3). Recommended: accept as proposed. The builds (issues 175, 178, 7 and the two opened from them) follow the proposals until he rules **D157 items 1 to 6 built 2026-12-01 (issue 178, pull request 208):** the phone's menu as written, Settings with reduced motion only and the two videos as links out; `web/hit.mjs` holds every target to 48 by 48 px and the page to no scroll at 390 by 844 and 360 by 640. Its readings (⚠): the `fx` and `write` blocks sit beside the menu target, each 62 px wide, because they do not fit under it (asked in issue 207); a sheet's head has a second 48 px key back to the list; nothing is tried on a phone. **D156 built 2026-12-01 (issue 175, pull request 209):** the view at 96 bytes and ABI 17 as written, the four families one table in `core/src/weave.rs`, the core drawing the colour and each painter gaining sky and fern; measured, a frame of `pi_process` pays nothing beyond `make pairs`' spread (beat 15.5 ns before and after). Its readings (⚠): stopped, the newest quarter's ring reads thread, as §16's "nibble 0 is zero unless flag 3" says; an effect heard is sampled on each frame with a command or a tick, as the core reads the effect it sounds; nothing is seen by Kenny |
| O46 | ~~What D164 proposes for the terminal host against Scarlett TUI (issue 217; `docs/TERMINAL-HOMEWORK.md`), most consequential first: (1) keep truecolour and Loom, with no 16-colour theme, and `--no-color` as the mode that follows the terminal's theme; (2) keep our own cell drawing, no Ratatui; (3) one table for the one-key shortcuts and the colon's commands, the hold, tap and latch rules staying code; (4) the kept pictures drawn from the grid in a test, the gate failing on a stale one; (5) no `--json` from the terminal program; (6) offer Scarlett TUI a panic hook now and the held-key work as a recipe. And item 1's reading: should a terminal without truecolour, or `TERM=dumb`, get the no-colour screen?~~ | **Answered 2026-12-01: D165** (all six as recommended; yes to the no-colour screen for a terminal without truecolour or `TERM=dumb`). Was: Kenny. Recommended: accept as proposed. Then the two build issues and the Scarlett TUI issue drafted in the pull request are opened; nothing is built before he rules |
| O47 | ~~How the terminal host tells there is no truecolour (D166; issue 231; `docs/TERMINAL.md`, "A terminal without truecolour"), most consequential first: (1) the guess is `COLORTERM` alone, `truecolor` or `24bit`, and no colour otherwise, so ssh from foot shows no colour until forced; (2) `TERM` unset, empty or `dumb` is no colour above every option and the file; (3) the guess takes the default's place after `NO_COLOR` in D125 item 6's order, and its words on the launcher and the `t` row are `COLORTERM`, `no COLORTERM; --color forces it` and `TERM=dumb`; (4) `--color` and `--colour` force truecolour beside `colour = true`, refused with `--no-color`~~ | **Answered 2026-12-01: Kenny merged pull request 233** (D166 accepted as proposed, all four). Was: Kenny. Recommended: accept as proposed. **Built 2026-12-01 (issue 231)** |
| O48 | ~~The output cap (D169; issue 235; `docs/OUTPUT-CAP.md`): (1) the core caps nothing, D48 stands and is no longer provisional, volume 12 being the answer; or a cap in the core: B (the mix × 0.5), C1 (the core's own soft clip), C2 (a knee at 0.5) or D (a slow limiter)? (2) the terminal bends with tanh as the page does, in place of its hard clip? Listen in `target/cap-compare/` (`node harness/cap-compare.mjs` makes it), in D169's order~~ | **Answered 2026-12-02: D169** (yes to both: no cap in the core, and the terminal's bend, issue 241). Was: Kenny, by ear. Recommended: yes to both: keep D48, and the terminal's bend as its own small build |
| O49 | ~~The terminal's weave (D170), most consequential first: (1) the hatch a fern `╱` over the whole character, on the louder of its two cells, so a note beside it keeps its colour; (2) with no colour, three levels by a cell's colour, a faint cell one quadrant of its half (`▘`, `▗`, `▚`). Look at `design/term/term-weave-colour-step13.ans` and its `-no-color` twin (`cat` in a truecolour terminal)~~ | **Answered 2026-12-02: D170 ruled as proposed** (Kenny, on the two step-13 pictures: "Looks good to me."). Was: Kenny, by eye. Recommended: accept as built |
| O50 | What D172 fills in for effects 15 and 16, most consequential first: (1) 15 read by the step, five values, A by up to 6 semitones on the tones and B a quarter turn on (item 7), or a free wave, or other depths; (2) 16 no louder than dry, where the PO-12's is 8.7 dB louder (item 5); (3) 16's wave one step round, following the tempo, from the top (item 4); (4) 15 moving taps and leaving the slider outputs alone (item 8); (5) Rack's default ticks (item 11) | Kenny, by ear, once both are built; and the take of issue 12, which may retune either |
| O51 | ~~Does the instrument's name, Rhythm, keep the charter's promise 2 (their names are never in ours; D174)? Teenage Engineering sell the PO-12 as "PO-12 rhythm" (R156), and VCV's ethics guidelines name a product's "model name" (R1). An everyday word, and their model's name. Their answer of 2026-12-04 was about the project under that name and raised nothing about it (R149): a fact, not a ruling~~ | **Answered 2026-12-04: D174, "Ruled 2026-12-04"** (the name stays; promise 2 names their brand and model names and says why Rhythm is kept). Was: Kenny: keep the name and say why, or rename. Recommended: keep it |
| O52 | What D175 proposes for the manual, most consequential first: ~~(1) its path, `manual/rhythm.md`, a file an instrument, against `docs/MANUAL.md` (item 7); (2) where `manualUrl` points until the site page exists: the Markdown on GitHub's `main`, and whether the plugin's entry, the module's or both carry it; (3) whether the module's menu and tooltips take the panel's jack words in place of RETURN, A IN, B IN, Triggers and Voices (item 9);~~ (4) the manual's words, by reading it: the quick start, and what it says is ours and what is not built; (5) the one missing picture, the numbered panel (item 8); (6) added 2026-12-04, from the Rack section's timing: should a CLOCK edge inside the 1 ms after a RESET play step 1, where today step 1 waits for the next edge; (7) added the same day: with sounds ticked in the menu, should a one-channel cable into `SOUNDS` `IN`, `SLIDER A` `IN` or `SLIDER B` `IN` reach every ticked sound, where today every ticked sound but sound 1 reads 0 V | Kenny, by reading `manual/rhythm.md`. **(1) to (3) answered 2026-12-04, as recommended** (D175, "Ruled, 2026-12-04"). Recommended: (5) made by `rack/weave-shot.sh`'s kind of script in the build; (6) yes, as its own design issue: a clock that sends its reset with its first edge is common, and today Rhythm runs a step behind it; (7) yes, as its own design issue, for ticked sounds only: VCV's rule copies one channel to every channel (R157), and one LFO could then move several sounds; "As the cable carries" stays sound 1 alone, or a mono drum into `SOUNDS` `IN` would replace all sixteen |
| O53 | ~~What D176 proposes for the extensions beside Rhythm in Rack, most consequential first: (1) which module touches Rhythm's right edge, and may anything sit on its left: the editor on the left and the sends on the right (G), or the editor on the right (F), where the sends then fail; (2) how many kinds: two (the editor, one breakout kind), three (the editor, the 11 HP breakout and the sends) or one (a 39 HP module); (3) the breakout an expander that mirrors jacks (D86 item 4) or a cabled module (E); (4) D33 on a cable, one ruling with O55 (2); (5) whether this drawing counts as "Kenny asks" for issues 13, 14 and 18 (D161 item 7); (6) two-digit numbers on every extension face at 2.6 mm or 3.2 mm~~ | Kenny, on the canvas's Expanders page (Ar1, Ar2, Ar3). **(1) and (5) answered 2026-12-07** (D176, "Ruled 2026-12-07"): the editor on Rhythm's left (G), the right edge left for the sends; ~~this drawing is not "Kenny asks", so issues 13, 14 and 18 stay parked; designs ruled, none built~~. **(5) re-answered and (2), (3), (4), (6) answered later the same day** (D176, "Ruled 2026-12-07, later the same day"): (5) "Kenny asks" for issues 13 and 18, not 14, the builds (issue 5, then 13) each starting when Kenny says go; (4) by O55 (2), (b) with (d) opt-in; (6) 3.2 mm; (2) two kinds and (3) cabled first, ⚠ inferred from the breakout ruling, Kenny to confirm on the pull request. Nothing left but that confirmation. **Confirmed in a third pass the same day** (D176, "Ruled 2026-12-07, third pass"): (2) two kinds and (3) the breakout cabled, the sends a later third kind parked until Rack 3. **Nothing open.** Recommended (the designer's): (1) the editor on the left (G), though the editor's and the breakout's designers lean right; (2) two kinds (E); (3) cabled first; (4) no separate recommendation; (5) not until Kenny says so; (6) none: nothing is redrawn until Kenny rules |
| O54 | ~~What D177 proposes for the row and chain editor (issue 5), most consequential first: (1) A, B or C; (2) Rack: how the editor reads Rhythm, (a) a second `Latest`, (b) expander messages or (c) through Rhythm's widget only, and its side (O53 (1)); (3) E1, editing a pattern that is not active; (4) E2, the grid from the snapshot or a new view field; (5) E7, a tab sends a finger nobody pressed (D51), and choosing a row always chooses that sound; (6) E6, a Rack cell's edit `STEP` alone or `STEP` with `KEEP`; (7) E3, duplicate as COPY into the lowest unused slot, a host rule; (8) E5, chain editing; (9) the page's instrument off centre while the panel is open (D158 item 8); (10) the phone, A its own screen or B a sheet; (11) a ninth menu row "Patterns", amending D155 item 3 and D157 item 13; (12) the terminal's overlay from `: r`; (13) whether this task is D161 item 3's choice of what follows alpha.2; and the smaller ones on EdStates: a slot pressed while stopped, an empty pattern, the name in the head, probability and keeps, the phone's seeing-only slots~~ | Kenny, on EdRack, EdPage, EdPhone and EdStates. **Answered 2026-12-07, as recommended** (D177, "Ruled 2026-12-07"): (1) A; (3) to (10) and (12); the name and probability and keeps; the side by O53 (1), the left; (13) by D176's ruling, ~~not the next build~~ **re-answered later the same day: it is D161 item 3's choice, issue 5 the first of the next builds, when Kenny says go** (D177, "Ruled 2026-12-07, later the same day"). Left: (2), (11), and a slot pressed while stopped, an empty pattern, the phone's seeing-only slots. **Answered in a third pass the same day** (D177, "Ruled 2026-12-07, third pass"): (2) (c), through Rhythm's widget on the drawing thread ⚠ outside Rack's documented API; (11) yes, a ninth row "Patterns"; the three smaller states the build proposes, following Rhythm's existing behaviour, marked ⚠ in its pull request, and Kenny rules them on its preview. **Nothing open.** Recommended (the designer's): (1) A; (2) no recommendation for the read; (3) none in the first build, other patterns shown, not edited; (4) the snapshot, a view field when issue 15 is built; (5) yes to both; (6) `STEP` with `KEEP`, as a finger in write mode; (7) yes, a used slot needing a second press; (8) append only, as today; (9) yes, only while open; (10) B; (11) and (13) for Kenny; (12) yes, after Rack and the page; no name in the head; probability and keeps not shown (O10 stays parked) |
| O55 | ~~What D178 proposes for the voice breakout (issue 13), most consequential first: (1) A, B or C; (2) D33 against D86 item 4: does a patched breakout jack leave the mix, and where: (b) a plain mirror, (d) REST cabled back, opt-in, or (e) zero sent back inside the breakout; one ruling with O53 (4); (3) ins as well (13 HP, D176's E) or outs only (11 HP); (4) whether this drawing counts as "Kenny asks" for issues 13 and 14 (D161 item 7); (5) 11 HP with jacks at the keys' rows, or a narrower face; (6) the numbers at 3.2 mm (O53 (6)); (7) a triggers kind (D86 item 5) dropped, or a 16-channel trigger input on Rhythm planned; (8) a mono cable into IN: output 1 only, or copied to all sixteen; (9) the word POLY~~ | Kenny, on BrRack, BrPatch and BrStack. **(4) answered 2026-12-07** (D176, "Ruled 2026-12-07", item 1): ~~not "Kenny asks"; issues 13 and 14 stay parked~~. **Answered later the same day, as recommended** (D178, "Ruled 2026-12-07, later the same day"): (1) C; (2) (b) now with (d) REST cabled back as the opt-in, also O53 (4) (⚠ whether REST is on the first face, to confirm); (3) and (5) 11 HP, outs only; (4) re-answered: "Kenny asks" for 13 (the second of the next builds, when Kenny says go), not 14; (6) 3.2 mm, also O53 (6); (7) dropped for now; (9) POLY. Left: (8), with no recommendation. **Answered in a third pass the same day** (D178, "Ruled 2026-12-07, third pass"): (8) output 1 only, as Fundamental's Split (R158); and the ⚠ on (2) answered, REST on the first face beside IN, 11 HP. **Nothing open.** Recommended (the designer's): (1) C; (2) (b) now with (d) opt-in; D176's designer makes no separate recommendation, though its E draws (e); (3) none over D176's; (4) not yet; (5) 11 HP; (7) drop it for now; (9) POLY |
| O56 | What D179 offers as an idea for the effect sends, most consequential first: ~~(1) whether this drawing counts as "Kenny asks" for issue 13 (D161 item 7), or it waits for Rack 3;~~ (2) an expander or a cabled module (R60), and a third kind or D176's one kind placed on FX (O53 (2)); ~~(3) which module touches Rhythm's right edge (O53 (1));~~ (4) B, a fixed FX panel, or A, one kind with a menu; (5) returns on the face (11 HP) or sends only (7 HP); (6) reading (a), the dry bus addressed, or (b), each effect's wet sound; (7) whether a patched splitter sets ROUTE, and whether two patched returns are summed; (8) the plate twill; (9) port order, SEND 1-16 then RETURN 1-16; (10) rows by the keys' order or level with them | Kenny, on SdRack, SdStory and SdCabled. **(1) answered 2026-12-07** (D176, "Ruled 2026-12-07", item 1): not "Kenny asks"; it stays parked (later the same day: issue 13 is unparked as the breakout, D178; the sends stay parked until Rack 3's expander API is known). (3) is O53 (1)'s, answered: the right edge is left for the sends. Third pass the same day (D179): confirmed a later third kind, parked until Rack 3. The rest is not ruled. Recommended (the designer's): (1) keep it parked; (2) an expander, built only after Rack 3's API is known; (3) none here: O53's; (4) B; (5) keep the returns; (6) (a); (7) yes to both, by the expander API, as its own design issue; until then, a loop back into Rhythm's own FX RETURN, which sets ROUTE by being patched; (8) no; (9) yes; (10) none: both readings kept |
| O57 | Should a listing in a terminal store also be a condition for merging the `expanders` branch into main, beside Rhythm's listing in the VCV Library (D180 item 3)? | Kenny. Raised by him 2026-12-07 and left open; until ruled, the VCV Library listing is the only condition |
| O58 | ~~Which release dry run by hand stays, now that one a release is enough (D186 item 2): the one on the changelog branch, with its files the ones played, or the one on the played commit before the changelog commit, or one on the merged commit~~ | **Answered 2026-12-09: Kenny merged pull request 310** (D186 item 2 as recommended: the changelog branch's run stays, and its files are the ones played). Was: Kenny. Recommended: the changelog branch's. Merging the pull request that adds D186 rules it as recommended; amending it rules otherwise |
| O59 | What D188 reads for a recorded slider (issue 315), most consequential first: (1) write mode flips on the press and goes back at the first recorded move, not a write key that waits for its release (item 9); (2) a slider that has moved goes on writing its resting value until write is let go, so one nudge and a held key flattens a bar (item 7) *(amended 2026-12-29 for a dragged slider: D193, O62)*; (3) the step playing when the slider first moves is not rewritten (item 8); (4) nothing is recorded while stopped (item 10); (5) should the display say a slider is being recorded? It needs a view field and an ABI number; proposed: no, the second mark shows it as it plays back (item 11); (6) a terminal with no key-up: Shift+`p` latches write | Kenny. Recommended: accept (1) to (4) and (6), and judge (5) once it is built and played. A look at the PO-12 would settle (2) and (3): hold write, nudge A once at the start of a bar and rest; and start turning A in the middle of a long note. Merging the pull request that adds D188 rules them as read; amending it rules otherwise |
| O60 | What D190 leaves to be designed (issue 322, step 1), what blocks the build first: (1) ~~how a written step is heard while stopped, its commands, fixtures, ABI number and branch~~ designed the same day: D191, O61; (2) ~~how a cell on another row chooses that sound in silence~~ now O61 (1); (3) ~~what counts as stopped on an external clock in Rack~~ designed: D191 item 7, O61 (3); (4) the terminal: at what size the pattern sits beside, and under it whether the pattern takes the keys' place or the display's rows; (5) where duplicate, copy to, the chain and the slots go on a phone; (6) what the phone's square shows while pattern is held; (7) the backquote as the swap on a keyboard: the canvas says "not answered", issue 322 "build it, Kenny tests it"; if it is built, the page's hover hint names it, from the same key map as the others (D192); (8) the page's width where beside becomes the swap: issue 322 says any window under 1280 px, the canvas leaves it to the design; and a tablet either way up, not tried | Kenny. (4) from two pictures of the terminal, prepared for issue 322; (5), (6) and the tablet from the canvas, whose design session has been asked to draw them (2026-12-29); (7) by trying it; (8) on issue 322's proposal |
| O61 | What D191 reads for a step heard while stopped (issue 322), most consequential first: (1) ~~**not answered by merging:** how a cell on another row chooses its sound in silence~~ answered for now, to be judged on the preview: one command, `CELL` (D198). Recommended: one new command, a cell's press (track and step), that chooses the sound without playing it and then does what the write key does; it is an addition to the contract, so the next ABI number: 20 if it is built before D193's `PARAM_END`, which then takes 21; 21 if after, `PARAM_END` having taken 20 (which is first is not decided). The other way: sound + the key as today, and the choice is heard even while playing and when a step is cleared, which amends D190 item 7; (2) the key's rule is built on main, the cells on `expanders` (item 3); (3) in Rack, play on with a dead clock counts as playing, so a written step is silent (item 7); (4) no new ABI number for the key's rule (item 8); (5) the hit goes out of SOUNDS TRIG and takes A IN and B IN, as a tap does (item 4); (6) the departures' list is in `docs/WORKFLOW.md`, linked from the README; (7) ~~**not answered by merging:** whether pressing a cell lets a latched `write` go, as a press of any other key does~~ answered for now in the same way: it does not (D198). Recommended: no, so that a player can drag, press cells and drag again under one write (D193 item 2) | Kenny. Recommended: accept (2) to (6), and rule (1) and (7) before the cells are built; the key's rule does not wait for them. Merging the pull request that adds D191 rules (2) to (6) as read; amending it rules otherwise. ⚠ One check on the PO-12 would say whether the rule departs from it: stopped, write on, press an empty step and listen |
| O62 | What D193 reads for a slider that is dragged (issue 324), most consequential first: (1) the computer keys `t` `g` `y` `h` keep the built rule, recorded until write comes up, and so does the terminal (item 4); (2) one rule for every drag, so on a phone lifting the finger from the slider ends its recording though write is still held (item 3); (3) a bar is flattened by nudging the slider and keeping hold of it, no longer by one nudge and a held write (items 5 and 6); (4) a drag that ends before the next step arrives records nothing (item 7); (5) with write mode off before, the word `write` leaves the display at the first move while the latched key stays lit (item 8); (6) one new command and the next ABI number (item 9) | Kenny. Recommended: accept all six, and judge (4) and (5) on the preview once built. Merging the pull request that adds D193 rules them as read; amending it rules otherwise |
| O63 | What D194 reads for a slider position a sound (issue 337), most consequential first: (1) a tap of a sound that is not chosen plays at its own positions and not at the caps', so with the snare chosen, moving a slider and tapping the kick changes nothing (item 4); (2) choosing another sound ends a recording until a slider is moved again, though write is still down (item 6); (3) a slider moved after opening a beat changes only the chosen sound, where today a beat whose steps keep nothing changes as a whole (item 5), and there is no gesture for all sixteen at once (item 9); (4) in Rack a mapped MIDI controller does not pull a sound to its own position when the sound is chosen, only when it is next turned (item 8); (5) no new ABI number (item 7); (6) the pattern editor (D190) does not show each row's positions: the caps show the chosen row's | Kenny. Recommended: accept all six, and judge (1) and (3) on the preview once built. Merging the pull request that adds D194 rules them as read; amending it rules otherwise. The other answer to (1) is a tap that takes the caps' positions, as on the PO-12; it can be added later without changing what is saved |
| O64 | **Not answered by merging:** what a player is told recording a slider's movement is called (issue 337). Kenny: "our CV changes, our modulation, maybe our automated modulation, our real time modulation. I think real time modulation might be the right thing" | Kenny. Nothing waits on it and nothing is renamed; the documents go on saying "recording a slider's movement". Recommended: keep that plain name for a player, since it says what the hand does, and ⚠ in synthesizers "modulation" usually means a movement the machine makes by itself (general knowledge, no source looked up) |
| O65 | What D195 reads for a step turned off while stopped (issue 322), most consequential first: (1) it sounds where the sliders are, as a tap does, not at the ones the step kept (item 2); (2) a cell turned off while stopped is heard too, for the cell command's own design to take up (item 4; O61 (1)); (3) in Rack the off-press goes out of SOUNDS TRIG, takes A IN and B IN, and is silent while play is on with a dead clock (item 3) | Kenny. Recommended: accept all three. Merging pull request 338, which builds D195, rules them as read; amending it rules otherwise. (1) can be heard on its preview: write a step, move slider B a long way, press the step again |
| O66 | What D198 reads for a cell's press (issue 322), most consequential first: (1) a cell on another row ends a slider's recording until a slider is moved again, though write is still down (item 5); (2) a cell does the same whatever key is held, so `fx` or `pattern` with a cell is only a cell (item 4); (3) no latch is let go by a cell, not `write` alone (item 2); (4) the command carries the pattern on show and is ignored if that is not the active one (item 6); (5) ABI 21 after pull request 336's 20 (item 7) | Kenny. Recommended: accept all five, and judge items 1 and 2 of D198, with (1) to (3) here, once cells can be pressed on a preview. Merging the pull request that adds D198 rules them as read; amending it rules otherwise |
