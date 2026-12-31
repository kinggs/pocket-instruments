//! Every light of design/DESIGN.md's "A key's lights" on both screens, from the view, in
//! truecolour and with no colour (docs/TERMINAL.md, "What each light is in cells"; D115, D120).
//!
//! SPDX-License-Identifier: MIT
use pi_term::ffi::*;
use pi_term::host::{Host, Mode, Overlay};
use pi_term::screen::*;

/// A view with nothing lit: stopped, write off, volume 16, 120 bpm.
fn blank() -> [u8; PI_VIEW_SIZE] {
    let mut v = [0u8; PI_VIEW_SIZE];
    v[PI_VIEW_TEMPO..PI_VIEW_TEMPO + 4].copy_from_slice(&120_000u32.to_le_bytes());
    v[PI_VIEW_VOLUME] = 16;
    v[PI_VIEW_LENGTH] = 16;
    v[PI_VIEW_FLAGS] = PI_VIEW_FLAG_SOUNDS;
    v
}
fn set16(v: &mut [u8; PI_VIEW_SIZE], at: usize, m: u16) {
    v[at..at + 2].copy_from_slice(&m.to_le_bytes());
}
fn set32(v: &mut [u8; PI_VIEW_SIZE], at: usize, m: u32) {
    v[at..at + 4].copy_from_slice(&m.to_le_bytes());
}

struct Drawn {
    main: Grid,
    pocket: Grid,
}

fn draw(v: &[u8; PI_VIEW_SIZE], cores: u16, host: &Host) -> Drawn {
    draw_at(v, cores, host, true)
}

/// The same with the flicker in the half given (`flicker_lit`): lit, or dark.
fn draw_at(v: &[u8; PI_VIEW_SIZE], cores: u16, host: &Host, flicker: bool) -> Drawn {
    let weave = [0u8; PI_WEAVE_CELLS];
    let s = Scene {
        view: v,
        weave: &weave,
        cores,
        flicker,
        host,
        message: None,
        pattern: None,
    };
    Drawn {
        main: main_screen(&s),
        pocket: pocket_screen(&s),
    }
}

/// Key n's 15 cells on the main screen (5 by 3, rows top to bottom) and its 5 on the pocket.
fn main_key(g: &Grid, n: usize) -> [[Cell; 5]; 3] {
    let (x, y) = (2 + (n % 4) * 7, 11 + (n / 4) * 3);
    std::array::from_fn(|r| std::array::from_fn(|c| g.at(x + c, y + r)))
}
fn pocket_key(g: &Grid, n: usize) -> [Cell; 5] {
    let (x, y) = (1 + (n % 4) * 7, 2 + (n / 4) * 2);
    std::array::from_fn(|c| g.at(x + c, y))
}
fn mono(cells: &[Cell]) -> Vec<(char, Attr)> {
    cells.iter().map(|c| c.mono()).collect()
}
fn bg(c: Cell) -> Tok {
    match c {
        Cell::Text { bg, .. } => bg,
        _ => panic!("not text: {c:?}"),
    }
}
fn host() -> Host {
    let mut h = Host::new(Mode::Hold);
    h.view = blank();
    h
}

#[test]
fn an_unlit_key_is_tile_with_its_legend_and_draws_nothing_with_no_colour() {
    let v = blank();
    let d = draw(&v, 0, &host());
    let k = main_key(&d.main, 4);
    assert_eq!(
        k[0][0],
        Cell::Half {
            top: Tok::Ground,
            bottom: Tok::Tile
        }
    );
    assert_eq!(
        k[1][0],
        Cell::Side {
            left: Tok::Tile,
            right: Tok::Tile
        }
    );
    assert_eq!(
        k[1][2],
        Cell::text('q', Tok::Ecru, Tok::Tile),
        "the legend is the key you press"
    );
    assert_eq!(
        k[2][2],
        Cell::Half {
            top: Tok::Tile,
            bottom: Tok::Ground
        }
    );
    let m: Vec<char> = k.iter().flatten().map(|c| c.mono().0).collect();
    assert_eq!(
        m.iter().collect::<String>(),
        "       q       ",
        "with no colour only the legend shows"
    );
    assert_eq!(
        pocket_key(&d.pocket, 4)[2],
        Cell::text('q', Tok::Ecru, Tok::Tile)
    );
}

#[test]
fn frame_the_playhead_is_ochre_and_bold() {
    let mut v = blank();
    v[PI_VIEW_FLAGS] |= PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
    v[PI_VIEW_STEP] = 12;
    let d = draw(&v, 0, &host());
    let k = main_key(&d.main, 12);
    for c in 0..5 {
        assert_eq!(
            k[0][c],
            Cell::Half {
                top: Tok::Ground,
                bottom: Tok::Ochre
            }
        );
        assert_eq!(
            k[2][c],
            Cell::Half {
                top: Tok::Ochre,
                bottom: Tok::Ground
            }
        );
    }
    assert_eq!(
        k[1][0],
        Cell::Side {
            left: Tok::Ochre,
            right: Tok::Tile
        }
    );
    assert_eq!(
        k[1][4],
        Cell::Side {
            left: Tok::Tile,
            right: Tok::Ochre
        }
    );
    let a = Attr {
        bold: true,
        ..Attr::default()
    };
    assert_eq!(
        mono(&[k[0][0], k[1][0], k[1][4], k[2][0]]),
        vec![('▄', a), ('▌', a), ('▐', a), ('▀', a)]
    );
    let p = pocket_key(&d.pocket, 12);
    assert_eq!((bg(p[0]), bg(p[4])), (Tok::Ochre, Tok::Ochre));
    assert_eq!(
        mono(&[p[0]])[0].1,
        Attr {
            bold: true,
            reverse: true,
            ..Attr::default()
        }
    );
    // Stopped, or before the first step, there is no playhead (§14, flag 3).
    v[PI_VIEW_FLAGS] &= !PI_VIEW_FLAG_STEP;
    assert_eq!(
        main_key(&draw(&v, 0, &host()).main, 12)[0][0],
        Cell::Half {
            top: Tok::Ground,
            bottom: Tok::Tile
        }
    );
}

#[test]
fn field_a_lit_face_is_ecru_and_reversed() {
    let mut v = blank();
    set16(&mut v, PI_VIEW_FIELD, 1 << 4);
    let d = draw(&v, 0, &host());
    let k = main_key(&d.main, 4);
    assert_eq!(k[1][2], Cell::text('q', Tok::Ground, Tok::Ecru));
    assert_eq!(
        k[0][0],
        Cell::Half {
            top: Tok::Ground,
            bottom: Tok::Ecru
        },
        "the frame takes the face's colour"
    );
    assert_eq!(
        mono(&[k[1][2]])[0],
        (
            'q',
            Attr {
                reverse: true,
                ..Attr::default()
            }
        )
    );
    assert_eq!(
        pocket_key(&d.pocket, 4)[2],
        Cell::text('q', Tok::Ground, Tok::Ecru)
    );
    // Lit and on the playhead: the frame is told from the field by lightness (D115 item 4).
    v[PI_VIEW_FLAGS] |= PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
    v[PI_VIEW_STEP] = 4;
    let k = main_key(&draw(&v, 0, &host()).main, 4);
    assert_eq!(
        k[1][0],
        Cell::Side {
            left: Tok::Ochre,
            right: Tok::Ecru
        }
    );
    assert_eq!(
        k[1][0].mono(),
        (
            '█',
            Attr {
                bold: true,
                ..Attr::default()
            }
        )
    );
}

#[test]
fn core_white_while_sounding_fern_through_the_effect_with_dark_neighbours_on_a_lit_face() {
    let mut v = blank();
    let d = draw(&v, 1 << 4, &host());
    let k = main_key(&d.main, 4);
    assert_eq!(k[1][2], Cell::text('q', Tok::Ground, Tok::White));
    assert_eq!(bg(k[1][1]), Tok::Tile, "on a dark face no flank is needed");
    assert_eq!(
        k[1][2].mono(),
        (
            'q',
            Attr {
                reverse: true,
                bold: true,
                ..Attr::default()
            }
        )
    );
    // Through the effect being heard: fern (heard 6, sound 4 in the effects).
    v[PI_VIEW_HEARD] = 6;
    set16(&mut v, PI_VIEW_FX_SOUNDS, 1 << 4);
    let k = main_key(&draw(&v, 1 << 4, &host()).main, 4);
    assert_eq!(bg(k[1][2]), Tok::Fern);
    // Not in the effects: white though one is heard.
    set16(&mut v, PI_VIEW_FX_SOUNDS, 0);
    assert_eq!(
        bg(main_key(&draw(&v, 1 << 4, &host()).main, 4)[1][2]),
        Tok::White
    );
    // On a lit face the two beside it go dark, for Loom's dark line.
    let mut v = blank();
    set16(&mut v, PI_VIEW_FIELD, 1 << 4);
    let d = draw(&v, 1 << 4, &host());
    let k = main_key(&d.main, 4);
    assert_eq!(
        (bg(k[1][1]), bg(k[1][2]), bg(k[1][3])),
        (Tok::Ground, Tok::White, Tok::Ground)
    );
    let p = pocket_key(&d.pocket, 4);
    assert_eq!(
        (bg(p[1]), bg(p[2]), bg(p[3])),
        (Tok::Ground, Tok::White, Tok::Ground)
    );
    // No colour: reverse bold between two cells that are not reversed.
    assert_eq!(
        mono(&k[1][1..4])
            .iter()
            .map(|(_, a)| a.reverse)
            .collect::<Vec<_>>(),
        vec![false, true, false]
    );
}

#[test]
fn the_core_lasts_half_a_step_from_the_fires_counter() {
    let mut c = Cores::default();
    let mut v = blank();
    assert_eq!(c.update(&v, 0), 0, "the first view only sets the counters");
    v[PI_VIEW_FIRES + 4] = 1;
    assert_eq!(c.update(&v, 1000), 1 << 4);
    // 120 bpm: half a step is 62 ms.
    assert_eq!(c.update(&v, 1061), 1 << 4);
    assert_eq!(c.update(&v, 1063), 0);
    // Held to 40 at 300 bpm and 120 at 30.
    set32(&mut v, PI_VIEW_TEMPO, 300_000);
    v[PI_VIEW_FIRES + 4] = 2;
    c.update(&v, 2000);
    assert_eq!((c.update(&v, 2039), c.update(&v, 2040)), (1 << 4, 0));
}

#[test]
fn twill_the_effect_heard_is_hatched_fern_either_side_of_the_legend_and_hides_the_stitch() {
    let mut v = blank();
    v[PI_VIEW_HEARD] = 5; // effect 5: key 5, index 4
    set16(&mut v, PI_VIEW_STITCH, 1 << 4);
    let d = draw(&v, 0, &host());
    let k = main_key(&d.main, 4);
    let tw = Cell::text('╱', Tok::Fern, Tok::Ground);
    assert_eq!((k[1][1], k[1][3]), (tw, tw));
    assert_eq!(
        k[1][3].mono(),
        ('╱', Attr::default()),
        "hatched with no colour too"
    );
    let p = pocket_key(&d.pocket, 4);
    assert_eq!((p[1], p[3]), (tw, tw));
    assert_ne!(main_key(&d.main, 5)[1][1], tw, "only effect n's key");
}

#[test]
fn stitch_another_sound_s_step_is_a_square_dark_on_ecru_ecru_on_dark() {
    let mut v = blank();
    set16(&mut v, PI_VIEW_STITCH, 1 << 4 | 1 << 5);
    set16(&mut v, PI_VIEW_FIELD, 1 << 5);
    let d = draw(&v, 0, &host());
    assert_eq!(
        main_key(&d.main, 4)[1][3],
        Cell::text('▪', Tok::Ecru, Tok::Tile)
    );
    assert_eq!(
        main_key(&d.main, 5)[1][3],
        Cell::text('▪', Tok::Ground, Tok::Ecru)
    );
    assert_eq!(main_key(&d.main, 4)[1][3].mono(), ('▪', Attr::default()));
    assert_eq!(
        main_key(&d.main, 5)[1][3].mono(),
        (
            '▪',
            Attr {
                reverse: true,
                ..Attr::default()
            }
        )
    );
    assert_eq!(
        pocket_key(&d.pocket, 4)[3],
        Cell::text('▪', Tok::Ecru, Tok::Tile)
    );
}

#[test]
fn bar_madder_under_the_chosen_sound_ochre_while_pattern_is_held() {
    let mut v = blank();
    set16(&mut v, PI_VIEW_BAR, 1 << 2);
    let d = draw(&v, 0, &host());
    let k = main_key(&d.main, 2);
    for c in 0..5 {
        assert_eq!(
            k[2][c],
            Cell::Half {
                top: Tok::Tile,
                bottom: Tok::Madder
            }
        );
    }
    assert_eq!(k[2][0].mono(), ('▄', Attr::default()));
    // The pocket size underlines the three between the sides (⚠ D123 item 6).
    let p = pocket_key(&d.pocket, 2);
    assert!(p[1..4].iter().all(|c| matches!(
        c,
        Cell::Text {
            under: Some(Tok::Madder),
            ..
        }
    )));
    assert!(p[1..4].iter().all(|c| c.mono().1.underline));
    set32(&mut v, PI_VIEW_HELD, 1 << PI_KEY_PATTERN);
    set16(&mut v, PI_VIEW_BAR, 1);
    // Since patterns (§21) key 1 here is also the active pattern, whose field flickers: read in
    // the flicker's dark half, where the face is as it was before.
    assert_eq!(
        main_key(&draw_at(&v, 0, &host(), false).main, 0)[2][0],
        Cell::Half {
            top: Tok::Tile,
            bottom: Tok::Ochre
        }
    );
}

#[test]
fn pressed_is_white_with_a_ground_edge() {
    let mut v = blank();
    set32(&mut v, PI_VIEW_HELD, 1 << 4);
    let d = draw(&v, 0, &host());
    let k = main_key(&d.main, 4);
    assert_eq!(k[1][2], Cell::text('q', Tok::Ground, Tok::White));
    assert_eq!(
        k[0][0],
        Cell::Half {
            top: Tok::Ground,
            bottom: Tok::Ground
        }
    );
    assert_eq!(
        k[1][0],
        Cell::Side {
            left: Tok::Ground,
            right: Tok::White
        }
    );
    assert_eq!(
        k[1][2].mono().1,
        Attr {
            reverse: true,
            bold: true,
            ..Attr::default()
        }
    );
    assert_eq!(
        k[0][0].mono().0,
        ' ',
        "with no colour the edge is the dark around a bold face"
    );
}

#[test]
fn source_mark_a_dash_for_a_sample_while_sound_is_held_or_latched() {
    let mut v = blank();
    set16(&mut v, PI_VIEW_SAMPLED, 1 << 4);
    let h = host();
    assert_eq!(
        main_key(&draw(&v, 0, &h).main, 4)[1][1].ch(),
        ' ',
        "not shown unless sound is down"
    );
    set32(&mut v, PI_VIEW_HELD, 1 << PI_KEY_SOUND);
    let d = draw(&v, 0, &h);
    assert_eq!(
        main_key(&d.main, 4)[1][1],
        Cell::text('-', Tok::Ecru, Tok::Tile)
    );
    assert_eq!(pocket_key(&d.pocket, 4)[1].ch(), '-');
    assert_eq!(main_key(&d.main, 4)[1][1].mono(), ('-', Attr::default()));
}

#[test]
fn every_light_differs_from_an_unlit_key_with_no_colour() {
    // D115 item 2: no state told by hue alone. Each light alone, against the unlit key.
    let off = {
        let d = draw(&blank(), 0, &host());
        (
            mono(&main_key(&d.main, 4).concat()),
            mono(&pocket_key(&d.pocket, 4)),
        )
    };
    let mut cases: Vec<(&str, [u8; PI_VIEW_SIZE], u16)> = Vec::new();
    let mut v = blank();
    v[PI_VIEW_FLAGS] |= PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
    v[PI_VIEW_STEP] = 4;
    cases.push(("frame", v, 0));
    let mut v = blank();
    set16(&mut v, PI_VIEW_FIELD, 1 << 4);
    cases.push(("field", v, 0));
    cases.push(("core", blank(), 1 << 4));
    let mut v = blank();
    v[PI_VIEW_HEARD] = 5;
    cases.push(("twill", v, 0));
    let mut v = blank();
    set16(&mut v, PI_VIEW_STITCH, 1 << 4);
    cases.push(("stitch", v, 0));
    let mut v = blank();
    set16(&mut v, PI_VIEW_BAR, 1 << 4);
    cases.push(("bar", v, 0));
    let mut v = blank();
    set32(&mut v, PI_VIEW_HELD, 1 << 4);
    cases.push(("pressed", v, 0));
    let mut v = blank();
    set32(&mut v, PI_VIEW_HELD, 1 << PI_KEY_SOUND);
    set16(&mut v, PI_VIEW_SAMPLED, 1 << 4);
    cases.push(("source mark", v, 0));
    for (name, v, cores) in cases {
        let d = draw(&v, cores, &host());
        assert_ne!(mono(&main_key(&d.main, 4).concat()), off.0, "main: {name}");
        assert_ne!(mono(&pocket_key(&d.pocket, 4)), off.1, "pocket: {name}");
    }
}

#[test]
fn function_keys_idle_pressed_latched_and_lit() {
    let mut v = blank();
    let mut h = host();
    assert_eq!(fn_state(&v, 0, PI_KEY_SOUND), FnState::Idle);
    set32(&mut v, PI_VIEW_HELD, 1 << PI_KEY_SOUND);
    assert_eq!(fn_state(&v, 0, PI_KEY_SOUND), FnState::Pressed);
    assert_eq!(
        fn_state(&v, 1 << PI_KEY_SOUND, PI_KEY_SOUND),
        FnState::Latched
    );
    v[PI_VIEW_FLAGS] |= PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_WRITE;
    assert_eq!(fn_state(&v, 0, PI_KEY_PLAY), FnState::Lit);
    assert_eq!(fn_state(&v, 0, PI_KEY_WRITE), FnState::Lit);
    // Drawn: sound's band madder, fx's fern (D112 item 3), the letter in the face.
    let d = draw(&blank(), 0, &h);
    assert_eq!(
        d.main.at(39, 11),
        Cell::Half {
            top: Tok::Ground,
            bottom: Tok::Madder
        }
    );
    assert_eq!(
        d.main.at(49, 17),
        Cell::Half {
            top: Tok::Ground,
            bottom: Tok::Fern
        }
    );
    assert_eq!(d.main.at(40, 12), Cell::text('7', Tok::Lilac, Tok::Tile));
    assert_eq!(
        bg(d.pocket.at(33, 6)),
        Tok::Fern,
        "the pocket's fx band is fern, not the board's ecru"
    );
    // Latched: its own face, the letter reversed.
    h.view = blank();
    let mut v = blank();
    set32(&mut v, PI_VIEW_HELD, 1 << PI_KEY_SOUND);
    let mut t = pi_term::input::Reader::new();
    for i in t.feed(&pi_term::input::kitty_bytes(
        '7',
        true,
        pi_term::input::Kind::Press,
    )) {
        if let pi_term::input::Input::Key(e) = i {
            h.key(e);
        }
    }
    let d = draw(&v, 0, &h);
    assert_eq!(d.main.at(40, 12), Cell::text('7', Tok::Madder, Tok::Ground));
    assert_eq!(bg(d.main.at(41, 13)), Tok::Madder);
}

#[test]
fn the_display_lists_what_each_key_means_while_a_function_key_is_down() {
    let mut v = blank();
    set32(&mut v, PI_VIEW_HELD, 1 << PI_KEY_SOUND);
    v[PI_VIEW_SEL] = 2;
    let d = draw(&v, 0, &host());
    let text = d.main.plain();
    for name in NAMES {
        assert!(text.contains(name), "{name}");
    }
    assert!(text.contains(" sound "), "the status line's block");
    let mut v = blank();
    set32(&mut v, PI_VIEW_HELD, 1 << PI_KEY_FX);
    let text = draw(&v, 0, &host()).main.plain();
    assert!(text.contains("low sample rate") && text.contains("feedback"));
}

#[test]
fn the_status_line_says_write_the_effect_heard_the_step_and_the_tempo() {
    let mut v = blank();
    v[PI_VIEW_FLAGS] = PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP | PI_VIEW_FLAG_WRITE;
    v[PI_VIEW_STEP] = 12;
    v[PI_VIEW_HEARD] = 3;
    let d = draw(&v, 0, &host());
    let top: String = d.main.plain().lines().next().unwrap().into();
    assert!(
        top.contains("rhythm")
            && top.contains("pattern 1")
            && top.contains(" write ")
            && top.contains(" fx 3 ")
            && top.contains("step 13")
            && top.contains("120 bpm"),
        "{top}"
    );
    let top: String = d.pocket.plain().lines().next().unwrap().into();
    assert!(
        top.contains("write") && top.contains("13") && top.contains("120"),
        "{top}"
    );
}

#[test]
fn the_helper_and_the_sheet_open_over_the_instrument() {
    let mut h = host();
    h.overlay = Overlay::Helper;
    let text = draw(&blank(), 0, &h).main.plain();
    assert!(
        text.contains("1234 qwer asdf zxcv")
            && text.contains("latch")
            && text.contains("esc or ? closes")
    );
    h.overlay = Overlay::Sheet;
    let mut v = blank();
    set16(&mut v, PI_VIEW_SAMPLED, 1);
    set16(&mut v, PI_VIEW_FX_SOUNDS, 0xffff);
    let text = draw(&v, 0, &h).main.plain();
    assert!(
        text.contains("bass drum")
            && text.contains("sample")
            && text.contains("code")
            && text.contains("through fx")
    );
}

/// `:bank` (D141, proposed): the bank's beats, numbered, on the display at both sizes; words only.
#[test]
fn the_bank_s_list_opens_over_the_instrument_at_both_sizes() {
    let mut h = host();
    let menu = pi_term::bank::Bank::compiled().menu();
    h.overlay = Overlay::Bank(menu.clone());
    let d = draw(&blank(), 0, &h);
    for text in [d.main.plain(), d.pocket.plain()] {
        assert!(
            text.contains("the bank") && text.contains("esc closes"),
            "{text}"
        );
        for l in &menu {
            assert!(text.contains(l.as_str()), "{l} not drawn:\n{text}");
        }
    }
}

/// Nine beats, and where each row falls, worked by hand from the sizes: the pocket's list has
/// seven rows under its heading and the colon's `b` seven there and eight at 80 by 24, so the
/// list runs on into a second column; `:bank` at 80 by 24 has 21 rows and keeps one. ⚠ The
/// second column is the build's stand-in (issue 164's list had seven beats and one column).
#[test]
fn a_bank_longer_than_the_display_runs_on_into_a_second_column() {
    let names = ["A", "B", "C", "D", "E", "F", "Backbeat and Fill", "H", "I"];
    let menu: Vec<String> = (1..).zip(names).map(|(n, l)| format!("{n}  {l}")).collect();
    let at = |g: &Grid, y: usize| rows_of(g)[y].trim_end().to_string();

    let mut h = host();
    h.overlay = Overlay::Bank(menu.clone());
    let d = draw(&blank(), 0, &h);
    assert_eq!(at(&d.main, 2), "  1  A");
    assert_eq!(at(&d.main, 10), "  9  I", "one column where they fit");
    // Two columns of 22 from cell 2: the second begins at cell 24.
    let second = |a: &str, b: &str| format!("{a:<24}{b}");
    assert_eq!(at(&d.pocket, 2), second("  1  A", "8  H"));
    assert_eq!(at(&d.pocket, 3), second("  2  B", "9  I"));
    assert_eq!(at(&d.pocket, 8), "  7  Backbeat and Fill");

    let mut h = colon("b", true);
    h.menu.bank = menu;
    let d = draw(&blank(), 0, &h);
    // 80 by 24: the row of words, then eight rows; columns of 38 from cell 2, a space before each.
    let first = format!("{:<41}{}", "   1  A", "9  I");
    assert_eq!(at(&d.main, 3), first);
    assert_eq!(at(&d.main, 10), "   8  H");
    // 48 by 10: seven rows; columns of 23 from cell 1.
    let first = format!("{:<25}{}", "  1  A", "8  H");
    assert_eq!(at(&d.pocket, 2), first);
    assert_eq!(at(&d.pocket, 8), "  7  Backbeat and Fill");
}

#[test]
fn colour_is_truecolour_and_no_colour_sends_no_colour() {
    let d = draw(&blank(), 0, &host());
    let colour = Painter::new(false).paint(d.main);
    assert!(colour.contains("48;2;20;19;31"), "ground as truecolour");
    let d = draw(&blank(), 0, &host());
    let plain = Painter::new(true).paint(d.main);
    assert!(
        !plain.contains("38;2") && !plain.contains("48;2") && !plain.contains("58;2"),
        "no colour at all"
    );
    // Only what changed is sent the second time.
    let mut p = Painter::new(false);
    p.paint(draw(&blank(), 0, &host()).main);
    assert_eq!(p.paint(draw(&blank(), 0, &host()).main), "\x1b[0m");
}

// ---- patterns: ENGINE.md §21, docs/WORKFLOW.md (issue 143) ----

/// Playing, step 6 under the playhead, effect 6 heard, and the view's pattern bytes: pattern 3
/// plays, second in the chain 1 3, pattern 5 waits; patterns 1, 2 and 6 are used. With pattern
/// held the core lights field (used), stitch (the next chain, which waits) and bar (pattern 3).
fn patterns_view(held: bool) -> [u8; PI_VIEW_SIZE] {
    let mut v = blank();
    v[PI_VIEW_FLAGS] |= PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
    v[PI_VIEW_STEP] = 5;
    v[PI_VIEW_HEARD] = 6;
    set16(&mut v, PI_VIEW_FX_SOUNDS, 0xffff);
    v[PI_VIEW_PATTERN] = 2;
    v[PI_VIEW_POS] = 1;
    v[PI_VIEW_CHAIN_LEN] = 2;
    v[PI_VIEW_CHAIN] = 2 << 4; // entries 0 and 2
    v[PI_VIEW_NEXT_LEN] = 1;
    v[PI_VIEW_NEXT] = 4;
    set16(&mut v, PI_VIEW_USED, 0b10_0011);
    if held {
        set32(&mut v, PI_VIEW_HELD, 1 << PI_KEY_PATTERN);
        v[PI_VIEW_FLAGS] &= !PI_VIEW_FLAG_SOUNDS;
        set16(&mut v, PI_VIEW_FIELD, 0b10_0011);
        set16(&mut v, PI_VIEW_STITCH, 1 << 4);
        set16(&mut v, PI_VIEW_BAR, 1 << 2);
    }
    v
}

#[test]
fn pattern_held_draws_no_frame_core_or_twill_on_either_screen() {
    let v = patterns_view(true);
    let cores = 1 << 5 | 1 << 1;
    for flicker in [true, false] {
        let d = draw_at(&v, cores, &host(), flicker);
        // Key 6 is under the playhead, sounding, and its effect is heard: none of it shows.
        let k = main_key(&d.main, 5);
        assert_eq!(
            k[0][0],
            Cell::Half {
                top: Tok::Ground,
                bottom: Tok::Ecru
            },
            "no ochre frame: the frame is the face (used: lit)"
        );
        assert_eq!(k[1][2], Cell::text('w', Tok::Ground, Tok::Ecru), "no core");
        assert!(k[1].iter().all(|c| c.ch() != '╱'), "no twill");
        let p = pocket_key(&d.pocket, 5);
        assert_eq!((bg(p[0]), bg(p[2])), (Tok::Ecru, Tok::Ecru));
        assert!(p.iter().all(|c| c.ch() != '╱'));
        // Key 2 sounds and is used: lit, no core.
        assert_eq!(
            main_key(&d.main, 1)[1][2],
            Cell::text('2', Tok::Ground, Tok::Ecru)
        );
        // Unused and not active: dark.
        assert_eq!(
            main_key(&d.main, 3)[1][2],
            Cell::text('4', Tok::Ecru, Tok::Tile)
        );
        // No colour: key 6 reads as a lit field (reverse, not bold), with no bold frame.
        let m = mono(&main_key(&d.main, 5).concat());
        assert!(
            m.iter().all(|(_, a)| !a.bold),
            "no ochre (bold) anywhere on key 6: {m:?}"
        );
        assert_eq!(
            m[7],
            (
                'w',
                Attr {
                    reverse: true,
                    ..Attr::default()
                }
            )
        );
    }
    // The same view with pattern let go shows them all again: the frame, the core, the twill.
    let d = draw(&patterns_view(false), cores, &host());
    let k = main_key(&d.main, 5);
    assert_eq!(
        k[0][0],
        Cell::Half {
            top: Tok::Ground,
            bottom: Tok::Ochre
        }
    );
    assert_eq!(k[1][1], Cell::text('╱', Tok::Fern, Tok::Ground));
    assert_eq!(
        bg(main_key(&d.main, 1)[1][2]),
        Tok::Fern,
        "the core, through the effect"
    );
}

#[test]
fn pattern_held_the_used_are_lit_the_chain_stitched_the_active_barred_and_flickering() {
    let v = patterns_view(true);
    let lit = draw_at(&v, 0, &host(), true);
    let dark = draw_at(&v, 0, &host(), false);
    for d in [&lit, &dark] {
        // Used: patterns 1, 2 and 6, steady in both halves.
        for n in [0, 1, 5] {
            assert_eq!(
                bg(main_key(&d.main, n)[1][2]),
                Tok::Ecru,
                "pattern {} used",
                n + 1
            );
            assert_eq!(bg(pocket_key(&d.pocket, n)[2]), Tok::Ecru);
        }
        // The next chain (pattern 5) stitched; the bar ochre under pattern 3.
        assert_eq!(
            main_key(&d.main, 4)[1][3],
            Cell::text('▪', Tok::Ecru, Tok::Tile)
        );
        assert_eq!(
            pocket_key(&d.pocket, 4)[3],
            Cell::text('▪', Tok::Ecru, Tok::Tile)
        );
        assert_eq!(main_key(&d.main, 2)[2][0].ch(), '▀');
        assert!(matches!(
            main_key(&d.main, 2)[2][0],
            Cell::Half {
                bottom: Tok::Ochre,
                ..
            }
        ));
        assert!(pocket_key(&d.pocket, 2)[1..4].iter().all(|c| matches!(
            c,
            Cell::Text {
                under: Some(Tok::Ochre),
                ..
            }
        )));
    }
    // Pattern 3 is empty and active: it flickers, lit then dark (⚠ open (empty flicker)'s default).
    assert_eq!(
        main_key(&lit.main, 2)[1][2],
        Cell::text('3', Tok::Ground, Tok::Ecru)
    );
    assert_eq!(
        main_key(&dark.main, 2)[1][2],
        Cell::text('3', Tok::Ecru, Tok::Tile)
    );
    assert_eq!(bg(pocket_key(&lit.pocket, 2)[2]), Tok::Ecru);
    assert_eq!(bg(pocket_key(&dark.pocket, 2)[2]), Tok::Tile);
    // With no colour the two halves differ: reverse, then not; the bar under it in both.
    let (ml, md) = (
        mono(&main_key(&lit.main, 2).concat()),
        mono(&main_key(&dark.main, 2).concat()),
    );
    assert_ne!(ml, md);
    assert_eq!((ml[7].1.reverse, md[7].1.reverse), (true, false));
    assert_eq!(
        md[10],
        (
            '▄',
            Attr {
                bold: true,
                ..Attr::default()
            }
        ),
        "the bar, ochre, is bold"
    );
    let (pl, pd) = (
        mono(&pocket_key(&lit.pocket, 2)),
        mono(&pocket_key(&dark.pocket, 2)),
    );
    assert_eq!((pl[2].1.reverse, pd[2].1.reverse), (true, false));
    assert!(pd[1..4].iter().all(|(_, a)| a.underline));
    // A used active pattern flickers too: dark in the dark half though the core lit its field.
    let mut v = patterns_view(true);
    v[PI_VIEW_PATTERN] = 0;
    assert_eq!(
        bg(main_key(&draw_at(&v, 0, &host(), false).main, 0)[1][2]),
        Tok::Tile
    );
    assert_eq!(
        bg(main_key(&draw_at(&v, 0, &host(), true).main, 0)[1][2]),
        Tok::Ecru
    );
}

#[test]
fn pattern_latched_by_this_host_shows_the_patterns_as_held_does() {
    // The view's held bit off (as between a tap and the engine's next block); the host's latch on.
    let mut v = patterns_view(true);
    set32(&mut v, PI_VIEW_HELD, 0);
    let mut h = Host::new(Mode::Tap);
    h.view = v;
    let mut r = pi_term::input::Reader::new();
    for i in r.feed(b"8") {
        if let pi_term::input::Input::Key(e) = i {
            h.key(e);
        }
    }
    assert!(h.is_latched(PI_KEY_PATTERN));
    let d = draw_at(&v, 1 << 5, &h, false);
    assert_eq!(
        main_key(&d.main, 5)[0][0],
        Cell::Half {
            top: Tok::Ground,
            bottom: Tok::Ecru
        },
        "no frame"
    );
    assert_eq!(
        main_key(&d.main, 2)[1][2],
        Cell::text('3', Tok::Ecru, Tok::Tile),
        "the flicker's dark half"
    );
    assert!(
        !d.main.plain().contains("pattern 16"),
        "no list over the steps (D222)"
    );
}

#[test]
fn the_flicker_is_a_quarter_second_lit_and_a_quarter_dark_and_still_with_reduced_motion() {
    assert!(flicker_lit(0, false) && flicker_lit(249, false));
    assert!(!flicker_lit(250, false) && !flicker_lit(499, false));
    assert!(flicker_lit(500, false));
    assert!(
        (0..2000).step_by(50).all(|t| flicker_lit(t, true)),
        "nothing flashes with reduced motion"
    );
}

#[test]
fn the_status_line_says_the_pattern_its_place_in_the_chain_and_the_one_waiting() {
    let mut v = blank();
    let top = |v: &[u8; PI_VIEW_SIZE]| -> (String, String) {
        let d = draw(v, 0, &host());
        (
            d.main.plain().lines().next().unwrap().into(),
            d.pocket.plain().lines().next().unwrap().into(),
        )
    };
    let (m, p) = top(&v);
    assert!(
        m.contains("rhythm  pattern 1 ") && !m.contains('/') && !m.contains('→'),
        "{m}"
    );
    assert!(p.contains("rhythm pattern 1 "), "{p}");
    // Pattern 3, second of a chain of four, pattern 5 waiting.
    v[PI_VIEW_PATTERN] = 2;
    v[PI_VIEW_POS] = 1;
    v[PI_VIEW_CHAIN_LEN] = 4;
    v[PI_VIEW_NEXT_LEN] = 2;
    v[PI_VIEW_NEXT] = 4 | 6 << 4;
    let (m, p) = top(&v);
    assert!(m.contains("rhythm  pattern 3 2/4 → 5 "), "{m}");
    assert!(p.contains("rhythm pattern 3 2/4 → 5 "), "{p}");
    // The pocket size beside write, an effect and a long tempo keeps what fits: the pattern first.
    v[PI_VIEW_FLAGS] |= PI_VIEW_FLAG_WRITE | PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
    v[PI_VIEW_STEP] = 12;
    v[PI_VIEW_HEARD] = 14;
    let (m, p) = top(&v);
    assert!(
        m.contains("pattern 3 2/4 → 5") && m.contains(" fx 14 ") && m.contains(" write "),
        "{m}"
    );
    assert!(
        p.contains("rhythm pattern 3 ")
            && p.contains(" write ")
            && p.contains(" fx 14 ")
            && p.contains("13"),
        "{p}"
    );
    // With no colour the words are the same characters (the status line is lettering).
    let d = draw(&v, 0, &host());
    assert!(
        d.main
            .plain_mono()
            .lines()
            .next()
            .unwrap()
            .contains("pattern 3 2/4 → 5")
    );
}

/// Write down, then pattern: the copy as it always was, which begins no state (D222). Pattern by itself
/// lists nothing: the line and the keys are the patterns, and the step marks stay in sight.
fn chord(mode: Mode, v: [u8; PI_VIEW_SIZE]) -> Host {
    let mut h = Host::new(mode);
    h.view = v;
    let bytes: &[u8] = match mode {
        Mode::Hold => b"\x1b[112u\x1b[56u",
        Mode::Tap => b"P8",
    };
    for i in pi_term::input::Reader::new().feed(bytes) {
        if let pi_term::input::Input::Key(e) = i {
            h.key(e);
        }
    }
    assert_eq!(h.picking(), None);
    h
}

#[test]
fn while_pattern_is_held_with_write_the_display_lists_the_sixteen_by_their_keys() {
    let v = patterns_view(true);
    let d = draw(&v, 0, &chord(Mode::Hold, v));
    let text = d.main.plain();
    for n in 1..=16 {
        assert!(text.contains(&format!("pattern {n}")), "pattern {n}");
    }
    // The chain that waits is the chain line's, not spelled a second time (D217).
    let line: String = (13..24).map(|x| d.main.at(x, 10).ch()).collect();
    assert_eq!(line, " 5   +   · ");
    // Each by its key, the marks as words under the name: in the display's rows 2 to 9.
    let row = |y: usize| -> String { (0..80).map(|x| d.main.at(x, y).ch()).collect() };
    assert!(
        row(2).contains("1 pattern 1")
            && row(2).contains("3 pattern 3")
            && row(2).contains("4 pattern 4"),
        "{}",
        row(2)
    );
    let marks = row(3);
    assert!(
        marks.contains("used chain"),
        "pattern 1: used and in the chain: {marks}"
    );
    assert_eq!(
        marks.matches("used").count(),
        2,
        "patterns 1 and 2: {marks}"
    );
    assert!(
        marks.contains("chain") && !marks.contains("next"),
        "{marks}"
    );
    assert!(
        row(5).contains("next") && row(5).contains("used"),
        "pattern 5 waits, 6 is used: {}",
        row(5)
    );
    // The playing one: its key lit in ochre (reverse and bold with no colour), its name underlined.
    let x = 1 + 2 * 19 + 1; // the third column's cap: pattern 3, on key 3
    assert_eq!(d.main.at(x, 2), Cell::text('3', Tok::Ground, Tok::Ochre));
    assert_eq!(
        d.main.at(x, 2).mono().1,
        Attr {
            reverse: true,
            bold: true,
            ..Attr::default()
        }
    );
    assert!(matches!(
        d.main.at(x + 2, 2),
        Cell::Text {
            ch: 'p',
            under: Some(Tok::Ochre),
            ..
        }
    ));
    assert!(d.main.at(x + 2, 2).mono().1.underline);
    let y = (0..80).find(|&x| d.main.at(x, 2).ch() == '1').unwrap();
    assert_eq!(
        d.main.at(y, 2).mono().1,
        Attr::default(),
        "another key's cap is plain"
    );
    // The pocket size: the marks' row says the pattern, the chain and the next; no playhead.
    let p = d.pocket.plain();
    let line = p.lines().nth(1).unwrap();
    assert!(line.contains("pattern 3  chain 1 3  next 5"), "{line}");
    assert!(!line.contains('█'), "no playhead mark: {line}");
    // Function held names the pattern its clear empties.
    let mut f = blank();
    f[PI_VIEW_PATTERN] = 6;
    set32(&mut f, PI_VIEW_HELD, 1 << PI_KEY_FUNCTION);
    assert!(
        draw(&f, 0, &host())
            .main
            .plain()
            .contains("clears pattern 7")
    );
}

#[test]
fn the_footer_says_where_the_copy_of_write_and_pattern_goes() {
    let v = patterns_view(true);
    for mode in [Mode::Hold, Mode::Tap] {
        let g = draw(&v, 0, &chord(mode, v)).main.plain();
        let foot = g.lines().nth(23).unwrap();
        assert!(
            foot.contains("  1…v copy there  esc let go  ? help"),
            "{foot}"
        );
        assert_eq!(foot.trim_end().ends_with("tap"), mode == Mode::Tap);
    }
}

// ---- the colon's list: D155 item 3, D157 items 7 to 13 (issue 204; D157 proposed, O45) ----

use pi_term::host::{MenuInfo, menu_info};
use pi_term::settings::{Args, Config, Env, resolve};

fn rows_of(g: &Grid) -> Vec<String> {
    g.plain().lines().map(str::to_string).collect()
}

/// A host with the line open on `typed`, and what main.rs gives the list.
fn colon(typed: &str, from_menu: bool) -> Host {
    let mut h = host();
    let s = resolve(&Args::default(), &Config::default(), &Env::truecolour());
    h.menu = menu_info(
        &s,
        Mode::Hold,
        "this terminal reports key-up",
        Some(("/c/pocket-instruments/config.toml", true)),
        from_menu,
        pi_term::bank::Bank::compiled().menu(),
    );
    h.overlay = Overlay::Command(typed.into());
    h
}

const TITLES: [&str; 8] = [
    "playing it",
    "keys",
    "beat",
    "sounds",
    "settings",
    "copy this beat's link",
    "two videos of a PO-12",
    "back to the instruments",
];

/// The list takes the display's rows at 80 by 24 (1 to 10) with the keys lit under it, and the
/// eight display rows at 48 by 10; the line stays on the footer (D157 items 7 and 13).
#[test]
fn the_colon_s_list_is_drawn_in_the_display_with_the_keys_lit_at_both_sizes() {
    let h = colon("", true);
    let d = draw(&blank(), 0, &h);
    let main = rows_of(&d.main);
    for (i, (letter, title)) in "pkbstlvq".chars().zip(TITLES).enumerate() {
        let r = &main[2 + i];
        assert!(
            r.starts_with(&format!("  {letter}  {title}")),
            "main row {}: {r}",
            2 + i
        );
        let p = &rows_of(&d.pocket)[1 + i];
        assert!(
            p.starts_with(&format!(" {letter}  {title}")),
            "pocket row {}: {p}",
            1 + i
        );
    }
    assert!(
        main[1].contains("the menu") && main[1].contains("esc closes"),
        "{}",
        main[1]
    );
    for r in &main[11..23] {
        assert!(
            !TITLES.iter().any(|t| r.contains(t)),
            "the list stays in the display: {r}"
        );
    }
    assert_eq!(
        main_key(&d.main, 4)[1][2],
        Cell::text('q', Tok::Ecru, Tok::Tile),
        "the keys are drawn under the list"
    );
    assert_eq!(
        d.main.at(1, 23),
        Cell::text(':', Tok::Ecru, Tok::Ground),
        "the line on the footer, as today"
    );
    assert_eq!(
        d.main.at(2, 23),
        Cell::text(' ', Tok::Ground, Tok::Ecru),
        "and its cursor"
    );
    assert_eq!(
        d.pocket.at(1, 9),
        Cell::text(':', Tok::Ecru, Tok::Ground),
        "the pocket's line on its last row"
    );
    // The row's letter is a key's legend, on tile, as the sounds sheet draws a key.
    assert_eq!(d.main.at(2, 2), Cell::text('p', Tok::Ecru, Tok::Tile));
}

/// Each letter typed first shows its row, at both sizes; typed on, the list again.
#[test]
fn each_letter_shows_its_row_at_both_sizes() {
    let bank = pi_term::bank::Bank::compiled().menu();
    let says: [(char, &[&str]); 8] = [
        ('p', &["playing it", "7+key chooses a sound", "space plays"]),
        ('k', &["the keys", "1234 qwer asdf zxcv", "esc or ? closes"]),
        ('b', &["beat", ":w", ":e <file>", ":new"]),
        ('s', &["the sounds", "bass drum"]),
        ('t', &["settings", "off (C)", "keys", "colour", "config"]),
        ('l', &["copy this beat's link", "enter"]),
        ('v', &["two videos of a PO-12", "Ricky Tinez", "XNB"]),
        ('q', &["back to the instruments", "enter"]),
    ];
    for (c, words) in says {
        let d = draw(&blank(), 0, &colon(&c.to_string(), true));
        for (size, g) in [("main", &d.main), ("pocket", &d.pocket)] {
            let text = g.plain();
            for w in words {
                assert!(text.contains(w), "{c} at {size}: no {w:?}\n{text}");
            }
            if c == 'b' {
                for l in &bank {
                    assert!(
                        text.contains(l.as_str()),
                        "{c} at {size}: {l} not drawn\n{text}"
                    );
                }
            }
            for (l, t) in "pkbstlvq".chars().zip(TITLES).filter(|&(l, _)| l != c) {
                assert!(
                    !text.contains(&format!("{l}  {t}")),
                    "{c} at {size}: the list is gone\n{text}"
                );
            }
        }
        if !matches!(c, 'k') {
            assert_eq!(
                main_key(&d.main, 4)[1][2],
                Cell::text('q', Tok::Ecru, Tok::Tile),
                "{c}: the keys stay lit at 80 by 24"
            );
        }
    }
    let d = draw(&blank(), 0, &colon("bank 3", true));
    assert!(
        d.main.plain().contains("the menu"),
        "typed on, the list again"
    );
}

/// `v` holds R53's two addresses and their makers, and the line that neither is ours.
#[test]
fn v_holds_r53_s_two_addresses_and_makers_and_the_line() {
    let d = draw(&blank(), 0, &colon("v", true));
    for g in [&d.main, &d.pocket] {
        let text = g.plain();
        for w in [
            "Ricky Tinez, 2018",
            "https://www.youtube.com/watch?v=nlD7HYoXkLE",
            "XNB, 2022",
            "https://www.youtube.com/watch?v=suClJvy4rX0",
        ] {
            assert!(
                rows_of(g)
                    .iter()
                    .any(|r| r.trim() == w || r.trim_start().starts_with(w)),
                "{w} on a row of its own:\n{text}"
            );
        }
        let joined = rows_of(g)
            .iter()
            .map(|r| r.trim())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            joined.contains("other people's videos of Teenage Engineering's instrument"),
            "{joined}"
        );
        assert!(joined.contains("not affiliated with either"), "{joined}");
    }
}

/// `t` says what is in force and where each came from, as the launcher does (D125 item 4),
/// and the config file's path; a setting is still changed in the file (D125 item 5).
#[test]
fn t_names_each_setting_s_source_as_the_launcher_does() {
    let file = Config {
        audio: Some(pi_term::audio::Backend::None),
        ..Config::default()
    };
    let s = resolve(
        &pi_term::settings::parse_args(&["--reduced-motion".to_string()]).unwrap(),
        &file,
        &Env {
            no_color: true,
            ..Env::truecolour()
        },
    );
    let mut h = host();
    h.menu = menu_info(
        &s,
        Mode::Hold,
        "this terminal reports key-up",
        Some(("/c/pocket-instruments/config.toml", false)),
        true,
        vec![],
    );
    h.overlay = Overlay::Command("t".into());
    let d = draw(&blank(), 0, &h);
    let main = d.main.plain();
    for (name, value, from) in [
        ("keys", "hold (this terminal reports key-up)", "default"),
        ("sound", "none, silent", "config"),
        ("colour", "off", "NO_COLOR"),
        ("motion", "reduced", "option"),
    ] {
        let line = main
            .lines()
            .find(|l| l.trim_start().starts_with(name))
            .unwrap_or_else(|| panic!("no {name}:\n{main}"));
        assert!(
            line.contains(value) && line.trim_end().ends_with(from),
            "{line}"
        );
    }
    assert!(
        main.contains("/c/pocket-instruments/config.toml not there"),
        "{main}"
    );
    assert!(
        main.contains("changed in that file or on the command line"),
        "{main}"
    );
    let pocket = d.pocket.plain();
    for w in [
        "keys",
        "hold",
        "default",
        "sound",
        "config",
        "colour",
        "NO_COLOR",
        "motion",
        "option",
        "config.toml",
    ] {
        assert!(pocket.contains(w), "pocket: no {w}\n{pocket}");
    }
    // The same words the launcher shows for the same settings.
    let i = pi_term::menu::Intro {
        settings: &s,
        mode: Mode::Hold,
        why: "this terminal reports key-up",
        config: None,
        note: None,
        version: "0",
        help: "",
    };
    let launcher = pi_term::menu::intro_screen(&pi_term::menu::Menu::default(), &i).plain();
    for (name, value, from) in &h.menu.settings {
        let line = format!("{name:<8}{value}  {from}");
        assert!(
            launcher.contains(&line),
            "the launcher says {line:?}:\n{launcher}"
        );
    }
}

/// `q`'s words by how the instrument was started: back to the instruments from the menu,
/// quit when `pocket-instruments rhythm` started it (D157 item 8).
#[test]
fn q_s_words_by_how_the_instrument_was_started() {
    for (from_menu, word, not) in [
        (true, "back to the instruments", "quit"),
        (false, "quit", "back to the instruments"),
    ] {
        for typed in ["", "q"] {
            let d = draw(&blank(), 0, &colon(typed, from_menu));
            for g in [&d.main, &d.pocket] {
                let text = g.plain();
                let row = text
                    .lines()
                    .find(|l| l.trim_start().starts_with("q  "))
                    .unwrap_or_else(|| panic!("no q row:\n{text}"));
                assert!(
                    row.contains(word) && !row.contains(not),
                    "{from_menu} {typed:?}: {row}"
                );
            }
        }
    }
    let _ = MenuInfo::default();
}

/// No colour (`NO_COLOR`): the list and each row in normal, bold and reverse only, the words
/// whole (D115 item 5).
#[test]
fn with_no_colour_the_list_is_normal_bold_and_reverse_only() {
    for typed in ["", "p", "b", "t", "l", "v", "q", "k", "s"] {
        let d = draw(&blank(), 0, &colon(typed, true));
        for g in [d.main, d.pocket] {
            // The display's rows (1 to 10 at 80 by 24; 1 to 8 in the pocket, 1 to 22 for k's
            // helper) are words only: every character survives no colour.
            let rows = if typed == "k" && g.h == 24 {
                22
            } else if g.h == 24 {
                10
            } else {
                8
            };
            let (plain, mono) = (g.plain(), g.plain_mono());
            for (a, b) in plain.lines().zip(mono.lines()).skip(1).take(rows) {
                assert_eq!(a, b, "{typed:?}: the words survive no colour");
            }
            let sent = Painter::new(true).paint(g);
            assert!(
                !sent.contains("38;2") && !sent.contains("48;2") && !sent.contains("58;2"),
                "{typed:?}: no colour at all"
            );
            assert!(
                !sent.contains("\x1b[4m") && !sent.contains(";4m") && !sent.contains(";4;"),
                "{typed:?}: no underline"
            );
        }
    }
    let d = draw(&blank(), 0, &colon("", true));
    assert!(d.main.at(2, 1).mono().1.bold, "the heading is bold");
    assert!(d.main.at(2, 23).mono().1.reverse, "the cursor is reversed");
}

#[test]
fn the_t_row_says_why_colour_is_off_at_both_sizes() {
    // D166 item 5: the same words as the launcher, whole at 80 by 24 and at 48 by 10.
    let e = Env {
        no_color: false,
        term: Some("xterm-256color".into()),
        colorterm: None,
    };
    let s = resolve(&Args::default(), &Config::default(), &e);
    let mut h = host();
    h.menu = menu_info(
        &s,
        Mode::Hold,
        "this terminal reports key-up",
        None,
        true,
        vec![],
    );
    h.overlay = Overlay::Command("t".into());
    let d = draw(&blank(), 0, &h);
    for (size, text) in [("main", d.main.plain()), ("pocket", d.pocket.plain())] {
        let line = text
            .lines()
            .find(|l| l.trim_start().starts_with("colour"))
            .unwrap_or_else(|| panic!("{size}: no colour row\n{text}"));
        assert!(
            line.contains("off  no COLORTERM; --color forces it"),
            "{size}: {line}"
        );
    }
}

// ---- The weave's stepped twin (D167 ruling 4; docs/TERMINAL.md, "The weave") ----

/// The main screen with the weave's cells given; the weave sits at (1, 1), two rows a line.
fn draw_weave(cells: &[(usize, usize, u8)]) -> Grid {
    let v = blank();
    let mut weave = [0u8; PI_WEAVE_CELLS];
    for &(x, y, c) in cells {
        weave[y * PI_WEAVE_W + x] = c;
    }
    let h = host();
    main_screen(&Scene {
        view: &v,
        weave: &weave,
        cores: 0,
        flicker: true,
        host: &h,
        message: None,
        pattern: None,
    })
}

// §16's values, as `core/include/pi_engine.h` numbers them.
const TILE: u8 = 5;
const MADDER: u8 = 6;
const ECRU: u8 = 2;
const DARK_DRUMS: u8 = 9;
const LIGHT_DRUMS: u8 = 13;
const FADE1_DRUMS: u8 = 17;
const GREY_DRUMS: u8 = 25;
const BEATLINE: u8 = 29;
const WARP: u8 = 30;
const SHED: u8 = 31;

#[test]
fn weave_a_cell_is_the_cores_colour_over_and_under_included() {
    let g = draw_weave(&[
        (0, 0, MADDER | PI_WEAVE_OVER),
        (0, 1, GREY_DRUMS | PI_WEAVE_UNDER),
    ]);
    assert_eq!(
        g.at(1, 1),
        Cell::Half {
            top: Tok::Weave(MADDER | PI_WEAVE_OVER),
            bottom: Tok::Weave(GREY_DRUMS | PI_WEAVE_UNDER)
        }
    );
    for v in [
        MADDER | PI_WEAVE_OVER,
        GREY_DRUMS | PI_WEAVE_UNDER,
        BEATLINE,
        WARP,
        SHED,
    ] {
        let c = weave_rgb(v);
        assert_eq!(
            Tok::Weave(v).rgb(),
            ((c >> 16) as u8, (c >> 8) as u8, c as u8)
        );
    }
    // The beater's line is not a metal note's ochre, nor the warp the tile (the stand-in's
    // two confusions).
    assert_ne!(Tok::Weave(BEATLINE).rgb(), Tok::Ochre.rgb());
    assert_ne!(Tok::Weave(WARP).rgb(), Tok::Tile.rgb());
    // A value of 0 is the display; the 16 rows fill 8 lines and the ninth is not the weave's.
    assert_eq!(
        g.at(2, 1),
        Cell::Half {
            top: Tok::Display,
            bottom: Tok::Display
        }
    );
    assert_eq!(g.at(1, 8), {
        let g = draw_weave(&[]);
        g.at(1, 8)
    });
}

#[test]
fn weave_the_hatch_is_a_fern_slash_on_the_louder_of_its_two_cells() {
    // Effect 2 on the snare's row (y 14) over a kick note (y 15); then over the tile alone.
    let hatch = TILE | PI_WEAVE_UNDER | PI_WEAVE_HATCH;
    let g = draw_weave(&[
        (3, 14, hatch),
        (3, 15, MADDER | PI_WEAVE_OVER),
        (4, 14, hatch),
        (4, 15, TILE | PI_WEAVE_OVER),
        (5, 1, hatch), // the hatched cell below its pair
        (5, 0, GREY_DRUMS),
    ]);
    assert_eq!(
        g.at(4, 8),
        Cell::text('╱', Tok::Fern, Tok::Weave(MADDER | PI_WEAVE_OVER)),
        "the kick note keeps its colour under the hatch"
    );
    assert_eq!(
        g.at(5, 8),
        Cell::text('╱', Tok::Fern, Tok::Weave(TILE | PI_WEAVE_UNDER)),
        "a tie: the hatched cell's own colour"
    );
    assert_eq!(
        g.at(6, 1),
        Cell::text('╱', Tok::Fern, Tok::Weave(GREY_DRUMS)),
        "a grey mark is louder than the tile"
    );
    // With no colour the slash is there on any ground; reversed where its ground stands out.
    assert_eq!(
        g.at(4, 8).mono(),
        (
            '╱',
            Attr {
                reverse: true,
                ..Attr::default()
            }
        )
    );
    assert_eq!(g.at(5, 8).mono(), ('╱', Attr::default()));
    assert_eq!(g.at(6, 1).mono(), ('╱', Attr::default()));
}

#[test]
fn weave_with_no_colour_a_note_is_a_half_block_and_a_faint_cell_a_quadrant() {
    // Column by column: top and bottom cells, and the character each pair draws.
    let pairs = [
        (MADDER, TILE, '▀'),           // a new note over the cloth
        (TILE, FADE1_DRUMS, '▄'),      // its first fade still stands out
        (DARK_DRUMS, MADDER, '█'),     // a note in the band, one on the ring
        (GREY_DRUMS, TILE, '▘'),       // a grey mark
        (TILE, GREY_DRUMS, '▗'),       //
        (GREY_DRUMS, GREY_DRUMS, '▚'), // two
        (ECRU, LIGHT_DRUMS, '▜'),      // the heart, and a note in it (the lens)
        (BEATLINE, MADDER, '▙'),       // the beater's line, and a note on the beater
        (WARP, WARP, ' '),             // the warp is ground
        (SHED, WARP, '▘'),             // the shed above an unset thread
        (0, 0, ' '),                   // nothing
    ];
    let cells: Vec<_> = pairs
        .iter()
        .enumerate()
        .flat_map(|(x, &(t, b, _))| [(x, 4, t | PI_WEAVE_OVER), (x, 5, b | PI_WEAVE_UNDER)])
        .collect();
    let g = draw_weave(&cells);
    for (x, &(t, b, ch)) in pairs.iter().enumerate() {
        assert_eq!(
            g.at(1 + x, 3).mono(),
            (ch, Attr::default()),
            "values {t} over {b}"
        );
    }
}
