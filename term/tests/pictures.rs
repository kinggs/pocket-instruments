//! The terminal's kept pictures, written from the grid (D165 item 4; issue 229).
//!
//! Each picture in `design/term/` is a scene played from fixed inputs: a beat given here or
//! taken from the bank, keys as the bytes a terminal sends, the real engine run in blocks of
//! 10 ms, the clock counted in those blocks. The screen is drawn as the program draws it
//! (`main_screen`, `pocket_screen`, the menu's pages) and painted by `Painter::paint`, the
//! function that writes to the terminal, so a `.ans` file is the bytes the program sends for
//! that frame: `cat` one in a truecolour terminal. The README's pictures are the same grids
//! painted as SVG, cell by cell (`svg`, below).
//!
//! `make term-pictures` writes them all (`PI_WRITE_PICTURES=1`). Otherwise the test compares
//! each with the committed file and fails on a stale one, naming it and the command. The
//! shape is Scarlett TUI's `make screenshots` and its `demo_screenshots_are_current`
//! (kinggs/scarlett-tui, MIT, `src/ui.rs` and `src/screenshot_svg.rs`); the code is ours.
//!
//! Fixed inputs only: no clock, no path from the machine (the config file is named as
//! `~/.config/...`), and the version is the crate's own (`Cargo.toml`), never the release
//! tag's suffix or the commit.
//!
//! SPDX-License-Identifier: MIT
use pi_term::audio::{Runner, Shared};
use pi_term::bank::Bank;
use pi_term::ffi::*;
use pi_term::host::{self, Action, Host, Mode, Overlay, Room};
use pi_term::input::{Input, Kind, Reader, kitty_bytes};
use pi_term::menu::{self, Intro, Menu};
use pi_term::pattern::{Picture, Watch};
use pi_term::screen::{self, Cell, Grid, Painter, Tok};
use pi_term::settings::{self, Config, Settings};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The command that writes them.
const REFRESH: &str = "make term-pictures";
/// The variable that makes this test write in place of compare.
const WRITE: &str = "PI_WRITE_PICTURES";
/// The config file as the menu and the colon's `t` name it, not this machine's.
const CONFIG: &str = "~/.config/pocket-instruments/config.toml";
/// Why the key mode is tap, as the program says it in a terminal with no key-up.
const NO_KEY_UP: &str = "this terminal reports no key-up";

/// The bar of the weave's colour pictures (issue 175, `design/DESIGN.md`: "the board's bar",
/// the canvas's option C), for the weave's pictures and the README's. Its own (D137). Read
/// back from the cells of the hand capture of step 13 that issue 175 made, family by family:
/// drums on 1, 5, 9 and 13; tones on 2, 4 and 8; metal on 3, 7 and 11; kick, snare and clap
/// on 13; nothing on 6; effect 2 heard over 6 to 8 and on 13. ⚠ Which sound of a family, and
/// steps 15 and 16 (a sound there, its family not woven by step 13), are this file's choice.
const BAR: &str = "\
pocket-instruments beat 1
name The weave's bar
credit Pocket Instruments contributors, 2026; CC0
tempo 120
seed 1

pattern 1
1  kick    x...x...x...x...
2  snare   ............x...
3  hat     ..x...x...x...x.
4  openhat ....x...........
9  clap    ............x...
14 blip    .x.x...........x
15 tone    .......x........
fx 6=2 7=2 8=2 13=2
";

/// Three patterns chained, for the patterns' pictures (`docs/WORKFLOW.md`, "See which pattern
/// plays"). Ours as well.
const CHAIN: &str = "\
pocket-instruments beat 1
name Three in a chain
credit Pocket Instruments contributors, 2026; CC0
tempo 120
seed 1
chain 1 2 3

pattern 1
1  kick  x...x...x...x...
3  hat   ..x...x...x...x.

pattern 2
1  kick  x.....x...x.....
2  snare ....x.......x...

pattern 3
2  snare ....x.......x...
3  hat   x.x.x.x.x.x.x.x.
";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The settings a scene starts with. The environment is fixed, never this process's: a
/// truecolour terminal (foot's `TERM` and `COLORTERM`, D166), with `NO_COLOR` as the scene asks.
fn settings(args: &[&str], no_color: bool) -> Settings {
    let a: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    let env = settings::Env {
        no_color,
        ..settings::Env::truecolour()
    };
    settings::resolve(&settings::parse_args(&a).unwrap(), &Config::default(), &env)
}

/// The program's rhythm without a terminal or a sound device: the engine on this thread.
struct Rig {
    shared: Arc<Shared>,
    runner: Runner,
    host: Host,
    reader: Reader,
    cores: screen::Cores,
    lit: u16,
    ms: u64,
    reduced: bool,
    watch: Watch,
    picture: Option<Picture>,
}

impl Rig {
    /// `beat` is a beat file's text; `s` the settings the colon's list shows.
    fn new(mode: Mode, beat: &[u8], s: &Settings) -> Rig {
        Rig::from_snapshot(mode, pi_term::beat::from_file(beat).unwrap().snapshot, s)
    }

    fn from_snapshot(mode: Mode, snap: Vec<u8>, s: &Settings) -> Rig {
        let mut e = Engine::new(48_000, 1);
        assert!(e.lend_delay());
        for t in 0..PI_TRACKS {
            e.set_sample(t as u32, pi_term::samples::sample(t));
        }
        assert_eq!(e.load(&snap), PI_OK, "the engine refused the beat");
        let shared = Shared::new();
        let runner = Runner::new(e, shared.clone());
        let mut host = Host::new(mode);
        let why = if s.keys.0.is_some() {
            "as asked"
        } else {
            NO_KEY_UP
        };
        host.menu = host::menu_info(
            s,
            mode,
            why,
            Some((CONFIG, false)),
            true,
            Bank::compiled().menu(),
        );
        let mut r = Rig {
            shared,
            runner,
            host,
            reader: Reader::new(),
            cores: screen::Cores::default(),
            lit: 0,
            ms: 0,
            reduced: s.reduced.0,
            watch: Watch::default(),
            picture: None,
        };
        r.run(1);
        r
    }

    fn amen(mode: Mode, s: &Settings) -> Rig {
        let (_, read) = Bank::compiled().read(1).unwrap();
        Rig::from_snapshot(mode, read.snapshot, s)
    }

    /// `blocks` of 480 frames, 10 ms each at 48 kHz.
    fn run(&mut self, blocks: usize) {
        for _ in 0..blocks {
            self.runner.block(None, 480, 1);
            self.ms += 10;
            let (view, taken) = self.shared.view_taken();
            self.lit = self.cores.update(&view, self.ms);
            self.picture = self.watch.look(&self.shared, &view, taken, self.ms);
        }
    }

    /// Runs until the playhead is on `step` (counted from 1, as the status line does).
    fn until_step(&mut self, step: u8) {
        for _ in 0..10_000 {
            let v = self.shared.view();
            if v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_STEP != 0 && v[PI_VIEW_STEP] + 1 == step {
                return;
            }
            self.run(1);
        }
        panic!("the playhead never reached step {step}");
    }

    /// Bytes as a terminal sends them, read as the program reads them; then one block, so the
    /// engine has had them.
    fn send(&mut self, bytes: &[u8]) {
        let (view, all) = self.shared.view_held();
        self.host.see(view, all);
        for i in self.reader.feed(bytes) {
            if let Input::Key(e) = i {
                self.host.key(e);
            }
            for c in self.host.take_cmds() {
                assert!(self.shared.push(c));
            }
        }
        for a in self.host.take_actions() {
            match a {
                Action::Bank(None) => self.host.overlay = Overlay::Bank(Bank::compiled().menu()),
                Action::Say(_) => {}
                other => panic!("a picture's keys asked for {other:?}"),
            }
        }
        self.run(1);
    }

    /// Typed, a byte a key: the keys of a terminal with no key-up.
    fn tap(&mut self, s: &str) {
        for c in s.chars() {
            self.send(c.to_string().as_bytes());
        }
    }
    fn press(&mut self, c: char) {
        self.send(&kitty_bytes(c, false, Kind::Press));
    }
    fn release(&mut self, c: char) {
        self.send(&kitty_bytes(c, false, Kind::Release));
    }

    /// The pattern as the program shows it, at 80 by 24 in the display's place or `wide` (D206).
    fn pattern(&self, wide: bool) -> Grid {
        let view = self.shared.view();
        let woven = weave(&view, self.reduced);
        let s = screen::Scene {
            view: &view,
            weave: &woven,
            cores: self.lit,
            flicker: true,
            host: &self.host,
            message: None,
            pattern: self.picture.as_ref(),
        };
        if wide {
            screen::wide_screen(&s)
        } else {
            screen::main_screen(&s)
        }
    }

    fn grid(&self, pocket: bool) -> Grid {
        let view = self.shared.view();
        let woven = weave(&view, self.reduced);
        let s = screen::Scene {
            view: &view,
            weave: &woven,
            cores: self.lit,
            flicker: screen::flicker_lit(self.ms, self.reduced),
            host: &self.host,
            message: None,
            pattern: None,
        };
        if pocket {
            screen::pocket_screen(&s)
        } else {
            screen::main_screen(&s)
        }
    }
}

/// The menu's page (D125 item 2), as the program draws it before an instrument starts.
fn intro(s: &Settings, help: bool, pocket: bool) -> Grid {
    let m = Menu { chosen: 0, help };
    let i = Intro {
        settings: s,
        mode: s.keys.0.unwrap_or(Mode::Tap),
        why: NO_KEY_UP,
        config: Some((CONFIG, false)),
        note: None,
        version: env!("CARGO_PKG_VERSION"),
        help: &pi_term::HELP,
    };
    if pocket {
        menu::intro_pocket(&m, &i)
    } else {
        menu::intro_screen(&m, &i)
    }
}

/// One kept picture: its file, and the grid and colouring it is painted from.
struct Shot {
    file: &'static str,
    grid: Grid,
    mono: bool,
}

fn shot(file: &'static str, grid: Grid, mono: bool) -> Shot {
    Shot { file, grid, mono }
}

/// Every scene of `design/term/` (`docs/TERMINAL.md` and `design/DESIGN.md` say what
/// each shows), the README's SVGs and the manual's.
fn shots() -> Vec<Shot> {
    // The menu as a player first sees it: no option, no config file.
    let first = settings(&[], false);
    let first_nc = settings(&[], true);
    // An instrument with no sound device: the colon's `t` row says so.
    let auto = settings(&["--audio", "none"], false);
    let tap = settings(&["--keys", "tap", "--audio", "none"], false);
    let hold = settings(&["--keys", "hold", "--audio", "none"], false);
    // The menu of instruments (D125): colour, NO_COLOR, `?`, the pocket size.
    let mut v = vec![
        shot("term/term-menu.ans", intro(&first, false, false), false),
        shot(
            "term/term-menu-no-color.ans",
            intro(&first_nc, false, false),
            true,
        ),
        shot(
            "term/term-menu-options.ans",
            intro(&first, true, false),
            false,
        ),
        shot(
            "term/term-menu-pocket.ans",
            intro(&first, false, true),
            false,
        ),
    ];

    // The helper, `?` (D117 item 2), over the instrument at rest.
    let mut r = Rig::new(Mode::Tap, BAR.as_bytes(), &tap);
    r.tap("?");
    v.push(shot("term/term-helper.ans", r.grid(false), false));

    // Sound held while the bar plays: the display lists the sixteen sounds.
    let mut r = Rig::new(Mode::Hold, BAR.as_bytes(), &hold);
    r.tap(" ");
    r.until_step(5);
    r.press('7');
    v.push(shot("term/term-sound-held.ans", r.grid(false), false));

    // fx latched and effect 5 started on a tap, write off; colour and none, the same moment.
    let mut r = Rig::new(Mode::Tap, BAR.as_bytes(), &tap);
    r.tap(" ");
    r.until_step(1);
    r.tap("iq");
    r.until_step(2);
    v.push(shot("term/term-write-off-fx.ans", r.grid(false), false));
    v.push(shot("term/term-no-color.ans", r.grid(false), true));
    // The pocket size at the same effect, later in the bar.
    r.until_step(12);
    v.push(shot("term/term-pocket.ans", r.grid(true), false));
    v.push(shot("term/term-pocket-no-color.ans", r.grid(true), true));

    // Write on while the bar plays.
    let mut r = Rig::new(Mode::Tap, BAR.as_bytes(), &tap);
    r.tap(" p");
    r.until_step(9);
    v.push(shot("term/term-write-on.ans", r.grid(false), false));

    // The weave's colour (issue 175): the bar at steps 3, 7 and 13 of its first time round,
    // 10, 10 and 20 ms into each step: the shuttle where issue 175's hand captures had it.
    // Every cell above the footer is the same as in those captures (the footer then still
    // showed the opening line), checked once on 2026-12-01 against them.
    let mut r = Rig::new(Mode::Tap, BAR.as_bytes(), &auto);
    r.tap(" ");
    r.until_step(3);
    r.run(1);
    v.push(shot(
        "term/term-weave-colour-step03.ans",
        r.grid(false),
        false,
    ));
    r.until_step(7);
    r.run(1);
    v.push(shot(
        "term/term-weave-colour-step07.ans",
        r.grid(false),
        false,
    ));
    r.until_step(13);
    r.run(2);
    v.push(shot(
        "term/term-weave-colour-step13.ans",
        r.grid(false),
        false,
    ));
    v.push(shot(
        "term/term-weave-colour-step13-no-color.ans",
        r.grid(false),
        true,
    ));
    // The README's: the same bar the next time round, with the cloth of the first behind it.
    r.until_step(1);
    r.until_step(13);
    v.push(shot("term-playing.svg", r.grid(false), false));

    // The patterns (§21): a chain of three playing; then pattern held with 5 waiting next.
    let mut r = Rig::new(Mode::Hold, CHAIN.as_bytes(), &hold);
    r.tap(" ");
    r.until_step(10);
    v.push(shot("term/term-pattern-chain.ans", r.grid(false), false));
    r.until_step(12);
    r.press('8');
    r.press('q');
    r.release('q');
    v.push(shot("term/term-pattern-held.ans", r.grid(false), false));
    v.push(shot(
        "term/term-pattern-held-no-color.ans",
        r.grid(false),
        true,
    ));
    v.push(shot("term/term-pattern-pocket.ans", r.grid(true), false));

    // The pattern, all sixteen sounds (D206): the scene of the drawings Kenny ruled on, write on
    // and the hat chosen, the bar's second time round, step 13.
    let mut r = Rig::new(Mode::Tap, BAR.as_bytes(), &tap);
    r.tap("` p73");
    r.until_step(1);
    r.until_step(13);
    for (wide, colour, mono, svg) in [
        (
            false,
            "term/term-pattern-display.ans",
            "term/term-pattern-display-no-color.ans",
            "term-pattern-display.svg",
        ),
        (
            true,
            "term/term-pattern-beside.ans",
            "term/term-pattern-beside-no-color.ans",
            "term-pattern-beside.svg",
        ),
    ] {
        r.host.room = if wide { Room::Wide } else { Room::Main };
        v.push(shot(colour, r.pattern(wide), false));
        v.push(shot(mono, r.pattern(wide), true));
        v.push(shot(svg, r.pattern(wide), false));
    }
    // The cursor (D211), stopped on the same bar: the snare's step 5 just written by space, and the
    // cursor moved on to the open hat's step 7, which is off.
    for (wide, colour, mono, svg) in [
        (
            false,
            "term/term-cursor-display.ans",
            "term/term-cursor-display-no-color.ans",
            "term-cursor-display.svg",
        ),
        (
            true,
            "term/term-cursor-beside.ans",
            "term/term-cursor-beside-no-color.ans",
            "term-cursor-beside.svg",
        ),
    ] {
        let mut r = Rig::new(Mode::Tap, BAR.as_bytes(), &tap);
        if wide {
            r.host.room = Room::Wide;
        }
        r.tap("72");
        r.send(b"\x1b[B");
        for _ in 0..4 {
            r.send(b"\x1b[C");
        }
        r.send(b" ");
        for arrow in [b"\x1b[B", b"\x1b[B", b"\x1b[C", b"\x1b[C"] {
            r.send(arrow);
        }
        r.run(30);
        v.push(shot(colour, r.pattern(wide), false));
        v.push(shot(mono, r.pattern(wide), true));
        v.push(shot(svg, r.pattern(wide), false));
    }

    // The chain line (D213, D217): the three patterns playing, the cursor on the second place; then on
    // `+`, a pattern just added; then on `copy`, a used pattern asking; then a range
    // being picked, and looping.
    for (wide, colour, mono, svg, add, copy, [range, looped, looped_mono]) in [
        (
            false,
            "term/term-chain-display.ans",
            "term/term-chain-display-no-color.ans",
            "term-chain-display.svg",
            "term/term-chain-display-add.ans",
            "term/term-chain-display-copy.ans",
            [
                "term/term-chain-display-range.ans",
                "term/term-chain-display-loop.ans",
                "term/term-chain-display-loop-no-color.ans",
            ],
        ),
        (
            true,
            "term/term-chain-beside.ans",
            "term/term-chain-beside-no-color.ans",
            "term-chain-beside.svg",
            "term/term-chain-beside-add.ans",
            "term/term-chain-beside-copy.ans",
            [
                "term/term-chain-beside-range.ans",
                "term/term-chain-beside-loop.ans",
                "term/term-chain-beside-loop-no-color.ans",
            ],
        ),
    ] {
        let mut r = Rig::new(Mode::Tap, CHAIN.as_bytes(), &tap);
        if wide {
            r.host.room = Room::Wide;
        }
        let arrows = |r: &mut Rig, n: usize, a: &[u8]| (0..n).for_each(|_| r.send(a));
        arrows(&mut r, 17, b"\x1b[B"); // the first place
        arrows(&mut r, 1, b"\x1b[C");
        r.tap("o");
        r.until_step(5);
        v.push(shot(colour, r.pattern(wide), false));
        v.push(shot(mono, r.pattern(wide), true));
        v.push(shot(svg, r.pattern(wide), false));
        arrows(&mut r, 2, b"\x1b[C");
        r.tap(" 2"); // the cursor is on done now
        v.push(shot(add, r.pattern(wide), false));
        if !wide {
            v.push(shot("term-chain-adding.svg", r.pattern(wide), false));
        }
        r.tap("  3"); // done, copy, and a used one
        v.push(shot(copy, r.pattern(wide), false));
        // Shift and an arrow from the third place to the second; then the two loop, once it lands.
        r.send(b"\x1b");
        r.send(b"\x1b");
        arrows(&mut r, 1, b"\x1b[B");
        arrows(&mut r, 16, b"\x1b[D"); // from the playhead's step to the first
        arrows(&mut r, 16, b"\x1b[B");
        arrows(&mut r, 2, b"\x1b[C");
        r.send(b"\x1b[1;2D");
        v.push(shot(range, r.pattern(wide), false));
        r.tap(" ");
        r.until_step(1);
        r.until_step(5);
        v.push(shot(looped, r.pattern(wide), false));
        v.push(shot(looped_mono, r.pattern(wide), true));
    }

    // The colon's list (D157) on the Amen Break, stopped: the list, then each row asked for.
    let colon = |typed: &str, pocket: bool| {
        let mut r = Rig::amen(Mode::Tap, &auto);
        r.tap(typed);
        r.grid(pocket)
    };
    v.push(shot("term/term-colon-list.ans", colon(":", false), false));
    v.push(shot(
        "term/term-colon-list-no-color.ans",
        colon(":", false),
        true,
    ));
    v.push(shot("term-colon-list.svg", colon(":", false), false));
    for (file, typed) in [
        ("term/term-colon-row-b.ans", ":b"),
        ("term/term-colon-row-q.ans", ":q"),
        ("term/term-colon-row-t.ans", ":t"),
        ("term/term-colon-row-v.ans", ":v"),
    ] {
        v.push(shot(file, colon(typed, false), false));
    }
    v.push(shot("term/term-colon-pocket.ans", colon(":", true), false));
    v.push(shot(
        "term/term-colon-pocket-no-color.ans",
        colon(":", true),
        true,
    ));
    v.push(shot("term-colon-pocket.svg", colon(":", true), false));
    v.push(shot(
        "term/term-colon-pocket-row-t.ans",
        colon(":t", true),
        false,
    ));
    v
}

/// The bytes the program sends for this frame on a fresh screen.
fn ans(g: Grid, mono: bool) -> Vec<u8> {
    Painter::new(mono).paint(g).into_bytes()
}

// ---- the SVG: the grid's cells as rectangles and text, for the README ----

const CW: usize = 10;
const CH: usize = 20;

fn hex(t: Tok) -> String {
    let (r, g, b) = t.rgb();
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// What a cell paints: its rectangles (top and bottom halves; a full cell is two of the same)
/// and the character drawn over them, if any. A block element is drawn as its rectangle, so
/// the picture does not hang on a font having it.
/// A character drawn over a cell: itself, its colour, and its underline's colour if any.
type Glyph = Option<(char, Tok, Option<Tok>)>;

fn parts(c: Cell) -> ([Tok; 4], Glyph) {
    // [top-left, top-right, bottom-left, bottom-right] quarters.
    match c {
        Cell::Half { top, bottom } => ([top, top, bottom, bottom], None),
        Cell::Side { left, right } => ([left, right, left, right], None),
        Cell::Text { ch, fg, bg, under } => match ch {
            '█' => ([fg; 4], None),
            '▀' => ([fg, fg, bg, bg], None),
            '▄' => ([bg, bg, fg, fg], None),
            '▌' => ([fg, bg, fg, bg], None),
            '▐' => ([bg, fg, bg, fg], None),
            '▘' => ([fg, bg, bg, bg], None),
            '▝' => ([bg, fg, bg, bg], None),
            '▖' => ([bg, bg, fg, bg], None),
            '▗' => ([bg, bg, bg, fg], None),
            _ => ([bg; 4], Some((ch, fg, under))),
        },
    }
}

/// The eighths a lower block fills (`▁` to `▇`), drawn as a rectangle over the cell.
fn lower_eighths(ch: char) -> Option<usize> {
    ('▁'..='▇')
        .contains(&ch)
        .then(|| ch as usize - '▁' as usize + 1)
}

fn svg(g: &Grid) -> String {
    let (w, h) = (g.w * CW, g.h * CH);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">"
    );
    let _ = writeln!(
        out,
        "<rect width=\"{w}\" height=\"{h}\" fill=\"{}\"/>",
        hex(Tok::Ground)
    );
    // Rectangles: each half row of cells, runs of one colour merged.
    for y in 0..g.h {
        for half in 0..2 {
            let mut x = 0;
            while x < g.w * 2 {
                let tok = |xx: usize| parts(g.at(xx / 2, y)).0[half * 2 + xx % 2];
                let t = tok(x);
                let start = x;
                while x < g.w * 2 && tok(x) == t {
                    x += 1;
                }
                if t != Tok::Ground {
                    let _ = writeln!(
                        out,
                        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
                        start * CW / 2,
                        y * CH + half * CH / 2,
                        (x - start) * CW / 2,
                        CH / 2,
                        hex(t)
                    );
                }
            }
        }
        // Lower blocks and underlines.
        for x in 0..g.w {
            if let (_, Some((ch, fg, under))) = parts(g.at(x, y)) {
                if let Some(n) = lower_eighths(ch) {
                    let hh = CH * n / 8;
                    let _ = writeln!(
                        out,
                        "<rect x=\"{}\" y=\"{}\" width=\"{CW}\" height=\"{hh}\" fill=\"{}\"/>",
                        x * CW,
                        y * CH + CH - hh,
                        hex(fg)
                    );
                }
                if let Some(u) = under {
                    let _ = writeln!(
                        out,
                        "<rect x=\"{}\" y=\"{}\" width=\"{CW}\" height=\"2\" fill=\"{}\"/>",
                        x * CW,
                        y * CH + CH - 3,
                        hex(u)
                    );
                }
            }
        }
    }
    // Text: each word (a run of one colour with no space) stretched to its cells, so the
    // columns hold whatever the font and no space can collapse. The program sends every
    // character bold (`colour_sgr`), so the picture does too.
    let _ = writeln!(
        out,
        "<g font-family=\"JetBrains Mono, DejaVu Sans Mono, monospace\" font-size=\"16\" font-weight=\"bold\">"
    );
    for y in 0..g.h {
        let glyph = |x: usize| match (x < g.w).then(|| parts(g.at(x, y)).1).flatten() {
            Some((ch, fg, _)) if ch != ' ' && lower_eighths(ch).is_none() => Some((ch, fg)),
            _ => None,
        };
        let mut x = 0;
        while x < g.w {
            let Some((_, fg)) = glyph(x) else {
                x += 1;
                continue;
            };
            let start = x;
            let mut word = String::new();
            while let Some((ch, _)) = glyph(x).filter(|(_, f)| *f == fg) {
                match ch {
                    '&' => word.push_str("&amp;"),
                    '<' => word.push_str("&lt;"),
                    '>' => word.push_str("&gt;"),
                    _ => word.push(ch),
                }
                x += 1;
            }
            let _ = writeln!(
                out,
                "<text x=\"{}\" y=\"{}\" fill=\"{}\" textLength=\"{}\" lengthAdjust=\"spacingAndGlyphs\">{word}</text>",
                start * CW,
                y * CH + 15,
                hex(fg),
                (x - start) * CW
            );
        }
    }
    out.push_str("</g>\n</svg>\n");
    out
}

/// Where the first difference is, in words: the row of the screen for a `.ans`, the line for
/// an SVG.
fn where_differs(file: &str, new: &[u8], old: &[u8]) -> String {
    let at = new
        .iter()
        .zip(old)
        .position(|(a, b)| a != b)
        .unwrap_or(new.len().min(old.len()));
    if file.ends_with(".svg") {
        let line = new[..at].iter().filter(|&&b| b == b'\n').count() + 1;
        return format!("line {line}");
    }
    // A fresh paint moves the cursor to column 1 at the start of each row.
    let row = String::from_utf8_lossy(&new[..at]).matches(";1H").count();
    format!("row {row}, byte {at}")
}

#[test]
fn the_kept_pictures_are_the_ones_the_screens_draw() {
    let design = root().join("design");
    let write = std::env::var_os(WRITE).is_some_and(|v| !v.is_empty());
    let shots = shots();
    let mut stale = Vec::new();
    for s in &shots {
        let path = design.join(s.file);
        let new = if s.file.ends_with(".svg") {
            svg(&s.grid).into_bytes()
        } else {
            ans(clone(&s.grid), s.mono)
        };
        let old = std::fs::read(&path).unwrap_or_default();
        if new == old {
            continue;
        }
        if write {
            std::fs::write(&path, &new).unwrap();
            println!("wrote design/{}", s.file);
        } else if old.is_empty() {
            stale.push(format!("design/{} is missing", s.file));
        } else {
            stale.push(format!(
                "design/{} is stale (first difference: {})",
                s.file,
                where_differs(s.file, &new, &old)
            ));
        }
    }
    assert!(
        stale.is_empty(),
        "the terminal's pictures differ from what it draws:\n  {}\nIf the change to the screen is meant, run `{REFRESH}` and commit design/.",
        stale.join("\n  ")
    );
}

/// Every `.ans` kept is one this test writes, so none is left to go stale by hand again.
#[test]
fn every_kept_picture_has_its_scene() {
    let ours: Vec<&str> = shots().iter().map(|s| s.file).collect();
    let mut extra = Vec::new();
    for e in std::fs::read_dir(root().join("design/term")).unwrap() {
        let name = e.unwrap().file_name().to_string_lossy().into_owned();
        let file = format!("term/{name}");
        if !ours.iter().any(|o| *o == file) {
            extra.push(format!("design/{file}"));
        }
    }
    extra.sort();
    assert!(
        extra.is_empty(),
        "kept pictures no scene in term/tests/pictures.rs writes: {extra:?}. Give each a scene, or remove it."
    );
}

fn clone(g: &Grid) -> Grid {
    Grid {
        w: g.w,
        h: g.h,
        cells: g.cells.clone(),
    }
}
