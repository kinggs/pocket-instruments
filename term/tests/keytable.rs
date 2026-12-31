//! The key table (D165 item 3): `docs/TERMINAL.md`'s "The map" holds the same keys and words
//! as `SHORTCUTS` and `COMMANDS` in `term/src/host.rs`, both ways, and a command the table
//! lists is on the helper, `--help` and the refusal.
//!
//! SPDX-License-Identifier: MIT
use pi_term::host::{
    Action, COMMANDS, Does, Hit, Host, KEYMAP, Mode, Overlay, SHORTCUTS, helper_lines,
    listed_commands, refusal,
};
use pi_term::input::{Key, KeyEvent, Kind};

/// The rows of the map's first table: keys and what they do.
fn the_map() -> Vec<(String, String)> {
    let doc = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/TERMINAL.md"))
        .expect("docs/TERMINAL.md");
    let from = doc.find("### The map").expect("the map's heading");
    doc[from..]
        .lines()
        .skip_while(|l| !l.starts_with('|'))
        .take_while(|l| l.starts_with('|'))
        .skip(2) // the heading and its rule
        .map(|l| {
            let cells: Vec<&str> = l.trim_matches('|').splitn(2, " | ").collect();
            (cells[0].trim().to_string(), cells[1].trim().to_string())
        })
        .collect()
}

/// The words a cell writes between backticks.
fn ticked(cell: &str) -> Vec<String> {
    cell.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

#[test]
fn the_map_is_the_key_table_both_ways() {
    let map = the_map();
    let keys: Vec<&str> = map.iter().map(|(k, _)| k.as_str()).collect();
    // The first three rows are KEYMAP's, the fourth the latch: neither is the table's.
    let groups: Vec<String> = keys[..3].iter().map(|k| ticked(k).concat()).collect();
    assert_eq!(
        groups.concat(),
        KEYMAP,
        "the map's first three rows are KEYMAP"
    );
    assert_eq!(keys[3], "Shift + a function key");
    let table: Vec<&str> = SHORTCUTS.iter().map(|s| s.map).collect();
    assert_eq!(
        &keys[4..],
        &table[..],
        "the map's other rows are SHORTCUTS, in order"
    );
}

#[test]
fn the_maps_colon_row_names_every_command_and_no_other() {
    let map = the_map();
    let (_, does) = map
        .iter()
        .find(|(k, _)| k == "`:`")
        .expect("the map's `:` row");
    let mut named = ticked(does);
    let mut words: Vec<String> = COMMANDS
        .iter()
        .flat_map(|c| c.words.iter().map(|w| w.to_string()))
        .collect();
    named.sort();
    words.sort();
    assert_eq!(named, words);
}

#[test]
fn no_key_and_no_word_is_in_the_table_twice() {
    let hits: Vec<Hit> = SHORTCUTS
        .iter()
        .flat_map(|s| s.hits)
        .map(|&(h, _)| h)
        .collect();
    for (i, h) in hits.iter().enumerate() {
        assert!(!hits[i + 1..].contains(h), "{h:?} twice");
    }
    let words: Vec<&str> = COMMANDS
        .iter()
        .flat_map(|c| c.words.iter().copied())
        .collect();
    for (i, w) in words.iter().enumerate() {
        assert!(!words[i + 1..].contains(w), "{w} twice");
    }
    for c in COMMANDS {
        assert!(
            c.words
                .iter()
                .all(|w| w.chars().all(|c| c.is_ascii_lowercase()))
        );
    }
}

fn enter(h: &mut Host, line: &str) -> Vec<Action> {
    h.overlay = Overlay::Command(line.to_string());
    h.key(KeyEvent {
        key: Key::Enter,
        kind: Kind::Press,
        shift: false,
        ctrl: false,
        alt: false,
        text: None,
    });
    h.take_actions()
}

#[test]
fn a_listed_command_is_on_the_helper_the_help_and_the_refusal() {
    let colon = helper_lines()
        .into_iter()
        .find(|(k, _)| k == ":")
        .expect("the helper's line for `:`");
    let help = pi_term::HELP.as_str();
    let mut h = Host::new(Mode::Hold);
    let Action::Say(refused) = enter(&mut h, "nothing").remove(0) else {
        panic!("a refusal");
    };
    assert_eq!(refused, refusal("nothing"));
    let help_colon = &help[help.rfind(": w").expect("--help's command line")..];
    for c in listed_commands() {
        let w = c.words[0];
        let said = |text: &str| {
            text.split(|ch: char| !ch.is_ascii_alphanumeric())
                .any(|t| t == w)
        };
        assert!(said(&colon.1), "{w} on the helper");
        assert!(said(help_colon), "{w} on --help");
        assert!(said(&refused), "{w} in the refusal");
    }
}

#[test]
fn the_helpers_lines_fit_eighty_columns() {
    // At 80 columns the words start at column 28 and end before the last.
    for (k, w) in helper_lines() {
        assert!(k.chars().count() < 26, "{k}");
        assert!(w.chars().count() <= 80 - 29, "{k}: {w}");
    }
}

/// The helper's words for the shortcuts, as Kenny will read them (stand-ins ⚠). Only the
/// line for `:` changed with the table: it said "a command (w e q)" on `esc`'s line.
#[test]
fn the_helpers_shortcut_lines() {
    let lines = helper_lines();
    let lines: Vec<(&str, &str)> = lines
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    assert_eq!(
        lines,
        [
            ("t g / y h", "slider A / B; shift, finer"),
            ("space  , .  < >", "play; tempo; swing"),
            ("- =  m", "volume; the sounds sheet"),
            (
                "`  arrows  space",
                "the pattern, and back; move in it; step on, off"
            ),
            (
                "esc  ^q",
                "leave the pattern; latches go; or the menu; quit"
            ),
            (":", "a command line: w e link bank new q"),
        ]
    );
}

#[test]
fn the_line_is_one_shortcut_and_ctrl_q_another() {
    let line = SHORTCUTS
        .iter()
        .filter(|s| s.hits.iter().any(|&(_, d)| d == Does::Line))
        .count();
    assert_eq!(line, 1);
    let quit: Vec<Hit> = SHORTCUTS
        .iter()
        .flat_map(|s| s.hits)
        .filter(|&&(_, d)| d == Does::QuitAll)
        .map(|&(h, _)| h)
        .collect();
    assert_eq!(quit, [Hit::Ctrl('q'), Hit::Ctrl('c')]);
}
