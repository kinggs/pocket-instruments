//! What a press does in the terminal (docs/TERMINAL.md, "Hold or tap" and "The map").
//!
//! Hold is the page's logic line for line (`web/rhythm.html`: `press`, `release`, `latch`,
//! `unlatch`, `letGo`, `shortcut`). Tap is D117 item 4 and D119 item 5. The host only says
//! what a finger did (`KEY_DOWN`, `KEY_UP`, `PARAM`, and the page's own edits for the one-key
//! shortcuts); the core decides the rest. Patterns: while `pattern`, `+` or `copy` has the keys choose
//! (`Pick`), D222's table says what every press sends; `words.rs` has what it says. Of D135 two rules
//! stand: Shift latches write; in tap mode a tap on `p` while pattern is latched holds write down until
//! the next grid key ends. Choose, chain, copy and clear are the core's (§21).
//!
//! SPDX-License-Identifier: MIT
use crate::ffi::*;
use crate::input::{Key, KeyEvent, Kind, Way};
use crate::scale::{Go, Scale};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Key-up is real: a key is down from its press to its release.
    Hold,
    /// No key-up (or none to trust): a tap latches, D119 item 5 for fx.
    Tap,
}

/// What the terminal's size has room for (docs/TERMINAL.md, "The screens"; D206).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    /// The instrument, and the pattern beside it: 150 by 24, the ruled drawing's size.
    Wide,
    /// The main screen: the pattern or the cloth.
    Main,
    /// The pocket size, which has no display to give the pattern.
    Pocket,
    Tiny,
}

impl Room {
    pub fn of(w: usize, h: usize, pocket: bool) -> Room {
        match () {
            _ if w < 48 || h < 10 => Room::Tiny,
            _ if w < 80 || h < 24 || pocket => Room::Pocket,
            _ if w < crate::screen::WIDE => Room::Main,
            _ => Room::Wide,
        }
    }
}

/// Where the pattern's cursor stands (D211; D217): a cell, or something on the chain line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// A sound and a step, from 0.
    Cell(u8, u8),
    /// A place of the chain, from 0.
    Place(u8),
    Plus,
    Copy,
    Remove,
}

/// Choosing: while it lasts the sixteen keys and the line are the patterns (D222, "The states").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// `pattern` is down and no pattern was pressed yet: the first begins a new chain.
    New,
    /// A key adds its pattern to the end of the chain: after New, or by `+`.
    Add,
    /// `copy`, or a held place: a key is where pattern `from` goes. `asked` is used and has been
    /// pressed once.
    Copy { from: u8, asked: Option<u8> },
}

/// Space down on a place, `+` or `remove`, where key-up is reported: they act as it comes up, or by how
/// long it has been down (D222).
#[derive(Clone, Copy)]
struct Held {
    on: Spot,
    at: u64,
}

/// The finger on `pattern`, where key-up is reported.
#[derive(Clone, Copy)]
struct Finger {
    at: u64,
    /// A pattern was pressed since it went down.
    used: bool,
}

/// A place held this long is ready to copy, and `pattern` held this long was not tapped (D222, B3).
pub const HOLD_MS: u64 = 500;
/// `remove`: before the first a tap; from it the warning; at the second the chain is cleared.
pub const WARN_MS: u64 = 250;
pub const CLEAR_MS: u64 = 750;

/// The chain the line shows (§21): the one that waits while one does, else the one playing. Its
/// first eight bytes in the view, its length, and whether it waits.
pub fn chain_shown(v: &[u8; PI_VIEW_SIZE]) -> (usize, u8, bool) {
    match v[PI_VIEW_NEXT_LEN] {
        0 => (PI_VIEW_CHAIN, v[PI_VIEW_CHAIN_LEN].clamp(1, 16), false),
        n => (PI_VIEW_NEXT, n.min(16), true),
    }
}

/// The pattern at place `i` of the chain the line shows.
pub fn pattern_at(v: &[u8; PI_VIEW_SIZE], i: u8) -> u8 {
    let (at, ..) = chain_shown(v);
    v[at + i as usize / 2] >> (4 * (i & 1)) & 15
}

/// The loop asked for (§21, D214), its first and last place on the line: what is picked.
pub fn loop_asked(v: &[u8; PI_VIEW_SIZE]) -> Option<(u8, u8)> {
    match v[PI_VIEW_ASK_LEN] {
        0 => None,
        n => Some((v[PI_VIEW_ASK], v[PI_VIEW_ASK] + n - 1)),
    }
}

/// Whether something asked for has not landed yet: a next chain, a loop, or a loop let go.
pub fn waits(v: &[u8; PI_VIEW_SIZE]) -> bool {
    v[PI_VIEW_NEXT_LEN] != 0
        || (v[PI_VIEW_LOOP], v[PI_VIEW_LOOP_LEN]) != (v[PI_VIEW_ASK], v[PI_VIEW_ASK_LEN])
}

/// The first pattern after `from` with nothing in it, 1 following 16: where a copy would go.
pub fn next_free(v: &[u8; PI_VIEW_SIZE], from: u8) -> Option<u8> {
    let used = u16_at(v, PI_VIEW_USED);
    (1..16)
        .map(|k| (from + k) % 16)
        .find(|&n| used >> n & 1 == 0)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Overlay {
    None,
    Helper,
    Sheet,
    Command(String),
    /// `:bank`: the bank's beats, numbered (docs/BANK.md; D141, proposed). Esc closes.
    Bank(Vec<String>),
    /// `:link`: the beat's link over the display, for the terminal's own selection to copy
    /// (docs/LINK.md, "Sharing"; D145 item 3). Esc closes.
    Link(crate::link::Shown),
    /// A row of the colon's list kept after enter (`p`, `t`, `v`: they only show; D157 item 8,
    /// proposed ⚠). The line is closed; esc shuts the row.
    Row(char),
}

/// The colon's list, in its order: a row's letter and its words (docs/TERMINAL.md, "The map",
/// "Ruled 2026-12-01"; D155 item 3, D157 items 7 to 13, proposed, O45). `q`'s words are
/// `QUIT_ALONE` when no menu started the instrument. Every word is a stand-in for Kenny ⚠.
pub const MENU_ROWS: [(char, &str); 8] = [
    ('p', "playing it"),
    ('k', "keys"),
    ('b', "beat"),
    ('s', "sounds"),
    ('t', "settings, the scale"),
    ('l', "copy this beat's link"),
    ('v', "two videos of a PO-12"),
    ('q', "back to the instruments"),
];
pub const QUIT_ALONE: &str = "quit";

/// What the display shows of the colon's list: the list, or one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    List,
    Row(char),
}

/// What the list needs from outside the host, set once by main.rs (D157 items 8 and 10).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuInfo {
    /// D125's launcher started the instrument: `q` goes back there. Otherwise it quits.
    pub from_menu: bool,
    /// The bank's beats, numbered, as `:bank` lists them.
    pub bank: Vec<String>,
    /// What is in force and where each came from: name, value, source (D125 item 4).
    pub settings: Vec<(String, String, String)>,
    /// The config file's path, and whether it is there.
    pub config: Option<(String, bool)>,
}

/// The list's facts, as the launcher shows them (`menu.rs`, `rows`; a test in
/// `term/tests/screens.rs` holds the words the same). D125's launcher is not touched (D157
/// item 12), so its private `rows` is not shared.
pub fn menu_info(
    s: &crate::settings::Settings,
    mode: Mode,
    why: &str,
    config: Option<(&str, bool)>,
    from_menu: bool,
    bank: Vec<String>,
) -> MenuInfo {
    let word = if mode == Mode::Hold { "hold" } else { "tap" };
    let keys = if s.keys.0.is_some() {
        word.to_string()
    } else {
        format!("{word} ({why})")
    };
    let audio = match s.audio.0 {
        crate::audio::Backend::Default => "default",
        crate::audio::Backend::PipeWire => "pipewire",
        crate::audio::Backend::None => "none, silent",
    };
    let settings = [
        ("keys", keys, s.keys.1),
        ("sound", audio.to_string(), s.audio.1),
        (
            "colour",
            if s.mono.0 { "off" } else { "on" }.to_string(),
            s.mono.1,
        ),
        (
            "motion",
            if s.reduced.0 { "reduced" } else { "full" }.to_string(),
            s.reduced.1,
        ),
    ]
    .into_iter()
    .map(|(n, v, f)| (n.to_string(), v, f.word().to_string()))
    .collect();
    MenuInfo {
        from_menu,
        bank,
        settings,
        config: config.map(|(p, t)| (p.to_string(), t)),
    }
}

/// Something for the program around the host to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// `:q`: leave the instrument (back to the menu when the menu started it; D125 item 3).
    Quit,
    /// Ctrl+Q (or Ctrl+C): leave the program, from anywhere (D125 item 3).
    QuitAll,
    Save(Option<String>),
    Open(String),
    Say(String),
    /// `:bank` (None): list the bank; `:bank <n>`: load its n-th beat, keeping the one it
    /// replaces (D141, D142, proposed; the words are for Kenny ⚠).
    Bank(Option<usize>),
    /// `:new`: the empty beat, keeping the one it replaces.
    New,
    /// `:link`: show the beat's link and offer it to the terminal's clipboard (D145 item 3).
    Link,
    /// `:open <link>` (or `:e <link>`): open a link's beat as `:bank <n>` opens one, keeping the
    /// one it replaces. An argument that is not a link is a file, as before.
    OpenLink(String),
}

/// Who holds a key down, as the page's `holders` sets: the keyboard, or a latch.
const KBD: u8 = 1;
const LATCH: u8 = 2;
/// Space, on a number of the line.
const LINE: u8 = 4;

/// The grid on `1234 / qwer / asdf / zxcv`, then sound, pattern, bpm on `7 8 9`, then
/// function, fx, play, write on `u i o p` (D28, D116 item 1).
pub const KEYMAP: &str = "1234qwerasdfzxcv789uiop";

pub fn key_of(c: char) -> Option<u8> {
    KEYMAP.find(c).map(|i| i as u8)
}

pub fn char_of(k: u8) -> char {
    KEYMAP.as_bytes()[k as usize] as char
}

/// The five keys Shift latches (D113), and a tap latches in tap mode.
pub fn latching(k: u8) -> bool {
    matches!(
        k,
        PI_KEY_SOUND | PI_KEY_PATTERN | PI_KEY_BPM | PI_KEY_FUNCTION | PI_KEY_FX
    )
}

/// The keys Shift latches since D135 item 2: the five, and write (a modifier for copy). Its
/// latch still flips write mode on the press, as write always does; a copy puts it back (§21).
pub fn shift_latching(k: u8) -> bool {
    latching(k) || k == PI_KEY_WRITE
}

/// How a shortcut's key is read: its character with Shift either way, up, or down; esc; or
/// with Ctrl. The terminal sends `<` as Shift and `,`, `?` as Shift and `/`, `:` as Shift and
/// `;` (`input.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Any(char),
    Plain(char),
    Shifted(char),
    Esc,
    Ctrl(char),
    Arrow(Way),
}

impl Hit {
    fn reads(self, e: &KeyEvent) -> bool {
        match (self, e.key) {
            (Hit::Esc, Key::Esc) => !e.ctrl,
            (Hit::Arrow(w), Key::Arrow(k)) => !e.ctrl && w == k,
            (Hit::Ctrl(c), Key::Char(k)) => e.ctrl && c == k,
            (Hit::Any(c), Key::Char(k)) => !e.ctrl && c == k,
            (Hit::Plain(c), Key::Char(k)) => !e.ctrl && !e.shift && c == k,
            (Hit::Shifted(c), Key::Char(k)) => !e.ctrl && e.shift && c == k,
            _ => false,
        }
    }
}

/// What a shortcut does. A slider, the tempo, the swing and the volume repeat while the key is
/// held, as on the page and in Rack; the rest act once, on the press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// Slider A (0) or B (1), up (true) or down.
    Slider(usize, bool),
    Play,
    Tempo(i32),
    Swing(i32),
    Volume(i32),
    Sheet,
    Helper,
    /// The pattern or the cloth; beside the instrument, the steps or the keys (D206, D217).
    Pattern,
    /// The pattern's cursor: there, then a cell that way (D211).
    Cursor(Way),
    /// The command line; its words are `COMMANDS`.
    Line,
    LetGo,
    QuitAll,
}

impl Does {
    fn repeats(self) -> bool {
        matches!(
            self,
            Does::Slider(..) | Does::Tempo(_) | Does::Swing(_) | Does::Volume(_) | Does::Cursor(_)
        )
    }
}

/// One row of the map's shortcuts: its keys and what each does, and the words each list shows.
pub struct Shortcut {
    pub hits: &'static [(Hit, Does)],
    /// The keys as `docs/TERMINAL.md`, "The map", writes them (a test holds the two the same).
    pub map: &'static str,
    /// `--help`'s keys and words; None leaves it off. The command line's words are `COMMANDS`'.
    pub help: Option<(&'static str, &'static str)>,
    /// The helper's line (shortcuts with one number share a line), keys and words; None leaves
    /// it off. The command line's words are `COMMANDS`'.
    pub helper: Option<(u8, &'static str, &'static str)>,
}

/// The one-key shortcuts (D119 item 3, D122 item 2), in the map's order (D165 item 3). The grid
/// and function keys are `KEYMAP`; the hold, tap and latch rules are `key`, `tap` and `press`,
/// which no table can say. Every word is a stand-in for Kenny ⚠.
pub const SHORTCUTS: &[Shortcut] = &[
    Shortcut {
        hits: &[
            (Hit::Any('t'), Does::Slider(0, true)),
            (Hit::Any('g'), Does::Slider(0, false)),
            (Hit::Any('y'), Does::Slider(1, true)),
            (Hit::Any('h'), Does::Slider(1, false)),
        ],
        map: "`t` `g`, `y` `h`",
        help: Some(("t g y h", "sliders")),
        helper: Some((1, "t g / y h", "slider A / B; shift, finer")),
    },
    Shortcut {
        hits: &[(Hit::Any(' '), Does::Play)],
        map: "`space`",
        help: Some(("space", "play")),
        helper: Some((2, "space", "play")),
    },
    Shortcut {
        hits: &[
            (Hit::Plain(','), Does::Tempo(-TEMPO_STEP)),
            (Hit::Plain('.'), Does::Tempo(TEMPO_STEP)),
        ],
        map: "`,` `.`",
        help: Some((", .", "tempo")),
        helper: Some((2, ", .", "tempo")),
    },
    Shortcut {
        hits: &[
            (Hit::Shifted(','), Does::Swing(-1)),
            (Hit::Shifted('.'), Does::Swing(1)),
        ],
        map: "`<` `>`",
        help: Some(("< >", "swing")),
        helper: Some((2, "< >", "swing")),
    },
    Shortcut {
        hits: &[
            (Hit::Any('-'), Does::Volume(-1)),
            (Hit::Any('='), Does::Volume(1)),
        ],
        map: "`-` `=`",
        help: Some(("- =", "volume")),
        helper: Some((3, "- =", "volume")),
    },
    Shortcut {
        hits: &[(Hit::Any('m'), Does::Sheet)],
        map: "`m`",
        help: Some(("m", "sounds")),
        helper: Some((3, "m", "the sounds sheet")),
    },
    Shortcut {
        // ⚠ The key left of `1`, as on the page: built to be tried (D206, O60 (7)).
        hits: &[(Hit::Plain('`'), Does::Pattern)],
        map: "`` ` ``",
        help: Some(("`", "pattern")),
        helper: Some((4, "`", "the pattern, and back")),
    },
    Shortcut {
        // Space is above, with play: it is the cell's while the cursor is up (D211).
        hits: &[
            (Hit::Arrow(Way::Up), Does::Cursor(Way::Up)),
            (Hit::Arrow(Way::Down), Does::Cursor(Way::Down)),
            (Hit::Arrow(Way::Left), Does::Cursor(Way::Left)),
            (Hit::Arrow(Way::Right), Does::Cursor(Way::Right)),
        ],
        map: "`↑` `↓` `←` `→`",
        help: None, // --help is full: one screen of 22 lines. The screen itself names them.
        helper: Some((4, "arrows  space", "move in it; step on, off")),
    },
    Shortcut {
        hits: &[(Hit::Shifted('/'), Does::Helper)],
        map: "`?`",
        help: Some(("?", "keys")),
        helper: None, // the helper is what it opens
    },
    Shortcut {
        hits: &[(Hit::Esc, Does::LetGo)],
        map: "`esc`",
        help: Some(("esc", "back, menu")),
        helper: Some((5, "esc", "leave the pattern; latches go; or the menu")),
    },
    Shortcut {
        hits: &[(Hit::Shifted(';'), Does::Line)],
        map: "`:`",
        help: Some((":", "")),
        helper: Some((6, ":", "a command line:")),
    },
    Shortcut {
        hits: &[
            (Hit::Ctrl('q'), Does::QuitAll),
            (Hit::Ctrl('c'), Does::QuitAll),
        ],
        map: "`Ctrl+Q`",
        help: Some(("^q", "quit")),
        helper: Some((5, "^q", "quit")),
    },
];

/// What a colon command does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Run {
    Save,
    SaveQuit,
    /// A file, or a link's beat (`link::is_link`).
    Open,
    Bank,
    New,
    Link,
    Quit,
    /// The colon's list keeps the row of the command's letter (`p`, `t`, `v`).
    Row,
    Helper,
    Sheet,
}

/// One colon command: its words, and what it does.
pub struct Command {
    /// Its spellings; the first is the one the lists show.
    pub words: &'static [&'static str],
    /// Only with nothing after it: a row's letter, which typed on is not this command (D157
    /// items 7 to 9).
    pub alone: bool,
    pub run: Run,
    /// `--help`'s words after its first word, its argument first. Some puts it on `--help`,
    /// the helper and the refusal; None leaves it off all three (a second way to say one).
    pub help: Option<&'static str>,
}

/// The command line's words (D116 item 2, D141, D142, D145 item 3, D157 items 8 and 9; all
/// proposed ⚠), in `--help`'s order (D165 item 3). A command added here is on `--help`, the
/// helper and the refusal. Every word is a stand-in for Kenny ⚠.
pub const COMMANDS: &[Command] = &[
    Command {
        words: &["w", "save"],
        alone: false,
        run: Run::Save,
        help: Some("save"),
    },
    Command {
        words: &["wq", "x"],
        alone: false,
        run: Run::SaveQuit,
        help: None,
    },
    Command {
        words: &["e", "open"],
        alone: false,
        run: Run::Open,
        help: Some("FILE|LINK open"),
    },
    Command {
        words: &["link"],
        alone: false,
        run: Run::Link,
        help: Some(""),
    },
    Command {
        words: &["bank", "b"],
        alone: false,
        run: Run::Bank,
        help: Some("[N] a beat"),
    },
    Command {
        words: &["new"],
        alone: false,
        run: Run::New,
        help: Some("empty"),
    },
    Command {
        words: &["q", "quit"],
        alone: false,
        run: Run::Quit,
        help: Some("leave"),
    },
    Command {
        words: &["p"],
        alone: true,
        run: Run::Row,
        help: None,
    },
    Command {
        words: &["t"],
        alone: true,
        run: Run::Row,
        help: None,
    },
    Command {
        words: &["v"],
        alone: true,
        run: Run::Row,
        help: None,
    },
    Command {
        words: &["k"],
        alone: true,
        run: Run::Helper,
        help: None,
    },
    Command {
        words: &["s"],
        alone: true,
        run: Run::Sheet,
        help: None,
    },
    Command {
        words: &["l"],
        alone: true,
        run: Run::Link,
        help: None,
    },
];

/// The shortcut a key is, and what it does.
pub fn shortcut_of(e: &KeyEvent) -> Option<Does> {
    SHORTCUTS
        .iter()
        .flat_map(|s| s.hits)
        .find(|(h, _)| h.reads(e))
        .map(|&(_, d)| d)
}

/// The command a line's first word is, given whether anything follows it.
pub fn command_of(word: &str, arg: bool) -> Option<&'static Command> {
    COMMANDS
        .iter()
        .find(|c| c.words.contains(&word) && !(c.alone && arg))
}

/// The commands the lists show, by their first word, in order.
pub fn listed_commands() -> impl Iterator<Item = &'static Command> {
    COMMANDS.iter().filter(|c| c.help.is_some())
}

/// The refusal of a word that is not a command.
pub fn refusal(word: &str) -> String {
    let list: Vec<&str> = listed_commands().map(|c| c.words[0]).collect();
    format!("not a command: {word} ({})", list.join(", "))
}

/// The helper's "one key each" lines: keys and words, the shortcuts that share a line joined.
pub fn helper_lines() -> Vec<(String, String)> {
    let mut rows: Vec<u8> = SHORTCUTS
        .iter()
        .filter_map(|s| s.helper.map(|h| h.0))
        .collect();
    rows.sort();
    rows.dedup();
    rows.into_iter()
        .map(|r| {
            let on: Vec<&Shortcut> = SHORTCUTS
                .iter()
                .filter(|s| s.helper.is_some_and(|h| h.0 == r))
                .collect();
            let keys: Vec<&str> = on.iter().filter_map(|s| s.helper.map(|h| h.1)).collect();
            let words: Vec<String> = on
                .iter()
                .map(|s| {
                    let (_, _, w) = s.helper.unwrap_or_default();
                    if s.hits.iter().any(|&(_, d)| d == Does::Line) {
                        let list: Vec<&str> = listed_commands().map(|c| c.words[0]).collect();
                        format!("{w} {}", list.join(" "))
                    } else {
                        w.to_string()
                    }
                })
                .collect();
            (keys.join("  "), words.join("; "))
        })
        .collect()
}

/// `--help`'s words for the keys: what never changes (the grid, the function keys, the latch),
/// then each shortcut, and at the colon each command. Each shortcut and each command is one
/// piece that never breaks across lines; the lines are at most `width` characters.
pub fn help_keys(width: usize) -> String {
    let mut units: Vec<String> = "rhythm: 1234 qwer asdf zxcv the grid; 7 8 9 sound, pattern, \
        bpm; u i o p function, fx, play, write; shift+key latches;"
        .split_whitespace()
        .map(str::to_string)
        .collect();
    let mut pieces: Vec<(String, bool)> = Vec::new(); // the piece, and whether after the colon
    let mut colon = false;
    for s in SHORTCUTS {
        let Some((k, w)) = s.help else { continue };
        if s.hits.iter().any(|&(_, d)| d == Does::Line) {
            colon = true;
            for (i, c) in listed_commands().enumerate() {
                let lead = if i == 0 {
                    format!("{k} ")
                } else {
                    String::new()
                };
                let more = c.help.filter(|h| !h.is_empty());
                let piece = match more {
                    Some(h) => format!("{lead}{} {h}", c.words[0]),
                    None => format!("{lead}{}", c.words[0]),
                };
                pieces.push((piece, true));
            }
        } else {
            pieces.push((format!("{k} {w}"), colon));
        }
    }
    let n = pieces.len();
    for (i, (p, after)) in pieces.into_iter().enumerate() {
        let end = match (i + 1 == n, after) {
            (true, _) => "",
            (false, true) => ",",
            (false, false) => ";",
        };
        units.push(format!("{p}{end}"));
    }
    let mut lines: Vec<String> = Vec::new();
    for u in units {
        match lines.last_mut() {
            Some(l) if l.chars().count() + 1 + u.chars().count() <= width => {
                l.push(' ');
                l.push_str(&u);
            }
            _ => lines.push(u),
        }
    }
    lines.join("\n")
}

/// One press of a shortcut: D122 item 2's defaults. A slider moves a 16th of its travel, as on the
/// page and in Rack, and with Shift a 64th (D219, amending D126).
pub const SLIDER_STEP: i32 = 4096;
pub const SLIDER_FINE: i32 = 1024;
/// The pace of a held slider key where key-up is reported: the whole travel in this long (⚠ D219
/// item 2, for Kenny to feel). Two 16ths a step at 120 bpm.
pub const SLIDER_TRAVEL_MS: u64 = 1000;
/// A press shorter than this is one step and no more (⚠ D219 item 3).
pub const SLIDER_TAP_MS: u64 = 120;
pub const TEMPO_STEP: i32 = 1000;
pub const TEMPO_MIN: i32 = 60_000;
pub const TEMPO_MAX: i32 = 240_000;

/// A slider key that is down, where key-up is reported (D219).
#[derive(Clone, Copy)]
struct Glide {
    up: bool,
    /// Where the slider was, and when (`Host::tick`'s clock), as the key went down.
    from: i32,
    at: u64,
}

pub struct Host {
    pub mode: Mode,
    holders: [u8; PI_KEYS],
    latched: u32,
    /// Where the hand left each slider of the chosen sound (§20): None until it moves one.
    pub hand: [Option<u16>; 2],
    /// The sound `hand` is about (D194).
    hand_of: u8,
    /// A slider a key moved, to be let go once a step has arrived since (D199): 0 no, 1 moved, else
    /// 2 and the step it was moved in.
    loose: [u64; 2],
    /// The key that is moving each slider (D219 item 2).
    glide: [Option<Glide>; 2],
    /// `tick`'s last time, in milliseconds.
    now: u64,
    /// What slider A of the two tones is held to (D227): the config file's, then the settings row's.
    pub scale: Scale,
    pub view: [u8; PI_VIEW_SIZE],
    pub overlay: Overlay,
    /// What the terminal has room for now; main.rs sets it.
    pub room: Room,
    /// The pattern is in the display's place on the main screen. On a wide one it is always beside
    /// (⚠ D217 item 5).
    in_display: bool,
    /// The pattern's cursor (D211). `spot()` says where it is, if it can be used.
    cursor: Option<Spot>,
    pick: Option<Pick>,
    /// `pattern` began it and is down for it, so finishing lets it up.
    by_pattern: bool,
    finger: Option<Finger>,
    held: Option<Held>,
    /// What the last press did, until the next (D222, "An answer stands").
    answer: Option<String>,
    /// Where Shift and the arrows began, until the range is sent (D217 item 12).
    range: Option<u8>,
    /// What the colon's list needs from outside (D157); main.rs sets it.
    pub menu: MenuInfo,
    out: Vec<Cmd>,
    actions: Vec<Action>,
}

impl Host {
    pub fn new(mode: Mode) -> Host {
        Host {
            mode,
            holders: [0; PI_KEYS],
            latched: 0,
            hand: [None, None],
            hand_of: 0,
            loose: [0; 2],
            glide: [None; 2],
            now: 0,
            scale: Scale::default(),
            view: [0; PI_VIEW_SIZE],
            overlay: Overlay::None,
            room: Room::Main,
            in_display: false,
            cursor: None,
            pick: None,
            by_pattern: false,
            finger: None,
            held: None,
            answer: None,
            range: None,
            menu: MenuInfo::default(),
            out: Vec::new(),
            actions: Vec::new(),
        }
    }

    /// The commands made since last asked, in order.
    pub fn take_cmds(&mut self) -> Vec<Cmd> {
        std::mem::take(&mut self.out)
    }

    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// What the display shows of the colon's list (D157 items 7 and 8): the list while the
    /// line is open, one row while the line holds only that row's letter or the row was kept
    /// after enter, and nothing otherwise.
    pub fn shown(&self) -> Option<Shown> {
        match &self.overlay {
            Overlay::Row(c) => Some(Shown::Row(*c)),
            Overlay::Command(t) => {
                let mut cs = t.chars();
                match (cs.next(), cs.next()) {
                    (Some(c), None) if MENU_ROWS.iter().any(|&(l, _)| l == c) => {
                        Some(Shown::Row(c))
                    }
                    _ => Some(Shown::List),
                }
            }
            _ => None,
        }
    }

    /// Whether the screen shows the pattern at this size.
    pub fn pattern_up(&self) -> bool {
        match self.room {
            Room::Wide => true,
            Room::Main => self.in_display,
            Room::Pocket | Room::Tiny => false,
        }
    }

    /// Where the cursor is, while it can be seen (D211): not with the pattern away, nor with a held
    /// key's list over it on the main screen. It is never past the pattern's length or the line's
    /// end, which can change under it.
    pub fn spot(&self) -> Option<Spot> {
        let last = self.view[PI_VIEW_LENGTH].clamp(1, 16) - 1;
        self.cursor
            .filter(|_| self.pattern_up() && !self.pattern_covered())
            .map(|c| match c {
                Spot::Cell(t, s) => Spot::Cell(t, s.min(last)),
                Spot::Place(i) => Spot::Place(i.min(self.places() - 1)),
                // The number in its place, or the last place of a full chain.
                Spot::Plus => self.on_chain(chain_shown(&self.view).1),
                c => c,
            })
    }

    /// What the line has: the chain's places, or the sixteen patterns while they are chosen.
    fn places(&self) -> u8 {
        match self.pick {
            Some(_) => 16,
            None => chain_shown(&self.view).1,
        }
    }

    /// The cell under the cursor, a sound and a step from 0; none on the chain line.
    pub fn cursor(&self) -> Option<(u8, u8)> {
        match self.spot() {
            Some(Spot::Cell(t, s)) => Some((t, s)),
            _ => None,
        }
    }

    /// What the sixteen keys and the line are for, if not the sounds and the chain.
    pub fn picking(&self) -> Option<Pick> {
        self.pick
    }

    /// What the last press did, while it stands.
    pub fn answer(&self) -> Option<&str> {
        self.answer.as_deref()
    }

    /// `remove` is held, and is about to clear the chain.
    pub fn warns(&self) -> bool {
        self.held
            .is_some_and(|h| h.on == Spot::Remove && self.now.saturating_sub(h.at) >= WARN_MS)
    }

    /// `remove` does nothing now: one place left, before a new chain's first pattern, or in a copy.
    pub fn remove_dim(&self) -> bool {
        chain_shown(&self.view).1 < 2 || matches!(self.pick, Some(Pick::New | Pick::Copy { .. }))
    }

    /// The latches to light: those there are, and `pattern` while `+` adds.
    pub fn lit_mask(&self) -> u32 {
        let adding = self.pick == Some(Pick::Add) && !self.by_pattern;
        self.latched | (adding as u32) << PI_KEY_PATTERN
    }

    /// The function key whose list is over the display. `pattern`'s only where it began no state, so
    /// that the step marks stay in sight while choosing (⚠ D225 item 1); and by what this host holds,
    /// since the view has it down a moment longer.
    pub fn listed(&self, v: &[u8; PI_VIEW_SIZE]) -> Option<u8> {
        let mut held = u32_at(v, PI_VIEW_HELD) | self.latched;
        if self.pick.is_some() || self.holders[PI_KEY_PATTERN as usize] == 0 {
            held &= !(1 << PI_KEY_PATTERN);
        }
        crate::screen::shown_fn(held)
    }

    /// Another beat was opened: the hand is off the sliders, and the answer was about the last one.
    pub fn beat_opened(&mut self) {
        self.hand = [None, None];
        self.answer = None;
    }

    /// The pattern `copy` copies: the picked place's, a range's first, or the one playing (D215).
    pub fn source(&self) -> u8 {
        match loop_asked(&self.view) {
            Some((first, _)) => pattern_at(&self.view, first),
            None => self.view[PI_VIEW_PATTERN],
        }
    }

    /// The places Shift and the arrows have marked and not yet sent, the first and the last.
    pub fn range(&self) -> Option<(u8, u8)> {
        let (from, to) = self.range_ends()?;
        Some((from.min(to), from.max(to)))
    }

    /// Where the range began, and the cursor.
    fn range_ends(&self) -> Option<(u8, u8)> {
        let (_, len, _) = chain_shown(&self.view);
        match (self.range, self.spot()) {
            (Some(a), Some(Spot::Place(i))) => Some((a.min(len - 1), i)),
            _ => None,
        }
    }

    /// The range goes to the engine, once, as a drag does when the finger lifts. True if there was one.
    fn send_range(&mut self) -> bool {
        let ends = self.range_ends();
        self.range = None;
        if let Some((from, to)) = ends {
            self.answer = None;
            self.send(Cmd::new(PI_CMD_LOOP, from, to, 1));
        }
        ends.is_some()
    }

    fn pattern_covered(&self) -> bool {
        self.room == Room::Main && self.listed(&self.view).is_some()
    }

    /// The cursor on the chosen sound, at the step that plays, or step 1.
    fn put_cursor(&mut self) {
        let on = PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
        let playing = self.view[PI_VIEW_FLAGS] & on == on;
        let s = if playing { self.view[PI_VIEW_STEP] } else { 0 };
        self.cursor = Some(Spot::Cell(self.view[PI_VIEW_SEL], s));
    }

    fn lose_cursor(&mut self) {
        self.cursor = None;
        self.held = None;
        self.range = None;
    }

    /// An arrow: the pattern up if it is not, and the cursor there; then a cell that way, stopping
    /// at the edges. Past sound 16 is the chain line (D217 item 7).
    fn move_cursor(&mut self, way: Way, repeat: bool, shift: bool) {
        if self.pattern_up() && self.pattern_covered() {
            return;
        }
        let Some(at) = self.spot() else {
            if repeat {
                return; // esc put it away under a held arrow
            }
            if !self.pattern_up() {
                self.swap_pattern();
            }
            if self.pattern_up() {
                self.put_cursor();
            }
            return;
        };
        self.held = None;
        if shift && self.pick.is_none() {
            // Along the places only: a range is of places (D217 item 12).
            match (at, way) {
                (Spot::Place(i), Way::Left | Way::Right) => {
                    let (_, len, _) = chain_shown(&self.view);
                    let to = if way == Way::Left {
                        i.saturating_sub(1)
                    } else {
                        (i + 1).min(len - 1)
                    };
                    if to != i && self.range.is_none() {
                        self.range = Some(i);
                    }
                    self.cursor = Some(Spot::Place(to));
                    return;
                }
                _ if self.range.is_some() => return,
                _ => {}
            }
        }
        self.range = None;
        self.cursor = Some(match at {
            Spot::Cell(t, s) => match way {
                Way::Up => Spot::Cell(t.saturating_sub(1), s),
                Way::Down if t == 15 => self.on_chain(s),
                Way::Down => Spot::Cell(t + 1, s),
                Way::Left => Spot::Cell(t, s.saturating_sub(1)),
                Way::Right => Spot::Cell(t, s + 1), // spot() keeps it in the pattern
            },
            at => self.along_chain(at, way),
        });
    }

    /// The chain line's `i`th thing: a place, or `+` after the last; none is after the sixteenth.
    fn on_chain(&self, i: u8) -> Spot {
        if i < self.places() {
            Spot::Place(i)
        } else if self.places() == 16 {
            Spot::Place(15)
        } else {
            Spot::Plus
        }
    }

    /// An arrow on the chain line. At 80 by 24 it is one row, `copy`, `remove`, the places and `+`;
    /// beside, `copy` and `remove` are a row of their own, under the first places.
    fn along_chain(&self, at: Spot, way: Way) -> Spot {
        let len = self.places();
        let wide = self.room == Room::Wide;
        let i = match at {
            Spot::Place(i) => i,
            Spot::Plus => len,
            Spot::Remove => 1,
            Spot::Copy | Spot::Cell(..) => 0,
        };
        match (at, way) {
            (Spot::Copy | Spot::Remove, Way::Up) if wide => self.on_chain(i),
            (_, Way::Up) => Spot::Cell(15, i),
            (Spot::Copy | Spot::Remove, Way::Down) => at,
            (_, Way::Down) if wide => {
                if i == 0 {
                    Spot::Copy
                } else {
                    Spot::Remove
                }
            }
            (_, Way::Down) => at,
            (Spot::Copy, Way::Left) => at,
            (Spot::Copy, Way::Right) => Spot::Remove,
            (Spot::Remove, Way::Left) => Spot::Copy,
            (Spot::Remove, Way::Right) if wide => at,
            (Spot::Remove, Way::Right) => Spot::Place(0),
            (_, Way::Left) if i == 0 => {
                if wide {
                    at
                } else {
                    Spot::Remove
                }
            }
            (_, Way::Left) => self.on_chain(i - 1),
            (_, Way::Right) => self.on_chain(i + 1),
        }
    }

    /// Space under the cursor.
    fn press_spot(&mut self, at: Spot) {
        match at {
            Spot::Cell(t, s) => {
                // The pattern the screen shows: the core ignores a cell of any other (D198).
                let shown = self.view[PI_VIEW_PATTERN] as u32;
                self.send(Cmd::new(PI_CMD_CELL, t, s, shown));
            }
            Spot::Copy if self.pick.is_some() => self.finish(),
            Spot::Copy => self.start_copy(self.source()),
            Spot::Place(n) if self.pick.is_some() => self.pick_key(n, LINE),
            Spot::Place(_) if self.send_range() => {}
            Spot::Remove if self.remove_dim() => {}
            at if self.mode == Mode::Hold => {
                self.held = Some(Held {
                    on: at,
                    at: self.now,
                })
            }
            at => self.lift(at),
        }
    }

    /// Space repeating or coming up while it holds something down. True if it does.
    fn held_space(&mut self, kind: Kind) -> bool {
        let Some(h) = self.held.filter(|_| kind != Kind::Press) else {
            return false;
        };
        if kind == Kind::Release {
            self.held = None;
            let tap = h.on != Spot::Remove || self.now.saturating_sub(h.at) < WARN_MS;
            if tap && self.spot() == Some(h.on) {
                self.lift(h.on);
            }
        }
        true
    }

    /// Space came up on a place, `+` or `remove`; where that is not reported, it went down.
    fn lift(&mut self, at: Spot) {
        match at {
            Spot::Place(_) if chain_shown(&self.view).1 == 1 => {
                self.answer = Some("only one place. Press + to add".into());
            }
            Spot::Place(i) => {
                self.answer = None;
                // The same every time: the engine says whether it loops or lets go (D214).
                self.send(Cmd::new(PI_CMD_LOOP, i, i, 1));
            }
            Spot::Plus => {
                self.answer = None;
                (self.pick, self.by_pattern) = (Some(Pick::Add), false);
                self.cursor = Some(Spot::Copy);
            }
            Spot::Remove if !self.remove_dim() => self.remove(),
            _ => {}
        }
    }

    /// While adding, the last place, a loop let go first; else what loops, or the last place.
    fn remove(&mut self) {
        let asked = loop_asked(&self.view);
        if self.pick.is_some() {
            if asked.is_some() {
                self.send(Cmd::new(PI_CMD_LOOP, 0, 0, 0));
            }
        } else {
            let last = chain_shown(&self.view).1 - 1;
            let (a, b) = asked.unwrap_or((last, last));
            self.answer = Some(if a == b {
                let p = pattern_at(&self.view, a) + 1;
                format!("took out {p}. Pattern {p} is kept")
            } else {
                "took them out. Patterns kept".into()
            });
        }
        self.send(Cmd::new(PI_CMD_REMOVE, 0, 0, 0));
    }

    /// Space held long enough: a place's pattern is ready to copy, `remove` clears the chain.
    fn holding(&mut self) {
        let Some(h) = self.held else { return };
        let down = self.now.saturating_sub(h.at);
        match h.on {
            Spot::Place(i) if down >= HOLD_MS => {
                self.held = None;
                if self.spot() == Some(h.on) {
                    self.start_copy(pattern_at(&self.view, i));
                }
            }
            Spot::Remove if down >= CLEAR_MS => {
                self.held = None;
                if !self.remove_dim() {
                    self.finish();
                    let p = self.view[PI_VIEW_PATTERN];
                    self.answer = Some(format!("cleared to pattern {}", p + 1));
                    self.send(Cmd::new(PI_CMD_PATTERN, 0, 0, p as u32));
                }
            }
            _ => {}
        }
    }

    fn start_copy(&mut self, from: u8) {
        self.answer = None;
        (self.pick, self.by_pattern) = (Some(Pick::Copy { from, asked: None }), false);
        self.cursor = Some(Spot::Copy);
    }

    /// Done, or a copy cancelled: `pattern` comes up if it began it, and nothing else is sent.
    fn finish(&mut self) {
        self.pick = None;
        self.answer = None;
        self.finger = None;
        if std::mem::take(&mut self.by_pattern) {
            self.latched &= !(1 << PI_KEY_PATTERN);
            self.holders[PI_KEY_PATTERN as usize] = 0;
            self.send(Cmd::new(PI_CMD_KEY_UP, PI_KEY_PATTERN, 0, 0));
        }
    }

    /// `pattern` goes down. False where it is the chord with function or write, or already down for
    /// one: the key is then as it was (D222, "already down when `pattern` goes down").
    fn pattern_down(&mut self) -> bool {
        if matches!(self.pick, Some(Pick::New | Pick::Add)) {
            self.finish();
            return true;
        }
        self.pick = None; // a copy that waits is dropped
        self.answer = None;
        if [PI_KEY_FUNCTION, PI_KEY_WRITE, PI_KEY_PATTERN]
            .iter()
            .any(|&k| self.holders[k as usize] != 0)
        {
            return false;
        }
        (self.pick, self.by_pattern) = (Some(Pick::New), true);
        if self.mode == Mode::Hold {
            self.finger = Some(Finger {
                at: self.now,
                used: false,
            });
            self.press(PI_KEY_PATTERN, KBD);
        } else {
            self.latch(PI_KEY_PATTERN); // no key-up: every press is a tap
        }
        true
    }

    /// `pattern` comes up: tapped, it stays; held, or pressed under, it finishes. False if it is not
    /// down for a state.
    fn pattern_up_again(&mut self) -> bool {
        let Some(f) = self.finger.take() else {
            return false;
        };
        if f.used || self.now.saturating_sub(f.at) >= HOLD_MS {
            self.finish();
        } else {
            self.holders[PI_KEY_PATTERN as usize] = LATCH;
            self.latched |= 1 << PI_KEY_PATTERN;
        }
        true
    }

    /// Pattern `n` chosen, by its key or by its number on the line. A key pressed under `pattern` comes
    /// up in `release`, as any key does.
    fn pick_key(&mut self, n: u8, who: u8) {
        let value = n as u32;
        match self.pick {
            Some(Pick::Add) if !self.by_pattern => {
                self.send(Cmd::new(PI_CMD_CHAIN, 0, 0, value));
            }
            Some(Pick::Copy { from, .. }) if n == from => self.finish(),
            Some(Pick::Copy { from, asked }) => {
                let used = u16_at(&self.view, PI_VIEW_USED) >> n & 1 != 0;
                if used && asked != Some(n) {
                    let asked = Some(n);
                    self.pick = Some(Pick::Copy { from, asked });
                } else {
                    self.copy(from, n);
                }
            }
            _ => {
                if let Some(f) = self.finger.as_mut() {
                    f.used = true;
                }
                // With write down it is the core's copy, and the chain is still to begin (D225 item 4).
                if self.holders[PI_KEY_WRITE as usize] == 0 {
                    self.pick = Some(Pick::Add);
                }
                self.press(n, who);
                if who == LINE || self.mode == Mode::Tap {
                    self.release(n, who);
                }
            }
        }
    }

    /// The copy, which joins the end of the chain if it is not in it and there is room.
    fn copy(&mut self, from: u8, to: u8) {
        self.finish();
        self.send(Cmd::new(PI_CMD_COPY_FROM, from, 0, to as u32));
        let len = chain_shown(&self.view).1;
        let there = (0..len).any(|i| pattern_at(&self.view, i) == to);
        let and = match (there, len) {
            (true, _) => "",
            (_, 16) => ". Chain is full",
            _ => {
                self.send(Cmd::new(PI_CMD_CHAIN, 0, 0, to as u32));
                " and added it"
            }
        };
        self.answer = Some(format!("copied {} to {}{and}", from + 1, to + 1));
    }

    /// The backquote: at 80 by 24 the pattern or the cloth; on a wide terminal, where both are
    /// there, the steps or the keys (⚠ D217 item 5).
    fn swap_pattern(&mut self) {
        let was = self.spot().is_some();
        self.lose_cursor();
        match self.room {
            Room::Wide if !was => self.put_cursor(),
            Room::Wide => {}
            Room::Main => self.in_display = !self.in_display,
            Room::Pocket | Room::Tiny => self.actions.push(Action::Say(
                "no room for the pattern: it needs 80 by 24".into(),
            )),
        }
    }

    /// Nothing for `esc` to let go of, so it opens the list `:` opens (D227, Kenny 2026-12-31): no
    /// key or slider held, no latch, nothing being chosen, no cursor in sight. What `esc` never let go
    /// (write mode, a loop, an answer) does not count (⚠ D225 item 10).
    pub fn at_rest(&self) -> bool {
        self.down_mask() | self.latched == 0
            && self.glide.iter().all(Option::is_none)
            && self.pick.is_none()
            && self.range.is_none()
            && self.held.is_none()
            && self.spot().is_none()
    }

    pub fn is_latched(&self, k: u8) -> bool {
        self.latched >> k & 1 != 0
    }

    pub fn latched_mask(&self) -> u32 {
        self.latched
    }

    /// Keys this host holds down, by finger or latch.
    pub fn down_mask(&self) -> u32 {
        (0..PI_KEYS)
            .filter(|&k| self.holders[k] != 0)
            .fold(0, |m, k| m | 1 << k)
    }

    fn send(&mut self, c: Cmd) {
        self.out.push(c);
    }

    fn grid_down(&self) -> bool {
        self.holders[..16].iter().any(|&h| h != 0)
    }

    fn press(&mut self, k: u8, who: u8) {
        if self.holders[k as usize] & who != 0 {
            return;
        }
        // D78: while fx is latched it goes down before a grid key, so each press punches.
        // Not while the keys choose (D222).
        if k < 16 && self.is_latched(PI_KEY_FX) && self.pick.is_none() {
            self.press(PI_KEY_FX, LATCH);
        }
        let was = self.holders[k as usize];
        self.holders[k as usize] |= who;
        if was == 0 {
            self.send(Cmd::new(PI_CMD_KEY_DOWN, k, 0, 0));
        }
    }

    fn release(&mut self, k: u8, who: u8) {
        if self.holders[k as usize] & who == 0 {
            return;
        }
        self.holders[k as usize] &= !who;
        if self.holders[k as usize] == 0 {
            self.send(Cmd::new(PI_CMD_KEY_UP, k, 0, 0));
        }
        if k < 16 && self.is_latched(PI_KEY_FX) && !self.grid_down() {
            self.release(PI_KEY_FX, LATCH);
        }
        // D60: any other press that ends finishes the gesture, and every latched key lets go.
        // But fx: its latch stays until it is latched again (D78, D113). And pattern while the keys
        // choose: it stays until it is finished (D222).
        if who != LATCH {
            let keep = self.by_pattern;
            // D199: choosing a sound keeps write's latch, so that the new sound can be recorded.
            let choosing =
                k == PI_KEY_SOUND || (k < 16 && self.holders[PI_KEY_SOUND as usize] != 0);
            for j in 0..PI_KEYS as u8 {
                if j != PI_KEY_FX
                    && self.is_latched(j)
                    && !(keep && j == PI_KEY_PATTERN)
                    && !(choosing && j == PI_KEY_WRITE)
                {
                    self.unlatch(j);
                }
            }
        }
    }

    fn latch(&mut self, k: u8) {
        self.latched |= 1 << k;
        if k != PI_KEY_FX || self.grid_down() {
            self.press(k, LATCH);
        }
    }

    fn unlatch(&mut self, k: u8) {
        self.latched &= !(1 << k);
        self.release(k, LATCH);
    }

    fn toggle_latch(&mut self, k: u8) {
        if self.is_latched(k) {
            self.unlatch(k)
        } else {
            self.latch(k)
        }
    }

    /// esc: every latch lets go, fx's too (D119 item 3). In tap mode the keyboard holds an
    /// effect's key down (D119 item 5), so that goes too.
    pub fn let_go(&mut self) {
        if self.pick.is_some() {
            self.finish();
        }
        // The effect's key first, so fx comes up after it, as when a finger lifts.
        if self.mode == Mode::Tap {
            self.release_all(KBD);
        }
        for j in 0..PI_KEYS as u8 {
            if self.is_latched(j) {
                self.unlatch(j);
            }
        }
    }

    /// A key whose release this host will never see (the terminal lost focus).
    pub fn release_all(&mut self, who: u8) {
        self.glide = [None; 2];
        if self.finger.is_some() {
            self.finish(); // its coming up will not be seen (⚠ D225 item 6)
        }
        for k in 0..PI_KEYS as u8 {
            self.release(k, who);
        }
    }

    /// Every key the keyboard holds goes up (at quit).
    pub fn release_all_keys(&mut self) {
        self.release_all(KBD);
    }

    pub fn focus_lost(&mut self) {
        // The key that would finish them comes up somewhere else.
        self.held = None;
        self.range = None;
        if self.mode == Mode::Hold {
            self.release_all(KBD);
        }
    }

    fn held_in_view(&self, k: u8) -> bool {
        u32_at(&self.view, PI_VIEW_HELD) >> k & 1 != 0
    }

    /// The engine's latest view, and whether it holds everything this host has sent. §20 (D194):
    /// each sound has its own slider positions, so when it shows another sound chosen the hand's
    /// were the last sound's, and this one's are the view's. Not before the view holds all that was
    /// sent, so that two quick presses of a slider's key add up.
    pub fn see(&mut self, view: [u8; PI_VIEW_SIZE], all: bool) {
        self.view = view;
        if all && view[PI_VIEW_SEL] != self.hand_of {
            self.hand = [None, None];
            self.hand_of = view[PI_VIEW_SEL];
            self.glide = [None; 2]; // the key was moving the other sound's
        }
        if all {
            self.let_loose_go();
        }
    }

    /// §20 (D199): a key has nothing to let go of, and write mode stays on. So when it is write mode
    /// that records and write is not down, a key's move is let go once a step has arrived since:
    /// that step takes it and the next does not.
    fn let_loose_go(&mut self) {
        let (flags, on) = (
            self.view[PI_VIEW_FLAGS],
            PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_WRITE,
        );
        let records = flags & on == on && !self.held_in_view(PI_KEY_WRITE);
        let step = 2 + u32_at(&self.view, PI_VIEW_TICK) as u64 / 96;
        for which in 0..2 {
            match self.loose[which] {
                0 => {}
                _ if !records => self.loose[which] = 0,
                1 => self.loose[which] = step,
                was if was != step => {
                    self.loose[which] = 0;
                    self.send(Cmd::new(PI_CMD_PARAM_END, which as u8, 0, 0));
                }
                _ => {}
            }
        }
    }

    /// A slider's cap: the view's value while bpm is held (swing and tempo) or before the hand
    /// moved it; otherwise where the hand left it (the page's `capOf`).
    pub fn cap(&self, which: usize) -> u16 {
        let shown = u16_at(&self.view, if which == 0 { PI_VIEW_A } else { PI_VIEW_B });
        if self.held_in_view(PI_KEY_BPM) {
            shown
        } else {
            self.hand[which].unwrap_or(shown)
        }
    }

    /// A slider set to `value`, as a drag would (the page's `slide`). The fixtures use it for
    /// `param`; the keys for `t g y h`. With a scale chosen it goes to the nearest note (D227).
    pub fn slide(&mut self, which: usize, value: i32) {
        let v = value.clamp(0, 65535) as u16;
        let v = self.in_scale(which, v, Go::Nearest).unwrap_or(v);
        if self.holders[PI_KEY_BPM as usize] == 0 {
            self.hand[which] = Some(v);
        }
        self.send(Cmd::new(PI_CMD_PARAM, which as u8, 0, v as u32));
    }

    /// A key's step: `d`, or with a scale chosen the next note that way (D227 item 5).
    fn nudge(&mut self, which: usize, d: i32) {
        let from = self.cap(which);
        let way = if d > 0 { Go::Up } else { Go::Down };
        let to = self.in_scale(which, from, way).map(i32::from);
        self.slide(which, to.unwrap_or(from as i32 + d));
    }

    /// Where the scale puts slider `which` (D227); None where it has no say: no scale, slider B, a
    /// sound that is no tone, or bpm held, when the slider is the swing.
    fn in_scale(&self, which: usize, value: u16, way: Go) -> Option<u16> {
        if which != 0 || self.holders[PI_KEY_BPM as usize] != 0 || self.held_in_view(PI_KEY_BPM) {
            return None;
        }
        let sound = self.view[PI_VIEW_SEL];
        let sampled = u16_at(&self.view, PI_VIEW_SAMPLED) >> (sound & 15) & 1 != 0;
        self.scale.snap(sound, sampled, value, way)
    }

    /// The settings row's arrows: left and right the root, up and down the scale (D227 item 8). True if
    /// it was one.
    fn scale_key(&mut self, e: &KeyEvent) -> bool {
        let Key::Arrow(way) = e.key else { return false };
        if self.shown() != Some(Shown::Row('t')) {
            return false;
        }
        if e.kind != Kind::Release {
            match way {
                Way::Left => self.scale.turn(-1, 0),
                Way::Right => self.scale.turn(1, 0),
                Way::Up => self.scale.turn(0, -1),
                Way::Down => self.scale.turn(0, 1),
            }
        }
        true
    }

    /// With bpm held a slider is the swing (A) or the tempo (B), and one press is one step of
    /// either (D126): the slider value that reads back as the next whole step (`ENGINE.md` §13,
    /// `PARAM` with bpm held). It stays a slider move, so bpm counts as used and letting it go
    /// keeps the tempo instead of stepping to a preset.
    fn bpm_slide(&mut self, which: usize, d: i32) {
        let v = if which == 0 {
            let s = (self.view[PI_VIEW_SWING] as i32 + d).clamp(0, PI_SWING_MAX as i32);
            (s * 65535 + 24) / 48
        } else {
            let bpm = (u32_at(&self.view, PI_VIEW_TEMPO) / 1000) as i32;
            let b = (bpm + d).clamp(TEMPO_MIN / 1000, TEMPO_MAX / 1000);
            ((b - 60) * 65535 + 90) / 180
        };
        self.slide(which, v);
    }

    /// A slider key: with bpm held one step of the swing or tempo; else a 16th, and where key-up is
    /// reported the slider goes on moving until it comes up (`tick`), so the terminal's repeats are not
    /// counted; with Shift a 64th, repeating as the terminal does (D219).
    fn slider_key(&mut self, which: usize, up: bool, shift: bool, repeat: bool) {
        let d = if up { 1 } else { -1 };
        if self.held_in_view(PI_KEY_BPM) {
            self.glide[which] = None;
            return self.bpm_slide(which, d);
        }
        if repeat && self.mode == Mode::Hold && (!shift || self.glide[which].is_some()) {
            return;
        }
        self.glide[which] = (!shift && self.mode == Mode::Hold).then(|| Glide {
            up,
            from: self.cap(which) as i32,
            at: self.now,
        });
        self.nudge(which, d * if shift { SLIDER_FINE } else { SLIDER_STEP });
        self.loose[which] = 1;
    }

    /// The time, in milliseconds from any start, once a frame: a held slider key moves its slider to
    /// where it is by now (D219 items 2 and 3), and a held place or `remove` does what it is held for.
    pub fn tick(&mut self, now: u64) {
        self.now = now;
        self.holding();
        if self.held_in_view(PI_KEY_BPM) {
            self.glide = [None; 2]; // the sliders are the swing and the tempo now
        }
        for which in 0..2 {
            let Some(g) = self.glide[which] else { continue };
            // Recorded for as long as it is down, at the end of the travel too (D199).
            self.loose[which] = 1;
            let held = now.saturating_sub(g.at);
            if held < SLIDER_TAP_MS {
                continue;
            }
            let moved = (65536 * held.min(SLIDER_TRAVEL_MS) / SLIDER_TRAVEL_MS) as i32;
            let to = (g.from + if g.up { moved } else { -moved }).clamp(0, 65535);
            let held_to = self.in_scale(which, to as u16, Go::Nearest);
            let to = held_to.map_or(to, i32::from);
            if to != self.cap(which) as i32 {
                self.slide(which, to);
            }
        }
    }

    /// A slider key came up: its slider stops, unless the other key has it now.
    fn slider_up(&mut self, e: &KeyEvent) {
        for (c, which, up) in [
            ('t', 0, true),
            ('g', 0, false),
            ('y', 1, true),
            ('h', 1, false),
        ] {
            if e.key == Key::Char(c) && self.glide[which].is_some_and(|g| g.up == up) {
                self.glide[which] = None;
            }
        }
    }

    fn tempo(&mut self, d: i32) {
        let t = u32_at(&self.view, PI_VIEW_TEMPO) as i32;
        self.send(Cmd::new(
            PI_CMD_TEMPO,
            0,
            0,
            (t + d).clamp(TEMPO_MIN, TEMPO_MAX) as u32,
        ));
    }

    fn swing(&mut self, d: i32) {
        let s = self.view[PI_VIEW_SWING] as i32;
        self.send(Cmd::new(
            PI_CMD_SWING,
            0,
            0,
            (s + d).clamp(0, PI_SWING_MAX as i32) as u32,
        ));
    }

    /// The volume has no edit of its own: bpm held and a key (§13), sent as one gesture. Not
    /// while bpm, or the key it would press, is down (the page's and Rack's rule).
    fn volume(&mut self, d: i32) {
        let n = self.view[PI_VIEW_VOLUME] as i32 + d;
        if !(1..=16).contains(&n)
            || self.holders[PI_KEY_BPM as usize] != 0
            || self.holders[(n - 1) as usize] != 0
        {
            return;
        }
        let k = (n - 1) as u8;
        self.send(Cmd::new(PI_CMD_KEY_DOWN, PI_KEY_BPM, 0, 0));
        self.send(Cmd::new(PI_CMD_KEY_DOWN, k, 0, 0));
        self.send(Cmd::new(PI_CMD_KEY_UP, k, 0, 0));
        self.send(Cmd::new(PI_CMD_KEY_UP, PI_KEY_BPM, 0, 0));
    }

    /// One key event from the terminal.
    pub fn key(&mut self, e: KeyEvent) {
        if e.kind == Kind::Release {
            self.slider_up(&e); // whatever else is down, or it would run on
        }
        if e.key == Key::Char(' ') && self.held_space(e.kind) {
            return;
        }
        if e.key == Key::Shift {
            // Shift up finishes a range, where up is real (R80).
            if e.kind == Kind::Release && self.mode == Mode::Hold {
                self.send_range();
            }
            return;
        }
        if e.ctrl {
            if e.kind != Kind::Release && shortcut_of(&e) == Some(Does::QuitAll) {
                self.actions.push(Action::QuitAll);
            }
            return;
        }
        if e.alt {
            return;
        }
        if self.scale_key(&e) {
            return;
        }
        match self.overlay.clone() {
            Overlay::Command(text) => return self.command_key(e, text),
            Overlay::Helper => {
                if e.kind == Kind::Press
                    && (e.key == Key::Esc || (e.key == Key::Char('/') && e.shift))
                {
                    self.overlay = Overlay::None;
                }
                return;
            }
            Overlay::Sheet => return self.sheet_key(e),
            Overlay::Bank(_) | Overlay::Link(_) | Overlay::Row(_) => {
                if e.kind == Kind::Press && e.key == Key::Esc {
                    self.overlay = Overlay::None;
                }
                return;
            }
            Overlay::None => {}
        }
        let k = match e.key {
            Key::Char(c) => key_of(c),
            _ => None,
        };
        if e.kind == Kind::Press {
            // A key that has a list or a sheet drops what is half done, unsent (⚠ D225 item 5): a
            // range, a held place or `remove`. A sound's key, a slider, play and write do not.
            let had = self.range.is_some() || self.held.is_some();
            if k.is_some_and(latching)
                || matches!(
                    shortcut_of(&e),
                    Some(Does::Sheet | Does::Helper | Does::Line | Does::Pattern | Does::LetGo)
                )
            {
                self.range = None;
                self.held = None;
            }
            if had && e.key == Key::Esc {
                return; // one step back: the cursor stays
            }
        }
        if self.shortcut(e) {
            return;
        }
        let Some(k) = k else { return };
        if e.kind == Kind::Press {
            match k {
                PI_KEY_PATTERN if self.pattern_down() => return,
                PI_KEY_PLAY => self.answer = None,
                _ if k < 16 && self.pick.is_some() => return self.pick_key(k, KBD),
                // The key is itself, and its list needs the keys.
                _ if k != PI_KEY_PATTERN && latching(k) && self.pick.is_some() => self.finish(),
                _ => {}
            }
        }
        if e.kind == Kind::Release && k == PI_KEY_PATTERN && self.pattern_up_again() {
            return;
        }
        match self.mode {
            Mode::Hold => match e.kind {
                Kind::Repeat => {}
                Kind::Press => {
                    // D113: Shift and a key latches the five; D135 item 2: and write.
                    if e.shift && shift_latching(k) {
                        self.toggle_latch(k);
                    } else {
                        self.press(k, KBD);
                    }
                }
                Kind::Release => self.release(k, KBD),
            },
            Mode::Tap => {
                if e.kind != Kind::Press {
                    return; // herdr's releases are not real (R80); repeats are not presses
                }
                self.tap(k, e.shift);
            }
        }
    }

    /// Tap mode (D117 item 4, D119 item 5; D135 for patterns).
    fn tap(&mut self, k: u8, shift: bool) {
        if latching(k) {
            return self.toggle_latch(k);
        }
        // D135 item 3: with pattern latched a tap on `p` holds write down until the next grid
        // key ends (a latch of write). Shift latches it too, as in hold (D135 item 2). A tap on
        // `p` while write is so held lets it go, as a second tap lets any latch go (⚠ ours: the
        // design is silent on a second tap).
        if k == PI_KEY_WRITE
            && (shift || self.is_latched(PI_KEY_PATTERN) || self.is_latched(PI_KEY_WRITE))
        {
            return self.toggle_latch(k);
        }
        if k >= 16 {
            // play, write: they act on the press, as everywhere.
            self.press(k, KBD);
            return self.release(k, KBD);
        }
        if self.is_latched(PI_KEY_FX) {
            if self.holders[k as usize] & KBD != 0 {
                // A second tap stops that effect.
                return self.release(k, KBD);
            }
            // A tap starts it; on another key it switches: the new key first, so fx stays down.
            let others: Vec<u8> = (0..16u8)
                .filter(|&j| j != k && self.holders[j as usize] & KBD != 0)
                .collect();
            self.press(k, KBD);
            for j in others {
                self.release(j, KBD);
            }
            return;
        }
        self.press(k, KBD);
        self.release(k, KBD);
    }

    /// The one-key shortcuts (D119 item 3, D122 item 2), as `SHORTCUTS` says. True if the key
    /// was one.
    fn shortcut(&mut self, e: KeyEvent) -> bool {
        let Some(d) = shortcut_of(&e) else {
            return false;
        };
        // A held key repeats, as on the page and in Rack; the rest act on the press.
        let acts = if d.repeats() {
            e.kind != Kind::Release
        } else {
            e.kind == Kind::Press
        };
        if !acts {
            return true;
        }
        match d {
            Does::Slider(which, up) => {
                self.slider_key(which, up, e.shift, e.kind == Kind::Repeat);
            }
            Does::Play => match self.spot() {
                Some(at) => self.press_spot(at),
                None => {
                    self.answer = None;
                    self.press(PI_KEY_PLAY, KBD);
                    self.release(PI_KEY_PLAY, KBD);
                }
            },
            Does::Tempo(t) => self.tempo(t),
            Does::Swing(s) => self.swing(s),
            Does::Volume(v) => self.volume(v),
            Does::Sheet => {
                self.release_all(KBD);
                self.overlay = Overlay::Sheet;
            }
            Does::Helper => {
                self.release_all(KBD);
                self.overlay = Overlay::Helper;
            }
            Does::Line => {
                self.release_all(KBD);
                self.overlay = Overlay::Command(String::new());
            }
            Does::Pattern => self.swap_pattern(),
            Does::Cursor(way) => self.move_cursor(way, e.kind == Kind::Repeat, e.shift),
            Does::LetGo if self.pick.is_some() => self.finish(),
            Does::LetGo if self.spot().is_some() => self.lose_cursor(),
            Does::LetGo if self.at_rest() => self.overlay = Overlay::Command(String::new()),
            Does::LetGo => self.let_go(),
            Does::QuitAll => self.actions.push(Action::QuitAll),
        }
        true
    }

    /// The sounds sheet: a grid key switches its sound between code and sample and plays it;
    /// Shift and the key switches whether it goes through the effects (the page's sheet).
    fn sheet_key(&mut self, e: KeyEvent) {
        if e.kind != Kind::Press {
            return;
        }
        match e.key {
            Key::Esc => self.overlay = Overlay::None,
            Key::Char('m') => self.overlay = Overlay::None,
            Key::Char(c) => {
                if let Some(t) = key_of(c).filter(|&t| t < 16) {
                    if e.shift {
                        let on = u16_at(&self.view, PI_VIEW_FX_SOUNDS) >> t & 1 != 0;
                        self.send(Cmd::new(PI_CMD_FXSOUND, t, 0, if on { 0 } else { 1 }));
                    } else {
                        let on = u16_at(&self.view, PI_VIEW_SAMPLED) >> t & 1 != 0;
                        self.send(Cmd::new(PI_CMD_VOICE, t, 0, if on { 0 } else { 1 }));
                        self.send(Cmd::new(PI_CMD_FIRE, t, 0, 0));
                    }
                }
            }
            _ => {}
        }
    }

    /// Text pasted (the terminal's bracketed paste): on the command line it is typed in, its line
    /// ends and tabs dropped, so a link a mail program wrapped arrives whole (docs/LINK.md,
    /// "Reading a link", step 1, drops them as well). Anywhere else a paste is not a key and does
    /// nothing.
    pub fn paste(&mut self, text: &str) {
        if let Overlay::Command(mut t) = self.overlay.clone() {
            t.extend(text.chars().filter(|c| !c.is_control()));
            self.overlay = Overlay::Command(t);
        }
    }

    /// The command line (D116 item 2, proposed ⚠): `w [file]`, `e <file>`, `q`; since issue
    /// 164 (D141, D142, proposed ⚠) `bank`, `bank <n>`, `new`; and since issue 7 (D145 item 3)
    /// `link` and `open <link>`. Since issue 204 (D157 items 8 and 9, proposed ⚠) a row's
    /// letter alone is a command too: `p`, `t`, `v` keep their row, `k` the helper, `s` the
    /// sounds sheet, `b` and `l` are `bank` and `link`, `q` was already one. The words are
    /// `COMMANDS` (D165 item 3).
    fn command_key(&mut self, e: KeyEvent, mut text: String) {
        if e.kind == Kind::Release {
            return;
        }
        match e.key {
            // Not its repeat: the press that opened the list may still be down.
            Key::Esc if e.kind == Kind::Repeat => {}
            Key::Esc => self.overlay = Overlay::None,
            Key::Enter => {
                self.overlay = Overlay::None;
                let t = text.trim();
                let (cmd, arg) = t
                    .split_once(' ')
                    .map(|(a, b)| (a, Some(b.trim().to_string())))
                    .unwrap_or((t, None));
                if cmd.is_empty() {
                    return;
                }
                let Some(c) = command_of(cmd, arg.is_some()) else {
                    return self.actions.push(Action::Say(refusal(cmd)));
                };
                match c.run {
                    Run::Quit => self.actions.push(Action::Quit),
                    Run::Save => self.actions.push(Action::Save(arg)),
                    Run::Row => self.overlay = Overlay::Row(cmd.chars().next().unwrap_or('p')),
                    Run::Helper => self.overlay = Overlay::Helper,
                    Run::Sheet => self.overlay = Overlay::Sheet,
                    Run::Link => self.actions.push(Action::Link),
                    Run::SaveQuit => {
                        self.actions.push(Action::Save(arg));
                        self.actions.push(Action::Quit);
                    }
                    Run::Open => match arg {
                        Some(l) if crate::link::is_link(&l) => {
                            self.actions.push(Action::OpenLink(l))
                        }
                        Some(f) => self.actions.push(Action::Open(f)),
                        None => self
                            .actions
                            .push(Action::Say("open what? :e <file>".into())),
                    },
                    Run::Bank => match arg.as_deref().map(str::parse::<usize>) {
                        None => self.actions.push(Action::Bank(None)),
                        Some(Ok(n)) => self.actions.push(Action::Bank(Some(n))),
                        Some(Err(_)) => self.actions.push(Action::Say(
                            "which beat? :bank lists them, :bank <n> loads one".into(),
                        )),
                    },
                    Run::New => self.actions.push(Action::New),
                }
            }
            Key::Backspace => {
                text.pop();
                self.overlay = Overlay::Command(text);
            }
            _ => {
                if let Some(c) = e.text.filter(|c| !c.is_control()) {
                    text.push(c);
                    self.overlay = Overlay::Command(text);
                }
            }
        }
    }
}
