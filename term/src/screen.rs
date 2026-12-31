//! The two screens, drawn from the view (docs/TERMINAL.md, "The screens"; `ENGINE.md` §14's
//! host table, "§14 and §17, designed 2026-11-26"; `design/DESIGN.md`, "Loom in a terminal").
//!
//! A screen is a grid of cells, each a character in two of Loom's tokens. Output turns tokens
//! into truecolour, or with no colour into normal, bold and reverse only (D115 item 5).
//!
//! SPDX-License-Identifier: MIT
use crate::ffi::*;
use crate::host::{
    Host, KEYMAP, MENU_ROWS, Mode, Overlay, Pick, QUIT_ALONE, Room, Shown, Spot, chain_shown,
    char_of, loop_asked, next_free, pattern_at, waits,
};
use crate::pattern::Picture;
use crate::words::words;
use std::fmt::Write as _;

/// Loom's tokens (`design/DESIGN.md`, "Tokens").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tok {
    Ground,
    Tile,
    Display,
    Table,
    Ecru,
    White,
    Ochre,
    Madder,
    Sky,
    Fern,
    Lilac,
    Thread,
    /// Thread as a ground: the playhead's column in the pattern where no step is set. With no
    /// colour it is nothing, so that a set step is told by its shape (D206).
    Column,
    /// A cell of the weave: its value from `pi_weave`, bits 0 to 6 (colour, over, under; the
    /// hatch is drawn as a character). Its colour is the core's, `pi_weave_rgb`: Loom's tokens
    /// mixed once in the core, so the terminal holds no mix (D167).
    Weave(u8),
}

impl Tok {
    pub fn rgb(self) -> (u8, u8, u8) {
        match self {
            Tok::Ground => (0x14, 0x13, 0x1f),
            Tok::Tile => (0x2b, 0x29, 0x42),
            Tok::Display => (0x0b, 0x0a, 0x12),
            Tok::Table => (0x07, 0x06, 0x0c),
            Tok::Ecru => (0xf2, 0xe8, 0xd0),
            Tok::White => (0xff, 0xff, 0xff),
            Tok::Ochre => (0xf0, 0xb4, 0x29),
            Tok::Madder => (0xf0, 0x65, 0x4a),
            Tok::Sky => (0x8f, 0xaa, 0xf7),
            Tok::Fern => (0x6f, 0xd6, 0xa0),
            Tok::Lilac => (0xc9, 0xc2, 0xdd),
            Tok::Thread | Tok::Column => (0x6e, 0x6a, 0x92),
            Tok::Weave(v) => {
                let c = weave_rgb_cached(v);
                ((c >> 16) as u8, (c >> 8) as u8, c as u8)
            }
        }
    }

    /// With no colour a token is a level (docs/TERMINAL.md): nothing, normal or bold.
    pub fn level(self) -> Level {
        match self {
            Tok::Ground | Tok::Tile | Tok::Display | Tok::Table | Tok::Column => Level::None,
            Tok::White | Tok::Ochre => Level::Bold,
            Tok::Weave(v) => weave_level(v),
            _ => Level::Normal,
        }
    }
}

/// `pi_weave_rgb` for each of the 128 values, asked of the core once.
fn weave_rgb_cached(v: u8) -> u32 {
    static TABLE: std::sync::OnceLock<[u32; 128]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| std::array::from_fn(|i| weave_rgb(i as u8)))[(v & 127) as usize]
}

/// A weave cell's level with no colour (docs/TERMINAL.md, "The weave with no colour"): what
/// stands out is normal, what is faint is faint, the ground is nothing. By its colour (§16's
/// table), over and under left out. ⚠ The session's reading, for Kenny's eye.
fn weave_level(v: u8) -> Level {
    match v & 31 {
        // The band, the cloth outside the diamond, the warp: the ground.
        0 | 5 | 30 => Level::None,
        // The ring with nothing fired, a note in the heart (the lens), a note's second fade
        // and its grey mark, the beater's line, the shed.
        1 | 13..=16 | 21..=29 | 31 => Level::Faint,
        // A note in full, dark or its first fade; a ring that fired; the heart and the centre
        // stitch (ecru); the shuttle and its weft.
        _ => Level::Normal,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    None,
    /// The weave's alone: half a half block, drawn as a quadrant.
    Faint,
    Normal,
    Bold,
}

/// One cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// A character in `fg` on `bg`; `under` underlines it in that colour.
    Text {
        ch: char,
        fg: Tok,
        bg: Tok,
        under: Option<Tok>,
    },
    /// Upper half `top`, lower half `bottom` (drawn `▀`).
    Half { top: Tok, bottom: Tok },
    /// Left half `left`, right half `right` (drawn `▌`).
    Side { left: Tok, right: Tok },
}

impl Cell {
    pub const fn blank(bg: Tok) -> Cell {
        Cell::Text {
            ch: ' ',
            fg: Tok::Ecru,
            bg,
            under: None,
        }
    }
    pub const fn text(ch: char, fg: Tok, bg: Tok) -> Cell {
        Cell::Text {
            ch,
            fg,
            bg,
            under: None,
        }
    }
    pub fn ch(&self) -> char {
        match *self {
            Cell::Text { ch, .. } => ch,
            Cell::Half { top, bottom } if top == bottom => ' ',
            Cell::Half { .. } => '▀',
            Cell::Side { left, right } if left == right => ' ',
            Cell::Side { .. } => '▌',
        }
    }

    /// The cell with no colour: the character drawn and its attributes (D115 item 5).
    pub fn mono(&self) -> (char, Attr) {
        let halves = |a: Tok, b: Tok, both: char, first: char, second: char| {
            let lit = |l: Level| if l == Level::Faint { Level::Normal } else { l };
            let (la, lb) = (lit(a.level()), lit(b.level()));
            let bold = la.max(lb) == Level::Bold;
            match (la == Level::None, lb == Level::None) {
                (true, true) => (' ', Attr::default()),
                (false, true) => (
                    first,
                    Attr {
                        bold: la == Level::Bold,
                        ..Attr::default()
                    },
                ),
                (true, false) => (
                    second,
                    Attr {
                        bold: lb == Level::Bold,
                        ..Attr::default()
                    },
                ),
                (false, false) => (
                    both,
                    Attr {
                        bold,
                        ..Attr::default()
                    },
                ),
            }
        };
        match *self {
            Cell::Half { top, bottom }
                if top.level() == Level::Faint || bottom.level() == Level::Faint =>
            {
                // The weave: a faint half is one quadrant of it, the top's at the left and the
                // bottom's at the right, so two faint halves are a checker.
                let ch = match (top.level(), bottom.level()) {
                    (Level::Faint, Level::None) => '▘',
                    (Level::None, Level::Faint) => '▗',
                    (Level::Faint, Level::Faint) => '▚',
                    (_, Level::Faint) => '▜',
                    _ => '▙',
                };
                let bold = top.level().max(bottom.level()) == Level::Bold;
                (
                    ch,
                    Attr {
                        bold,
                        ..Attr::default()
                    },
                )
            }
            Cell::Half { top, bottom } => halves(top, bottom, '█', '▀', '▄'),
            Cell::Side { left, right } => halves(left, right, '█', '▌', '▐'),
            Cell::Text { ch, fg, bg, under } => {
                let u = under.is_some_and(|u| u.level() != Level::None);
                if bg.level() > Level::Faint {
                    (
                        ch,
                        Attr {
                            reverse: true,
                            bold: bg.level() == Level::Bold,
                            underline: u,
                        },
                    )
                } else if fg.level() == Level::None || ch == ' ' {
                    (
                        ' ',
                        Attr {
                            underline: u,
                            ..Attr::default()
                        },
                    )
                } else {
                    (
                        ch,
                        Attr {
                            bold: fg.level() == Level::Bold,
                            underline: u,
                            ..Attr::default()
                        },
                    )
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Attr {
    pub bold: bool,
    pub reverse: bool,
    pub underline: bool,
}

/// Text from outside the program (a beat's name, a file's path, a message that quotes either)
/// as the terminal may show it: its control characters dropped, as typed text's are (host.rs,
/// input.rs), so none reaches the player's terminal as a command to it. C1 controls (U+0080 to
/// U+009F) are dropped too: some terminals act on them.
pub fn printable(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect()
}

pub struct Grid {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Cell>,
}

impl Grid {
    pub fn new(w: usize, h: usize, bg: Tok) -> Grid {
        Grid {
            w,
            h,
            cells: vec![Cell::blank(bg); w * h],
        }
    }
    pub fn at(&self, x: usize, y: usize) -> Cell {
        self.cells[y * self.w + x]
    }
    pub fn put(&mut self, x: usize, y: usize, c: Cell) {
        if x < self.w && y < self.h {
            self.cells[y * self.w + x] = c;
        }
    }
    pub fn fill(&mut self, x: usize, y: usize, w: usize, h: usize, bg: Tok) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.put(xx, yy, Cell::blank(bg));
            }
        }
    }
    /// Text from (x, y), clipped at `max` cells. Returns where it ended. A control character is
    /// dropped (`printable`): much of what is drawn comes from outside, a beat's name among it.
    pub fn text(&mut self, x: usize, y: usize, s: &str, fg: Tok, bg: Tok) -> usize {
        let mut xx = x;
        for ch in s.chars().filter(|c| !c.is_control()) {
            self.put(xx, y, Cell::text(ch, fg, bg));
            xx += 1;
        }
        xx
    }
    /// The characters, a line a row, as drawn in colour.
    pub fn plain(&self) -> String {
        let mut s = String::new();
        for y in 0..self.h {
            for x in 0..self.w {
                s.push(self.at(x, y).ch());
            }
            s.push('\n');
        }
        s
    }
    /// The characters as drawn with no colour.
    pub fn plain_mono(&self) -> String {
        let mut s = String::new();
        for y in 0..self.h {
            for x in 0..self.w {
                s.push(self.at(x, y).mono().0);
            }
            s.push('\n');
        }
        s
    }
}

pub const NAMES: [&str; 16] = [
    "bass drum",
    "snare drum",
    "closed hat",
    "open hat",
    "synth snare",
    "sticks",
    "cymbal",
    "noise",
    "hand clap",
    "click",
    "low tom",
    "high tom",
    "cow bell",
    "blip",
    "tone",
    "bass tone",
];
/// Each effect in our words (`rack/src/Rhythm.cpp`, `FX_NAMES`; `ENGINE.md` §17, §18).
pub const FX_NAMES: [&str; 16] = [
    "low sample rate",
    "distortion",
    "bit crush",
    "delay",
    "lowpass",
    "lowpass sweep",
    "hipass",
    "hipass sweep",
    "repeat 4 a beat",
    "repeat 3 a beat",
    "repeat 8 a beat",
    "repeat 6 a beat",
    "note shuffle",
    "feedback",
    "parameter lfo",
    "vibrato",
];
const FN_WORDS: [&str; 7] = ["sound", "pattern", "bpm", "function", "fx", "play", "write"];

/// A function key's own colour: the band, and its latched face for the top three.
pub fn fn_colour(k: u8) -> Tok {
    match k {
        PI_KEY_SOUND => Tok::Madder,
        PI_KEY_PATTERN => Tok::Ochre,
        PI_KEY_BPM => Tok::Sky,
        PI_KEY_FX => Tok::Fern,
        _ => Tok::Ecru,
    }
}

/// Dark ink on a lit ground, ecru on a dark one.
pub fn ink(bg: Tok) -> Tok {
    if bg.level() == Level::None {
        Tok::Ecru
    } else {
        Tok::Ground
    }
}

/// The core's clock (§14: a firing lights the core for half a step at the view's tempo, held
/// to 40 to 120 ms). Kept by the screen, from the `fires` counters.
#[derive(Default)]
pub struct Cores {
    seen: Option<[u8; 16]>,
    until: [u64; 16],
}

impl Cores {
    /// Takes a view at `now_ms` and returns the sounds whose core is lit.
    pub fn update(&mut self, v: &[u8; PI_VIEW_SIZE], now_ms: u64) -> u16 {
        let ext = u16_at(v, PI_VIEW_EXT) as u64;
        let mbpm = if ext != 0 {
            ext * 100
        } else {
            u32_at(v, PI_VIEW_TEMPO) as u64
        }
        .max(1);
        // Half a step: 60 000 ms / (bpm × 4) / 2 = 7 500 000 / mbpm.
        let hold = (7_500_000 / mbpm).clamp(40, 120);
        let fires: [u8; 16] = v[PI_VIEW_FIRES..PI_VIEW_FIRES + 16].try_into().unwrap();
        if let Some(seen) = self.seen {
            for t in 0..16 {
                if fires[t] != seen[t] {
                    self.until[t] = now_ms + hold;
                }
            }
        }
        self.seen = Some(fires);
        (0..16)
            .filter(|&t| now_ms < self.until[t])
            .fold(0, |m, t| m | 1 << t)
    }
}

/// Every light of grid key `n` (design/DESIGN.md, "A key's lights"), read from the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyLights {
    pub frame: Tok,
    pub face: Tok,
    pub pressed: bool,
    pub lit: bool,
    pub twill: bool,
    pub core: Option<Tok>,
    pub stitch: bool,
    pub bar: Option<Tok>,
    pub mark: Option<char>,
    pub legend: char,
}

/// The flicker's half: a quarter of a second lit, a quarter dark (`ENGINE.md` §21; the rate is
/// ours ⚠). With reduced motion nothing flashes (`--reduced-motion`), so the key stays lit ⚠.
pub const FLICKER_MS: u64 = 250;

pub fn flicker_lit(now_ms: u64, reduced: bool) -> bool {
    reduced || (now_ms / FLICKER_MS).is_multiple_of(2)
}

/// Whether the grid shows the patterns: pattern held (the view's bit 17), or latched by this
/// host (§21, "What a host does while held bit 17 (pattern) is set").
pub fn pattern_shown(v: &[u8; PI_VIEW_SIZE], latched: u32) -> bool {
    (u32_at(v, PI_VIEW_HELD) | latched) >> PI_KEY_PATTERN & 1 != 0
}

/// `flicker` is the flicker's half now (`flicker_lit`): the active pattern's field while the
/// grid shows the patterns.
pub fn key_lights(
    v: &[u8; PI_VIEW_SIZE],
    cores: u16,
    latched: u32,
    flicker: bool,
    n: usize,
) -> KeyLights {
    let flags = v[PI_VIEW_FLAGS];
    let held = u32_at(v, PI_VIEW_HELD);
    let bit = |m: u16| m >> n & 1 != 0;
    let pressed = held >> n & 1 != 0;
    // §21: while pattern is held the core lights field (the used patterns), stitch (the chain
    // shown) and bar (the active pattern); the host draws no frame, core or twill (R90) and
    // flickers the active pattern's field, used or not (⚠ open (empty flicker), its default).
    let patterns = pattern_shown(v, latched);
    let lit = if patterns && v[PI_VIEW_PATTERN] as usize == n {
        flicker
    } else {
        bit(u16_at(v, PI_VIEW_FIELD))
    };
    let playhead = !patterns
        && flags & PI_VIEW_FLAG_PLAYING != 0
        && flags & PI_VIEW_FLAG_STEP != 0
        && v[PI_VIEW_STEP] as usize == n;
    let face = if pressed {
        Tok::White
    } else if lit {
        Tok::Ecru
    } else {
        Tok::Tile
    };
    let frame = if pressed {
        Tok::Ground
    } else if playhead {
        Tok::Ochre
    } else {
        face
    };
    let heard = if patterns {
        0
    } else {
        v[PI_VIEW_HEARD] as usize
    };
    let core = (!patterns && cores >> n & 1 != 0).then(|| {
        if heard != 0 && bit(u16_at(v, PI_VIEW_FX_SOUNDS)) {
            Tok::Fern
        } else {
            Tok::White
        }
    });
    let bar =
        bit(u16_at(v, PI_VIEW_BAR)).then_some(if patterns { Tok::Ochre } else { Tok::Madder });
    // The source mark (D112 item 4; §14): while sound, or fx, is held or latched; sound's
    // first. A terminal sends no ROUTE, so only the dash can show (a sample).
    let down = |k: u8| held >> k & 1 != 0 || latched >> k & 1 != 0;
    let mark = if down(PI_KEY_SOUND) {
        bit(u16_at(v, PI_VIEW_SAMPLED)).then_some('-')
    } else {
        None
    };
    KeyLights {
        frame,
        face,
        pressed,
        lit,
        twill: heard == n + 1,
        core,
        stitch: bit(u16_at(v, PI_VIEW_STITCH)),
        bar,
        mark,
        legend: char_of(n as u8),
    }
}

/// Grid key `n` while the keys choose (D222, "What is lit"), from the view's own bytes: the used lit,
/// the chain's with a square, the one playing barred in ochre and flickering. In a copy it is neither;
/// the next free one is framed, and a used one that asks is framed in red with a `?`.
pub fn pick_lights(v: &[u8; PI_VIEW_SIZE], pick: Pick, flicker: bool, n: usize) -> KeyLights {
    let active = v[PI_VIEW_PATTERN] as usize == n && !matches!(pick, Pick::Copy { .. });
    let (at, len, _) = chain_shown(v);
    let lit = if active {
        flicker
    } else {
        u16_at(v, PI_VIEW_USED) >> n & 1 != 0
    };
    // Under `pattern` a key is a finger the engine knows of.
    let pressed = u32_at(v, PI_VIEW_HELD) >> n & 1 != 0;
    let face = match (pressed, lit) {
        (true, _) => Tok::White,
        (_, true) => Tok::Ecru,
        _ => Tok::Tile,
    };
    let (asked, free) = asked_free(v, pick, n);
    KeyLights {
        frame: match (asked, free) {
            _ if pressed => Tok::Ground,
            (true, _) => Tok::Madder,
            (_, true) => Tok::Ecru,
            _ => face,
        },
        face,
        pressed,
        lit,
        twill: false,
        core: None,
        stitch: in_chain(v, at, len, n),
        bar: active.then_some(Tok::Ochre),
        mark: asked.then_some('?'),
        legend: char_of(n as u8),
    }
}

/// Grid key `n` as it is now: a pattern, or a sound.
fn lights(s: &Scene, n: usize) -> KeyLights {
    match s.host.picking() {
        Some(p) => pick_lights(s.view, p, s.flicker, n),
        None => key_lights(s.view, s.cores, s.host.latched_mask(), s.flicker, n),
    }
}

/// Whether pattern `n` is the one that asks, and whether it is where the copy would go.
fn asked_free(v: &[u8; PI_VIEW_SIZE], pick: Pick, n: usize) -> (bool, bool) {
    match pick {
        Pick::New | Pick::Add => (false, false),
        Pick::Copy { from, asked } => (asked == Some(n as u8), next_free(v, from) == Some(n as u8)),
    }
}

/// The three cells between a key's frame sides: left (mark or twill), centre (legend or
/// core), right (stitch or twill). With the core on a lit face the two beside it go dark,
/// standing in for Loom's dark line (D115 item 4).
fn inner(k: &KeyLights, under: Option<Tok>) -> [Cell; 3] {
    let dark_flank = k.core.is_some() && k.face != Tok::Tile;
    let flank_bg = if dark_flank { Tok::Ground } else { k.face };
    let twill = Cell::Text {
        ch: '╱',
        fg: Tok::Fern,
        bg: Tok::Ground,
        under,
    };
    let left = match k.mark {
        Some(m) => Cell::Text {
            ch: m,
            fg: ink(flank_bg),
            bg: flank_bg,
            under,
        },
        None if k.twill => twill,
        None => Cell::Text {
            ch: ' ',
            fg: ink(flank_bg),
            bg: flank_bg,
            under,
        },
    };
    let centre = match k.core {
        Some(c) => Cell::Text {
            ch: k.legend,
            fg: Tok::Ground,
            bg: c,
            under,
        },
        None => Cell::Text {
            ch: k.legend,
            fg: ink(k.face),
            bg: k.face,
            under,
        },
    };
    // The stitch is not drawn under the twill (`Lights`' terminal rule ⚠).
    let right = if k.twill {
        twill
    } else if k.stitch {
        Cell::Text {
            ch: '▪',
            fg: ink(flank_bg),
            bg: flank_bg,
            under,
        }
    } else {
        Cell::Text {
            ch: ' ',
            fg: ink(flank_bg),
            bg: flank_bg,
            under,
        }
    };
    [left, centre, right]
}

/// A key in 5 by 3 cells (D115 item 3), its top left at (x, y), on `ground`.
pub fn draw_key(g: &mut Grid, x: usize, y: usize, k: &KeyLights, ground: Tok) {
    for i in 0..5 {
        g.put(
            x + i,
            y,
            Cell::Half {
                top: ground,
                bottom: k.frame,
            },
        );
        g.put(
            x + i,
            y + 2,
            Cell::Half {
                top: k.frame,
                bottom: k.bar.unwrap_or(ground),
            },
        );
    }
    g.put(
        x,
        y + 1,
        Cell::Side {
            left: k.frame,
            right: k.face,
        },
    );
    let [a, b, c] = inner(k, None);
    g.put(x + 1, y + 1, a);
    g.put(x + 2, y + 1, b);
    g.put(x + 3, y + 1, c);
    g.put(
        x + 4,
        y + 1,
        Cell::Side {
            left: k.face,
            right: k.frame,
        },
    );
}

/// A key in one row of 5 cells (the pocket size): the frame is the two side cells, the bar an
/// underline under the three between (⚠ D123 item 6).
pub fn draw_pocket_key(g: &mut Grid, x: usize, y: usize, k: &KeyLights) {
    g.put(x, y, Cell::blank(k.frame));
    let [a, b, c] = inner(k, k.bar);
    g.put(x + 1, y, a);
    g.put(x + 2, y, b);
    g.put(x + 3, y, c);
    g.put(x + 4, y, Cell::blank(k.frame));
}

/// How a function key stands (`States`): idle, pressed, latched, or lit (play, write).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FnState {
    Idle,
    Pressed,
    Latched,
    Lit,
}

pub fn fn_state(v: &[u8; PI_VIEW_SIZE], latched: u32, k: u8) -> FnState {
    let held = u32_at(v, PI_VIEW_HELD) >> k & 1 != 0;
    let flags = v[PI_VIEW_FLAGS];
    if latched >> k & 1 != 0 {
        FnState::Latched
    } else if held {
        FnState::Pressed
    } else if (k == PI_KEY_PLAY && flags & PI_VIEW_FLAG_PLAYING != 0)
        || (k == PI_KEY_WRITE && flags & PI_VIEW_FLAG_WRITE != 0)
    {
        FnState::Lit
    } else {
        FnState::Idle
    }
}

/// (band, face, cap ink, cap background, word ink) for a function key.
fn fn_look(k: u8, s: FnState) -> (Tok, Tok, Tok, Tok, Tok) {
    let colour = fn_colour(k);
    // Latched, the top three take their own colour; function, fx, play and write go ecru (the
    // page's rule: fx's band alone is fern).
    let latched_face = if k <= PI_KEY_BPM { colour } else { Tok::Ecru };
    match s {
        FnState::Idle => (colour, Tok::Tile, Tok::Lilac, Tok::Tile, Tok::Ecru),
        FnState::Pressed => (
            Tok::Ground,
            Tok::White,
            Tok::Ground,
            Tok::White,
            Tok::Ground,
        ),
        FnState::Latched => (colour, latched_face, latched_face, Tok::Ground, Tok::Ground),
        FnState::Lit => (colour, Tok::Ecru, Tok::Ground, Tok::Ecru, Tok::Ground),
    }
}

fn draw_fn_key(g: &mut Grid, x: usize, y: usize, w: usize, k: u8, s: FnState) {
    let (band, face, cap_ink, cap_bg, word_ink) = fn_look(k, s);
    for i in 0..w {
        g.put(
            x + i,
            y,
            Cell::Half {
                top: Tok::Ground,
                bottom: band,
            },
        );
        for r in 1..4 {
            g.put(x + i, y + r, Cell::blank(face));
        }
        g.put(
            x + i,
            y + 4,
            Cell::Half {
                top: face,
                bottom: Tok::Ground,
            },
        );
    }
    g.put(x + 1, y + 1, Cell::text(char_of(k), cap_ink, cap_bg));
    g.text(x + 1, y + 2, FN_WORDS[k as usize - 16], word_ink, face);
}

fn draw_pocket_fn(g: &mut Grid, x: usize, y: usize, w: usize, k: u8, s: FnState) {
    let (band, face, cap_ink, cap_bg, word_ink) = fn_look(k, s);
    let band = if s == FnState::Pressed {
        Tok::White
    } else {
        band
    };
    g.put(x, y, Cell::blank(band));
    g.fill(x + 1, y, w - 1, 1, face);
    g.put(x + 2, y, Cell::text(char_of(k), cap_ink, cap_bg));
    g.text(x + 4, y, FN_WORDS[k as usize - 16], word_ink, face);
}

/// What the screen knows besides the view.
pub struct Scene<'a> {
    pub view: &'a [u8; PI_VIEW_SIZE],
    pub weave: &'a [u8; PI_WEAVE_CELLS],
    pub cores: u16,
    /// The flicker's half now (`flicker_lit`).
    pub flicker: bool,
    pub host: &'a Host,
    /// A line to show in the footer for a while (saved, a refusal).
    pub message: Option<&'a str>,
    /// The pattern, where the screen is to show it (`Host::pattern_up`): in the display's place
    /// on the main screen, beside it on the wide one.
    pub pattern: Option<&'a Picture>,
}

/// ABI 18 (§16, D167): a cell's colour is the core's, its value's bits 0 to 6 (colour, over and
/// under), so a note fades as on the page: full, two fades, then its family's grey. A value of
/// 0 is painted as the display, as §16 says a host paints nothing there. The terminal steps
/// (D167 ruling 4): it takes the stepped grid, and no glide and no nudge.
fn weave_tok(c: u8) -> Tok {
    match c & 0x7f {
        0 => Tok::Display,
        v => Tok::Weave(v),
    }
}

/// The function key whose meaning the display lists (D117 item 2): held or latched; sound,
/// then bpm, pattern, function, fx.
pub(crate) fn shown_fn(held: u32) -> Option<u8> {
    [
        PI_KEY_SOUND,
        PI_KEY_BPM,
        PI_KEY_PATTERN,
        PI_KEY_FUNCTION,
        PI_KEY_FX,
    ]
    .into_iter()
    .find(|&k| held >> k & 1 != 0)
}

fn tempo_text(v: &[u8; PI_VIEW_SIZE]) -> String {
    let ext = u16_at(v, PI_VIEW_EXT);
    if v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_EDGES != 0 {
        if ext == 0 {
            "--".into()
        } else {
            format!("{}", (ext as u32 + 5) / 10)
        }
    } else {
        format!("{}", u32_at(v, PI_VIEW_TEMPO) / 1000)
    }
}

/// The pattern's words for the status line (`docs/WORKFLOW.md`, "See which pattern plays"):
/// `pattern 3`; `2/4` while a chain of more than one runs; `→ 5` while a next chain waits (the
/// pattern it goes on with, which after a removal need not be its first: byte 92, D214). Longest first; the line takes the first
/// that fits.
pub fn pattern_words(v: &[u8; PI_VIEW_SIZE]) -> [String; 3] {
    let p = format!("pattern {}", v[PI_VIEW_PATTERN] as u32 + 1);
    let place = if v[PI_VIEW_CHAIN_LEN] > 1 {
        format!(" {}/{}", v[PI_VIEW_POS] as u32 + 1, v[PI_VIEW_CHAIN_LEN])
    } else {
        String::new()
    };
    let next = if v[PI_VIEW_NEXT_LEN] > 0 {
        format!(" → {}", pattern_at(v, v[PI_VIEW_THEN] & 15) + 1)
    } else {
        String::new()
    };
    [format!("{p}{place}{next}"), format!("{p}{next}"), p]
}

/// Entry `i` of a chain kept as nibbles in the view (§21: bytes 72 and 80).
fn entry(v: &[u8; PI_VIEW_SIZE], at: usize, i: usize) -> usize {
    (v[at + i / 2] >> (4 * (i & 1)) & 15) as usize
}

/// A chain as a player counts it: `1 2 3`.
fn chain_text(v: &[u8; PI_VIEW_SIZE], at: usize, len: u8) -> String {
    (0..len as usize)
        .map(|i| format!("{}", entry(v, at, i) + 1))
        .collect::<Vec<_>>()
        .join(" ")
}

fn in_chain(v: &[u8; PI_VIEW_SIZE], at: usize, len: u8, p: usize) -> bool {
    (0..len as usize).any(|i| entry(v, at, i) == p)
}

/// The status line: `rhythm`, the pattern; a block for each held or latched function key,
/// `fx n` while an effect is heard, the write mark, the step, the tempo.
fn status(g: &mut Grid, s: &Scene, pocket: bool) {
    let v = s.view;
    let w = g.w;
    g.fill(0, 0, w, 1, Tok::Ground);
    let x = g.text(1, 0, "rhythm", Tok::Ecru, Tok::Ground);
    let flags = v[PI_VIEW_FLAGS];
    let step = if flags & PI_VIEW_FLAG_STEP != 0 {
        format!("{}", v[PI_VIEW_STEP] + 1)
    } else {
        "-".into()
    };
    let ext = flags & PI_VIEW_FLAG_EDGES != 0;
    let mut right: Vec<(String, Tok, Tok)> = Vec::new();
    let held = u32_at(v, PI_VIEW_HELD) | s.host.latched_mask();
    for k in [
        PI_KEY_SOUND,
        PI_KEY_PATTERN,
        PI_KEY_BPM,
        PI_KEY_FUNCTION,
        PI_KEY_FX,
    ] {
        if held >> k & 1 != 0 && !pocket {
            right.push((
                format!(" {} ", FN_WORDS[k as usize - 16]),
                Tok::Ground,
                fn_colour(k),
            ));
        }
    }
    if v[PI_VIEW_HEARD] != 0 {
        right.push((format!(" fx {} ", v[PI_VIEW_HEARD]), Tok::Ground, Tok::Fern));
    }
    if flags & PI_VIEW_FLAG_WRITE != 0 {
        right.push((" write ".into(), Tok::Ground, Tok::Ochre));
    }
    right.push((
        if pocket {
            step.clone()
        } else {
            format!("step {step}")
        },
        Tok::Ecru,
        Tok::Ground,
    ));
    right.push((
        format!("{} {}", tempo_text(v), if ext { "ext" } else { "bpm" }),
        Tok::Ecru,
        Tok::Ground,
    ));
    let total: usize = right.iter().map(|(t, ..)| t.chars().count() + 1).sum();
    let right_x = w.saturating_sub(total);
    // The pattern after `rhythm`, as much as fits before the right side (⚠ ours: on the pocket
    // size, or beside many blocks, the chain's place goes first, then the next).
    let gap = if pocket { 1 } else { 2 };
    // The two words stand after the longest the pattern's can be, so they do not move as the chain
    // does; beside many blocks they give way to the left, and the pattern's words before them.
    let words_x = WORDS.min(right_x.saturating_sub(16));
    let room = if pocket { right_x } else { words_x };
    if !pocket && words_x > x {
        side_words(g, s, words_x);
    }
    if let Some(p) = pattern_words(v)
        .into_iter()
        .find(|p| x + gap + p.chars().count() < room)
    {
        g.text(x + gap, 0, &p, Tok::Lilac, Tok::Ground);
    }
    let mut x = right_x;
    for (t, fg, bg) in right {
        x = g.text(x, 0, &t, fg, bg) + 1;
    }
}

/// Where the status line's two words start: past `rhythm  pattern 16 16/16 → 16`.
const WORDS: usize = 31;

/// `keys` and `steps`, the side the cursor is in lit, with the key that swaps before them (D213 i
/// and k; ⚠ D217 item 3).
fn side_words(g: &mut Grid, s: &Scene, x: usize) {
    let steps = s.host.spot().is_some();
    let look = |on: bool| {
        if on {
            (Tok::Ground, Tok::Ecru)
        } else {
            (Tok::Lilac, Tok::Tile)
        }
    };
    g.text(x, 0, "`", Tok::Ecru, Tok::Ground);
    let (fg, bg) = look(!steps);
    let x = g.text(x + 2, 0, " keys ", fg, bg);
    let (fg, bg) = look(steps);
    g.text(x, 0, " steps ", fg, bg);
}

/// The weave in half blocks (78 by 16 cells in 8 rows since ABI 18), at (1, 1).
///
/// The hatch (`PI_WEAVE_HATCH`, effect n on voice n's row; never on a note) is a fern `╱`, the
/// terminal's twill (D167 ruling 4). It takes the whole character, so it shares it with the
/// row above or below: its ground is the louder of the two cells by their level with no
/// colour, the hatched cell's own on a tie, so a note beside the hatch keeps its colour. ⚠ The
/// session's reading, for Kenny's eye.
fn weave(g: &mut Grid, s: &Scene) {
    for r in 0..PI_WEAVE_H / 2 {
        for c in 0..PI_WEAVE_W {
            let t = s.weave[(2 * r) * PI_WEAVE_W + c];
            let b = s.weave[(2 * r + 1) * PI_WEAVE_W + c];
            let cell = if (t | b) & PI_WEAVE_HATCH != 0 {
                let (hatched, other) = if t & PI_WEAVE_HATCH != 0 {
                    (t, b)
                } else {
                    (b, t)
                };
                let (h, o) = (weave_tok(hatched), weave_tok(other));
                Cell::text('╱', Tok::Fern, if o.level() > h.level() { o } else { h })
            } else {
                Cell::Half {
                    top: weave_tok(t),
                    bottom: weave_tok(b),
                }
            };
            g.put(1 + c, 1 + r, cell);
        }
    }
}

/// The lane's ticks (fern) and the sixteen step marks, each mark 3 cells with 2 between.
fn marks(
    g: &mut Grid,
    s: &Scene,
    ticks_row: Option<usize>,
    marks_row: usize,
    x0: usize,
    width: usize,
    gap: usize,
) {
    let v = s.view;
    let flags = v[PI_VIEW_FLAGS];
    let playing = flags & PI_VIEW_FLAG_PLAYING != 0 && flags & PI_VIEW_FLAG_STEP != 0;
    let lane = u16_at(v, PI_VIEW_FX_STEPS);
    for st in 0..16 {
        let x = x0 + st * (width + gap);
        let (ch, fg) = if playing && v[PI_VIEW_STEP] as usize == st {
            ('█', Tok::Ochre)
        } else if st % 4 == 0 {
            ('▄', Tok::Thread)
        } else {
            ('▂', Tok::Thread)
        };
        for i in 0..width {
            g.put(x + i, marks_row, Cell::text(ch, fg, Tok::Display));
            if let Some(t) = ticks_row
                && lane >> st & 1 != 0
            {
                g.put(x + i, t, Cell::text('▂', Tok::Fern, Tok::Display));
            }
        }
        if ticks_row.is_none() && width > 1 && lane >> st & 1 != 0 {
            // Over the chain line the ticks have no row (⚠ D217 item 2): the mark's middle cell is
            // the fern hatch, so that the step is told by a shape too.
            g.put(
                x + width / 2,
                marks_row,
                Cell::text('╱', Tok::Fern, Tok::Display),
            );
        } else if ticks_row.is_none() && lane >> st & 1 != 0 {
            // The pocket size has no row for the ticks: the mark's own cell takes fern above.
            g.put(
                x,
                marks_row,
                Cell::text(
                    ch,
                    if ch == '█' { Tok::Ochre } else { Tok::Fern },
                    Tok::Display,
                ),
            );
        }
    }
}

/// What each key now means while a function key is held or latched (D117 item 2): the
/// display's rows from `y`, `h` of them, `w` wide from `x`.
fn meanings(g: &mut Grid, s: &Scene, k: u8, x: usize, y: usize, w: usize, h: usize) {
    let v = s.view;
    g.fill(x, y, w, h, Tok::Display);
    let (title, about): (&str, String) = match k {
        PI_KEY_SOUND => (
            "sound",
            "the grid is sixteen sounds: a key chooses one and plays it".into(),
        ),
        PI_KEY_BPM => (
            "bpm",
            format!(
                "a key sets the volume; A swing {}, B tempo {}",
                v[PI_VIEW_SWING],
                tempo_text(v)
            ),
        ),
        PI_KEY_PATTERN => (
            "pattern",
            "a key chooses; more keys chain; with write, a key copies".into(),
        ),
        PI_KEY_FUNCTION => (
            "function",
            format!(
                "with pattern: clears pattern {}, the one playing",
                v[PI_VIEW_PATTERN] as u32 + 1
            ),
        ),
        _ => (
            "fx",
            "hold a key for its effect; alone, it takes effects off the steps".into(),
        ),
    };
    let tx = g.text(x + 1, y, title, fn_colour(k), Tok::Display);
    g.text(
        tx + 1,
        y,
        &about[..about.len().min(w.saturating_sub(tx - x + 2))],
        Tok::Lilac,
        Tok::Display,
    );
    if k == PI_KEY_PATTERN {
        return pattern_list(g, s, x, y, w, h);
    }
    if k == PI_KEY_FUNCTION {
        return;
    }
    let col = w / 4;
    let rows = (h - 1).min(8);
    let step = (rows / 4).max(1);
    for n in 0..16usize {
        let (cx, cy) = (
            x + 1 + (n % 4) * col,
            y + 1 + (n / 4) * step + if step > 1 { 1 } else { 0 },
        );
        if cy >= y + h {
            continue;
        }
        let (label, on): (String, bool) = match k {
            PI_KEY_SOUND => (NAMES[n].into(), v[PI_VIEW_SEL] as usize == n),
            PI_KEY_BPM => (
                format!("volume {}", n + 1),
                (v[PI_VIEW_VOLUME] as usize) == n + 1,
            ),
            _ => (FX_NAMES[n].into(), v[PI_VIEW_HEARD] as usize == n + 1),
        };
        let colour = fn_colour(k);
        let (cap_fg, cap_bg) = if on {
            (Tok::Ground, colour)
        } else {
            (Tok::Ecru, Tok::Tile)
        };
        g.put(cx, cy, Cell::text(char_of(n as u8), cap_fg, cap_bg));
        let room = col.saturating_sub(3);
        let label: String = label.chars().take(room).collect();
        g.text(
            cx + 2,
            cy,
            &label,
            if on { colour } else { Tok::Ecru },
            Tok::Display,
        );
    }
}

/// While pattern and write are held or latched the display lists the sixteen patterns by their keys, each
/// marked used, in the chain, playing or waiting (`docs/WORKFLOW.md`; D117 item 2's list). A
/// stand-in until Kenny rules a look (no board draws it): the playing one as the sound list
/// marks the chosen sound, its key lit in its key's colour, and its name underlined; the other
/// marks as words under each name, so none is told by hue alone. The chain itself is the chain
/// line's to say (D217).
fn pattern_list(g: &mut Grid, s: &Scene, x: usize, y: usize, w: usize, h: usize) {
    let v = s.view;
    let active = v[PI_VIEW_PATTERN] as usize;
    let (clen, nlen) = (v[PI_VIEW_CHAIN_LEN], v[PI_VIEW_NEXT_LEN]);
    let used = u16_at(v, PI_VIEW_USED);
    let col = w / 4;
    let room = col.saturating_sub(3);
    for n in 0..16usize {
        let (cx, cy) = (x + 1 + (n % 4) * col, y + 1 + (n / 4) * 2);
        if cy + 1 >= y + h {
            continue;
        }
        let on = n == active;
        let (cap_fg, cap_bg) = if on {
            (Tok::Ground, Tok::Ochre)
        } else {
            (Tok::Ecru, Tok::Tile)
        };
        g.put(cx, cy, Cell::text(char_of(n as u8), cap_fg, cap_bg));
        let name: String = format!("pattern {}", n + 1).chars().take(room).collect();
        for (i, ch) in name.chars().enumerate() {
            let fg = if on { Tok::Ochre } else { Tok::Ecru };
            g.put(
                cx + 2 + i,
                cy,
                Cell::Text {
                    ch,
                    fg,
                    bg: Tok::Display,
                    under: on.then_some(Tok::Ochre),
                },
            );
        }
        let mut marks = Vec::new();
        if used >> n & 1 != 0 {
            marks.push("used");
        }
        if clen > 1 && in_chain(v, PI_VIEW_CHAIN, clen, n) {
            marks.push("chain");
        }
        if nlen > 0 && in_chain(v, PI_VIEW_NEXT, nlen, n) {
            marks.push("next");
        }
        let marks: String = marks.join(" ").chars().take(room).collect();
        g.text(cx + 2, cy + 1, &marks, Tok::Lilac, Tok::Display);
    }
}

fn footer(g: &mut Grid, s: &Scene, y: usize, pocket: bool) {
    let w = g.w;
    g.fill(0, y, w, 1, Tok::Ground);
    if let Overlay::Command(t) = &s.host.overlay {
        // A line longer than the footer (a pasted link: the Amen's is 542 characters since D151, 480 before) shows its
        // end, after an ellipsis, so the cursor and the last characters typed stay in sight.
        let room = w.saturating_sub(3);
        let n = t.chars().count();
        let shown: String = if n > room {
            std::iter::once('…')
                .chain(t.chars().skip(n + 1 - room))
                .collect()
        } else {
            t.clone()
        };
        let x = g.text(1, y, ":", Tok::Ecru, Tok::Ground);
        let x = g.text(x, y, &shown, Tok::Ecru, Tok::Ground);
        g.put(x, y, Cell::text(' ', Tok::Ground, Tok::Ecru));
        return;
    }
    if let Some(m) = s.message {
        g.text(1, y, m, Tok::Ecru, Tok::Ground);
        return;
    }
    let v = s.view;
    let tap = s.host.mode == Mode::Tap;
    let room = if tap && !pocket { w - 5 } else { w };
    // The words (D222): beside, they have rows of their own; on the pocket size the label has.
    let mut x = 1;
    let (label, sentence) = words(v, s.host, usize::MAX);
    if !pocket && s.host.room != Room::Wide && !label.is_empty() {
        let label = words(v, s.host, room - 4 - sentence.chars().count()).0;
        x = g.text(x, y, &label, Tok::Lilac, Tok::Ground) + 2;
    }
    let said = (pocket || s.host.room != Room::Wide) && !sentence.is_empty();
    if said {
        x = g.text(x, y, &sentence, Tok::Ecru, Tok::Ground) + 2;
    }
    let write = v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_WRITE != 0;
    let playing = v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_PLAYING != 0;
    let stop = if playing { "stop" } else { "play" };
    // The key that swaps, by its own character, and what it brings (D211).
    let swap = match s.host.room {
        Room::Main if s.host.pattern_up() => ("`", "weave"),
        Room::Wide if s.host.spot().is_some() => ("`", "keys"),
        Room::Wide => ("`", "steps"),
        _ => ("`", "pattern"),
    };
    let list = s.host.listed(v);
    let on = s.host.spot();
    let mut hints: Vec<(&str, &str)> = if let Some(p) = s.host.picking() {
        let end = match p {
            Pick::Copy { .. } => "cancel",
            _ => "done",
        };
        let key = match p {
            Pick::Copy { asked: None, .. } => ("1…v", "copy there"),
            Pick::Copy { asked: Some(n), .. } => {
                let n = n as usize; // its key, on its own
                (&KEYMAP[n..n + 1], "again: replace it")
            }
            _ => ("1…v", "add a pattern"),
        };
        let mut h = vec![(
            if on == Some(Spot::Copy) {
                "space"
            } else {
                "esc"
            },
            end,
        )];
        if !said {
            h.insert(0, key); // the sentence says it
        }
        if !pocket {
            h.push(("o", stop));
        }
        h.push(("?", "help"));
        h
    } else if pocket {
        vec![
            ("?", "help"),
            (":", "command"),
            ("esc", if s.host.at_rest() { "menu" } else { "let go" }),
            ("^q", "quit"),
        ]
    } else if list == Some(PI_KEY_PATTERN) {
        // With write it copies; with function it cleared, and a key chooses.
        let writes = (u32_at(v, PI_VIEW_HELD) | s.host.down_mask()) >> PI_KEY_WRITE & 1 != 0;
        let does = if writes { "copy there" } else { "choose" };
        vec![("1…v", does), ("esc", "let go"), ("?", "help")]
    } else if list.is_some() {
        vec![
            ("1…v", "choose"),
            (if tap { "tap" } else { "shift+key" }, "latch"),
            ("esc", "let go"),
            ("?", "help"),
        ]
    } else if let Some((a, b)) = s.host.range() {
        let len = chain_shown(v).1;
        let all = (a, b) == (0, len - 1) || loop_asked(v) == Some((a, b));
        vec![
            ("shift+arrows", "more"),
            ("space", if all { "let go" } else { "loop them" }),
            ("esc", "not now"),
            ("o", stop),
            ("?", "help"),
        ]
    } else if let Some(at) = on {
        let space = match at {
            Spot::Cell(..) => "on, off",
            Spot::Plus => "add",
            Spot::Copy => "copy",
            Spot::Remove => "remove",
            Spot::Place(i) if loop_asked(v) == Some((i, i)) => "let go",
            Spot::Place(_) => "loop",
        };
        let mut h = vec![("arrows", "move")];
        // Not beside `let go`: the line would lose its last word in tap mode.
        if matches!(at, Spot::Place(_)) && space == "loop" {
            h.push(("shift", "range"));
        }
        h.extend([("space", space), ("o", stop)]);
        h.extend([("esc", "leave"), swap, ("?", "help")]);
        h
    } else if write {
        vec![
            ("1…v", "step"),
            ("7+key", "sound"),
            ("t g", "A"),
            ("y h", "B"),
            ("space", stop),
            swap,
            ("?", "help"),
            (":", "command"),
            ("^q", "quit"),
        ]
    } else {
        vec![
            ("1…v", "play"),
            ("7+key", "sound"),
            ("p", "write"),
            ("i+key", "fx"),
            ("space", stop),
            swap,
            ("?", "help"),
            (":", "command"),
        ]
    };
    // After a sentence what space does comes first, and `? help` keeps the end (⚠ D225 item 7).
    let mut kept = 0;
    if said {
        hints.retain(|h| !matches!(h.0, "arrows" | "shift" | "shift+arrows"));
        kept = "? help  ".len();
    }
    for (k, what) in hints {
        let kept = if k == "?" { 0 } else { kept };
        if x + k.chars().count() + what.len() + 1 + kept >= room {
            if said {
                continue;
            }
            break;
        }
        x = g.text(x, y, k, Tok::Ecru, Tok::Ground) + 1;
        x = g.text(x, y, what, Tok::Lilac, Tok::Ground) + 2;
    }
    if tap && !pocket {
        g.text(w - 4, y, "tap", Tok::Lilac, Tok::Ground);
    }
}

/// A slider in a column: a thread, the cap and the second mark (bytes 60 to 63).
fn slider(
    g: &mut Grid,
    x: usize,
    y: usize,
    rows: usize,
    width: usize,
    cap: u16,
    hit: u16,
    name: char,
) {
    let row_of = |v: u16| y + (rows - 1) - (v as usize * (rows - 1) + 32767) / 65535;
    for r in 0..rows {
        for i in 0..width {
            g.put(x + i, y + r, Cell::blank(Tok::Ground));
        }
        g.put(
            x + width / 2,
            y + r,
            Cell::text('│', Tok::Thread, Tok::Ground),
        );
    }
    let hr = row_of(hit);
    for i in 0..width {
        g.put(x + i, hr, Cell::text('─', Tok::Madder, Tok::Ground));
    }
    let cr = row_of(cap);
    for i in 0..width {
        g.put(x + i, cr, Cell::text(' ', Tok::Ground, Tok::Ecru));
    }
    if width >= 3 {
        g.put(x + width / 2, cr, Cell::text(name, Tok::Ground, Tok::Ecru));
    }
}

fn helper(g: &mut Grid, y0: usize, h: usize) {
    let w = g.w;
    g.fill(0, y0, w, h, Tok::Display);
    let each = crate::host::helper_lines();
    let rules: &[(&str, &str)] = &[
        ("the keys", ""),
        ("1234 qwer asdf zxcv", "the grid, keys 1 to 16"),
        ("7 8 9", "sound, pattern, bpm"),
        ("u i o p", "function, fx, play, write"),
        ("two keys at once", ""),
        (
            "hold one, press the other",
            "or shift and a function key to latch it",
        ),
        (
            "fx stays latched",
            "until shifted again; the rest let go after a key",
        ),
        (
            "no key-up here?",
            "a tap latches; with fx: tap starts, stops, switches",
        ),
        ("patterns", ""),
        ("8 and keys", "the first chooses a pattern, the rest chain"),
        (
            "shift+key",
            "keeps a latched pattern: a chain, a key at a time",
        ),
        ("8 p and a key", "copies the pattern there; u 8 clears it"),
        ("one key each", ""),
    ];
    // The rules are words; the one-key shortcuts are the key table's (D165 item 3).
    let lines = rules
        .iter()
        .map(|&(a, b)| (a, b))
        .chain(each.iter().map(|(a, b)| (a.as_str(), b.as_str())));
    for (y, (a, b)) in (y0..).zip(lines) {
        if y >= y0 + h {
            break;
        }
        if b.is_empty() {
            g.text(1, y, a, Tok::Ochre, Tok::Display);
        } else {
            let x = g.text(2, y, a, Tok::Ecru, Tok::Display);
            let x = x.max(if w >= 80 { 28 } else { x + 1 });
            let room = w.saturating_sub(x + 1);
            let b: String = b.chars().take(room).collect();
            g.text(x, y, &b, Tok::Lilac, Tok::Display);
        }
    }
    g.text(
        w.saturating_sub(16),
        y0,
        "esc or ? closes",
        Tok::Lilac,
        Tok::Display,
    );
}

/// `:link`: the beat's link over the display (docs/LINK.md, "Sharing"; D145 item 3, D147), wrapped
/// to the width, a row at a time from the second column, nothing else on its rows, so the
/// terminal's own selection copies it (`pib_link_read` drops the line ends a selection adds).
/// A link longer than the rows hold is not shown in part: the words say so and where it went.
/// Words only, a stand-in until Kenny rules a look ⚠.
fn link(g: &mut Grid, l: &crate::link::Shown, y0: usize, h: usize) {
    let w = g.w;
    g.fill(0, y0, w, h, Tok::Display);
    let heading: String = l.heading.chars().take(w.saturating_sub(2)).collect();
    g.text(1, y0, &heading, Tok::Ochre, Tok::Display);
    let help = "esc closes";
    if heading.chars().count() + help.len() + 3 <= w {
        g.text(w - help.len() - 1, y0, help, Tok::Lilac, Tok::Display);
    }
    let width = w.saturating_sub(2).max(1);
    let chars: Vec<char> = l.link.chars().collect();
    let rows: Vec<String> = chars.chunks(width).map(|c| c.iter().collect()).collect();
    let mut words = Vec::new();
    let fits = rows.len() + 2 <= h; // the heading, a blank row, then the link's rows
    let mut y = y0 + 2;
    if fits {
        for r in &rows {
            g.text(1, y, r, Tok::Ecru, Tok::Display);
            y += 1;
        }
        y += 1;
    } else {
        words.push(format!("This link is {} characters, more than this screen shows. It was offered to the terminal's clipboard; or :w FILE saves the beat as a file.", chars.len()));
    }
    words.extend(crate::link::long_warning(&l.link));
    for line in words.iter().flat_map(|t| wrap(t, width)) {
        if y >= y0 + h {
            break;
        }
        g.text(1, y, &line, Tok::Lilac, Tok::Display);
        y += 1;
    }
}

/// Words wrapped at spaces to `width` cells.
fn wrap(t: &str, width: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in t.split(' ') {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

/// `:bank`: the bank's beats, numbered (docs/BANK.md; D141, proposed). Words only, a stand-in
/// until Kenny rules a look: a title, one beat a line, and how to load one.
fn bank(g: &mut Grid, lines: &[String], y0: usize, h: usize) {
    let w = g.w;
    g.fill(0, y0, w, h, Tok::Display);
    g.text(1, y0, "the bank", Tok::Ochre, Tok::Display);
    let help = if w >= 80 {
        ":bank <n> loads one, keeping this beat   esc closes"
    } else {
        ":bank <n> loads   esc closes"
    };
    g.text(
        w.saturating_sub(help.chars().count() + 1),
        y0,
        help,
        Tok::Lilac,
        Tok::Display,
    );
    let rows = bank_rows(lines, h.saturating_sub(1), w.saturating_sub(3));
    for (i, l) in rows.iter().enumerate() {
        g.text(2, y0 + 1 + i, l, Tok::Ecru, Tok::Display);
    }
}

/// The bank's beats in `rows` rows of `width` cells: one column while they fit, else as many as
/// they need, each read downwards. ⚠ The second column is a stand-in, as the list is.
fn bank_rows(lines: &[String], rows: usize, width: usize) -> Vec<String> {
    let columns = lines.len().div_ceil(rows.max(1)).max(1);
    let each = width / columns;
    // Beside another column a name leaves a cell between them.
    let room = if columns > 1 {
        each.saturating_sub(1)
    } else {
        each
    };
    (0..rows.min(lines.len()))
        .map(|r| {
            let row: String = (lines.iter().skip(r).step_by(rows))
                .map(|l| format!("{:<each$}", l.chars().take(room).collect::<String>()))
                .collect();
            row.trim_end().to_string()
        })
        .collect()
}

fn sheet(g: &mut Grid, s: &Scene, y0: usize, h: usize) {
    let w = g.w;
    let v = s.view;
    g.fill(0, y0, w, h, Tok::Display);
    g.text(1, y0, "the sounds", Tok::Madder, Tok::Display);
    let help = "key: code or sample   shift+key: through fx   esc closes";
    if w >= 80 {
        g.text(14, y0, help, Tok::Lilac, Tok::Display);
    }
    let sampled = u16_at(v, PI_VIEW_SAMPLED);
    let fx = u16_at(v, PI_VIEW_FX_SOUNDS);
    let cols = if w >= 80 { 2 } else { 1 };
    let per = 16 / cols;
    for n in 0..16usize {
        let (c, r) = (n / per, n % per);
        let y = y0 + 1 + r;
        if y >= y0 + h {
            continue;
        }
        let x = 1 + c * (w / cols);
        let fired = s.cores >> n & 1 != 0;
        g.put(x, y, Cell::text(char_of(n as u8), Tok::Ecru, Tok::Tile));
        let name: String = NAMES[n].chars().take(12).collect();
        g.text(
            x + 2,
            y,
            &name,
            if fired { Tok::White } else { Tok::Ecru },
            Tok::Display,
        );
        let (vtxt, vtok) = if sampled >> n & 1 != 0 {
            ("sample", Tok::Ecru)
        } else {
            ("code", Tok::Lilac)
        };
        g.text(x + 15, y, vtxt, vtok, Tok::Display);
        if fx >> n & 1 != 0 {
            g.text(x + 23, y, "through fx", Tok::Ground, Tok::Fern);
        } else {
            g.text(x + 23, y, "dry", Tok::Lilac, Tok::Display);
        }
    }
}

/// "Playing it", five lines (D157 item 8; the page's "Playing it" in the terminal's keys). Each
/// fits the pocket's 46 cells. Stand-ins for Kenny ⚠.
pub const PLAYING: [&str; 5] = [
    "7+key chooses a sound; p writes its steps",
    "space plays, stops; t g / y h: sliders A, B",
    "9 held: key volume, A swing, B tempo",
    "i+key as it plays: an effect, kept on steps",
    "8+keys: a pattern, then a chain; u 8 clears",
];

/// R53's two videos: maker and year, then the address (D157 item 11). Nothing is fetched and
/// the terminal opens no browser.
pub const VIDEOS: [(&str, &str); 2] = [
    (
        "Ricky Tinez, 2018",
        "https://www.youtube.com/watch?v=nlD7HYoXkLE",
    ),
    ("XNB, 2022", "https://www.youtube.com/watch?v=suClJvy4rX0"),
];
pub const VIDEOS_LINE: &str = "These are other people's videos of Teenage Engineering's instrument; this project is not affiliated with either.";

/// The colon's list, or one of its rows, over the display's rows (docs/TERMINAL.md, "The map",
/// "Ruled 2026-12-01"; D155 item 3, D157 items 7, 8, 10, 11 and 13, proposed ⚠). At 80 by 24
/// it has the display's ten rows and the keys stay lit below; in the pocket size the eight.
/// Words only, a stand-in until Kenny rules a look ⚠: a row's letter is a key's legend on tile,
/// as the sounds sheet draws one.
fn menu(g: &mut Grid, s: &Scene, shown: Shown, x0: usize, y0: usize, w: usize, h: usize) {
    let pocket = h < 10;
    match shown {
        Shown::Row('k') => return helper(g, y0, h),
        Shown::Row('s') => return sheet(g, s, y0, h),
        _ => {}
    }
    g.fill(x0, y0, w, h, Tok::Display);
    let title = |c: char, t: &'static str| {
        if c == 'q' && !s.host.menu.from_menu {
            QUIT_ALONE
        } else {
            t
        }
    };
    let right = |g: &mut Grid, y: usize, help: &str| {
        g.text(
            (x0 + w).saturating_sub(help.chars().count() + 1),
            y,
            help,
            Tok::Lilac,
            Tok::Display,
        );
    };
    let room = w.saturating_sub(2);
    let cut = |t: &str| -> String { t.chars().take(room).collect() };
    let Shown::Row(c) = shown else {
        let mut y = y0;
        if !pocket {
            g.text(x0 + 1, y, "the menu", Tok::Ochre, Tok::Display);
            right(g, y, "a letter shows its row   enter does it   esc closes");
            y += 1;
        }
        for (l, t) in MENU_ROWS {
            g.put(x0 + 1, y, Cell::text(l, Tok::Ecru, Tok::Tile));
            g.text(x0 + 4, y, title(l, t), Tok::Ecru, Tok::Display);
            y += 1;
        }
        return;
    };
    let t = MENU_ROWS
        .iter()
        .find(|&&(l, _)| l == c)
        .map_or("", |&(l, t)| title(l, t));
    g.put(x0 + 1, y0, Cell::text(c, Tok::Ecru, Tok::Tile));
    let mut hx = g.text(x0 + 4, y0, t, Tok::Ochre, Tok::Display);
    let help = match c {
        'b' if pocket => "b <n> loads",
        'b' => "b <n> and enter loads one   esc closes",
        'l' if pocket => "enter copies",
        'l' => "enter copies   esc closes",
        'q' if pocket => "enter leaves",
        'q' => "enter leaves   esc closes",
        _ => "esc closes",
    };
    let mut lines: Vec<(String, Tok)> = Vec::new();
    match c {
        'p' => lines.extend(PLAYING.iter().map(|l| (l.to_string(), Tok::Ecru))),
        'b' => {
            let words = ":w saves  :e <file> opens  :new empties";
            if pocket {
                hx = g.text(hx + 2, y0, ":w  :e <file>  :new", Tok::Lilac, Tok::Display);
            } else {
                lines.push((words.into(), Tok::Lilac));
            }
            let beats: Vec<String> = s.host.menu.bank.iter().map(|l| format!(" {l}")).collect();
            let rows = h.saturating_sub(1 + lines.len());
            lines.extend(
                bank_rows(&beats, rows, room)
                    .into_iter()
                    .map(|l| (l, Tok::Ecru)),
            );
        }
        't' => {
            let arrows = if pocket {
                "←→ root ↑↓ scale"
            } else {
                "← → the root   ↑ ↓ the scale"
            };
            let scale = s.host.scale.to_string();
            let gap = room
                .saturating_sub(9 + scale.len() + arrows.chars().count())
                .min(3);
            let gap = " ".repeat(gap);
            lines.push((format!(" {:<8}{scale}{gap}{arrows}", "scale"), Tok::Ecru));
            for (name, value, from) in &s.host.menu.settings {
                let value = if pocket {
                    value.split(" (").next().unwrap_or(value)
                } else {
                    value
                };
                lines.push((format!(" {name:<8}{value}  {from}"), Tok::Ecru));
            }
            if let Some((path, there)) = &s.host.menu.config {
                let end = if *there { "read" } else { "not there" };
                let fits = room.saturating_sub(" config ".len() + end.len() + 1);
                let n = path.chars().count();
                let shown: String = if n > fits {
                    std::iter::once('…')
                        .chain(path.chars().skip(n + 1 - fits))
                        .collect()
                } else {
                    path.clone()
                };
                lines.push((format!(" config {shown} {end}"), Tok::Ecru));
            }
            let how = if pocket {
                "The others: that file, or --help."
            } else {
                "Another setting is changed in that file or on the command line (pocket-instruments --help)."
            };
            lines.extend(wrap(how, room).into_iter().map(|l| (l, Tok::Lilac)));
        }
        'l' => {
            let t = "Enter copies this beat's link, as :link: it is shown here a row at a time, for the terminal's own selection, and offered to the terminal's clipboard (OSC 52).";
            lines.extend(wrap(t, room).into_iter().map(|l| (l, Tok::Ecru)));
        }
        'v' => {
            for (who, at) in VIDEOS {
                lines.push((who.into(), Tok::Ecru));
                lines.push((at.into(), Tok::Lilac));
            }
            if !pocket {
                lines.push((String::new(), Tok::Ecru));
            }
            lines.extend(wrap(VIDEOS_LINE, room).into_iter().map(|l| (l, Tok::Lilac)));
            if !pocket {
                lines.push((
                    "The terminal opens no browser: copy an address to watch.".into(),
                    Tok::Lilac,
                ));
            }
        }
        'q' => {
            let t = if s.host.menu.from_menu {
                "Enter leaves rhythm for the menu of instruments, as :q."
            } else {
                "Enter quits, as :q."
            };
            lines.extend(wrap(t, room).into_iter().map(|l| (l, Tok::Ecru)));
            lines.push((
                "ctrl+q leaves the program from anywhere.".into(),
                Tok::Lilac,
            ));
        }
        _ => {}
    }
    if hx + 3 + help.chars().count() <= x0 + w {
        right(g, y0, help);
    }
    for (i, (l, tok)) in lines.iter().take(h.saturating_sub(1)).enumerate() {
        g.text(x0 + 1, y0 + 1 + i, &cut(l), *tok, Tok::Display);
    }
}

/// A cell of the pattern: what it stands for, whatever its shape on either screen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Set,
    /// Set, on the playhead's step, and its sound is sounding: its centre's colour, a key's core's.
    Sounding(Tok),
    Clear,
    /// Past the pattern's length: nothing, or a step kept there and not played.
    Past,
    Kept,
}

fn step_of(p: &Picture, scene: &Scene, t: usize, s: usize) -> Step {
    let set = p.rows[t] >> s & 1 != 0;
    match (s < p.length as usize, set) {
        (false, true) => Step::Kept,
        (false, false) => Step::Past,
        (true, false) => Step::Clear,
        (true, true) if p.step == Some(s as u8) && scene.cores >> t & 1 != 0 => {
            let v = scene.view;
            let fern = v[PI_VIEW_HEARD] != 0 && u16_at(v, PI_VIEW_FX_SOUNDS) >> t & 1 != 0;
            Step::Sounding(if fern { Tok::Fern } else { Tok::White })
        }
        (true, true) => Step::Set,
    }
}

/// The keys over their steps, three cells each at `at(step)`; the playhead's is ochre.
fn step_letters(g: &mut Grid, p: &Picture, y: usize, at: impl Fn(usize) -> usize) {
    for s in 0..16 {
        let (fg, bg) = if p.step == Some(s as u8) {
            (Tok::Ground, Tok::Ochre)
        } else {
            (Tok::Lilac, Tok::Display)
        };
        g.text(at(s), y, &format!(" {} ", char_of(s as u8)), fg, bg);
    }
}

/// A sound's number, two cells; the chosen one's is madder, one that sounds is on white.
fn sound_number(g: &mut Grid, p: &Picture, cores: u16, t: usize, x: usize, y: usize) {
    let (fg, bg) = if p.chosen as usize == t {
        (Tok::Ground, Tok::Madder)
    } else if cores >> t & 1 != 0 {
        (Tok::Ground, Tok::White)
    } else {
        (Tok::Lilac, Tok::Display)
    };
    g.text(x, y, &format!("{:>2}", t + 1), fg, bg);
}

/// The pattern in the display's place (D206 items 1 and 2): one column a step, sixteen sounds in
/// eight lines of half blocks.
fn pattern_in_display(g: &mut Grid, s: &Scene) {
    let Some(p) = s.pattern else { return };
    let at = |st: usize| 10 + st * 4 + st / 4;
    let cursor = s.host.cursor();
    step_letters(g, p, 1, at);
    for line in 0..8 {
        let y = 2 + line;
        let (a, b) = (2 * line, 2 * line + 1);
        sound_number(g, p, s.cores, a, 4, y);
        sound_number(g, p, s.cores, b, 7, y);
        for st in 0..16 {
            // `i`: which of the step's three cells. A kept step is the middle one alone.
            // The cursor has the outer two, so the middle one still says what is there.
            let on = |t: usize| cursor == Some((t as u8, st as u8));
            let face = |t: usize, i: usize| match step_of(p, s, t, st) {
                _ if i != 1 && on(t) => Tok::Madder,
                // As a key's core: the cells either side of it go dark (D115 item 4).
                Step::Sounding(c) if i == 1 => c,
                Step::Sounding(_) => Tok::Display,
                Step::Set => Tok::Ecru,
                Step::Clear if p.step == Some(st as u8) => Tok::Column,
                Step::Clear => Tok::Tile,
                Step::Kept if i == 1 => Tok::Thread,
                Step::Kept | Step::Past => Tok::Display,
            };
            for i in 0..3 {
                let (top, bottom) = (face(a, i), face(b, i));
                g.put(at(st) + i, y, Cell::Half { top, bottom });
            }
        }
    }
    if let Some((t, st)) = cursor {
        let (t, x) = (t as usize, at(st as usize));
        let (left, right) = if t % 2 == 0 {
            ('▝', '▘')
        } else {
            ('▗', '▖')
        };
        cursor_marks(g, x, 2 + t / 2, left, right);
    }
}

/// The cursor (D211): a mark either side of the cell whose three columns start at `x`. ⚠ A
/// stand-in for Kenny.
fn cursor_marks(g: &mut Grid, x: usize, y: usize, left: char, right: char) {
    g.put(x - 1, y, Cell::text(left, Tok::Madder, Tok::Display));
    g.put(x + 3, y, Cell::text(right, Tok::Madder, Tok::Display));
}

/// The chain line on row `y`, a place in three cells every fourth from `x` (D213 c; the board
/// PatTerm): the chain, `+`, and what is left of the sixteen as dots. Lit plays, ochre is now, and
/// what is outside the loop asked for is dark; the place that plays next flickers while something
/// waits (D214's view).
fn chain_line(g: &mut Grid, s: &Scene, x: usize, y: usize) {
    let v = s.view;
    let on = s.host.spot();
    if let Some(pick) = s.host.picking() {
        return pattern_line(g, s, pick, x, y);
    }
    let (at, len, waiting) = chain_shown(v);
    let len = len as usize;
    let (first, last) = loop_asked(v).unwrap_or((0, 15));
    let next = waits(v).then_some(v[PI_VIEW_THEN] as usize);
    // A range not sent yet is marked as the cursor is, bracketed at its two ends.
    let marked = match (s.host.range(), on) {
        (Some((a, b)), _) => a as usize..=b as usize,
        (None, Some(Spot::Place(i))) => i as usize..=i as usize,
        (None, Some(Spot::Plus)) => len..=len,
        _ => 99..=99,
    };
    for i in 0..16 {
        let x = x + 4 * i;
        let (text, face) = if i < len {
            let face = if next == Some(i) && !s.flicker {
                Tok::Tile
            } else if !waiting && i == v[PI_VIEW_POS] as usize {
                Tok::Ochre
            } else if (first as usize..=last as usize).contains(&i) {
                Tok::Ecru
            } else {
                Tok::Tile
            };
            (format!("{:>2} ", entry(v, at, i) + 1), face)
        } else if i == len {
            (" + ".into(), Tok::Tile)
        } else {
            g.put(x + 1, y, Cell::text('·', Tok::Thread, Tok::Display));
            continue;
        };
        let dark = i < len && face == Tok::Tile;
        g.text(x, y, &text, if dark { Tok::Lilac } else { ink(face) }, face);
        if marked.contains(&i) {
            // The outer two of the three are red, as a cell's are, and brackets say it with no
            // colour. A second digit stays on the place's own colour.
            outer_two(g, x, y, Tok::Madder);
            if i == *marked.start() {
                g.put(x - 1, y, Cell::text('[', Tok::Madder, Tok::Display));
            }
            if i == *marked.end() {
                g.put(x + 3, y, Cell::text(']', Tok::Madder, Tok::Display));
            }
        }
    }
}

/// The frame of a place on the line: the outer two of its three cells.
fn outer_two(g: &mut Grid, x: usize, y: usize, frame: Tok) {
    for x in [x, x + 2] {
        let ch = g.at(x, y).ch();
        g.put(x, y, Cell::text(ch, Tok::Ground, frame));
    }
}

/// The line while the keys choose: patterns 1 to 16 in the chain's own places, with the keys' marks
/// (D222, "What is lit"; ⚠ D225 item 2). Nothing on it flickers.
fn pattern_line(g: &mut Grid, s: &Scene, pick: Pick, x: usize, y: usize) {
    let v = s.view;
    let (at, len, _) = chain_shown(v);
    let copying = matches!(pick, Pick::Copy { .. });
    for n in 0..16 {
        let x = x + 4 * n;
        let (asked, free) = asked_free(v, pick, n);
        let face = match u16_at(v, PI_VIEW_USED) >> n & 1 != 0 {
            _ if asked => Tok::Madder,
            true => Tok::Ecru,
            false => Tok::Tile,
        };
        let mark = match in_chain(v, at, len, n) {
            _ if asked => '?',
            true => '▪',
            false => ' ',
        };
        let fg = if face == Tok::Tile {
            Tok::Lilac
        } else {
            ink(face)
        };
        g.text(x, y, &format!("{:>2}{mark}", n + 1), fg, face);
        if free {
            outer_two(g, x, y, Tok::Ecru);
        } else if !copying && v[PI_VIEW_PATTERN] as usize == n {
            outer_two(g, x, y, Tok::Ochre);
        }
        if s.host.spot() == Some(Spot::Place(n as u8)) {
            outer_two(g, x, y, Tok::Madder);
            cursor_marks(g, x, y, '[', ']');
        }
    }
}

/// `copy`, which reads `done` while adding, and `remove`, from `x`.
fn chain_words(g: &mut Grid, s: &Scene, x: usize, y: usize) {
    let (word, lit) = match s.host.picking() {
        Some(Pick::New | Pick::Add) => ("done", Tok::Tile),
        Some(Pick::Copy { .. }) => ("copy", Tok::White),
        None => ("copy", Tok::Tile),
    };
    let (dim, warns) = (s.host.remove_dim(), s.host.warns());
    let remove = match warns {
        true => (Tok::Ground, Tok::Madder),
        _ if dim => (Tok::Thread, Tok::Tile),
        _ => (Tok::Ecru, Tok::Tile),
    };
    for (x, word, at, (fg, face)) in [
        (x, word, Spot::Copy, (ink(lit), lit)),
        (x + 5, "remove", Spot::Remove, remove),
    ] {
        let end = g.text(x, y, word, fg, face);
        if s.host.spot() == Some(at) {
            for (x, ch) in [(x - 1, '['), (end, ']')] {
                // At 80 by 24 the first column is the red edge: the bracket is on it.
                let edge = x == 0;
                let (fg, bg) = if edge {
                    (Tok::Ground, Tok::Madder)
                } else {
                    (Tok::Madder, Tok::Display)
                };
                g.put(x, y, Cell::text(ch, fg, bg));
            }
        }
    }
}

/// The red edge: the side the cursor is in (D213 i; ⚠ D217 item 4).
fn edge(g: &mut Grid, x: usize, rows: std::ops::Range<usize>) {
    for y in rows {
        g.put(x, y, Cell::blank(Tok::Madder));
    }
}

/// Beside `copy` and `remove` on a wide terminal, where D222 has no sentence: where the cursor is, and
/// what space does.
fn spot_words(s: &Scene) -> String {
    let v = s.view;
    match s.host.spot() {
        None => "arrows: a cursor, to write".into(),
        Some(Spot::Cell(t, st)) => {
            format!("{}, step {}   space on, off", NAMES[t as usize], st + 1)
        }
        Some(Spot::Place(i)) => {
            let p = pattern_at(v, i) + 1;
            format!("place {}, pattern {p}   space loops it", i + 1)
        }
        Some(Spot::Plus) => "add to the chain   space, then the keys".into(),
        Some(Spot::Copy) => format!("copy pattern {}   space, then a key", s.host.source() + 1),
        Some(Spot::Remove) if s.host.remove_dim() => "the last place always stays".into(),
        Some(Spot::Remove) => "remove the last place   space".into(),
    }
}

/// The width at which the pattern sits beside the instrument (D206 item 3, the ruled drawing's):
/// the main screen's 80, a gap of 2, and the pattern's 68.
pub const WIDE: usize = 150;
const PANEL: usize = 82;

/// The wide screen, 150 by 24: the main screen with nothing given up, and the pattern beside it,
/// a sound a line. An open list or sheet stays over the instrument.
pub fn wide_screen(s: &Scene) -> Grid {
    let instrument = instrument(
        &Scene {
            pattern: None,
            ..*s
        },
        false,
    );
    let mut g = Grid::new(WIDE, instrument.h, Tok::Ground);
    for y in 0..instrument.h {
        for x in 0..instrument.w {
            g.put(x, y, instrument.at(x, y));
        }
    }
    let Some(p) = s.pattern else { return g };
    let (x, bg) = (PANEL + 1, Tok::Display);
    g.fill(PANEL, 1, WIDE - PANEL, 21, bg);
    let head = format!(
        "pattern {} · {} step{}",
        p.pattern + 1,
        p.length,
        if p.length == 1 { "" } else { "s" }
    );
    let (label, sentence) = words(s.view, s.host, WIDE - x);
    let head = if label.is_empty() { &head } else { &label };
    g.text(x, 1, head, Tok::Ecru, bg);
    let at = |st: usize| x + 3 + st * 4;
    step_letters(&mut g, p, 2, at);
    for t in 0..16 {
        let y = 3 + t;
        sound_number(&mut g, p, s.cores, t, x, y);
        for st in 0..16 {
            if let Step::Sounding(c) = step_of(p, s, t, st) {
                // A key's core in one row: the centre, a dark line round it, the lit rim.
                let (rim, dark) = (Tok::Ecru, bg);
                let side = |left, right| Cell::Side { left, right };
                g.put(at(st), y, side(rim, dark));
                g.put(at(st) + 1, y, Cell::text('█', c, bg));
                g.put(at(st) + 2, y, side(dark, rim));
                continue;
            }
            let dot = if st % 4 == 0 { " ▪ " } else { " · " };
            let (three, fg) = match step_of(p, s, t, st) {
                Step::Set | Step::Sounding(_) => ("███", Tok::Ecru),
                Step::Clear if p.step == Some(st as u8) => (dot, Tok::Ochre),
                Step::Clear => (dot, Tok::Thread),
                Step::Kept => ("▫▫▫", Tok::Thread),
                Step::Past => continue,
            };
            g.text(at(st), y, three, fg, bg);
        }
    }
    if let Some((t, st)) = s.host.cursor() {
        cursor_marks(&mut g, at(st as usize), 3 + t as usize, '[', ']');
    }
    chain_line(&mut g, s, at(0), 20);
    chain_words(&mut g, s, at(0), 21);
    if sentence.is_empty() {
        g.text(x + 17, 21, &spot_words(s), Tok::Lilac, bg);
    } else {
        g.text(x + 17, 21, &sentence, Tok::Ecru, bg);
    }
    if s.host.spot().is_some() {
        edge(&mut g, PANEL - 1, 1..22);
    }
    g
}

/// The main screen, 80 by 24 (D117 item 1; `Main`).
pub fn main_screen(s: &Scene) -> Grid {
    instrument(s, true)
}

/// The 80 columns: with the chain line on the display's last row, or without it where the pattern
/// beside has it.
fn instrument(s: &Scene, chain: bool) -> Grid {
    let mut g = Grid::new(80, 24, Tok::Ground);
    let v = s.view;
    status(&mut g, s, false);
    match s.host.overlay {
        Overlay::Helper => helper(&mut g, 1, 22),
        Overlay::Sheet => sheet(&mut g, s, 1, 22),
        Overlay::Bank(ref l) => bank(&mut g, l, 1, 22),
        Overlay::Link(ref l) => link(&mut g, l, 1, 22),
        // The colon's `k`: the helper, as `?` (D157 item 8), over the same rows.
        _ if s.host.shown() == Some(Shown::Row('k')) => helper(&mut g, 1, 22),
        _ => {
            g.fill(0, 1, 80, 10, Tok::Ground);
            g.fill(1, 1, 78, 10, Tok::Display);
            match s.host.listed(v) {
                Some(k) => meanings(&mut g, s, k, 1, 1, 78, if chain { 9 } else { 10 }),
                None if s.pattern.is_some() => pattern_in_display(&mut g, s),
                None => {
                    weave(&mut g, s);
                    let (ticks, row) = if chain { (None, 9) } else { (Some(9), 10) };
                    marks(&mut g, s, ticks, row, 1, 3, 2);
                }
            }
            if chain {
                chain_words(&mut g, s, 1, 10);
                chain_line(&mut g, s, 13, 10);
                if s.host.spot().is_some() {
                    let bracket = g.at(0, 10);
                    edge(&mut g, 0, 1..11);
                    edge(&mut g, 79, 1..11);
                    if bracket.ch() == '[' {
                        g.put(0, 10, bracket);
                    }
                }
            }
            // The colon's list takes the display's rows, as a held key's meanings do (D157 item 7).
            if let Some(m) = s.host.shown() {
                g.fill(0, 1, 80, 10, Tok::Ground);
                menu(&mut g, s, m, 1, 1, 78, 10);
            }
            for n in 0..16 {
                let k = lights(s, n);
                draw_key(&mut g, 2 + (n % 4) * 7, 11 + (n / 4) * 3, &k, Tok::Ground);
            }
            g.text(31, 11, "t", Tok::Lilac, Tok::Ground);
            g.text(35, 11, "y", Tok::Lilac, Tok::Ground);
            slider(
                &mut g,
                30,
                12,
                10,
                3,
                s.host.cap(0),
                u16_at(v, PI_VIEW_HIT_A),
                'A',
            );
            slider(
                &mut g,
                34,
                12,
                10,
                3,
                s.host.cap(1),
                u16_at(v, PI_VIEW_HIT_B),
                'B',
            );
            g.text(31, 22, "g", Tok::Lilac, Tok::Ground);
            g.text(35, 22, "h", Tok::Lilac, Tok::Ground);
            for (i, k) in [PI_KEY_SOUND, PI_KEY_PATTERN, PI_KEY_BPM]
                .into_iter()
                .enumerate()
            {
                draw_fn_key(
                    &mut g,
                    39 + i * 14,
                    11,
                    11,
                    k,
                    fn_state(v, s.host.lit_mask(), k),
                );
            }
            for (i, k) in [PI_KEY_FUNCTION, PI_KEY_FX, PI_KEY_PLAY, PI_KEY_WRITE]
                .into_iter()
                .enumerate()
            {
                draw_fn_key(
                    &mut g,
                    39 + i * 10,
                    17,
                    9,
                    k,
                    fn_state(v, s.host.lit_mask(), k),
                );
            }
        }
    }
    footer(&mut g, s, 23, false);
    g
}

/// The pocket size, 48 by 10 (D117 item 3; `Pocket`), with every light (D123 item 6).
pub fn pocket_screen(s: &Scene) -> Grid {
    let mut g = Grid::new(48, 10, Tok::Ground);
    let v = s.view;
    status(&mut g, s, true);
    match s.host.overlay {
        Overlay::Helper => helper(&mut g, 1, 8),
        Overlay::Sheet => sheet(&mut g, s, 1, 8),
        Overlay::Bank(ref l) => bank(&mut g, l, 1, 8),
        Overlay::Link(ref l) => link(&mut g, l, 1, 8),
        // The colon's list has the eight display rows; the line keeps the last (D157 item 13).
        _ if s.host.shown().is_some() => menu(
            &mut g,
            s,
            s.host.shown().unwrap_or(Shown::List),
            0,
            1,
            48,
            8,
        ),
        _ => {
            g.fill(0, 1, 48, 1, Tok::Display);
            marks(&mut g, s, None, 1, 1, 1, 2);
            match s.host.listed(v) {
                Some(k)
                    if k == PI_KEY_SOUND
                        || k == PI_KEY_FX
                        || k == PI_KEY_BPM
                        || k == PI_KEY_PATTERN =>
                {
                    // The pocket size has no display rows: the chosen name goes in the marks' row.
                    // For pattern that hides the playhead, as §21 asks while pattern is held.
                    let name = match k {
                        PI_KEY_SOUND => NAMES[v[PI_VIEW_SEL] as usize].to_string(),
                        PI_KEY_BPM => format!("volume {}", v[PI_VIEW_VOLUME]),
                        PI_KEY_PATTERN => {
                            let mut t = format!(
                                "pattern {}  chain {}",
                                v[PI_VIEW_PATTERN] as u32 + 1,
                                chain_text(v, PI_VIEW_CHAIN, v[PI_VIEW_CHAIN_LEN])
                            );
                            if v[PI_VIEW_NEXT_LEN] > 0 {
                                t += &format!(
                                    "  next {}",
                                    chain_text(v, PI_VIEW_NEXT, v[PI_VIEW_NEXT_LEN])
                                );
                            }
                            t.chars().take(46).collect()
                        }
                        _ if v[PI_VIEW_HEARD] != 0 => {
                            FX_NAMES[v[PI_VIEW_HEARD] as usize - 1].to_string()
                        }
                        _ => "fx: hold a key".into(),
                    };
                    g.fill(0, 1, 48, 1, Tok::Display);
                    g.text(1, 1, &name, fn_colour(k), Tok::Display);
                }
                _ => {}
            }
            let label = words(v, s.host, 46).0;
            if !label.is_empty() {
                g.fill(0, 1, 48, 1, Tok::Display);
                g.text(1, 1, &label, Tok::Ecru, Tok::Display);
            }
            for n in 0..16 {
                let k = lights(s, n);
                draw_pocket_key(&mut g, 1 + (n % 4) * 7, 2 + (n / 4) * 2, &k);
            }
            slider(
                &mut g,
                28,
                2,
                7,
                1,
                s.host.cap(0),
                u16_at(v, PI_VIEW_HIT_A),
                'A',
            );
            slider(
                &mut g,
                30,
                2,
                7,
                1,
                s.host.cap(1),
                u16_at(v, PI_VIEW_HIT_B),
                'B',
            );
            for (i, k) in (PI_KEY_SOUND..=PI_KEY_WRITE).enumerate() {
                draw_pocket_fn(&mut g, 33, 2 + i, 14, k, fn_state(v, s.host.lit_mask(), k));
            }
        }
    }
    footer(&mut g, s, 9, true);
    g
}

/// Too small for either: one line, and the sound goes on.
pub fn tiny_screen(w: usize, h: usize) -> Grid {
    let mut g = Grid::new(w.max(1), h.max(1), Tok::Ground);
    g.text(0, 0, "rhythm needs 48 by 10", Tok::Ecru, Tok::Ground);
    g
}

/// Writes a grid to the terminal, sending only the cells that differ from `old`.
pub struct Painter {
    pub mono: bool,
    old: Option<Grid>,
}

impl Painter {
    pub fn new(mono: bool) -> Painter {
        Painter { mono, old: None }
    }

    pub fn invalidate(&mut self) {
        self.old = None;
    }

    pub fn paint(&mut self, g: Grid) -> String {
        let mut out = String::new();
        let full = self.old.as_ref().is_none_or(|o| o.w != g.w || o.h != g.h);
        if full {
            out.push_str("\x1b[0m\x1b[2J");
        }
        let mut style: Option<String> = None;
        for y in 0..g.h {
            let mut cursor_ok = false;
            for x in 0..g.w {
                let c = g.at(x, y);
                if !full && self.old.as_ref().is_some_and(|o| o.at(x, y) == c) {
                    cursor_ok = false;
                    continue;
                }
                if !cursor_ok {
                    let _ = write!(out, "\x1b[{};{}H", y + 1, x + 1);
                    cursor_ok = true;
                }
                let (ch, sgr) = if self.mono {
                    mono_sgr(&c)
                } else {
                    colour_sgr(&c)
                };
                if style.as_deref() != Some(sgr.as_str()) {
                    out.push_str(&sgr);
                    style = Some(sgr);
                }
                // Every cell is a character the terminal shows, never a command to it: a
                // control character put in a cell other than by `text` is written as a space.
                out.push(if ch.is_control() { ' ' } else { ch });
            }
        }
        out.push_str("\x1b[0m");
        self.old = Some(g);
        out
    }
}

fn colour_sgr(c: &Cell) -> (char, String) {
    let rgb = |t: Tok, base: u8| {
        let (r, g, b) = t.rgb();
        format!("{base};2;{r};{g};{b}")
    };
    match *c {
        Cell::Text { ch, fg, bg, under } => {
            let u = match under {
                Some(t) => {
                    let (r, g, b) = t.rgb();
                    format!(";4;58;2;{r};{g};{b}")
                }
                None => String::new(),
            };
            (
                ch,
                format!("\x1b[0;1;{};{}{}m", rgb(fg, 38), rgb(bg, 48), u),
            )
        }
        Cell::Half { top, bottom } => {
            ('▀', format!("\x1b[0;{};{}m", rgb(top, 38), rgb(bottom, 48)))
        }
        Cell::Side { left, right } => {
            ('▌', format!("\x1b[0;{};{}m", rgb(left, 38), rgb(right, 48)))
        }
    }
}

fn mono_sgr(c: &Cell) -> (char, String) {
    let (ch, a) = c.mono();
    let mut s = String::from("\x1b[0");
    if a.bold {
        s.push_str(";1");
    }
    if a.underline {
        s.push_str(";4");
    }
    if a.reverse {
        s.push_str(";7");
    }
    s.push('m');
    (ch, s)
}
