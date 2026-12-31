// The phone page's wiring (web/rhythm.html, Session 12): open it with ?auto in a real browser,
// headless, let web/play-auto.js press its keys, and judge what each phase reports.
//
//   node web/play.mjs <node report> [chromium] [firefox]     exits 0 only if every browser passed
//
// Served and launched as web/listen.mjs does: no Playwright, a throwaway profile each, a
// browser that is not installed is skipped, none at all is exit 2. The page runs three
// phases, reloading itself between them in the same profile.
//
// The bar, written before the page first ran (docs/history/PLAN-HISTORY.md, Session 12):
//   - the first touch starts the audio thread and counts as a press (write comes on);
//   - straight-sixteenths' pattern entered by keys while stopped, then the play key: the
//     worklet's trace over the first two bars is that fixture's `expect`, line for line
//     (the play key resets, so ticks start at 0);
//   - keys-bpm-family's edits and keys pressed: the last view, as text, is the fixture's last;
//   - every drawing, read back off the face, equals the view it was drawn from (more than
//     fifty drawings, none different);
//   - two pointers held at once choose a sound: sound and key 6 both held, key 6 chosen;
//     and when both lift, nothing stays held;
//   - a reload brings the beat back: the page loads the kept snapshot (result 0) and saves
//     the same bytes;
//   - ~~Ctrl+click~~ Shift+click latches (D60, D61; added 2026-11-23; Shift since D113, issue
//     101: the gestures below are the same with Shift in place of Ctrl): Shift+click sound, click key 16:
//     sound held and lit as latched, then key 16 chosen and nothing held or lit; Ctrl+click
//     bpm, two slider moves leave it held, Ctrl+click it again: the tempo is B's 170 bpm,
//     not a preset; Ctrl+click function, click pattern: cleared; a right-click: nothing;
//     Ctrl+click on play: a plain press, it plays;
//   - a double-click puts a slider back (D63): the chosen sound's A to 32768; with bpm
//     held, A to swing 0 and B to 120 bpm;
//   - the sounds sheet (D60): a name fires its sound once and switches nothing; the switch
//     turns it to its sample and fires it once more;
//   - §20 (D75; added in Session 21): an old beat with two sounds' sliders apart loads and its
//     cap goes to the chosen sound's A; choosing the other sound sounds it at its own A
//     (the mark goes there) and the cap stays; the hand's move and a step written by key
//     keep what they were written with, and played, the mark shows both; every drawing's
//     cap and mark are held to the view (or to the hand where the phase moved it apart);
//   - D188 (issue 315): write held and slider A dragged while playing, by touch: each step
//     takes its own A and leaves its B, write mode is as it was, and the next bar plays it with
//     the hand elsewhere; write latched by Shift+click, `t` and a drag let nothing go and a bar
//     at rest flattens the steps; esc lets write go;
//   - D191, D195 (issue 322): stopped, with write on, a grid key fires the chosen sound once,
//     whether it turns the step on or off; playing, neither fires:
//     writes-are-heard-stopped (format 4) by touch, its eleven views and its trace, then the two
//     presses alone by the engine's own events;
//   - the effects (added in Session 19; D69, D78, D81): every drawing's effect block, lane
//     ticks and "through fx" switches are held to the view's bytes 55 to 59, as the rest is;
//     fx-repeat-punch (format 3) played on the page, fx and key 11 by touch and fx alone by
//     the computer key: its four views, as text, are the fixture's, and its trace (ticks from
//     the first) is the fixture's `expect`; keeps-what-it-was-written-with (format 4) by
//     touch: its five views are the fixture's; fx-shuffle (format 3, effect 13; added in
//     Session 28) by its edits: its four views and its trace are the fixture's;
//   - fx + key 11 by the computer keys: fx down, then the key, heard 11, and up in reverse;
//   - D78 by a mouse (Shift since D113): Shift+click fx lights it and sends nothing; a click on key 2 sends fx
//     down then the key and is heard as effect 2; its release sends the key up then fx; a bar
//     with nothing clicked replays the lane (2 heard) and changes nothing; a second click
//     punches 3; Ctrl+click sound and a key still lets sound go, and fx stays latched;
//     Ctrl+click fx again lets it go and sends nothing, and a click is then a plain press;
//   - the sheet's "through fx" (D69): a tap sends FXSOUND 0 for that sound alone, the view
//     says so and the switch goes dark; a second tap sends 1;
//   - the weave (added in Session 14; ENGINE.md §16, D167 since 2026-12-01): in every phase,
//     every drawing's cells, read back off the canvas by colour where pi_weave_glide says they
//     are, are pi_weave's for the view they were drawn from (the checker's own instance of the
//     .wasm), and the page painted if and only if the cells or the glide changed; played with
//     two sounds a step, the cloth glides (four or more drawings in one step); with reduced
//     motion asked for, nothing glides and a step is one drawing; stopped, nothing is painted.
//     With PI_REDUCED=1 the browsers are launched with reduced motion as their own setting, and
//     nothing may glide or travel in any phase;
//   - P6's browser half: the pattern entered by keys while it plays, the snapshot the page
//     saved is byte for byte one the wasm host loaded and got straight-sixteenths' trace from
//     (a "# straight-sixteenths ... snapshot <hex>" label in the Node report), and is what
//     the browser kept.
// Added for issue 101 (D113, D116, D119, D120), written before the page's code changed:
//   - D113: Ctrl+click on sound is a plain press now: held while the button is down, nothing
//     latched after; Shift+7 then q latches sound by the computer keys and chooses sound 5.
//   - D120, the core: in every drawing a grid key shows a core exactly while ENGINE.md §14's
//     host rule says (track n's `fires` moved within half a step at the view's tempo), in
//     every row, write on or off; it is fern exactly while `heard` is not 0 and fx sounds
//     names the sound; and a firing never whitens a face (white is `held` alone). Seen: a
//     core with write on, one with write off, and a fern core.
//     Since issue 249 "within half a step" is by the drawing's own clock (`rhythm.drawnAt`, the
//     one reading the page drew with), started at the drawing in which the count moved; until
//     then by a second reading the check made after the drawing, which a stalled browser put 21
//     to 31 ms from the page's. A drawing within 15 ms of a core's end is not judged, as before.
//     That clock never runs back and is never ahead of the check's own reading.
//     ⚠ Where the tempo moves while a core is lit, §14 does not say whose half step ends it,
//     the view's the count moved in or the view's being drawn: a drawing between the two ends
//     (each with its 15 ms) is not judged, and is counted in the closing line.
//   - D120, the twill: in every drawing the key `heard` − 1 shows the twill and no other key
//     does; seen at least once.
//   - D120, the source marks: in every drawing a key shows a dash exactly while sound is
//     held or latched and `sampled` names it; the page shows no ring and no disc (it sends no
//     ROUTE); seen at least once, with sound latched.
//   - D112 item 3: the fx key's band, the fx block and the lane's ticks are drawn in fern.
//   - D116, D119 item 3 (⚠ the step of one press is the build's reading, not ruled): space
//     sends the play key down and up; `,` and `.` send TEMPO one bpm down and up; `<` and `>`
//     SWING one down and up; `-` and `=` move the volume one down and up (the view says so);
//     `t` `g` `y` `h` send PARAM 4096 up or down from where the hand is; esc lets every latch
//     go, fx's too.
//   - D116 item 3, D119 item 6: `?` opens the keys helper and esc closes it.
//   - D192: with a mouse over it, each key's hint names the computer key that sends it (pressed,
//     that key goes down first), each slider's the two that move it up and down, the menu target's
//     the two sheets, the Keys row's `?` and the close buttons' esc, and the display's the backquote; no button or slider of the
//     face is without one; none is there before a mouse comes, nor under a finger.
// Changed for issue 178 (D155 item 3, D157; written before the page's code ran): `m` opens the
//   menu on Sounds (it scrolled to the sheet), esc shuts it; `?` opens Keys at once, `?` or esc
//   shuts it, and focus goes back to the menu target; the target, 48 by 48 px, is in the display's
//   top right corner (the ? mark was) and opens the list; its Keys row opens the helper; the
//   menu is a modal dialog named by its head, Tab goes round inside it both ways and comes in
//   from outside; back leads to the list with focus on the row it left; while it is open a grid
//   key's computer key sends nothing. Each row but Share opens its own sheet alone, named in the
//   head, in the order Playing it, Keys, Beat, (Patterns,) Sounds, Settings, Share, Watch a PO-12 played,
//   Credits; the ids inside Beat and Sounds (and the build line) are in those sheets; Playing it
//   starts with five lines; Settings holds three choices; the two videos are links to R53's two
//   addresses, named "Ricky Tinez, 2018" and "XNB, 2022", in a new tab, rel "noopener
//   noreferrer", no referrer, under a first line that says they are other people's and that
//   this is not affiliated; nothing on the page embeds a video or loaded one. Share is the row:
//   the menu shuts and it shares at once, its words as before; a closed notice gives focus to the
//   target. Settings' reduced motion: as the system asks at first; on, every drawing woven with
//   flag 1 and no white drawn; off, woven with flag 0 and white drawn, whatever the browser asks;
//   each kept in the page's storage; on is still on after a reload; back to the system's, the
//   page follows the browser.
// Added for issue 5 (D177; ENGINE.md §22, "ruled 2026-12-07"; the row order is EdPage's): the menu
//   has a ninth row, Patterns, after Beat; it opens the patterns panel, not a sheet.
//   - every drawing of the panel is held to the view and the snapshot: the sixteen rows, the bar on
//     the chosen one, the playhead's column by its place on the screen, a core only on the
//     playhead's set cell of a sound sounding, the chain, the next chain, the slots, the head;
//   - a tab sends sound down, key n down and up, sound up, and nothing else;
//     straight-sixteenths entered by tabs and keys is what the rows show and its trace is the
//     fixture's `expect`, line for line;
//   - duplicate sends COPY into the lowest unused slot alone and shows it; a slot pressed while
//     playing sends nothing, and shows that pattern; `copy to` sends nothing, nor does the active
//     slot; an unused slot is one COPY, a used one a COPY on its second press only; with all
//     sixteen used duplicate sends nothing and the head says why;
//   - ⚠ (the build's readings, for Kenny) a slot pressed while stopped sends PATTERN and is active
//     at once; esc lets `copy to` go, then goes back to the active pattern, then shuts the panel;
//   - beside, space with a tab focused is play.
// Changed for issue 322 (D190 items 1 to 3 and 8; written before the page's code): the sheet over
//   the keys is gone, with its modal dialog, its tabs that shut it and `copy to` handed to the keys
//   (D177's ruling, item 3 (10), which D190 replaced). In its place, under 1280 px, the pattern in
//   the keys' square:
//   - every drawing of it is held as the panel's rows are, and the display says `sound n`, the chosen
//     row, but while an effect is heard, whose word has that place;
//   - the menu's row, a press on the display and the backquote key each swap it and the keys, either
//     way, and send nothing; it is no dialog;
//   - the computer keys and the function keys are themselves while it is up;
//   - esc lets the latches go, then brings the keys back;
//   - a window made narrower with `copy to` on or another pattern shown: both are let go.
// Changed the same day for D200 (Kenny's ruling on issue 322; written before its code). Two bars of the
//   list above went: "pattern held leaves it as it is" and "a finger on a grid key when the keys go is
//   let go"; the first is now the opposite, by item 3, and so is the second ("a finger keeps the meaning
//   it had when it went down"). In a window under 1280 px:
//   - sound, pattern, bpm and fx, held or latched, bring the keys back, and the pattern returns when
//     they are let go; function, play and write leave it up;
//   - a finger on a key when the pattern returns, or when the display swaps, sends its release when it
//     lifts and not before;
//   - while pattern is held or latched, the pattern up or not, the display holds the chain, or a
//     next chain that waits (both, as the board draws them, where they are five places or fewer), and
//     `duplicate` and `copy to`, which act on the press: a second finger brings no click;
//   - duplicate is one COPY into the lowest unused slot, on an empty pattern too; after `copy to` the
//     keys stay slots with pattern let go, lit as pattern keys; an unused one is one COPY and no
//     finger, a used one wants a second press, its key framed and the display asking; then the keys
//     or the pattern are as before; esc, a function key or the menu lets it go, and the function key
//     is itself; a latched pattern lets go after the slot, as after any key.
// Changed for D198 (D190 item 6; ENGINE.md §13, "The hosts"; written before the page's code). Two bars
//   above went, "a cell sends nothing", in the panel and in the keys' place. A press of a cell:
//   - sends one CELL, its row, its step and the pattern on show, as it goes down, and nothing as it
//     comes up; the engine's view then has that row chosen and that step flipped, and, stopped, one
//     more firing of it a press; write mode is as it was, and a latched key stays latched;
//   - beside, a mouse presses; a touch sends nothing (D200 item 5). In the keys' place a touch does;
//   - with another pattern shown it carries that one's number, and the chosen sound does not change.
// Changed for D212 (the pattern in the instrument's row; written before the page's code). The panel's
//   head, slots, copies and esc went, and with them the bars above on a slot, on another pattern shown
//   and on a touch that sends nothing. Beside: a finger's press of a cell is one CELL, as a mouse's;
//   `duplicate` and `copy to` are D200's, in the display while pattern is held; the line over the grid
//   says the pattern, its steps and the chain, in words over twelve places; esc lets `copy to` go, then
//   shuts it; a window that loses the room lets `copy to` go and shows the keys. Under ?auto it starts
//   shut. That it starts open, and stays as it was left, is web/hit.mjs's.
// Changed for D213 and D216 (`edit`, `duplicate`, `copy to`, the line over the grid, the chain in the
//   display and closing it went, and the bars above on each):
//   - beside the keys the steps are there from the start, and esc, the backquote and a press on the
//     display do nothing to them; in the keys' place the keys are up at first, the lit word is what is
//     in sight, and the display, the menu's row and the backquote swap the two;
//   - in every drawing of every phase the chain line holds the view's chain, or the one that waits, its
//     first place lit and dark in turn; the place now framed; `+` after the last while there is room,
//     lit while pattern is held or `+` is on;
//   - (step 2; D214, D215, ABI 22) a place tapped is one LOOP; the others dark; one that waits flickers;
//     `remove` one REMOVE, none with one place left; a place held and a key is one COPY_FROM, no LOOP;
//   - `copy` then a key is one COPY_FROM, of the picked place's pattern or the one playing, and no finger: the lowest unused key framed and saying free, the
//     playing one not taken, a used one on its second press; off after the copy;
//   - `+` then keys is one CHAIN a key and no finger, on until pressed again or sixteen are in; play
//     leaves either on; esc, the menu and any other function key let it go, and the key is itself; so
//     does a window that gains the room;
//   - in the keys' place either brings the keys, and the steps after; a press on the display then shows
//     the steps and lets go;
//   - a step's core is fern while its key's is, and beside the keys a name is lit while its key has a core.
// Changed for D222 (the chain line is the patterns while one is chosen; worked from the decision).
//   Kenny ruled these bars of the lists above away:
//   - `pattern` pressed stays on, so Shift+click on it, and "a plain click ends the chain", went: a click, the
//     keys, then `pattern` again (D135 item 1); Shift+`p` comes before Shift+`8` for a copy (item 2);
//   - `copy` or `+` twice: `copy` reads `done` and finishes adding, and `+` is not there while the line is the
//     patterns; the sixteenth place leaves it adding; a copy joins the end of the chain, one CHAIN after
//     its COPY_FROM; the copy's own source cancels it, and the free one is the first after it;
//   - a key with a place down is its sound; a place held half a second is ready to copy instead;
//   - in every drawing while a pattern is chosen, the line's sixteen patterns, used, in the chain, playing, free,
//     asking and the source, are held to the view; in a copy no key flickers and none has the bar.
//   Every press in every state, what it sends and says, is web/chain-checks.mjs's, run by web/hit.mjs.
// Added for issue 141 (ENGINE.md §21; D133, D135, D136):
//   - in every drawing, while pattern is held (the view's bit 17) or latched: every key's
//     field but the active pattern's, the stitch, the bar and pressed are the view's; no frame,
//     no core and no twill is drawn (counted where each would show); the display's line is
//     `pattern <64 + 1>`, then `<65 + 1>/<66>` while the chain is longer than one, then
//     `→ <80's low four bits + 1>` while a next chain waits;
//   - the four patterns-* fixtures played by touch, each in a fresh page: every view, as text
//     (format 5), is the fixture's, and each stretch of play's trace, its ticks counted from
//     the stretch's first event, is the fixture's `expect` cut the same way;
//   - D135 item 1: Shift+click pattern, Shift+click key 2, Shift+click key 3 (pattern stays
//     held and lit), a plain click on key 1: the chain 2 3 1 and nothing latched; the same by
//     Shift+8, Shift+3, 4: the chain 3 4;
//   - D135 item 2: Shift+click write latches it (held, lit) and flips write mode; Shift+click
//     pattern and click key 6: the active pattern is in slot 6, write mode is back off and
//     both latches are gone; Shift+8, Shift+p, e: slot 7 the same; Shift+click function, click
//     pattern clears the active pattern only; esc lets a latched pattern go;
//   - the flicker: the active key's field, sampled in every drawing, starts lit and turns every
//     250 ms (190 to 340 allowed, three turns or more), stopped on an empty pattern (⚠ open
//     (empty flicker)) and playing on a used one; let go, the field is the view's again;
//   - the display: `pattern 6 → 7` while a chain waits, `pattern 7 1/2` once it lands;
//   - the save throttle: a drag of 150 pointer moves over about 1.5 s sends a PARAM for each
//     and the worklet posts at most one snapshot a quarter second (no gap under 150 ms at the
//     page, at most the drag's quarter seconds plus two), the last holding the drag's last value;
//   - a version 4 snapshot (straight-sixteenths', fixtures/snapshots-v4.txt) in the page's
//     storage loads (result 0) as pattern 1, the chain pattern 1 alone; the play key plays
//     straight-sixteenths' two bars line for line; saved again it is version 5, 1 640 bytes.
//   - the bank (issue 164; D141, D142, proposed): with nothing stored, a person's page (the
//     checks' "first") opens on the bank's first beat, pib_read of the file bank.txt's first
//     line names, byte for byte, and it plays beat-amen-break's views and trace; a beat from the
//     Beats list replaces it and keeps it, once, in the storage's second key; Your last beat
//     brings it back; Empty is pi_init's beat; a beat stored wins over the default; a bank whose
//     first beat does not read leaves the page empty and says why; and no other phase opens on
//     the bank (D142 item 5: under ?auto the page starts empty).
//   - the link (issue 7; D143 to D145, D147, written before the page first ran it): Share, with a
//     share sheet, gives the beat's name, words that say the link is the whole beat and all its
//     patterns, and a link at the page's own address that the check's own pib_link_read reads
//     back to the stored Amen byte for byte; a sheet closed says nothing; with no sheet the
//     clipboard gets the same link and the page says "Link copied: the whole beat, Amen Break,
//     all 4 patterns (<n> characters)."; with the clipboard refused the link is in a field,
//     selected. The words are docs/LINK.md's, "The whole beat, in words" (D147; held to them
//     after the merge that brought D147 in). Then that link,
//     Share's own, in a fresh profile (a second launch): nothing stored, so it opens without a
//     prompt, is stored, leaves the address, and plays beat-amen-break's views and trace; over a
//     stored beat it asks ("Open a whole beat from a link?", the name, "All 4 patterns, chain 1 2
//     3 4, 136 bpm", the credit, "It replaces your whole beat, all its patterns."), changes nothing until answered; Keep mine keeps it and clears the address; Save
//     yours first saves the file byte for byte and the prompt stays; Open it loads the link's
//     beat and keeps the player's as Your last beat, in the storage too; the same link after the
//     beat has played is already open; and each designed refusal (damaged, cut, newer form,
//     newer beat, another instrument, too long, a bomb) says why, changes nothing and stays in
//     the address.
//   - (D185 item 7) in each launch, each browser reports nothing of the page's Content
//     Security Policy, from the first parse of the HTML to the last phase. Planted: a style=""
//     attribute put back, and the policy without 'wasm-unsafe-eval'; each failed in both.
// Each line fails once on a planted fault (docs/history/PLAN-HISTORY.md, "After Session 12").
//
// SPDX-License-Identifier: MIT
import { createServer } from "node:http";
import { spawnSync } from "node:child_process";
import {
  profileDir,
  launch as startBrowser,
  RETRY,
  CHROMIUM_CONSOLE,
  CHROMIUM_DEVTOOLS,
  chromiumPage,
  FIREFOX_CONSOLE,
  FIREFOX_CONSOLE_PREFS,
  FIREFOX_MUTE,
  firefoxPolicy,
} from "./browsers.mjs"; // closes them on every way out (issue 211); reads their consoles (D185)
import { readFileSync, rmSync, writeFileSync, existsSync } from "node:fs";
import { extname, join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("..", import.meta.url)); // pocket-instruments/
const [reportPath, ...asked] = process.argv.slice(2);
if (!reportPath) {
  console.error("usage: play.mjs <node report> [chromium] [firefox]");
  process.exit(2);
}
const browsers = asked.length ? asked : ["chromium", "firefox"];
const TYPES = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".mjs": "text/javascript",
  ".css": "text/css",
  ".json": "application/json",
  ".wasm": "application/wasm",
  ".s16": "application/octet-stream",
  ".txt": "text/plain",
  ".beat": "text/plain",
  ".webmanifest": "application/manifest+json",
  ".woff2": "font/woff2",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".ico": "image/x-icon",
}; // the installed page's (issue 7)
const report = readFileSync(reportPath, "utf8");
const sixteenths = JSON.parse(
  readFileSync(join(root, "fixtures/straight-sixteenths.json"), "utf8"),
);

let results = [],
  finished = null;
const server = createServer((req, res) => {
  if (req.method === "POST" && req.url === "/result") {
    let body = "";
    req.on("data", (d) => (body += d));
    req.on("end", () => {
      res.end("ok");
      const r = JSON.parse(body);
      results.push(r);
      if (r.done && finished) finished();
    });
    return;
  }
  // Issue 164: a bank whose first beat does not read, for the page's "badbank" check.
  const BADBANK = {
    "/play-badbank/bank.txt": "amen-break.beat\n",
    "/play-badbank/amen-break.beat": "pocket-instruments beat 1\ntempo 999\n",
  };
  const bad = BADBANK[req.url.split("?")[0]];
  if (bad) {
    res.writeHead(200, { "content-type": "text/plain", "cache-control": "no-store" }).end(bad);
    return;
  }
  const path = normalize(join(root, decodeURIComponent(req.url.split("?")[0])));
  if (!path.startsWith(root) || !existsSync(path) || !TYPES[extname(path)]) {
    res.writeHead(404).end();
    return;
  }
  res
    .writeHead(200, { "content-type": TYPES[extname(path)], "cache-control": "no-store" })
    .end(readFileSync(path));
});
await new Promise((r) => server.listen(0, "127.0.0.1", r));
const url = `http://127.0.0.1:${server.address().port}/web/rhythm.html?auto=1`;

const REDUCED = !!process.env.PI_REDUCED; // the browser's own prefers-reduced-motion, on
// Each browser is read for the page's Content Security Policy (D185 item 7): what it reports lands
// in `policy`, and any one report fails the browser. Chromium's console comes on its stderr and
// its issues through DevTools; Firefox's console through WebDriver BiDi. So each opens
// about:blank and is sent to the page once it is being read (web/browsers.mjs).
let policy = [];
async function launch(name, profile, at = url) {
  if (name === "chromium") {
    const child = startBrowser(
      "chromium",
      [
        "--headless=new",
        "--autoplay-policy=no-user-gesture-required",
        "--no-first-run",
        "--disable-gpu",
        ...CHROMIUM_CONSOLE,
        ...CHROMIUM_DEVTOOLS,
        ...(REDUCED ? ["--force-prefers-reduced-motion"] : []),
        `--user-data-dir=${profile}`,
        "about:blank",
      ],
      { stdio: ["ignore", "ignore", "pipe"] },
    );
    const devtools = await chromiumPage(child);
    policy = devtools.found;
    await devtools.navigate(at);
    return child;
  }
  writeFileSync(
    join(profile, "user.js"),
    'user_pref("media.autoplay.default", 0);\nuser_pref("media.autoplay.blocking_policy", 0);\nuser_pref("datareporting.policy.dataSubmissionEnabled", false);\n' +
      FIREFOX_CONSOLE_PREFS +
      FIREFOX_MUTE +
      (REDUCED ? 'user_pref("ui.prefersReducedMotion", 1);\n' : ""),
  );
  const child = startBrowser(
    "firefox",
    ["--headless", "--no-remote", ...FIREFOX_CONSOLE, "--profile", profile, "about:blank"],
    { stdio: ["ignore", "ignore", "pipe"] },
  );
  const bidi = await firefoxPolicy(child);
  policy = bidi.found;
  await bidi.navigate(at);
  return child;
}

function judge(phases) {
  const bad = [];
  const p = Object.fromEntries(phases.map((r) => [r.phase, r]));
  for (const r of phases) for (const f of r.failed) bad.push(`phase ${r.phase}: ${f}`);
  for (const name of [
    "1",
    "reload",
    "bpm",
    "latch",
    "keep",
    "record",
    "punch",
    "shuffle",
    "written",
    "heard",
    "fxlatch",
    "keys",
    "still",
    "panel",
    "pchoose",
    "pchain",
    "pcopy",
    "pchange",
    "pshift",
    "old",
    "beat",
    "first",
    "kept",
    "badbank",
    "share",
  ])
    if (!p[name]) bad.push(`phase ${name} never reported`);
  // Each phase reports under its own name: p.reload.reload, p.bpm.bpm. (A first draft read
  // p.bpm.last, and undefined equalled undefined: the bpm line passed with nothing checked.)
  const one = p["1"] || {},
    reload = p.reload?.reload || {},
    bpm = p.bpm?.bpm || {};
  if (!bpm.want) bad.push("keys-bpm-family: no view to hold");
  if (!(one.firstTouch?.state === "running" && one.firstTouch?.write))
    bad.push(`first touch: ${JSON.stringify(one.firstTouch)}`);
  const want = sixteenths.expect;
  if (!one.trace || one.trace.join("\n") !== want.join("\n")) {
    const at = (one.trace || []).findIndex((l, i) => l !== want[i]);
    bad.push(
      `trace: ${one.trace?.length} lines, not the fixture's ${want.length}; first difference at line ${at < 0 ? Math.min(one.trace?.length ?? 0, want.length) + 1 : at + 1}: "${one.trace?.[at]}" for "${want[at]}"`,
    );
  }
  if (bpm.last !== bpm.want)
    bad.push(`keys-bpm-family's last view:\n     got  ${bpm.last}\n     want ${bpm.want}`);
  const drawn = phases.reduce((n, r) => n + r.drawn.checked, 0);
  const drawnBad = phases.flatMap((r) => r.drawn.bad);
  if (drawn <= 50) bad.push(`only ${drawn} drawings checked`);
  for (const d of drawnBad) bad.push(`a drawing is not its view: ${d}`);
  // D120 (until then Session 20's white, D82 item 4): every drawing's core, twill, dash and
  // fern held to ENGINE.md §14's host rule; and each seen.
  for (const r of phases)
    for (const d of r.core?.bad || []) bad.push(`phase ${r.phase}: a light is not §14's: ${d}`);
  const pw = phases.reduce((t, r) => {
    for (const k of Object.keys(r.core || {}))
      if (k === "clockBehind") t[k] = Math.max(t[k] || 0, r.core[k]);
      else if (k !== "bad") t[k] = (t[k] || 0) + r.core[k];
    return t;
  }, {});
  for (const k of ["writeOn", "writeOff", "fern", "twill", "dash", "fernDrawn"])
    if (!(pw[k] > 0)) bad.push(`D120: never seen: ${k} (${JSON.stringify(pw)})`);
  if (!(one.two?.sel === 5 && (one.two.held & 0x10020) === 0x10020 && one.two.after === 0))
    bad.push(`two pointers: ${JSON.stringify(one.two)}`);
  if (!(reload.loaded === 0 && reload.hex && reload.hex === reload.before))
    bad.push(
      `reload: loaded ${reload.loaded}; saved ${reload.hex?.slice(0, 32)}…, kept ${reload.before?.slice(0, 32)}…`,
    );
  const L = p.latch?.latch || {};
  const latchOk =
    L.soundHeld === 1 << 16 &&
    L.soundLit === true &&
    L.chosen === 15 &&
    L.afterLit === false &&
    L.bpmStillHeld === true &&
    L.tempo === 170000 &&
    L.fieldAfterClear === 0 &&
    L.afterRight?.held === 0 &&
    L.afterRight?.lit === false &&
    L.playAfterCtrl?.playing === 1;
  if (!latchOk)
    bad.push(
      `Shift+click latch: ${JSON.stringify({ ...L, nameFired: undefined, nameSampled: undefined, switchFired: undefined, switchSampled: undefined, switchLabel: undefined })}`,
    );
  if (
    !(
      L.nameFired === 1 &&
      L.nameSampled === 0 &&
      L.switchFired === 2 &&
      L.switchSampled === 4 &&
      L.switchLabel === "sample"
    )
  )
    bad.push(
      `sounds sheet: name fired ${L.nameFired} (sampled ${L.nameSampled}); switch fired ${L.switchFired} (sampled ${L.switchSampled}, "${L.switchLabel}")`,
    );
  if (!(L.ctrl?.down === 1 << 16 && L.ctrl?.after === 0 && L.ctrl?.lit === false))
    bad.push(`D113: Ctrl+click is not a plain press: ${JSON.stringify(L.ctrl)}`);
  if (!(L.dash === 1 << 2 && L.dashAfter === 0))
    bad.push(
      `D112 item 4: the dash with sound latched: ${L.dash?.toString(16)}, after ${L.dashAfter?.toString(16)}`,
    );
  if (
    !(
      L.shiftKeys?.held === 1 << 16 &&
      L.shiftKeys?.sel === 4 &&
      L.shiftKeys?.after === 0 &&
      L.shiftKeys?.lit === false
    )
  )
    bad.push(`D113: Shift+7 q: ${JSON.stringify(L.shiftKeys)}`);
  if (!(L.dblA === 32768 && L.dblBpm?.swing === 0 && L.dblBpm?.tempo === 120000))
    bad.push(`double-click: A ${L.dblA}; with bpm ${JSON.stringify(L.dblBpm)}`);
  const K = p.keep?.keep || {};
  // ABI 16 (§21): version 5, 276 bytes and 1 364 a pattern written (version 4's 1464 until then).
  const patternsWritten = [...Array(16).keys()].filter((p) => (K.written >> p) & 1).length;
  const keepOk =
    K.version === 5 &&
    K.size === 276 + 1364 * patternsWritten &&
    K.loadedCap === true &&
    K.chosen?.a === 60000 &&
    K.chosen?.mark === 60000 &&
    K.chosen?.capMoved === true &&
    K.marks?.join() === "20000,60000" &&
    K.kept?.keep === 0b10001 &&
    K.kept?.step1?.join() === "60000,32768" &&
    K.kept?.step5?.join() === "20000,32768";
  // D194, the view's A and the drawn cap (to a pixel of the slider's travel) in each case.
  const ownWant = {
    "sound 1 again": 1000,
    "t twice": 9192,
    "sound 2 again": 20000,
    "bpm let go": 20000,
    "loaded with bpm held, let go": 1000, // issue 264
  };
  for (const [what, a] of Object.entries(ownWant)) {
    const got = K.own?.find(([w]) => w === what);
    if (!(got?.[1] === a && Math.abs(got[2] - a) < 2))
      bad.push(
        `D194, each sound's own slider positions: ${what}: view and cap ${got?.slice(1)}, not ${a}`,
      );
  }
  if (!K.own?.some(([w, a]) => w === "bpm held" && a !== 20000))
    bad.push(
      `D194: with bpm held the cap did not leave the sound's position: ${JSON.stringify(K.own)}`,
    );
  if (!keepOk) bad.push(`§20, the hand and what a step keeps: ${JSON.stringify(K)}`);
  // D188 (issue 315): a slider's movement recorded. A little over a bar at 120 bpm under a drag
  // that climbs all the way, so every step was written, each higher than the last to arrive but
  // where the bar's end wrote over its start.
  const R = p.record?.record || {};
  const rec = R.kept?.map((ab) => ab?.[0] ?? 0) || [];
  const recordChecks = {
    "write held shows write mode on until a slider moves, then as it was":
      R.pressed === 1 && R.moved?.write === 0 && R.moved.held === 1 << 22 && R.after === 0,
    "every step took its own A, one rise round the bar":
      rec.length === 16 &&
      rec.every((x) => x > 32768) &&
      new Set(rec).size >= 14 &&
      rec.filter((x, i) => x < rec[(i + 15) % 16]).length === 1,
    "slider B, never moved, left each step's B": R.kept?.every((ab) => ab?.[1] === 32768),
    "the next bar plays what was recorded, the hand at 1000":
      R.marks?.length === 17 &&
      R.marks.every(([s, a, b]) => a === R.kept?.[s]?.[0] && b === 32768) &&
      JSON.stringify(R.keptAfter) === JSON.stringify(R.kept),
    "write latched: t and a drag of B let nothing go":
      R.latched?.held === 1 << 22 && R.latched.latched?.join() === "22" && R.latched.write === 0,
    // D193: t's move has nothing to let go of, B's drag was let go (fixtures/README.md, format 8).
    "a bar with A at rest after t flattens it, and B, dragged and let go, is left as it was":
      R.rest?.[0] === 5096 &&
      R.rest[1] > 32768 &&
      R.flat?.length === 16 &&
      R.flat.every((ab) => ab?.join() === "5096,32768"),
    "esc lets write go, write mode as it was": R.esc?.latched?.length === 0 && R.esc.write === 0,
  };
  for (const [who, x] of Object.entries({
    "a mouse, write latched": R.mouse,
    "two fingers": R.fingers,
  })) {
    const changed = (s) => x?.after?.[s]?.join() !== x?.before?.[s]?.join();
    const took = (s, i) => x?.after?.[s]?.join() === `${x?.values?.[i]},32768`;
    recordChecks[
      `${who}: each drag is recorded while it is held, the second with write not pressed again`
    ] =
      x?.values?.length === 2 &&
      x.values[0] !== x.values[1] &&
      [3, 4, 5].every((s) => changed(s) && took(s, 0)) &&
      [10, 11, 12].every((s) => changed(s) && took(s, 1));
    recordChecks[`${who}: no step takes a slider that was let go, for more than a bar`] =
      x?.after?.length === 16 && [0, 1, 7, 8, 14, 15].every((s) => !changed(s));
    recordChecks[`${who}: write stays down between and after, write mode as it was`] =
      x?.held === 1 << 22 && x.write === 0 && x.end === 0 && x.lit === (x === R.mouse);
  }
  const V = R.moving;
  recordChecks[
    "a slider moving while eight steps arrive, let go: two bars on, write still latched, each step plays what it took"
  ] =
    V?.drag?.length === 8 &&
    new Set(V.drag.map(([, a]) => a)).size === 8 &&
    V.drag.every(([, a]) => a !== V.rest) &&
    V.held === 1 << 22 &&
    V.after.length === 33 &&
    V.drag.every(
      ([step, a]) =>
        V.kept?.[step]?.[0] === a &&
        V.after.filter(([t]) => t === step).length >= 2 &&
        V.after.every(([t, b]) => t !== step || b === a),
    );
  for (const [name, ok] of Object.entries(recordChecks))
    if (!ok) bad.push(`D188, ${name}: ${JSON.stringify(R)}`);
  // D199: a sound recorded, another chosen and recorded, by a mouse: a plain click on write or a
  // latched one, in both orders. Each sound's steps keep what they were heard with as the drag
  // passed them, and no other step or slider moves.
  const alike = (x, y) => JSON.stringify(x) === JSON.stringify(y);
  if (R.sounds?.length !== 4) bad.push(`D199: ${R.sounds?.length} of 4 sequences ran`);
  if (!R.sounds?.[0]?.key) bad.push("D199: no press of t was tried");
  for (const q of R.sounds || []) {
    const how = `D199, ${q.shift ? "Shift+click" : "a plain click"} on write, sound ${q.order.map((n) => n + 1).join(" then ")}`;
    for (const [i, d] of q.drags.entries()) {
      const took = new Map(d.steps),
        j = d.n === 0 ? 0 : 1;
      const want = q.was[j].map((ab, s) => (took.has(s) ? [ab[0], took.get(s)] : ab));
      if (
        !(
          took.size >= 5 &&
          took.size < 16 &&
          new Set(took.values()).size > 3 &&
          alike(q.kept[j], want)
        )
      )
        bad.push(
          `${how}: sound ${d.n + 1} (${i ? "second" : "first"}) kept ${JSON.stringify(q.kept[j])}, not ${JSON.stringify(want)}`,
        );
      const down =
        d.before.held === 1 << 22 && d.after.held === 1 << 22 && d.after.latched.includes(22);
      if (!(q.shift ? down && !d.after.write : !d.before.held && !d.after.held && d.after.write))
        bad.push(`${how}: write was not as it was left: ${JSON.stringify([d.before, d.after])}`);
    }
    if (q.key) {
      const j = q.order[1] === 0 ? 0 : 1;
      const want = q.kept[j].map((ab, s) => (s === q.key.step ? [q.key.to, ab[1]] : ab));
      if (!alike(q.keyed, want) || alike(q.keyed, q.kept[j]))
        bad.push(
          `${how}: one press of t kept ${JSON.stringify(q.keyed)}, not ${JSON.stringify(want)}`,
        );
    }
  }
  // Session 19: the effects.
  const P = p.punch?.punch || {};
  if (!P.want?.length || P.got?.join("\n") !== P.want.join("\n"))
    bad.push(
      `fx-repeat-punch's views:\n${(P.want || []).map((w, i) => `     got  ${P.got?.[i]}\n     want ${w}`).join("\n")}`,
    );
  if (!P.wantTrace?.length || P.trace?.join("\n") !== P.wantTrace.join("\n")) {
    const at = (P.trace || []).findIndex((l, i) => l !== P.wantTrace?.[i]);
    bad.push(
      `fx-repeat-punch's trace: ${P.trace?.length} lines, not ${P.wantTrace?.length}; first difference at line ${at + 1}: "${P.trace?.[at]}" for "${P.wantTrace?.[at]}"`,
    );
  }
  // Session 28: effect 13.
  const Q = p.shuffle?.shuffle || {};
  if (!Q.want?.length || Q.got?.join("\n") !== Q.want.join("\n"))
    bad.push(
      `fx-shuffle's views:\n${(Q.want || []).map((w, i) => `     got  ${Q.got?.[i]}\n     want ${w}`).join("\n")}`,
    );
  if (!Q.wantTrace?.length || Q.trace?.join("\n") !== Q.wantTrace.join("\n")) {
    const at = (Q.trace || []).findIndex((l, i) => l !== Q.wantTrace?.[i]);
    bad.push(
      `fx-shuffle's trace: ${Q.trace?.length} lines, not ${Q.wantTrace?.length}; first difference at line ${at + 1}: "${Q.trace?.[at]}" for "${Q.wantTrace?.[at]}"`,
    );
  }
  const W = p.written?.written || {};
  if (!W.want?.length || W.got?.join("\n") !== W.want.join("\n"))
    bad.push(
      `keeps-what-it-was-written-with's views:\n${(W.want || []).map((w, i) => `     got  ${W.got?.[i]}\n     want ${w}`).join("\n")}`,
    );
  const X = p.fxlatch?.fxlatch || {};
  const FX = 1 << 20,
    sent = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  const lanes = X.up1?.lane ?? 0,
    written = [...Array(16).keys()].filter((s) => (lanes >> s) & 1).length;
  const fxChecks = {
    "fx + key 11 by the computer keys":
      X.keys?.held === (FX | (1 << 10)) &&
      X.keys?.heard === 11 &&
      sent(X.keys?.sent, ["32 20 0 0", "32 10 0 0"]) &&
      sent(X.keys?.after, ["33 10 0 0", "33 20 0 0"]),
    "D78: Shift+click fx lights it and sends nothing":
      X.latched?.lit === true && X.latched?.held === 0 && sent(X.latched?.sent, []),
    "D78: a click sends fx down, then the key, and punches 2":
      X.click1?.held === (FX | (1 << 1)) && sent(X.click1?.sent, ["32 20 0 0", "32 1 0 0"]),
    "D78: its release sends the key up, then fx; the latch stays; steps took 2":
      sent(X.up1?.sent, ["33 1 0 0", "33 20 0 0"]) && X.up1?.lit === true && written >= 2,
    "D78: a bar with nothing clicked replays the lane and changes nothing":
      X.bar?.heard?.join() === "0,2" && sent(X.bar?.lanes, [lanes]) && sent(X.bar?.sent, []),
    "D78: a second click punches 3":
      X.click2?.held === (FX | (1 << 2)) &&
      sent(X.click2?.sent, ["32 20 0 0", "32 2 0 0"]) &&
      sent(X.up2?.sent, ["33 2 0 0", "33 20 0 0"]),
    "D78 item 5: sound's latch goes after a key, fx's stays":
      X.sound?.sel === 4 && X.sound?.soundLit === false && X.sound?.fxLit === true,
    "D78: Shift+click fx again lets it go; a click is then plain":
      X.off?.lit === false && sent(X.off?.sent, []) && sent(X.off?.click, ["32 1 0 0", "33 1 0 0"]),
    "D69: the through fx switch":
      X.through?.off === 0xfff7 &&
      sent(X.through?.sentOff, ["24 3 0 0"]) &&
      X.through?.lit === false &&
      X.through?.pressed === "false" &&
      X.through?.on === 0xffff &&
      sent(X.through?.sentOn, ["24 3 0 1"]),
  };
  for (const [name, ok] of Object.entries(fxChecks))
    if (!ok) bad.push(`${name}: ${JSON.stringify(X)}`);
  // Issue 101: the one-key shortcuts and the helper (D116, D119 items 3 and 6).
  const KY = p.keys?.keys || {};
  const keyChecks = {
    "space: the play key down and up, twice":
      sent(KY.space?.sent, ["32 21 0 0", "33 21 0 0"]) &&
      KY.space?.playing === 1 &&
      KY.space?.stopped === true,
    ". and ,: TEMPO one bpm up and down":
      sent(KY.tempoUp, ["4 0 0 121000"]) && sent(KY.tempoDown, ["4 0 0 120000"]),
    "> and <: SWING one up and down":
      sent(KY.swingUp, ["18 0 0 1"]) && sent(KY.swingDown, ["18 0 0 0"]),
    "- and =: the volume one down and up from pi_init's 12 (D168), the tempo kept":
      KY.volume?.down === 11 &&
      KY.volume?.up === 12 &&
      KY.volume?.held === 0 &&
      KY.volume?.tempo === 120000,
    "t g y h: PARAM 4096 from the hand":
      sent(KY.sliders, ["34 0 0 34096", "34 0 0 30000", "34 1 0 34096", "34 1 0 30000"]) &&
      KY.capA === 30000,
    "m: the menu opens on Sounds at once; esc shuts it":
      KY.m?.open === true &&
      KY.m.sheet === "sheetSounds" &&
      KY.m.sounds === true &&
      KY.m.shut === true,
    "?: Keys opens at once; esc and ? shut it; focus goes back to the menu target":
      KY.helper?.byKey === true &&
      KY.helper?.escClosed === true &&
      KY.helper?.focusBack === true &&
      KY.helper?.queryClosed === true,
    "the menu target, 48 by 48 in the corner, opens the list; its Keys row the helper; back to the list; esc":
      KY.helper?.corner === true &&
      KY.helper?.list === true &&
      KY.helper?.byMark === true &&
      KY.helper?.back === true &&
      KY.helper?.escClosed2 === true &&
      KY.helper?.focusBack2 === true,
    "the menu is a modal dialog named by its head, and Tab stays inside it":
      KY.dialog?.role === "dialog" &&
      KY.dialog.modal === "true" &&
      KY.dialog.name === "Keys" &&
      KY.dialog.wrap === true &&
      KY.dialog.wrapBack === true &&
      KY.dialog.held === true,
    "while the menu is open a grid key's computer key sends nothing": KY.helper?.quiet === true,
    "esc: every latch lets go, fx's too":
      sent(KY.esc?.before, [16, 20]) && sent(KY.esc?.after, []) && KY.esc?.lit === false,
  };
  for (const [name, ok] of Object.entries(keyChecks))
    if (!ok) bad.push(`${name}: ${JSON.stringify(KY)}`);
  // D192: the hint under a mouse is the key the map sends for it.
  const HN = KY.hints || {};
  const SPOKEN = { space: "Space", esc: "Escape", "?": "Shift+/" };
  const spoken = (hint) =>
    (hint || "")
      .split(" or ")
      .map((c) => SPOKEN[c] || c)
      .join(" ");
  // Each: whether it holds, and what to print when it does not.
  const wrongKeys = (HN.keys || []).filter(
    (h) => !h.downs.every((d) => d === `32 ${h.key} 0 0`) || h.spoken !== spoken(h.hint),
  );
  const hintChecks = {
    "hints: the computer key each of the 23 names presses it, play's two both": [
      HN.keys?.length === 23 && HN.keys[21].downs.length === 2 && wrongKeys.length === 0,
      wrongKeys,
    ],
    "hints: each slider's two keys move it up and down": [
      HN.sliders?.length === 2 &&
        HN.sliders.every(
          ({ up, down }, n) =>
            up?.way === "up" &&
            down?.way === "down" &&
            up.which === n &&
            down.which === n &&
            up.value > down.value,
        ),
      HN.sliders,
    ],
    "hints: the menu target's keys open the sheets they name": [
      HN.menu?.length === 2 && HN.menu.every((m) => m.opened === m.sheet) && HN.ask === true,
      [HN.menu, HN.ask],
    ],
    "hints: ? on the Keys row, esc on the buttons that shut": [
      HN.row?.opened === "helper" &&
        HN.row.spoken === spoken(HN.row.hint) &&
        HN.close?.shut === true &&
        HN.close.spoken === spoken(HN.close.hint) &&
        HN.notice?.shut === true &&
        HN.keep === "esc",
      [HN.row, HN.close, HN.notice, HN.keep],
    ],
    "hints: the pattern in the instrument's row has its sixteen names and no hint": [
      HN.panel?.place === "beside" &&
        HN.panel.open &&
        HN.panel.swap === false &&
        HN.panel.buttons === 16 &&
        HN.panel.hinted === 0,
      HN.panel,
    ],
    "hints: the display's key, and the Patterns row's, swaps the keys and the pattern": [
      HN.swap?.hint === "`" &&
        HN.swap.spoken === "`" &&
        HN.swap.row === "`" &&
        HN.swap.sent === 0 &&
        HN.swap.opened === "square" &&
        HN.swap.shut,
      HN.swap,
    ],
    "hints: every button and slider of the face has one, but duplicate and copy to, which no key presses":
      [HN.bare?.length === 0, HN.bare],
    "hints: none before a mouse comes, none under a finger": [
      HN.before === 0 && HN.touch === 0,
      [HN.before, HN.touch],
    ],
  };
  for (const [name, [ok, saw]] of Object.entries(hintChecks))
    if (!ok) bad.push(`${name}: ${JSON.stringify(saw)}`);
  // Issue 178: the menu's rows and sheets (D157 items 2 to 4), and Settings (item 3).
  const MN = p.menu?.menu || {},
    MO = p.motion?.motion || {},
    MK = p.motionkept?.motionkept || {};
  const ROWS = [
    ["rowPlaying", "Playing it"],
    ["rowKeys", "Keys"],
    ["rowBeat", "Beat"],
    ["rowPatterns", "Patterns"], // the ninth (D177, "third pass", item 2)
    ["rowSounds", "Sounds"],
    ["rowSettings", "Settings"],
    ["rowShare", "Share"],
    ["rowWatch", "Watch a PO-12 played"],
    ["rowCredits", "Credits"],
  ];
  const oneSheet = (id, head) =>
    MN.sheets?.[id]?.shown === true &&
    MN.sheets[id].others === 1 &&
    MN.sheets[id].head === head &&
    MN.sheets[id].back === true &&
    MN.sheets[id].focus === "menuClose";
  const link = (l, href, text) =>
    l?.href === href &&
    l.target === "_blank" &&
    l.rel === "noopener noreferrer" &&
    l.ref === "no-referrer" &&
    l.text === text;
  const menuChecks = {
    "the menu: nine rows, Playing it first, in the order ruled":
      JSON.stringify(MN.rows) === JSON.stringify(ROWS),
    "the menu: each row but Share and Patterns opens its own sheet alone, named in the head":
      ROWS.filter(([id]) => !["rowShare", "rowPatterns"].includes(id)).every(([id, head]) =>
        oneSheet(id, head),
      ) &&
      !MN.sheets?.rowShare &&
      !MN.sheets?.rowPatterns,
    "the menu: the ids inside Beat and Sounds, and the build line in Credits":
      MN.beatIds === true && MN.soundIds === true && MN.credits === true,
    "the menu: Playing it starts with five lines; Settings holds three choices":
      MN.five === 5 &&
      JSON.stringify(MN.motions) === JSON.stringify(["as the system asks", "on", "off"]),
    "the menu: the two videos are links out, credited, in a new tab with no referrer":
      link(MN.links?.[0], "https://www.youtube.com/watch?v=nlD7HYoXkLE", "Ricky Tinez, 2018") &&
      link(MN.links?.[1], "https://www.youtube.com/watch?v=suClJvy4rX0", "XNB, 2022"),
    "the menu: one line above them says they are other people's and this is not affiliated":
      MN.lineFirst === true &&
      /other people's videos/.test(MN.line || "") &&
      /not affiliated/.test(MN.line || ""),
    "the menu: nothing embeds a video, and nothing of one was loaded":
      MN.embeds === 0 && Array.isArray(MN.loaded) && MN.loaded.length === 0,
    "Settings: as the system asks, at first":
      MO.first?.motion === "system" &&
      MO.first.stored === null &&
      JSON.stringify(MO.first.checked) === '["motionSystem"]',
    "Settings: on, kept, woven still, and nothing drawn gliding":
      MO.on?.motion === "on" &&
      MO.on.reduced === true &&
      MO.on.stored === "on" &&
      JSON.stringify(MO.on.checked) === '["motionOn"]' &&
      MO.on.css === "still" &&
      MO.on.drawn?.drawings > 10 &&
      MO.on.drawn.glides === 0,
    "Settings: off, kept, woven moving, and drawn gliding whatever the browser asks":
      MO.off?.motion === "off" &&
      MO.off.reduced === false &&
      MO.off.stored === "off" &&
      JSON.stringify(MO.off.checked) === '["motionOff"]' &&
      MO.off.css === "moving" &&
      MO.off.drawn?.drawings > 10 &&
      MO.off.drawn.glides > 0,
    "Settings: on is still on after a reload":
      MO.left?.stored === "on" &&
      MK.kept?.motion === "on" &&
      MK.kept.reduced === true &&
      JSON.stringify(MK.kept.checked) === '["motionOn"]' &&
      MK.kept.css === "still",
    "Settings: back to the system's, kept as that, and the page follows the browser":
      MK.system?.motion === "system" &&
      MK.system.stored === "system" &&
      MK.system.reduced === MK.system.prefers &&
      MK.system.prefers === REDUCED,
  };
  // The scale (D227): E minor on the tone, by fixtures/snap.txt's positions.
  const SC = p.scale?.scale || {},
    SK = p.scalekept?.scalekept || {},
    E_MINOR = [
      0, 5462, 8192, 13654, 19115, 24576, 27307, 32768, 38229, 40960, 46421, 51882, 57344, 60074,
      65535,
    ];
  const said = (got, want) => JSON.stringify(got) === JSON.stringify(want);
  const scaleChecks = {
    "the scale: off at first, and a key a 16th":
      said(SC.first, { root: 0, kind: 0, stored: null }) &&
      said(SC.off, {
        sent: [
          [0, 36864],
          [0, 32768],
        ],
        caps: [32768, 32768],
      }),
    "the scale: chosen and kept, and choosing it moves nothing":
      said(SC.chosen, { root: 4, kind: 2, stored: "4 2" }) &&
      said(SC.still, { sent: [], caps: [32768, 32768] }),
    "the scale: a key is a note, the cap on it, and slider B as ever": said(SC.keys, {
      sent: [
        [0, 38229],
        [0, 40960],
        [0, 46421],
        [0, 40960],
        [1, 36864],
      ],
      caps: [40960, 36864],
    }),
    "the scale: a finger goes from note to note, up to the top":
      SC.drag?.sent.length > 5 &&
      SC.drag.sent.every(
        ([n, v], i, all) => !n && E_MINOR.includes(v) && v >= (all[i - 1]?.[1] ?? 0),
      ) &&
      new Set(SC.drag.sent.map(([, v]) => v)).size > 4 &&
      SC.drag.caps[0] === 65535,
    "the scale: a drum's slider A is untouched": said(SC.drum?.sent, [[0, 36864]]),
    "the scale: there after a reload":
      said(SK.kept, { root: 4, kind: 2 }) && said(SK.lists, ["E", "minor", false]),
  };
  for (const [name, ok] of Object.entries(scaleChecks))
    if (!ok) bad.push(`${name}: ${JSON.stringify({ SC, SK })}`);
  for (const [name, ok] of Object.entries(menuChecks))
    if (!ok) bad.push(`${name}: ${JSON.stringify({ MN, MO, MK }).slice(0, 1500)}`);
  // Issues 5 and 322: the pattern (D190, D200, D212; ENGINE.md §22).
  const PT = p.panel?.pat || {},
    PD = p.panel?.panel || {};
  for (const r of phases)
    for (const d of r.panel?.bad || []) bad.push(`phase ${r.phase}: the panel: ${d}`);
  const eq = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  const panelChecks = {
    "it is beside the keys from the start, and there is nothing to swap": eq(PT.opened, {
      open: true,
      role: "region",
      swap: false,
    }),
    "a name sends sound and key n, and chooses that sound":
      PT.tabs?.length === 3 &&
      PT.tabs.every(
        ([t, sel, s]) =>
          sel === t && eq(s, ["32 16 0 0", `32 ${t} 0 0`, `33 ${t} 0 0`, "33 16 0 0"]),
      ),
    "beside, a cell under a mouse is one CELL, and under a finger":
      eq(PT.cells, ["36 4 6 0", "36 4 6 0", "36 4 9 0"]) &&
      eq(PT.cellsTouched, ["36 4 6 0", "36 4 6 0"]),
    "its row is chosen, its step flipped, each press heard once, write mode as it was": eq(
      PT.cellView,
      { chosen: 4, field: 1 << 9, fired: 3, write: 2, row: 1 << 9 },
    ),
    "its rows are the steps entered, a set cell ecru and an unset one tile":
      PT.rows?.length === 16 &&
      eq(PT.rows, PT.wantRows) &&
      eq(PT.colours, ["rgb(242, 232, 208)", "rgb(43, 41, 66)"]),
    "the steps entered beside it are the steps the engine plays": eq(PT.trace, sixteenths.expect),
    "copy takes a key: the free one framed, its own cancels, an unused one is copied and joins": eq(
      [PT.copy, PT.copyFree, PT.copyActive, PT.copyUnused],
      [
        [[], [true, "copying", null]],
        [2, "free"],
        [[], [true, "rest", null]],
        [
          ["39 0 0 4", "28 0 0 4"],
          [true, "rest", null],
        ],
      ],
    ),
    "copy onto a used one wants its second press": eq(
      [PT.copyOnce, PT.copyTwice],
      [
        [[], [true, "copying", 4], "again"],
        [["39 0 0 4"], [true, "rest", null]],
      ],
    ),
    "+ stays on, and a key is one CHAIN and no finger": eq(
      [PT.add, PT.added],
      [
        [[], [true, "adding", null]],
        [["28 0 0 4", "28 0 0 0"], "0440", [true, "adding", null]],
      ],
    ),
    "play leaves + on, and copy reads done and finishes": eq(
      [PT.addPlay, PT.addCopy],
      [
        [
          ["32 21 0 0", "33 21 0 0", "32 21 0 0", "33 21 0 0"],
          [true, "adding", null],
        ],
        ["done", [], [true, "rest", null], "copy"],
      ],
    ),
    "a place tapped loops, copy copies it, the copy joins, and a place taps again": eq(PT.loop, [
      ["37 2 2 1"],
      [],
      ["39 4 0 11", "28 0 0 11"],
      ["37 2 2 1"],
    ]),
    "a place down and a key is the key's sound, and the place loops as it lifts": eq(PT.gripped, [
      ["32 12 0 0", "33 12 0 0"],
      ["37 1 1 1"],
      [true, "rest", null],
    ]),
    "remove is one REMOVE, by a keyboard too, and does nothing to the last place": eq(PT.removed, [
      ["38 0 0 0"],
      ["38 0 0 0"],
      ["38 0 0 0"],
      [],
      1,
    ]),
    "esc finishes it, the menu too, a function key, which is itself, and pattern": eq(
      PT.gone,
      [[], [], ["32 19 0 0", "33 19 0 0"], []].map((sent) => [sent, [true, "rest", null]]),
    ),
    "neither esc nor the backquote shuts the steps beside the keys": eq(PT.stays, [
      [true, "rest", null],
      true,
    ]),
    "beside, space with a name focused is play": eq(PT.space, ["32 21 0 0", "33 21 0 0"]),
    "the sixteenth place leaves it adding, done finishes, and there is no +": eq(PT.full, [
      ["28 0 0 3"],
      16,
      [true, "adding", null],
      [],
      false,
    ]),
    "in a window without the room the keys are up at first, and their word is lit": eq(
      PT.squareFirst,
      [false, true],
    ),
    "in the keys' place: from its row, no dialog, the keys gone and the panel shut": eq(PT.square, {
      open: true,
      place: "square",
      menu: false,
      role: "img",
      label: "pattern 1: every sound's steps",
      keys: 0,
      panel: true,
      steps: true,
    }),
    "the display and the backquote swap them, either way, and send nothing": eq(PT.swaps, [
      ["swap", false, []],
      ["swap", true, []],
      ["Backquote", false, []],
      ["Backquote", true, []],
    ]),
    "in the keys' place a cell under a finger is one CELL, and a latch stays":
      PT.squareCells?.sent.length === 2 &&
      eq(PT.squareCells.sent, PT.squareCells.want) &&
      PT.squareCells.chosen === 5 &&
      PT.squareCells.latched &&
      PT.squareCells.up,
    "in the keys' place the computer keys and the function keys are themselves": eq(PT.squareKeys, [
      "32 4 0 0",
      "33 4 0 0",
      "32 16 0 0",
      "33 16 0 0",
    ]),
    "a finger on a key stays the key's when the pattern returns, and when the display swaps": eq(
      PT.fingers,
      [
        [["32 16 0 0", "32 2 0 0"], false],
        [["33 16 0 0"], true],
        [["33 2 0 0"], true],
        [["32 5 0 0"], false],
        [[], true],
        [["33 5 0 0"], true],
      ],
    ),
    "sound, pattern, bpm and fx bring the keys back while held; function, play and write do not":
      eq(
        PT.holds,
        [16, 17, 18, 19, 20, 21, 22].map((k) => {
          const back = [16, 17, 18, 20].includes(k);
          return [k, !back, back ? 16 : 0, back, true];
        }),
      ),
    "pattern on keeps them back until it is off": eq(PT.latchedBack, [false, false, true]),
    "with the steps up, + brings the keys, and done the steps": eq(PT.squareAdd, [
      [],
      false,
      16,
      ["28 0 0 2"],
      false,
      [],
      true,
    ]),
    "and copy brings them for one key": eq(PT.squareCopy, [
      [],
      false,
      ["39 0 0 9", "28 0 0 9"],
      true,
    ]),
    "the display swaps what is in sight, and finishes": eq(PT.squareSwap, [
      [true, "rest", null],
      true,
    ]),
    "pattern stays on after a key, until done": eq(PT.latched, [
      ["32 2 0 0", "33 2 0 0"],
      ["33 17 0 0"],
      0,
    ]),
    "a window that gains the room finishes": eq(PT.widened, [true, "rest", null]),
    "esc lets the latches go, then brings the keys back": eq(PT.squareEscs, [
      [true, 0],
      [false, 0],
    ]),
    "its drawings in the keys' place were held to the view, an effect heard among them":
      PD.squares > 30 && PD.squareHeads > 10 && PD.quiet > 0 && PD.named > 20,
    "with all sixteen used, no key is framed as free": eq(PT.noneFree, 0),
    "the chain line was held to the view, one that waits lit and dark, and a step through an effect":
      PD.lines > 100 &&
      PD.choosing > 20 &&
      PD.waitsLit > 0 &&
      PD.waitsDark > 0 &&
      PD.ferns > 0 &&
      PD.loops > 0 &&
      PD.loopWaits > 0,
    "its drawings were held to the view, the playhead and a core among them":
      PD.checked > 50 && PD.heads > 20 && PD.cores > 5,
  };
  // Said without its trace and views, which would push the rest out of the message.
  const panelSaid = JSON.stringify({ PT, PD }, (k, x) =>
    k === "trace" || k === "view" ? undefined : x,
  );
  for (const [name, ok] of Object.entries(panelChecks))
    if (!ok) bad.push(`the pattern: ${name}: ${panelSaid}`);
  // Session 14: the weave. Every drawing's cells held to pi_weave; then what moves.
  const woven = phases.reduce((n, r) => n + (r.weave?.checked ?? 0), 0);
  if (woven <= 50) bad.push(`only ${woven} drawings of the weave checked`);
  for (const r of phases)
    for (const d of r.weave?.bad || [])
      bad.push(`phase ${r.phase}: the weave is not pi_weave's: ${d}`);
  const S = p.still?.still || {},
    prefers = phases.some((r) => r.weave?.prefers);
  if (prefers !== REDUCED)
    bad.push(
      `the browser's prefers-reduced-motion is ${prefers}, and this run asked for ${REDUCED}`,
    );
  if (!(S.moving?.drawings > 20 && S.reduced?.drawings > 20))
    bad.push(`the weave was not seen moving: ${JSON.stringify(S)}`);
  else {
    if (!prefers && !(S.moving.glides > 0))
      bad.push(`playing, and no drawing glided: ${JSON.stringify(S.moving)}`);
    if (!prefers && !(S.moving.travel >= 4))
      bad.push(`the cloth did not glide inside a step: ${JSON.stringify(S.moving)}`);
    if (prefers && !(S.moving.glides === 0 && S.moving.travel === 1))
      bad.push(
        `the browser asks for reduced motion and the weave moved: ${JSON.stringify(S.moving)}`,
      );
    if (S.reduced.glides !== 0)
      bad.push(`reduced motion drew a glide: ${JSON.stringify(S.reduced)}`);
    if (S.reduced.travel !== 1)
      bad.push(`reduced motion and the weave moved inside a step: ${JSON.stringify(S.reduced)}`);
    if (S.stoppedPaints !== 0) bad.push(`stopped, the weave was painted ${S.stoppedPaints} times`);
  }
  // Issue 141 (ENGINE.md §21; D133, D135, D136), written before the page's code changed.
  // The four patterns-* fixtures by touch: their views, as text (format 5), and their traces.
  const heard = p.heard?.heard || {};
  if (
    !(
      heard.on?.playing === 0 &&
      heard.on.fired?.join() === "trig 2" &&
      heard.off?.playing === 0 &&
      heard.off.fired?.join() === "trig 2"
    )
  )
    bad.push(
      `D191, D195: stopped, write on: step 3 on fired ${JSON.stringify(heard.on)}, not sound 3 once; off fired ${JSON.stringify(heard.off)}, not sound 3 once`,
    );
  for (const [name, key] of [
    ["patterns-choose-and-play", "pchoose"],
    ["patterns-chain", "pchain"],
    ["patterns-copy-and-clear", "pcopy"],
    ["patterns-change-playing", "pchange"],
    // Issue 322 (§13, D191, D195): a step written while stopped is heard, by the same player.
    ["writes-are-heard-stopped", "heard"],
  ]) {
    const F = p[key]?.[key] || {};
    if (!F.want?.length || F.got?.join("\n") !== F.want.join("\n"))
      bad.push(
        `${name}'s views:\n${(F.want || []).map((w, i) => `     got  ${F.got?.[i]}\n     want ${w}`).join("\n")}`,
      );
    if (!F.wantTrace?.length || F.trace?.join("\n") !== F.wantTrace.join("\n")) {
      const at = (F.trace || []).findIndex((l, i) => l !== F.wantTrace?.[i]);
      bad.push(
        `${name}'s trace: ${F.trace?.length} lines, not ${F.wantTrace?.length}; first difference at line ${at + 1}: "${F.trace?.[at]}" for "${F.wantTrace?.[at]}"`,
      );
    }
  }
  // D135 by a mouse and the keys; the lights while pattern is down; the display; the throttle.
  const D = p.pshift?.pshift || {},
    same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  const flickerOk = (F) =>
    F?.first === 1 &&
    F.inner?.length >= 3 &&
    F.inner.every((d) => d >= 190 && d <= 340) &&
    F.active?.length === 1;
  const T = D.throttle || {};
  const shiftChecks = {
    "D222: a click leaves pattern on and lit, through three keys":
      D.mouse?.afterFirst?.held === 1 << 17 &&
      D.mouse.afterFirst.lit === true &&
      same(D.mouse.afterFirst.latched, []) &&
      D.mouse.afterThird?.held === 1 << 17 &&
      D.mouse.afterThird.lit === true,
    "D222: pattern again ends the chain, 2 3 1, pattern let go":
      D.mouse?.end?.chain === "120" &&
      D.mouse.end.pat === 1 &&
      D.mouse.end.held === 0 &&
      D.mouse.end.lit === false &&
      same(D.mouse.end.latched, []),
    "D222 by the computer keys: 8, 3, 4, 8, with Shift or without":
      D.keys?.afterFirst?.held === 1 << 17 &&
      same(D.keys.afterFirst.latched, []) &&
      D.keys?.end?.chain === "23" &&
      D.keys.end.held === 0 &&
      same(D.keys.end.latched, []),
    "D135 item 2: Shift+click write latches it and flips write mode":
      D.copy?.writeLatched?.held === 1 << 22 &&
      D.copy.writeLatched.write === 1 &&
      D.copy.writeLatched.lit === true,
    "D135 item 2: Shift+click write, pattern, click 6 copies; write mode back; both let go":
      D.copy?.end?.used === 0x24 &&
      D.copy.end.pat === 2 &&
      D.copy.end.write === 0 &&
      same(D.copy.end.latched, []) &&
      same(D.copy.end.lit, [false, false]),
    "D135 item 2 by the computer keys: Shift+p, Shift+8, e copies to 7":
      D.copyKeys?.used === 0x64 &&
      D.copyKeys.pat === 2 &&
      D.copyKeys.write === 0 &&
      same(D.copyKeys.latched, []),
    "clear by a mouse: Shift+click function, click pattern: the active pattern only":
      D.clear?.used === 0x60 && D.clear.pat === 2,
    "esc lets pattern go": D.esc?.held === 0 && same(D.esc.latched, []),
    "§21: an empty active pattern flickers, stopped (⚠ open (empty flicker))":
      flickerOk(D.flickerEmpty) &&
      same(D.flickerEmpty.used, [0]) &&
      D.afterFlicker?.on === !!D.afterFlicker?.field,
    "§21: playing, the active pattern flickers while pattern is held":
      flickerOk(D.flickerPlaying) && same(D.flickerPlaying.used, [1]),
    "§21: playing with pattern held, no frame, core or twill was drawn where each would show":
      D.hidden?.framesHidden > 10 && D.hidden?.coresHidden > 0 && D.hidden?.twillsHidden > 0,
    "§21: the display says the pattern waiting, then the chain's place":
      D.waiting === "pattern 6 → 7" && D.landed === "pattern 7 1/2",
    "§21: a slider drag of many changes saves at most four times a second, and its last value":
      T.params >= 100 &&
      T.saves >= 2 &&
      T.saves <= Math.ceil(T.dragMs / 250) + 2 &&
      T.gaps?.every((g) => g >= 150) &&
      T.lastSaved === T.last,
  };
  for (const [name, ok] of Object.entries(shiftChecks))
    if (!ok) bad.push(`${name}: ${JSON.stringify(D)}`);
  const PH = phases.reduce((t, r) => {
    for (const k of Object.keys(r.pheld || {})) t[k] = (t[k] || 0) + r.pheld[k];
    return t;
  }, {});
  if (!(PH.chainShown > 0 && PH.nextShown > 0))
    bad.push(
      `§21: the display never drew a chain's place or a waiting pattern: ${JSON.stringify(PH)}`,
    );
  // A beat saved before this (§21): a version 4 snapshot in the page's storage loads and plays as it did.
  const O = p.old?.old || {};
  const oldOk =
    O.loaded === 0 &&
    O.keptVersion === 4 &&
    O.keptSize === 1464 &&
    O.view?.pat === 0 &&
    O.view?.chain === "0" &&
    O.saved?.version === 5 &&
    O.saved?.size === 1640 &&
    O.saved?.written === 1 &&
    O.trace?.join("\n") === want.join("\n");
  if (!oldOk)
    bad.push(
      `a version 4 beat from the page's storage: ${JSON.stringify({ ...O, trace: O.trace?.length })}`,
    );
  // The beat file (docs/BEAT.md; issue 141's last box), through the page's buttons and file input.
  const B = p.beat?.beat || {};
  const beatChecks = {
    "a refused file shows the crate's message and changes nothing":
      !!B.bad?.want && B.bad.got === B.bad.want && B.bad.ask === false && B.bad.unchanged === true,
    "a newer beat file shows the crate's message and changes nothing":
      /this is beat 2/.test(B.newer?.want || "") &&
      B.newer.got === B.newer.want &&
      B.newer.ask === false &&
      B.newer.unchanged === true,
    "opening asks first; keeping the beat changes nothing":
      B.ask?.shown === true &&
      /replaces the beat here/.test(B.ask.text) &&
      B.kept?.hidden === true &&
      B.kept.unchanged === true,
    "the worked example opens": B.opened === "Opened Four and a fill." && B.loaded === 0,
    "saved, it is the file byte for byte":
      B.saved?.same === true &&
      B.saved.name === "four-and-a-fill.beat" &&
      B.saveSaid === "Saved four-and-a-fill.beat.",
    "own 9 is said on opening":
      B.own ===
      "Opened Four and a fill. Key 9 used its writer's own sample; playing the starter pack's.",
  };
  for (const [name, ok] of Object.entries(beatChecks))
    if (!ok)
      bad.push(
        `${name}: ${JSON.stringify({ ...B, trace: undefined, wantTrace: undefined, views: undefined, wantViews: undefined })}`,
      );
  if (!B.wantViews?.length || B.views?.join("\n") !== B.wantViews.join("\n"))
    bad.push(
      `beat-four-and-a-fill's views:\n${(B.wantViews || []).map((w, i) => `     got  ${B.views?.[i]}\n     want ${w}`).join("\n")}`,
    );
  if (!B.wantTrace?.length || B.trace?.join("\n") !== B.wantTrace.join("\n")) {
    const at = (B.trace || []).findIndex((l, i) => l !== B.wantTrace?.[i]);
    bad.push(
      `beat-four-and-a-fill's trace: ${B.trace?.length} lines, not ${B.wantTrace?.length}; first difference at line ${at + 1}: "${B.trace?.[at]}" for "${B.wantTrace?.[at]}"`,
    );
  }
  // The bank and the beat a new player opens on (issue 164; D141, D142, proposed).
  const F = p.first?.first || {},
    KP = p.kept?.kept || {},
    BB = p.badbank?.badbank || {};
  const bankChecks = {
    "a first start opens on the bank's first beat, pib_read of the file, byte for byte":
      F.loaded === 0 &&
      F.defaultIsFile === true &&
      F.engineIsFile === true &&
      /^A new beat: /.test(F.said || ""),
    "beat-amen-break is the bank's first beat (bank.txt's first line moved: the fixture must follow it)":
      F.fixtureIsDefault === true,
    "the Beats list shows every beat in bank.txt": F.shown > 1 && F.lastHidden === true,
    "a beat from the list replaces the beat and keeps the one replaced, in the storage too":
      F.secondLoaded === true &&
      F.keptIsDefault === true &&
      F.keptStored === true &&
      F.lastShown === true,
    "Your last beat brings the replaced beat back":
      F.backLoaded === true && F.backKeptIsSecond === true,
    "Empty gives pi_init's beat, and keeps the one it replaced":
      F.emptyLoaded === true &&
      F.emptyView?.used === 0 &&
      F.emptyView?.chain === 1 &&
      F.emptyKeptIsDefault === true,
    "a beat opened while a latched write records a slider stands as it was opened, write still down (D231)":
      F.recorded === true && F.openedStands === true && F.writeStill === true,
    "under ?auto the page keeps no beat of its own, the default included": F.stored === null,
    "a beat stored wins over the default":
      KP.loaded === 0 &&
      KP.isMine === true &&
      KP.defaultOpened === false &&
      !/new beat/.test(KP.said || ""),
    "a bank whose first beat does not read: empty, and why":
      /^Started empty: the bank's first beat did not open: amen-break\.beat: line 2/.test(
        BB.said || "",
      ) &&
      BB.loaded === null &&
      BB.isEmpty === true &&
      BB.firstDisabled === true,
  };
  for (const [name, ok] of Object.entries(bankChecks))
    if (!ok)
      bad.push(
        `${name}: ${JSON.stringify({ first: { ...F, trace: undefined, wantTrace: undefined, views: undefined, wantViews: undefined }, kept: KP, badbank: BB })}`,
      );
  if (!F.wantViews?.length || F.views?.join("\n") !== F.wantViews.join("\n"))
    bad.push(
      `the default's views (beat-amen-break):\n${(F.wantViews || []).map((w, i) => `     got  ${F.views?.[i]}\n     want ${w}`).join("\n")}`,
    );
  if (!F.wantTrace?.length || F.trace?.join("\n") !== F.wantTrace.join("\n")) {
    const at = (F.trace || []).findIndex((l, i) => l !== F.wantTrace?.[i]);
    bad.push(
      `the default's trace (beat-amen-break): ${F.trace?.length} lines, not ${F.wantTrace?.length}; first difference at line ${at + 1}: "${F.trace?.[at]}" for "${F.wantTrace?.[at]}"`,
    );
  }
  for (const r of phases)
    if (r.defaultOpened !== (r.phase === "first"))
      bad.push(
        `phase ${r.phase}: opened on the bank's first beat: ${r.defaultOpened} (D142 item 5: only a person's first start does)`,
      );
  // Share (issue 7; D145 item 1, D147): the link Share makes is the Amen's, at the page's address.
  const SH = p.share?.share || {};
  const shareChecks = {
    "Share: a row of the menu that shuts it and shares at once":
      SH.row?.text === "Sharethis whole beat, as a link" && SH.row?.shut === true,
    "Share: the share sheet gets the beat's name, words that say it is the whole beat, all its patterns, and a link at the page's own address":
      SH.loaded === 0 &&
      SH.isAmen === true &&
      SH.sheet?.title === "Amen Break" &&
      SH.sheet?.text ===
        "A whole beat for Pocket Instruments' Rhythm: Amen Break, all 4 patterns" &&
      SH.sheet?.page === true &&
      SH.sheet?.notice === false &&
      SH.sheet?.said === "Shared: the whole beat, Amen Break, all 4 patterns.",
    "Share: its link reads back, by the check's own pib_link_read, to the Amen's snapshot byte for byte":
      SH.sheet?.opens === true,
    "Share: a sheet closed without sharing says nothing more":
      SH.closed?.said === "" && SH.closed?.notice === false,
    "Share: with no share sheet, the clipboard, and the page says so":
      SH.clip?.shown === true &&
      SH.clip.same === true &&
      SH.clip.field === false &&
      SH.clip.closed === true &&
      SH.clip.focus === "menumark" &&
      SH.clip.text ===
        `Link copied: the whole beat, Amen Break, all 4 patterns (${SH.sheet?.length} characters).`,
    "Share: with the clipboard refused, the link in a field, selected; esc closes it":
      SH.field?.shown === true &&
      SH.field.same === true &&
      SH.field.visible === true &&
      SH.field.selected === true &&
      SH.field.closed === true &&
      SH.field.text === "Copy this link: the whole beat, Amen Break, all 4 patterns.",
  };
  for (const [name, ok] of Object.entries(shareChecks))
    if (!ok) bad.push(`${name}: ${JSON.stringify(SH)}`);
  const p6 = one.p6 || {};
  const label =
    p6.hex && new RegExp(`^# straight-sixteenths .* snapshot ${p6.hex}$`, "m").test(report);
  if (!p6.playing) bad.push("P6: it was not playing while the keys went in");
  if (!label)
    bad.push(
      `P6: the page's snapshot is not one the wasm host ran straight-sixteenths from: ${p6.hex}`,
    );
  if (p6.stored !== p6.hex)
    bad.push("P6: what the browser kept is not the snapshot the page was sent");
  const whites = phases.reduce((n, r) => n + (r.core ? 1 : 0), 0);
  return { bad, drawn, p6, pw, whites, woven, S, D, PD };
}

// Three minutes since D210, two until then: it stops a page that hangs, and judges nothing else.
const LIMIT = 180000;

// One launch in a throwaway profile, at `at`, until the page says it is done: its phases in
// `results`, and whether it finished within LIMIT. What its console said of the page's
// Content Security Policy is added to `policyMet`.
const policyMet = [];
async function runIn(name, at) {
  results = [];
  const profile = profileDir(`pi-play-${name}-`);
  const done = new Promise((r) => (finished = r));
  const child = await launch(name, profile, at);
  const ok = await Promise.race([
    done.then(() => true),
    new Promise((r) => setTimeout(() => r(false), LIMIT)),
  ]);
  finished = null;
  await new Promise((r) => setTimeout(r, 300)); // a last message still on its way from the console
  policyMet.push(...policy);
  child.kill();
  await new Promise((r) => setTimeout(r, 500));
  rmSync(profile, { recursive: true, force: true, ...RETRY });
  return ok;
}

// The link's second launch (issue 7; D144, D147): Share's own link in a fresh profile, so nothing
// is stored: "linkfirst" opens it without asking and plays beat-amen-break; then "linkask", a beat
// of the player's own stored, is asked, and every answer and refusal holds.
function judgeLinks(phases, link) {
  const bad = [];
  const p = Object.fromEntries(phases.map((r) => [r.phase, r]));
  for (const r of phases) for (const f of r.failed) bad.push(`phase ${r.phase}: ${f}`);
  for (const r of phases)
    for (const d of [...(r.drawn?.bad || []), ...(r.weave?.bad || []), ...(r.core?.bad || [])])
      bad.push(`phase ${r.phase}: a drawing: ${d}`);
  for (const name of ["linkfirst", "linkask"])
    if (!p[name]) bad.push(`phase ${name} never reported`);
  for (const r of phases)
    if (r.defaultOpened)
      bad.push(`phase ${r.phase}: opened on the bank's first beat, not the link's`);
  const F = p.linkfirst?.linkfirst || {},
    A = p.linkask?.linkask || {};
  const frag = link.slice(link.indexOf("#"));
  const whole = "the whole beat, Amen Break, all 4 patterns";
  const checks = {
    "a new player is not asked: the link's beat opens in place of the bank's, and is stored":
      F.loaded === 0 &&
      F.isAmen === true &&
      F.asked === false &&
      F.stored === true &&
      F.said === `Opened from a link: ${whole}.`,
    "the link leaves the address once opened": F.seen === frag && F.hash === "",
    "over a beat of the player's own, the prompt: its title, the beat's name, all its patterns, chain, tempo, credit, and that it replaces the whole beat":
      A.loaded === 0 &&
      A.asked === true &&
      A.prompt?.name === "Amen Break" &&
      A.prompt.what === "All 4 patterns, chain 1 2 3 4, 136 bpm" &&
      A.prompt.head === "Open a whole beat from a link?" &&
      A.prompt.credit.length > 0 &&
      A.prompt.ownHidden === true &&
      A.prompt.whole === "It replaces your whole beat, all its patterns.",
    "until answered nothing changes, and the link stays in the address":
      A.whileAsked?.hash === true && A.whileAsked.mine === true,
    "Keep mine: nothing changes, and the link leaves the address":
      A.keep?.said === "Kept yours: the link's beat was not opened." &&
      A.keep.hidden === true &&
      A.keep.mine === true &&
      A.keep.hash === "" &&
      A.keep.last === null,
    "the link again, by the address: asked again; Save yours as a file first saves it, and the prompt stays":
      A.again === true &&
      A.save?.name === "four-and-a-fill.beat" &&
      A.save.same === true &&
      A.save.stays === true &&
      A.save.said === "Saved four-and-a-fill.beat.",
    "Open it: the link's beat, the player's kept as Your last beat, in the storage too; the link leaves the address":
      A.open?.loaded === true &&
      A.open.hidden === true &&
      A.open.hash === "" &&
      A.open.last === true &&
      A.open.lastStored === true &&
      A.open.lastShown === true &&
      A.open.said === `Opened from a link: ${whole}.`,
    "the same beat again, after it has played: already open, not asked":
      A.same?.said === "This beat is already open: Amen Break." &&
      A.same.asked === false &&
      A.same.hash === "" &&
      A.same.playedSame === true,
  };
  const shown = {
    linkfirst: {
      ...F,
      trace: undefined,
      wantTrace: undefined,
      views: undefined,
      wantViews: undefined,
      seen: F.seen?.slice(0, 40),
    },
    linkask: { ...A, refused: undefined },
  };
  for (const [name, ok] of Object.entries(checks))
    if (!ok) bad.push(`${name}: ${JSON.stringify(shown)}`);
  for (const name of [
    "damaged",
    "cut",
    "newer-form",
    "newer-beat",
    "sampler",
    "too-long",
    "bomb",
  ]) {
    const R = A.refused?.[name] || {};
    if (
      !(
        !!R.want &&
        R.said === R.want &&
        R.unchanged === true &&
        R.stays === true &&
        R.asked === false &&
        R.notice === true
      )
    )
      bad.push(
        `a refused link (${name}) says why, changes nothing and stays in the address: ${JSON.stringify(R)}`,
      );
  }
  if (!F.wantViews?.length || F.views?.join("\n") !== F.wantViews.join("\n"))
    bad.push(
      `the link's beat's views (beat-amen-break):\n${(F.wantViews || []).map((w, i) => `     got  ${F.views?.[i]}\n     want ${w}`).join("\n")}`,
    );
  if (!F.wantTrace?.length || F.trace?.join("\n") !== F.wantTrace.join("\n")) {
    const at = (F.trace || []).findIndex((l, i) => l !== F.wantTrace?.[i]);
    bad.push(
      `the link's beat's trace (beat-amen-break): ${F.trace?.length} lines, not ${F.wantTrace?.length}; first difference at line ${at + 1}: "${F.trace?.[at]}" for "${F.wantTrace?.[at]}"`,
    );
  }
  console.log(
    `  the link: Share's (${link.length} characters) opened in a fresh profile: ${F.trace?.length ?? 0} trace lines of beat-amen-break; then asked over a stored beat, ${Object.keys(A.refused || {}).length} refusals`,
  );
  return bad;
}

let ran = 0,
  failed = 0;
for (const name of browsers) {
  if (spawnSync("sh", ["-c", `command -v ${name}`]).status !== 0) {
    console.log(`play ${name}: not installed, skipped`);
    continue;
  }
  ran++;
  const ok = await runIn(name, url);
  const { bad, drawn, p6, pw, whites, woven, S, D, PD } = judge(results);
  if (!ok) bad.unshift("the page did not finish within three minutes");
  // Issue 7: the link Share made, opened in a fresh profile (a new player), then over a beat.
  const main = results;
  const link = main.find((r) => r.phase === "share")?.share?.link;
  if (!link) bad.push("Share made no link to open");
  else {
    const linkOk = await runIn(name, link.replace("#", "?auto=linkfirst#"));
    if (!linkOk) bad.push("the link's page did not finish within three minutes");
    bad.push(...judgeLinks(results, link));
    if (process.env.PI_DEBUG)
      console.log(
        JSON.stringify(
          results.map((r) => ({ ...r, trace: undefined, wantTrace: undefined })),
          null,
          1,
        ),
      );
    results = main;
  }
  // D185 item 7: nothing the page did, in either launch, met its Content Security Policy.
  for (const m of new Set(policyMet)) bad.push(`the Content Security Policy (D185): ${m}`);
  const policySeen = policyMet.length;
  policyMet.length = 0;
  if (bad.length) failed++;
  if (process.env.PI_DEBUG)
    console.log(
      JSON.stringify(
        results.map((r) => ({ ...r, trace: undefined })),
        null,
        1,
      ),
    );
  const one = results.find((r) => r.phase === "1");
  console.log(
    `play ${name} at ${one?.rate} Hz: ${bad.length ? "FAILED" : "passed"}; ${results.length} phases, ${drawn} drawings checked; ` +
      `P6: ${p6.hex ? "snapshot " + p6.hex.slice(32, 48) + "…" : "no snapshot"}, audio ${p6.behindMs} ms behind the page's clock over ${p6.seconds} s; ` +
      `lights held to §14 in ${whites} phases by each drawing's own clock, at most ${pw.clockBehind ?? "-"} ms behind the check's (cores: ${pw.writeOn ?? 0} with write on, ${pw.writeOff ?? 0} off, ${pw.fern ?? 0} fern; twill ${pw.twill ?? 0}; dash ${pw.dash ?? 0}; ${pw.tempoMoved ?? 0} drawings not judged, the tempo having moved inside a core); ` +
      `the weave held to pi_weave in ${woven} drawings${REDUCED ? " (the browser asking for reduced motion)" : ""}: moving, ${S.moving?.glides} gliding and ${S.moving?.travel} drawings in a step; ` +
      `reduced, ${S.reduced?.glides} and ${S.reduced?.travel}; stopped, ${S.stoppedPaints} paints; ` +
      `patterns: the flicker ${D?.flickerPlaying?.inner?.join("/") ?? "-"} ms, held while playing ${D?.hidden?.framesHidden ?? 0} drawings with no frame; ` +
      `the patterns panel held to the view and the snapshot in ${PD.checked ?? 0} drawings; ` +
      `a drag of ${D?.throttle?.params ?? 0} changes in ${D?.throttle?.dragMs ?? 0} ms saved ${D?.throttle?.saves ?? 0} times; ` +
      `the Content Security Policy: ${policySeen} reports from the browser`,
  );
  for (const b of bad) console.log(`  ${b}`);
}
server.close();
if (!ran) {
  console.log("play: no browser to run in");
  process.exit(2);
}
process.exit(failed ? 1 : 0);
