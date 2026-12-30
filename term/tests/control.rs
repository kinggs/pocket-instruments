//! Control characters from outside the program never reach the player's terminal. An old binary
//! beat's name and credit are loaded as its bytes are, control characters among them; a text beat
//! or a link that holds one, C1 (U+0080 to U+009F) with the rest, is refused (D203). The terminal
//! shows a name in `:link`'s heading, in what `:open` says, and in the lines said again after leaving.
//! What reaches the terminal is the name's printable characters only, as typed text is
//! (`host.rs`, `input.rs`: `!c.is_control()`). The beat file keeps its bytes as they were.
//!
//! SPDX-License-Identifier: MIT
use pi_term::audio::{self, Backend, Shared};
use pi_term::beat;
use pi_term::ffi::*;
use pi_term::host::{Host, Mode, Overlay};
use pi_term::link::{self, Shown};
use pi_term::screen::{self, Grid, Painter, Scene, main_screen, pocket_screen};
use std::path::{Path, PathBuf};

fn repo(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(file)
}

fn dir(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The zip CRC-32, bit by bit (ENGINE.md §8).
fn crc32(bytes: &[u8]) -> u32 {
    let mut c = !0u32;
    for b in bytes {
        c ^= *b as u32;
        for _ in 0..8 {
            c = c >> 1 ^ (0xEDB8_8320 & (c & 1).wrapping_neg());
        }
    }
    !c
}

/// The Amen Break's version 5 snapshot with `name` in bytes 112 to 143 and its CRC made good:
/// a binary beat file, as an old `rhythm.beat` is, that the core loads.
fn named(name: &[u8]) -> Vec<u8> {
    let mut s = beat::from_file(&std::fs::read(repo("beats/amen-break.beat")).unwrap())
        .unwrap()
        .snapshot;
    assert!(name.len() <= 32);
    s[112..144].fill(0);
    s[112..112 + name.len()].copy_from_slice(name);
    let n = s.len() - 4;
    let crc = crc32(&s[..n]);
    s[n..].copy_from_slice(&crc.to_le_bytes());
    s
}

/// A host on its own timer (`--audio none`), as main.rs starts it, with `start` loaded.
fn running(start: &[u8]) -> (audio::Output, std::sync::Arc<Shared>) {
    let shared = Shared::new();
    let (out, _) = audio::start(Backend::None, 1, shared.clone(), |e| {
        assert_eq!(e.load(start), PI_OK)
    })
    .unwrap();
    (out, shared)
}

/// Every control character in what the painter wrote, other than the painter's own sequences
/// (`ESC [` digits and semicolons, then one letter: colour, cursor, clear).
fn strays(out: &str) -> Vec<char> {
    let mut found = Vec::new();
    let mut it = out.chars().peekable();
    while let Some(c) = it.next() {
        if c == '\x1b' && it.peek() == Some(&'[') {
            it.next();
            while let Some(&p) = it.peek() {
                it.next();
                if !(p.is_ascii_digit() || p == ';') {
                    break;
                }
            }
        } else if c.is_control() {
            found.push(c);
        }
    }
    found
}

/// The grid as the player's terminal gets it, in colour and with none, and as characters: no
/// control character but the painter's own.
fn assert_clean(g: Grid, what: &str) {
    let plain = g.plain();
    let in_cells: Vec<char> = plain
        .chars()
        .filter(|c| c.is_control() && *c != '\n')
        .collect();
    let written: Vec<Vec<char>> = [false, true]
        .into_iter()
        .map(|mono| {
            let mut copy = Grid::new(g.w, g.h, screen::Tok::Ground);
            copy.cells.clone_from(&g.cells);
            strays(&Painter::new(mono).paint(copy))
        })
        .collect();
    assert!(
        in_cells.is_empty() && written.iter().all(Vec::is_empty),
        "{what}: {in_cells:?} in the cells; written to the terminal in colour {:?}, \
         with no colour {:?}:\n{plain}",
        written[0],
        written[1]
    );
}

fn scene_with<'a>(
    v: &'a [u8; PI_VIEW_SIZE],
    weave: &'a [u8; PI_WEAVE_CELLS],
    h: &'a Host,
    message: Option<&'a str>,
) -> Scene<'a> {
    Scene {
        view: v,
        weave,
        cores: 0,
        flicker: false,
        host: h,
        message,
        pattern: None,
    }
}

/// ESC with an OSC title, BEL, CR, LF, DEL, and the C1 CSI and OSC (U+009B, U+009D), which are
/// two bytes of UTF-8 each.
const C0_NAME: &[u8] = b"A\x1b]0;x\x07B\rC\nD\x7fE";
const C1_NAME: &str = "Amen\u{9b}2J\u{9d}0;x\u{9c}Break";

#[test]
fn a_binary_beat_s_name_with_control_characters_reaches_the_terminal_as_printable_text_only() {
    let d = dir("control-binary");
    let v = [0u8; PI_VIEW_SIZE];
    let weave = [0u8; PI_WEAVE_CELLS];
    for (label, name) in [("C0 and DEL", C0_NAME), ("C1", C1_NAME.as_bytes())] {
        // The file, opened as rhythm.beat, `--beat` or `:e` open it: its bytes as they are.
        let path = d.join("rhythm.beat");
        std::fs::write(&path, named(name)).unwrap();
        let opened = beat::open(&path);
        let snap = opened.snapshot.expect("a binary beat the core reads");
        assert_eq!(
            &snap[112..112 + name.len()],
            name,
            "{label}: loaded as it is"
        );
        let (_out, shared) = running(&snap);

        // `:link`'s heading, from the beat as the engine holds it.
        let heading = link::heading(&snap);
        let mut h = Host::new(Mode::Hold);
        h.overlay = Overlay::Link(Shown {
            heading,
            link: link::PUBLISHED.into(),
        });
        let s = scene_with(&v, &weave, &h, None);
        assert_clean(main_screen(&s), &format!("{label}: :link's heading"));
        assert_clean(
            pocket_screen(&s),
            &format!("{label}: :link's heading, pocket"),
        );
        // `:link` itself, and saving as text: the beat writer refuses a name with a control
        // character, C1 as C0 and DEL (D203), so each says why, and nothing of the name.
        for said in [
            link::share(&shared).expect_err("no link for this name"),
            beat::to_file(&snap).expect_err("no text for this name"),
        ] {
            assert_eq!(
                said, "the engine's save is not a version 5 snapshot",
                "{label}"
            );
        }
    }
}

/// `beat=rhythm.1.` and a beat's text as Node's `zlib.deflateSync` packs it, in base64url (the
/// recipe of `fixtures/beat-links.txt`), because the crate's writer makes no such link (D203):
/// `pocket-instruments beat 1`, `name ` and `C1_NAME`, `seed 1`, a line each.
const C1_LINK: &str = "beat=rhythm.1.eJwryE_OTi3RzcwrLikqzU3NKylWSEpNLFEw5MpLzE1VcMxNzTs028jr0FwD64pDc5yKUhOzuYpTU1MUDLkArmkWPQ";

/// Worked by hand: `name ` and `Amen` are nine characters, so U+009B is column 10.
const C1_REFUSED: &str =
    "line 2, column 10: name takes printable text: no tabs or control characters";

#[test]
fn a_link_or_a_text_beat_with_c1_controls_in_its_name_is_refused_and_changes_nothing() {
    let d = dir("control-refused");
    let path = d.join("rhythm.beat");
    let (_out, shared) = running(&named(b"Amen Break"));
    assert_eq!(
        link::open(&shared, Some(&path), C1_LINK),
        format!("not opened, and nothing changed: in the link's beat, {C1_REFUSED}")
    );
    assert_eq!(
        std::fs::read_dir(&d).unwrap().count(),
        0,
        "no beat kept as the one before: nothing was replaced"
    );
    // The player's own rhythm.beat: left alone, and why.
    let text = format!("pocket-instruments beat 1\nname {C1_NAME}\nseed 1\n");
    std::fs::write(&path, &text).unwrap();
    let opened = beat::open(&path);
    assert!(opened.snapshot.is_none() && !opened.writable);
    assert_eq!(
        opened.note.unwrap(),
        format!("rhythm.beat left alone: {C1_REFUSED}")
    );
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
}

#[test]
fn open_s_words_with_c1_controls_in_the_name_reach_the_terminal_as_printable_text_only() {
    // No link gives such a name since D203; the words are held to it all the same, from a snapshot.
    let v = [0u8; PI_VIEW_SIZE];
    let weave = [0u8; PI_WEAVE_CELLS];
    let said = link::opened(&named(C1_NAME.as_bytes()), "rhythm.previous.beat");
    assert!(said.contains('\u{9b}'), "{said:?}");
    // The footer, and the line said again on the terminal after leaving (said.len() > 78).
    let h = Host::new(Mode::Hold);
    let s = scene_with(&v, &weave, &h, Some(&said));
    assert_clean(main_screen(&s), ":open's words");
    assert_clean(pocket_screen(&s), ":open's words, pocket");
    let after = screen::printable(&said);
    assert!(
        !after.chars().any(char::is_control) && after.contains("Amen2J0;xBreak"),
        "{after:?}"
    );
}

#[test]
fn text_drops_every_control_character_and_keeps_the_rest() {
    let mut g = Grid::new(40, 1, screen::Tok::Ground);
    let all: String = (0u32..0xA0)
        .filter_map(char::from_u32)
        .filter(|c| c.is_control())
        .collect();
    let end = g.text(
        0,
        0,
        &format!("a{all}b é"),
        screen::Tok::Ecru,
        screen::Tok::Ground,
    );
    assert_eq!(end, 4, "a, b, a space and é: four cells");
    assert_eq!(g.plain().trim_end(), "ab é");
    assert_eq!(screen::printable(&format!("x{all}y")), "xy");
    // A control character put in a cell other than by `text` is written as a space.
    for c in all.chars() {
        let mut g = Grid::new(3, 1, screen::Tok::Ground);
        g.put(
            1,
            0,
            screen::Cell::text(c, screen::Tok::Ecru, screen::Tok::Ground),
        );
        for mono in [false, true] {
            let mut copy = Grid::new(3, 1, screen::Tok::Ground);
            copy.cells.clone_from(&g.cells);
            let out = Painter::new(mono).paint(copy);
            assert!(strays(&out).is_empty(), "{c:?} (mono {mono}): {out:?}");
        }
    }
}
