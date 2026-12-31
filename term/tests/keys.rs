//! Every key of the shared map, in hold and in tap, from the bytes a terminal sends
//! (docs/TERMINAL.md, "The keys"; D113, D119 items 3 and 5, D122 item 2).
//!
//! SPDX-License-Identifier: MIT
use pi_term::ffi::*;
use pi_term::host::{Action, Host, KEYMAP, Mode, Overlay};
use pi_term::input::{Input, Key, Kind, Reader, kitty_bytes};

fn down(k: u8) -> Cmd {
    Cmd::new(PI_CMD_KEY_DOWN, k, 0, 0)
}
fn up(k: u8) -> Cmd {
    Cmd::new(PI_CMD_KEY_UP, k, 0, 0)
}

/// A view as `pi_init` leaves it, enough for the shortcuts: tempo 120, volume 16, sliders mid.
fn fresh_view() -> [u8; PI_VIEW_SIZE] {
    let mut e = Engine::new(48000, 1);
    let mut ev = [Event::default(); 8];
    e.process(1, &[], &mut ev, None, PI_AUDIO_NONE);
    e.view()
}

struct T {
    host: Host,
    reader: Reader,
}

impl T {
    fn new(mode: Mode) -> T {
        let mut host = Host::new(mode);
        host.view = fresh_view();
        T {
            host,
            reader: Reader::new(),
        }
    }
    fn bytes(&mut self, b: &[u8]) -> Vec<Cmd> {
        for i in self.reader.feed(b) {
            match i {
                Input::Key(e) => self.host.key(e),
                Input::FocusOut => self.host.focus_lost(),
                _ => {}
            }
        }
        self.host.take_cmds()
    }
    fn press(&mut self, c: char) -> Vec<Cmd> {
        self.bytes(&kitty_bytes(c, false, Kind::Press))
    }
    fn release(&mut self, c: char) -> Vec<Cmd> {
        self.bytes(&kitty_bytes(c, false, Kind::Release))
    }
    fn shift(&mut self, c: char) -> Vec<Cmd> {
        let mut v = self.bytes(&kitty_bytes(c, true, Kind::Press));
        v.extend(self.bytes(&kitty_bytes(c, true, Kind::Release)));
        v
    }
    fn tap(&mut self, c: char) -> Vec<Cmd> {
        self.bytes(c.to_string().as_bytes())
    }
}

// ---- reading the bytes ----

#[test]
fn the_kitty_protocol_reads_press_repeat_release_shift_and_the_key_s_place() {
    let mut r = Reader::new();
    // As foot sent them (R78).
    let got =
        r.feed(b"\x1b[113;1:1;113u\x1b[113;1:3u\x1b[55:38;2:1;38u\x1b[57441;2:1u\x1b[113;1:2u");
    let keys: Vec<_> = got
        .iter()
        .map(|i| match i {
            Input::Key(k) => (k.key, k.shift, k.kind, k.text),
            _ => panic!(),
        })
        .collect();
    assert_eq!(keys[0], (Key::Char('q'), false, Kind::Press, Some('q')));
    assert_eq!(keys[1], (Key::Char('q'), false, Kind::Release, Some('q')));
    assert_eq!(keys[2], (Key::Char('7'), true, Kind::Press, Some('&')));
    assert_eq!(keys[3].0, Key::Shift); // left Shift on its own
    assert_eq!(keys[4].2, Kind::Repeat);
    // The base layout key wins: Cyrillic й on the key where q is on a US layout.
    let got = r.feed(b"\x1b[1081::113;1:1u");
    assert!(matches!(got[0], Input::Key(k) if k.key == Key::Char('q')));
    // The query's reply, the device attributes, focus.
    assert_eq!(
        r.feed(b"\x1b[?15u\x1b[?62;22c\x1b[I\x1b[O"),
        vec![
            Input::Flags(15),
            Input::DeviceAttributes,
            Input::FocusIn,
            Input::FocusOut
        ]
    );
}

#[test]
fn a_sequence_split_across_reads_is_kept_until_it_ends() {
    let mut r = Reader::new();
    assert!(r.feed(b"\x1b[55:38;2").is_empty());
    let got = r.feed(b":1;38u");
    assert!(matches!(got[0], Input::Key(k) if k.key == Key::Char('7') && k.shift));
}

#[test]
fn plain_bytes_are_taps_and_shifted_symbols_are_shift_with_their_key() {
    let mut r = Reader::new();
    let got = r.feed(b"qQ&*(<>?:\x11\x03 ");
    let keys: Vec<_> = got
        .iter()
        .map(|i| match i {
            Input::Key(k) => (k.key, k.shift, k.ctrl),
            _ => panic!(),
        })
        .collect();
    assert_eq!(
        keys,
        vec![
            (Key::Char('q'), false, false),
            (Key::Char('q'), true, false),
            (Key::Char('7'), true, false),
            (Key::Char('8'), true, false),
            (Key::Char('9'), true, false),
            (Key::Char(','), true, false),
            (Key::Char('.'), true, false),
            (Key::Char('/'), true, false),
            (Key::Char(';'), true, false),
            (Key::Char('q'), false, true),
            (Key::Char('c'), false, true),
            (Key::Char(' '), false, false),
        ]
    );
    // A lone ESC at the end of a read is esc.
    assert!(matches!(r.feed(b"\x1b")[0], Input::Key(k) if k.key == Key::Esc));
}

// ---- hold: the page's logic ----

#[test]
fn hold_every_key_of_the_map_goes_down_and_comes_up() {
    let mut t = T::new(Mode::Hold);
    for (k, c) in KEYMAP.chars().enumerate() {
        assert_eq!(t.press(c), vec![down(k as u8)], "{c}");
        t.host.tick(500 * (k as u64 + 1)); // held: a tap on `pattern` keeps it down (D222)
        assert_eq!(t.release(c), vec![up(k as u8)], "{c}");
    }
}

#[test]
fn hold_a_held_function_key_and_a_grid_key_are_two_keys_down() {
    let mut t = T::new(Mode::Hold);
    assert_eq!(t.press('7'), vec![down(PI_KEY_SOUND)]);
    assert_eq!(t.press('q'), vec![down(4)]);
    assert_eq!(t.release('q'), vec![up(4)]);
    assert_eq!(t.release('7'), vec![up(PI_KEY_SOUND)]);
    // A repeat is not a second press.
    assert_eq!(t.bytes(&kitty_bytes('q', false, Kind::Repeat)), vec![]);
}

#[test]
fn hold_shift_latches_the_functions_and_a_latch_lets_go_after_the_next_key() {
    let mut t = T::new(Mode::Hold);
    for (c, k) in [
        ('7', PI_KEY_SOUND),
        ('9', PI_KEY_BPM),
        ('u', PI_KEY_FUNCTION),
    ] {
        assert_eq!(t.shift(c), vec![down(k)], "{c}");
        assert!(t.host.is_latched(k));
        assert_eq!(t.press('q'), vec![down(4)]);
        assert_eq!(
            t.release('q'),
            vec![up(4), up(k)],
            "{c} lets go after the next key"
        );
        assert!(!t.host.is_latched(k));
    }
    // Shift again lets it go without a key.
    t.shift('7');
    assert_eq!(t.shift('7'), vec![up(PI_KEY_SOUND)]);
    // Play does not latch: Shift and o is o. Write did not either, until D135 item 2: see
    // `hold_shift_latches_write_and_it_lets_go_after_the_next_grid_key`.
    assert_eq!(
        t.bytes(&kitty_bytes('o', true, Kind::Press)),
        vec![down(PI_KEY_PLAY)]
    );
    assert!(!t.host.is_latched(PI_KEY_PLAY));
}

#[test]
fn hold_fx_latched_is_down_only_while_a_grid_key_is_and_stays_latched() {
    let mut t = T::new(Mode::Hold);
    assert_eq!(
        t.shift('i'),
        vec![],
        "D78: latching fx holds nothing by itself"
    );
    assert_eq!(t.press('q'), vec![down(PI_KEY_FX), down(4)]);
    assert_eq!(t.release('q'), vec![up(4), up(PI_KEY_FX)]);
    assert!(
        t.host.is_latched(PI_KEY_FX),
        "fx stays latched until Shift-pressed again"
    );
    assert_eq!(t.press('w'), vec![down(PI_KEY_FX), down(5)]);
    assert_eq!(t.release('w'), vec![up(5), up(PI_KEY_FX)]);
    assert_eq!(t.shift('i'), vec![]);
    assert!(!t.host.is_latched(PI_KEY_FX));
}

#[test]
fn hold_esc_lets_every_latch_go_and_focus_lost_lets_every_key_go() {
    let mut t = T::new(Mode::Hold);
    t.shift('i');
    t.shift('7');
    assert_eq!(t.bytes(b"\x1b[27u"), vec![up(PI_KEY_SOUND)]);
    assert!(!t.host.is_latched(PI_KEY_FX));
    t.press('q');
    t.press('7');
    assert_eq!(t.bytes(b"\x1b[O"), vec![up(4), up(PI_KEY_SOUND)]);
}

// ---- the one-key shortcuts (D119 item 3, D122 item 2) ----

fn param(which: u8, value: u32) -> Vec<Cmd> {
    vec![Cmd::new(PI_CMD_PARAM, which, 0, value)]
}

const MID: u32 = 32768;

#[test]
fn a_slider_key_is_a_sixteenth_from_where_the_hand_left_it_and_with_shift_a_64th() {
    // D219 items 1 and 5: D122's 4096, and D126's 1024.
    for mode in [Mode::Hold, Mode::Tap] {
        let mut t = T::new(mode);
        assert_eq!(u16_at(&t.host.view, PI_VIEW_A) as u32, MID);
        assert_eq!(t.press('t'), param(0, MID + 4096));
        t.release('t');
        assert_eq!(t.press('g'), param(0, MID));
        t.release('g');
        assert_eq!(t.press('y'), param(1, MID + 4096));
        t.release('y');
        assert_eq!(t.press('h'), param(1, MID));
        t.release('h');
        let fine = |t: &mut T, c, kind| t.bytes(&kitty_bytes(c, true, kind));
        assert_eq!(fine(&mut t, 't', Kind::Press), param(0, MID + 1024));
        assert_eq!(
            fine(&mut t, 't', Kind::Repeat),
            param(0, MID + 2048),
            "as the terminal repeats"
        );
        fine(&mut t, 't', Kind::Release);
        assert_eq!(fine(&mut t, 'h', Kind::Press), param(1, MID - 1024));
        fine(&mut t, 'h', Kind::Release);
        assert_eq!(t.bytes(b"T"), param(0, MID + 3072), "a capital is Shift");
        for _ in 0..20 {
            t.press('t');
            t.release('t');
        }
        assert_eq!(t.host.hand[0], Some(65535), "held to the travel");
    }
}

/// D227: E minor on the tone, by the hand-worked positions of `fixtures/snap.txt`.
#[test]
fn in_a_scale_a_slider_key_is_one_note_and_a_held_one_goes_from_note_to_note() {
    use pi_term::scale::Scale;
    let tone = |mode, sound: u8| {
        let mut t = T::new(mode);
        t.host.view[PI_VIEW_SEL] = sound;
        t.host.scale = Scale::parse("E minor").unwrap();
        t
    };
    for mode in [Mode::Hold, Mode::Tap] {
        for sound in [14, 15] {
            let mut t = tone(mode, sound);
            for at in [38229, 40960, 46421, 51882, 57344, 60074, 65535, 65535] {
                assert_eq!(t.press('t'), param(0, at));
                t.release('t');
            }
            assert_eq!(t.press('g'), param(0, 60074));
            t.release('g');
            let shift = kitty_bytes('g', true, Kind::Press);
            assert_eq!(t.bytes(&shift), param(0, 57344), "Shift is a note too");
            assert_eq!(t.press('y'), param(1, MID + 4096), "B is a length");
            t.release('y');
        }
        // Another sound's slider A is no note, and bpm held makes it the swing.
        assert_eq!(tone(mode, 0).press('t'), param(0, MID + 4096));
        let mut t = tone(mode, 14);
        t.host.view[PI_VIEW_HELD + 2] |= 1 << (PI_KEY_BPM - 16);
        assert_eq!(t.press('t'), param(0, 1365), "swing 1");
    }
    // Held: D219's pace, 65536 x ms / 1000 from the middle, and the note nearest to it.
    let mut t = tone(Mode::Hold, 14);
    t.host.tick(5000);
    assert_eq!(t.press('t'), param(0, 38229));
    let mut at = |ms: u64| {
        t.host.tick(5000 + ms);
        t.host.take_cmds()
    };
    assert_eq!(at(120), param(0, 40960)); // 40632
    assert_eq!(at(125), vec![], "the same note: nothing to say"); // 40960
    assert_eq!(at(250), param(0, 51882)); // 49152, between D and E: 2731 and 2730
    assert_eq!(at(500), param(0, 65535));
    assert_eq!(t.host.cap(0), 65535);
    // A drag, as the fixtures move a slider.
    t.host.slide(0, 35000);
    assert_eq!(t.host.take_cmds(), param(0, 32768));
    assert_eq!(t.host.cap(0), 32768, "the cap stands on the note");
}

/// D227 item 8: `:`, `t`, then the arrows.
#[test]
fn the_settings_row_s_arrows_choose_the_scale_and_send_nothing() {
    let mut t = T::new(Mode::Hold);
    let mut chosen = |bytes: &[u8]| {
        assert_eq!(t.bytes(bytes), vec![]);
        t.host.scale.to_string()
    };
    assert_eq!(chosen(b":"), "off (C)");
    assert_eq!(
        chosen(b"\x1b[B"),
        "off (C)",
        "the list's arrows are nothing"
    );
    assert_eq!(chosen(b"t"), "off (C)");
    assert_eq!(chosen(b"\x1b[B"), "C major");
    assert_eq!(chosen(b"\x1b[B"), "C minor");
    assert_eq!(chosen(b"\x1b[C\x1b[C\x1b[C\x1b[C"), "E minor");
    assert_eq!(chosen(b"\r"), "E minor");
    assert_eq!(
        chosen(b"\x1b[D"),
        "D# minor",
        "the row kept after enter too"
    );
    assert_eq!(chosen(b"\x1b[A\x1b[A\x1b[A"), "D# semitones", "round again");
    assert_eq!(chosen(b"\x1b"), "D# semitones");
}

#[test]
fn with_no_key_up_each_repeat_is_another_sixteenth_and_nothing_moves_by_itself() {
    let mut t = T::new(Mode::Tap);
    t.host.tick(0);
    assert_eq!(t.bytes(b"t"), param(0, MID + 4096));
    t.host.tick(900);
    assert_eq!(t.host.take_cmds(), vec![]);
    assert_eq!(t.bytes(b"t"), param(0, MID + 2 * 4096));
    let repeat = kitty_bytes('t', false, Kind::Repeat);
    assert_eq!(t.bytes(&repeat), param(0, MID + 3 * 4096));
}

#[test]
fn held_a_slider_crosses_in_a_second_from_the_moment_the_key_goes_down_and_stops_as_it_comes_up() {
    // D219's table, by hand: 65536 x ms / 1000 from the middle, and a tap is a sixteenth.
    let mut t = T::new(Mode::Hold);
    t.host.tick(5000);
    assert_eq!(t.press('t'), param(0, 36864));
    let mut at = |ms: u64| {
        t.host.tick(5000 + ms);
        t.bytes(&kitty_bytes('t', false, Kind::Repeat)) // the terminal's own are not counted
    };
    assert_eq!(at(100), vec![]);
    assert_eq!(at(119), vec![]);
    assert_eq!(at(120), param(0, 40632));
    assert_eq!(at(125), param(0, 40960));
    assert_eq!(at(250), param(0, 49152));
    assert_eq!(at(375), param(0, 57344));
    assert_eq!(at(500), param(0, 65535));
    assert_eq!(at(625), vec![], "at the end there is nothing more to say");
    t.release('t');
    // Down the whole way is a second, and it stops where the key came up.
    t.host.tick(9000);
    assert_eq!(t.press('g'), param(0, 65535 - 4096));
    t.host.tick(9750);
    assert_eq!(t.host.take_cmds(), param(0, 65535 - 49152));
    t.release('g');
    t.host.tick(9900);
    assert_eq!(t.host.take_cmds(), vec![]);
}

#[test]
fn the_key_pressed_last_has_the_slider_and_each_slider_its_own() {
    let mut t = T::new(Mode::Hold);
    t.press('t');
    t.press('y');
    t.host.tick(250);
    let both = [param(0, 49152), param(1, 49152)].concat();
    assert_eq!(t.host.take_cmds(), both);
    assert_eq!(t.press('g'), param(0, 49152 - 4096), "turned round");
    t.release('t');
    t.release('y');
    t.host.tick(500);
    assert_eq!(
        t.host.take_cmds(),
        param(0, 49152 - 16384),
        "g has it still"
    );
    // Shift with the key takes it over too, and stops it.
    t.bytes(&kitty_bytes('g', true, Kind::Press));
    t.host.tick(750);
    assert_eq!(t.host.take_cmds(), vec![]);
}

#[test]
fn a_held_slider_key_is_stopped_by_whatever_takes_the_keys_or_the_sliders() {
    let b = |c, shift| kitty_bytes(c, shift, Kind::Press);
    let ways: [(&str, Vec<u8>); 4] = [
        ("another window", b"\x1b[O".to_vec()),
        ("the helper", b('/', true)),
        ("the command line", b(';', true)),
        ("the sounds sheet", b('m', false)),
    ];
    for (way, bytes) in ways {
        let mut t = T::new(Mode::Hold);
        t.press('t');
        t.bytes(&bytes);
        t.host.tick(500);
        assert_eq!(t.host.take_cmds(), vec![], "{way}");
    }
    // Its key coming up is seen whatever else is down.
    let mut t = T::new(Mode::Hold);
    t.press('t');
    t.bytes(b"\x1b[116;5:3u"); // with Ctrl
    t.host.tick(500);
    assert_eq!(t.host.take_cmds(), vec![], "Ctrl went down first");
    // bpm, whose own the sliders then are; and another sound, whose slider the key was not moving.
    let mut b = Band::new(Mode::Hold);
    b.press('t');
    b.press('9');
    b.t.host.tick(500);
    assert_eq!(b.t.host.take_cmds(), vec![], "bpm");
    let mut b = Band::new(Mode::Hold);
    b.press('t');
    b.press('7');
    b.press('3');
    b.t.host.tick(500);
    assert_eq!(b.t.host.take_cmds(), vec![], "another sound");
}

/// The host and a real engine: what the keys send is played, and the view comes back.
struct Live {
    t: T,
    e: Engine,
}

impl Live {
    fn new() -> Live {
        let mut e = Engine::new(48000, 1);
        let mut ev = [Event::default(); 8];
        e.process(1, &[], &mut ev, None, PI_AUDIO_NONE);
        let mut t = T::new(Mode::Hold);
        t.host.view = e.view();
        Live { t, e }
    }
    fn send(&mut self, bytes: &[u8]) {
        let cmds = self.t.bytes(bytes);
        let mut ev = [Event::default(); 8];
        self.e.process(1, &cmds, &mut ev, None, PI_AUDIO_NONE);
        self.t.host.see(self.e.view(), true);
    }
    fn swing(&self) -> u8 {
        self.t.host.view[PI_VIEW_SWING]
    }
    fn bpm(&self) -> u32 {
        u32_at(&self.t.host.view, PI_VIEW_TEMPO) / 1000
    }
}

#[test]
fn choosing_a_sound_moves_the_caps_to_its_own_and_its_keys_go_from_there() {
    // ENGINE.md section 20, D194: each sound keeps its own slider positions.
    let mut l = Live::new();
    let mid = l.t.host.cap(0);
    let choose = |l: &mut Live, k: char| {
        l.send(&kitty_bytes('7', false, Kind::Press));
        l.send(&kitty_bytes(k, false, Kind::Press));
        l.send(&kitty_bytes(k, false, Kind::Release));
        l.send(&kitty_bytes('7', false, Kind::Release));
    };
    let (first, third) = ('1', '3');
    for _ in 0..3 {
        l.send(b"t");
    }
    assert_eq!(l.t.host.cap(0), mid + 3 * 4096, "sound 1, three steps up");
    choose(&mut l, third);
    assert_eq!(l.t.host.view[PI_VIEW_SEL], 2);
    assert_eq!(l.t.host.cap(0), mid, "sound 3 is where it was");
    l.send(b"g");
    assert_eq!(l.t.host.cap(0), mid - 4096, "and its key goes from there");
    choose(&mut l, first);
    assert_eq!(l.t.host.cap(0), mid + 3 * 4096, "sound 1 as it was left");
    // Two presses quick on the heels of a choice: the first view back holds the choice and not the
    // presses. The hand is not dropped until a view holds everything, so the second goes on from
    // the first.
    let mut chosen = l.t.bytes(&kitty_bytes('7', false, Kind::Press));
    chosen.extend(l.t.bytes(&kitty_bytes(third, false, Kind::Press)));
    let first = l.t.bytes(b"t");
    let mut ev = [Event::default(); 8];
    l.e.process(1, &chosen, &mut ev, None, PI_AUDIO_NONE);
    l.t.host.see(l.e.view(), false);
    assert_eq!(l.t.host.view[PI_VIEW_SEL], 2);
    let second = l.t.bytes(b"t");
    assert_eq!(second[0].value, first[0].value + 4096, "they add up");
}

#[test]
fn with_bpm_held_a_slider_key_is_one_swing_or_one_bpm_and_letting_go_keeps_it() {
    // D126: bpm held, t g one swing step, y h one bpm, exact through the engine's own reading
    // of the slider (ENGINE.md §13). Still a slider move, so bpm is used: letting it go does
    // not step the tempo to a preset.
    let mut l = Live::new();
    assert_eq!((l.swing(), l.bpm()), (0, 120));
    l.send(&kitty_bytes('9', false, Kind::Press));
    l.send(&kitty_bytes('t', false, Kind::Press));
    assert_eq!(l.swing(), 1, "t: one swing step");
    l.send(&kitty_bytes('t', false, Kind::Repeat));
    l.send(&kitty_bytes('t', false, Kind::Repeat));
    assert_eq!(l.swing(), 3, "held, it repeats");
    l.send(&kitty_bytes('g', false, Kind::Press));
    assert_eq!(l.swing(), 2, "g: one back");
    l.send(&kitty_bytes('y', false, Kind::Press));
    assert_eq!(l.bpm(), 121, "y: one bpm");
    l.send(&kitty_bytes('h', false, Kind::Press));
    l.send(&kitty_bytes('h', false, Kind::Press));
    assert_eq!(l.bpm(), 119, "h: one back each");
    l.send(&kitty_bytes('9', false, Kind::Release));
    assert_eq!(
        (l.swing(), l.bpm()),
        (2, 119),
        "letting bpm go keeps both: no preset"
    );
    // Every whole step across both ranges reads back exactly.
    let mut l = Live::new();
    l.send(&kitty_bytes('9', false, Kind::Press));
    for s in 1..=48u8 {
        l.send(&kitty_bytes('t', false, Kind::Repeat));
        assert_eq!(l.swing(), s);
    }
    l.send(&kitty_bytes('t', false, Kind::Repeat));
    assert_eq!(l.swing(), 48, "held to 48");
    for b in (60..120u32).rev() {
        l.send(&kitty_bytes('h', false, Kind::Repeat));
        assert_eq!(l.bpm(), b);
    }
    for b in 61..=240u32 {
        l.send(&kitty_bytes('y', false, Kind::Repeat));
        assert_eq!(l.bpm(), b);
    }
    l.send(&kitty_bytes('y', false, Kind::Repeat));
    assert_eq!(l.bpm(), 240, "held to 240");
}

#[test]
fn space_tempo_swing_and_volume() {
    let mut t = T::new(Mode::Hold);
    assert_eq!(t.press(' '), vec![down(PI_KEY_PLAY), up(PI_KEY_PLAY)]);
    assert_eq!(t.release(' '), vec![]);
    assert_eq!(t.press(','), vec![Cmd::new(PI_CMD_TEMPO, 0, 0, 119_000)]);
    assert_eq!(t.press('.'), vec![Cmd::new(PI_CMD_TEMPO, 0, 0, 121_000)]);
    assert_eq!(
        t.shift(','),
        vec![Cmd::new(PI_CMD_SWING, 0, 0, 0)],
        "< at 0 stays 0"
    );
    assert_eq!(t.shift('.')[0], Cmd::new(PI_CMD_SWING, 0, 0, 1));
    // The volume is bpm held and a key, as the page sends it: from pi_init's 12 (D168), one up
    // is key 13 and one down key 11.
    assert_eq!(t.host.view[PI_VIEW_VOLUME], 12, "pi_init's volume");
    assert_eq!(
        t.press('='),
        vec![down(PI_KEY_BPM), down(12), up(12), up(PI_KEY_BPM)]
    );
    assert_eq!(
        t.press('-'),
        vec![down(PI_KEY_BPM), down(10), up(10), up(PI_KEY_BPM)]
    );
    // 16 is the most.
    t.host.view[PI_VIEW_VOLUME] = 16;
    assert_eq!(t.press('='), vec![]);
    assert_eq!(
        t.press('-'),
        vec![down(PI_KEY_BPM), down(14), up(14), up(PI_KEY_BPM)]
    );
    // The plain bytes too (tap mode, or a terminal with no protocol).
    let mut p = T::new(Mode::Tap);
    assert_eq!(p.tap('<'), vec![Cmd::new(PI_CMD_SWING, 0, 0, 0)]);
    assert_eq!(p.tap('>'), vec![Cmd::new(PI_CMD_SWING, 0, 0, 1)]);
    assert_eq!(p.tap(' '), vec![down(PI_KEY_PLAY), up(PI_KEY_PLAY)]);
}

#[test]
fn the_tempo_is_held_to_60_and_240() {
    let mut t = T::new(Mode::Hold);
    t.host.view[PI_VIEW_TEMPO..PI_VIEW_TEMPO + 4].copy_from_slice(&240_000u32.to_le_bytes());
    assert_eq!(t.press('.'), vec![Cmd::new(PI_CMD_TEMPO, 0, 0, 240_000)]);
    t.host.view[PI_VIEW_TEMPO..PI_VIEW_TEMPO + 4].copy_from_slice(&60_000u32.to_le_bytes());
    assert_eq!(t.press(','), vec![Cmd::new(PI_CMD_TEMPO, 0, 0, 60_000)]);
}

#[test]
fn m_question_colon_esc_and_ctrl_q() {
    let mut t = T::new(Mode::Hold);
    t.press('m');
    assert_eq!(t.host.overlay, Overlay::Sheet);
    t.bytes(b"\x1b[27u");
    assert_eq!(t.host.overlay, Overlay::None);
    t.shift('/');
    assert_eq!(t.host.overlay, Overlay::Helper);
    t.press('q');
    assert_eq!(
        t.host.take_cmds(),
        vec![],
        "keys do nothing under the helper"
    );
    t.shift('/');
    assert_eq!(t.host.overlay, Overlay::None);
    t.shift(';');
    assert_eq!(t.host.overlay, Overlay::Command(String::new()));
    t.bytes(b"\x1b[113;1:1u\x1b[13u");
    assert_eq!(t.host.take_actions(), vec![Action::Quit]);
    t.bytes(b"\x1b[113;5:1u");
    // D125 item 3: Ctrl+Q leaves the program, `:q` only the instrument.
    assert_eq!(t.host.take_actions(), vec![Action::QuitAll], "Ctrl+Q");
    let mut p = T::new(Mode::Tap);
    p.tap(':');
    p.bytes(b"w my.beat\r");
    assert_eq!(
        p.host.take_actions(),
        vec![Action::Save(Some("my.beat".into()))]
    );
    p.bytes(b":e other.beat\r");
    assert_eq!(
        p.host.take_actions(),
        vec![Action::Open("other.beat".into())]
    );
    p.tap('\x11');
    assert_eq!(p.host.take_actions(), vec![Action::QuitAll]);
}

#[test]
fn the_sounds_sheet_switches_code_and_sample_and_the_effects() {
    let mut t = T::new(Mode::Hold);
    t.press('m');
    assert_eq!(
        t.press('w'),
        vec![
            Cmd::new(PI_CMD_VOICE, 5, 0, 1),
            Cmd::new(PI_CMD_FIRE, 5, 0, 0)
        ]
    );
    assert_eq!(
        t.shift('w'),
        vec![Cmd::new(PI_CMD_FXSOUND, 5, 0, 0)],
        "every sound goes through at pi_init"
    );
    t.press('m');
    assert_eq!(t.host.overlay, Overlay::None);
}

// ---- tap: D117 item 4, D119 item 5 ----

#[test]
fn tap_a_grid_key_goes_down_and_up_at_once() {
    let mut t = T::new(Mode::Tap);
    for (k, c) in KEYMAP.chars().take(16).enumerate() {
        assert_eq!(t.tap(c), vec![down(k as u8), up(k as u8)]);
    }
    assert_eq!(t.tap('o'), vec![down(PI_KEY_PLAY), up(PI_KEY_PLAY)]);
    assert_eq!(t.tap('p'), vec![down(PI_KEY_WRITE), up(PI_KEY_WRITE)]);
}

#[test]
fn tap_a_function_key_latches_and_lets_go_after_the_next_key_or_a_second_tap() {
    let mut t = T::new(Mode::Tap);
    for (c, k) in [
        ('7', PI_KEY_SOUND),
        ('9', PI_KEY_BPM),
        ('u', PI_KEY_FUNCTION),
    ] {
        assert_eq!(t.tap(c), vec![down(k)]);
        assert_eq!(t.tap('q'), vec![down(4), up(4), up(k)]);
        assert_eq!(t.tap(c), vec![down(k)]);
        assert_eq!(t.tap(c), vec![up(k)]);
    }
    // Clear is function, then pattern (§13): two latches.
    assert_eq!(t.tap('u'), vec![down(PI_KEY_FUNCTION)]);
    assert_eq!(t.tap('8'), vec![down(PI_KEY_PATTERN)]);
    // Shift latches too, as in hold ('&' is Shift and 7 on a US layout).
    let mut s = T::new(Mode::Tap);
    assert_eq!(s.tap('&'), vec![down(PI_KEY_SOUND)]);
}

#[test]
fn tap_with_fx_latched_a_tap_starts_an_effect_a_second_stops_it_another_switches() {
    let mut t = T::new(Mode::Tap);
    assert_eq!(
        t.tap('i'),
        vec![],
        "fx latched holds nothing by itself (D78)"
    );
    assert_eq!(
        t.tap('q'),
        vec![down(PI_KEY_FX), down(4)],
        "a tap starts effect 5"
    );
    assert_eq!(
        t.tap('q'),
        vec![up(4), up(PI_KEY_FX)],
        "a second tap stops it"
    );
    assert_eq!(t.tap('q'), vec![down(PI_KEY_FX), down(4)]);
    assert_eq!(
        t.tap('w'),
        vec![down(5), up(4)],
        "another key switches; fx stays down"
    );
    assert_eq!(
        t.tap('\x1b'),
        vec![up(5), up(PI_KEY_FX)],
        "esc lets it all go"
    );
    assert!(!t.host.is_latched(PI_KEY_FX));
}

#[test]
fn tap_ignores_releases_and_repeats_that_are_not_real() {
    // herdr answers the query and sends each release at once (R80): tap reads presses only.
    let mut t = T::new(Mode::Tap);
    assert_eq!(
        t.bytes(b"\x1b[55;;55u\x1b[55;1:3u"),
        vec![down(PI_KEY_SOUND)]
    );
    assert_eq!(t.bytes(b"\x1b[113;1:2u"), vec![]);
    assert_eq!(
        t.bytes(b"\x1b[113;;113u\x1b[113;1:3u"),
        vec![down(4), up(4), up(PI_KEY_SOUND)]
    );
}

#[test]
fn foot_s_bytes_for_a_shift_latch_then_a_held_sound() {
    // As foot sent them to the host (R78's probe, the build's end-to-end run).
    let mut t = T::new(Mode::Hold);
    let seq: &[&[u8]] = &[
        b"\x1b[57441;2:1u",
        b"\x1b[55:38;2:1u",
        b"\x1b[55:38;2:3u",
        b"\x1b[57441;1:3u",
        b"\x1b[119;1:1u",
        b"\x1b[119;1:3u",
        b"\x1b[122;1:1u",
        b"\x1b[122;1:3u",
        b"\x1b[55;1:1u",
        b"\x1b[115;1:1u",
        b"\x1b[115;1:3u",
        b"\x1b[55;1:3u",
    ];
    let mut all = Vec::new();
    for s in seq {
        all.extend(t.bytes(s));
    }
    assert_eq!(
        all,
        vec![
            down(PI_KEY_SOUND),
            down(5),
            up(5),
            up(PI_KEY_SOUND),
            down(12),
            up(12),
            down(PI_KEY_SOUND),
            down(9),
            up(9),
            up(PI_KEY_SOUND)
        ]
    );
}

// ---- patterns: D135, ENGINE.md §21 (issue 143) ----
//
// The gestures are the core's (pattern held: the first grid key chooses, the later ones chain;
// pattern and write held copies and puts write mode back; function and pattern clears). The host
// adds only D135's three rules. Each gesture is played through the bytes a terminal sends, into a
// real engine, and read back from the view's bytes 64 to 87.

/// A host in `mode` and a real engine, with time.
struct Band {
    t: T,
    e: Engine,
}

const STEP_FRAMES: u32 = 6000; // 120 bpm at 48 kHz: 48 000 × 60 / 120 / 4

impl Band {
    fn new(mode: Mode) -> Band {
        let mut e = Engine::new(48000, 1);
        let mut ev = [Event::default(); 64];
        e.process(1, &[], &mut ev, None, PI_AUDIO_NONE);
        let mut t = T::new(mode);
        t.host.view = e.view();
        Band { t, e }
    }
    fn cmds(&mut self, cmds: &[Cmd]) {
        let mut ev = [Event::default(); 64];
        self.e.process(1, cmds, &mut ev, None, PI_AUDIO_NONE);
        self.t.host.see(self.e.view(), true);
    }
    /// Bytes from the terminal; returns what the host sent.
    fn send(&mut self, bytes: &[u8]) -> Vec<Cmd> {
        let cmds = self.t.bytes(bytes);
        self.cmds(&cmds);
        cmds
    }
    fn press(&mut self, c: char) -> Vec<Cmd> {
        self.send(&kitty_bytes(c, false, Kind::Press))
    }
    fn release(&mut self, c: char) -> Vec<Cmd> {
        self.send(&kitty_bytes(c, false, Kind::Release))
    }
    fn shift_press(&mut self, c: char) -> Vec<Cmd> {
        self.send(&kitty_bytes(c, true, Kind::Press))
    }
    fn shift_release(&mut self, c: char) -> Vec<Cmd> {
        self.send(&kitty_bytes(c, true, Kind::Release))
    }
    /// A key held and let go, in the protocol.
    fn key(&mut self, c: char) -> Vec<Cmd> {
        let mut v = self.press(c);
        v.extend(self.release(c));
        v
    }
    fn run(&mut self, frames: u32) {
        let mut ev = vec![Event::default(); 256];
        let mut left = frames;
        while left > 0 {
            let n = left.min(500);
            self.e.process(n, &[], &mut ev, None, PI_AUDIO_NONE);
            left -= n;
        }
        self.t.host.see(self.e.view(), true);
    }
    fn v(&self) -> &[u8; PI_VIEW_SIZE] {
        &self.t.host.view
    }
    fn pattern(&self) -> u8 {
        self.v()[PI_VIEW_PATTERN]
    }
    fn chain(&self) -> Vec<u8> {
        nibbles(self.v(), PI_VIEW_CHAIN, self.v()[PI_VIEW_CHAIN_LEN])
    }
    fn next(&self) -> Vec<u8> {
        nibbles(self.v(), PI_VIEW_NEXT, self.v()[PI_VIEW_NEXT_LEN])
    }
    fn used(&self) -> u16 {
        u16_at(self.v(), PI_VIEW_USED)
    }
    fn write(&self) -> bool {
        self.v()[PI_VIEW_FLAGS] & PI_VIEW_FLAG_WRITE != 0
    }
    /// Pattern 1 (the active one) with a step on, by an edit.
    fn with_a_step(mode: Mode) -> Band {
        let mut b = Band::new(mode);
        b.cmds(&[Cmd::new(PI_CMD_STEP, 0, 0, 1)]);
        assert_eq!(b.used(), 1);
        b
    }
}

fn nibbles(v: &[u8; PI_VIEW_SIZE], at: usize, len: u8) -> Vec<u8> {
    (0..len as usize)
        .map(|i| v[at + i / 2] >> (4 * (i & 1)) & 15)
        .collect()
}

#[test]
fn hold_choose_chain_copy_and_clear_are_the_core_s_gestures() {
    // Choose: hold 8, press w (key 6).
    let mut b = Band::new(Mode::Hold);
    assert_eq!(b.press('8'), vec![down(PI_KEY_PATTERN)]);
    assert_eq!(b.key('w'), vec![down(5), up(5)]);
    assert_eq!(b.release('8'), vec![up(PI_KEY_PATTERN)]);
    assert_eq!(
        (b.pattern(), b.chain(), b.next()),
        (5, vec![5], vec![]),
        "stopped, a choice lands at once"
    );
    // Chain: hold 8, press 1 2 3.
    b.press('8');
    for c in ['1', '2', '3'] {
        b.key(c);
    }
    b.release('8');
    assert_eq!((b.pattern(), b.chain()), (0, vec![0, 1, 2]));
    // Copy: hold p and 8, press 4. Write mode goes back to off.
    let mut b = Band::with_a_step(Mode::Hold);
    b.press('p');
    assert!(b.write(), "write flips on the press, as always");
    b.press('8');
    b.key('4');
    b.release('8');
    b.release('p');
    assert_eq!(b.used(), 0b1001, "pattern 1 copied to 4");
    assert!(!b.write(), "a copy puts write mode back (§21)");
    assert_eq!(b.pattern(), 0, "the active pattern stays active");
    // Clear: hold u, press 8.
    b.press('u');
    assert_eq!(b.key('8'), vec![down(PI_KEY_PATTERN), up(PI_KEY_PATTERN)]);
    b.release('u');
    assert_eq!(b.used(), 0b1000, "the active pattern only");
}

#[test]
fn hold_with_pattern_on_plain_keys_chain_and_shift_changes_nothing() {
    // D222: a tap on 8 stays until it is finished; Shift, on it or on a key, is the plain press.
    for shift in [false, true] {
        let mut b = Band::new(Mode::Hold);
        let press = |b: &mut Band, c| b.send(&kitty_bytes(c, shift, Kind::Press));
        let release = |b: &mut Band, c| b.send(&kitty_bytes(c, shift, Kind::Release));
        assert_eq!(press(&mut b, '8'), vec![down(PI_KEY_PATTERN)]);
        assert_eq!(release(&mut b, '8'), vec![]);
        for (c, k) in [('1', 0), ('2', 1), ('3', 2)] {
            assert_eq!(press(&mut b, c), vec![down(k)]);
            assert_eq!(release(&mut b, c), vec![up(k)]);
            assert!(b.t.host.is_latched(PI_KEY_PATTERN));
        }
        assert_eq!(press(&mut b, '8'), vec![up(PI_KEY_PATTERN)]);
        assert_eq!(release(&mut b, '8'), vec![]);
        assert_eq!(b.chain(), vec![0, 1, 2]);
    }
    let mut b = Band::new(Mode::Hold);
    // A latched sound still lets go (D60).
    b.shift_press('7');
    b.shift_press('q');
    assert_eq!(b.shift_release('q'), vec![up(4), up(PI_KEY_SOUND)]);
    // And Shift on a grid key with nothing latched is the key.
    assert_eq!(b.shift_press('w'), vec![down(5)]);
    assert_eq!(b.shift_release('w'), vec![up(5)]);
}

#[test]
fn hold_shift_latches_write_and_it_lets_go_after_the_next_grid_key() {
    // D135 item 2: Shift+8, Shift+p, then w: a copy to pattern 6; write mode back; write lets go.
    let mut b = Band::with_a_step(Mode::Hold);
    b.shift_press('8');
    b.shift_release('8');
    assert_eq!(
        b.shift_press('p'),
        vec![down(PI_KEY_WRITE)],
        "the press still flips write mode"
    );
    assert_eq!(b.shift_release('p'), vec![]);
    assert!(b.t.host.is_latched(PI_KEY_WRITE) && b.write());
    assert_eq!(
        b.key('w'),
        vec![down(5), up(5), up(PI_KEY_WRITE)],
        "pattern stays, as D222 has it"
    );
    assert_eq!(b.key('8'), vec![up(PI_KEY_PATTERN)]);
    assert_eq!(b.used(), 0b10_0001);
    assert!(!b.write(), "a copy puts write mode back");
    assert!(!b.t.host.is_latched(PI_KEY_WRITE) && !b.t.host.is_latched(PI_KEY_PATTERN));
    // Shift+p again lets a latched write go, as Shift again lets any latch go (D113).
    b.shift_press('p');
    assert_eq!(b.shift_press('p'), vec![up(PI_KEY_WRITE)]);
}

#[test]
fn tap_choose_chain_copy_and_clear_in_plain_bytes() {
    // Choose: tap 8, then w, then 8 (D222: a plain key no longer lets pattern go).
    let mut b = Band::new(Mode::Tap);
    assert_eq!(b.send(b"8"), vec![down(PI_KEY_PATTERN)]);
    assert_eq!(b.send(b"w"), vec![down(5), up(5)]);
    assert_eq!(b.send(b"8"), vec![up(PI_KEY_PATTERN)]);
    assert_eq!((b.pattern(), b.chain()), (5, vec![5]));
    // Chain: tap 8, then the keys, with Shift or without, then 8.
    for keys in [b"123", b"!@3"] {
        b.send(b"8");
        for (i, c) in keys.iter().enumerate() {
            let k = i as u8;
            assert_eq!(b.send(&[*c]), vec![down(k), up(k)]);
        }
        assert_eq!(b.send(b"8"), vec![up(PI_KEY_PATTERN)]);
        assert_eq!(b.chain(), vec![0, 1, 2]);
    }
    // Copy: tap 8, tap p (write held down), then 4.
    let mut b = Band::with_a_step(Mode::Tap);
    b.send(b"8");
    assert_eq!(
        b.send(b"p"),
        vec![down(PI_KEY_WRITE)],
        "D135 item 3: write goes down and stays"
    );
    assert!(b.write());
    assert_eq!(
        b.send(b"4"),
        vec![down(3), up(3), up(PI_KEY_WRITE)],
        "until the grid key ends"
    );
    b.send(b"8");
    assert_eq!(b.used(), 0b1001);
    assert!(!b.write(), "a copy puts write mode back");
    // Without pattern latched a tap on p flips write mode, as before.
    assert_eq!(b.send(b"p"), vec![down(PI_KEY_WRITE), up(PI_KEY_WRITE)]);
    assert!(b.write());
    b.send(b"p");
    // Clear: tap u, tap 8; esc lets both go.
    assert_eq!(b.send(b"u"), vec![down(PI_KEY_FUNCTION)]);
    assert_eq!(b.send(b"8"), vec![down(PI_KEY_PATTERN)]);
    assert_eq!(b.used(), 0b1000);
    assert_eq!(
        b.send(b"\x1b"),
        vec![up(PI_KEY_PATTERN), up(PI_KEY_FUNCTION)]
    );
}

#[test]
fn tap_pattern_stays_in_the_protocol_too_and_a_second_tap_on_p_lets_write_go() {
    // herdr answers the query and its releases are not real (R80): tap mode in the protocol.
    let mut b = Band::new(Mode::Tap);
    b.send(&kitty_bytes('8', false, Kind::Press));
    b.send(&kitty_bytes('8', false, Kind::Release));
    for (c, k) in [('1', 0), ('2', 1)] {
        assert_eq!(
            b.send(&kitty_bytes(c, false, Kind::Press)),
            vec![down(k), up(k)]
        );
        b.send(&kitty_bytes(c, false, Kind::Release));
    }
    assert!(b.t.host.is_latched(PI_KEY_PATTERN));
    assert_eq!(b.chain(), vec![0, 1]);
    b.send(b"8");
    // A tap on p with pattern latched holds write; a second tap lets it go (⚠ ours).
    b.send(b"8");
    assert_eq!(b.send(b"p"), vec![down(PI_KEY_WRITE)]);
    assert_eq!(b.send(b"p"), vec![up(PI_KEY_WRITE)]);
    assert!(
        b.t.host.is_latched(PI_KEY_PATTERN),
        "pattern is still latched"
    );
    // Shift+p latches write in tap mode too (D135 item 2), with no pattern latched.
    let mut b = Band::new(Mode::Tap);
    assert_eq!(b.send(b"P"), vec![down(PI_KEY_WRITE)]);
    assert!(b.t.host.is_latched(PI_KEY_WRITE));
}

/// A change chosen while playing waits for the end of the bar (§21; R90), in either mode.
fn lands_at_the_end_of_the_bar(mode: Mode, choose: &[&[u8]]) {
    let mut b = Band::new(mode);
    b.cmds(&[Cmd::new(PI_CMD_PLAY, 0, 0, 1)]);
    b.run(STEP_FRAMES * 5 + 100);
    assert_eq!(b.pattern(), 0);
    let at = b.v()[PI_VIEW_STEP] as u32;
    assert!((3..10).contains(&at), "mid-bar: step {at}");
    for bytes in choose {
        b.send(bytes);
    }
    assert_eq!(
        (b.pattern(), b.next()),
        (0, vec![2]),
        "{mode:?}: pattern 3 waits"
    );
    // To step 16 of the bar: still pattern 1.
    b.run(STEP_FRAMES * (15 - at));
    assert_eq!(
        (b.v()[PI_VIEW_STEP], b.pattern()),
        (15, 0),
        "{mode:?}: still the old pattern on step 16"
    );
    b.run(STEP_FRAMES);
    assert_eq!(
        (b.v()[PI_VIEW_STEP], b.pattern(), b.next()),
        (0, 2, vec![]),
        "{mode:?}: landed on the next bar's first step"
    );
}

#[test]
fn a_change_lands_at_the_end_of_the_bar_in_hold_and_in_tap() {
    let hold = [
        kitty_bytes('8', false, Kind::Press),
        kitty_bytes('3', false, Kind::Press),
        kitty_bytes('3', false, Kind::Release),
        kitty_bytes('8', false, Kind::Release),
    ];
    lands_at_the_end_of_the_bar(
        Mode::Hold,
        &hold.iter().map(|b| b.as_slice()).collect::<Vec<_>>(),
    );
    lands_at_the_end_of_the_bar(Mode::Tap, &[b"8", b"3"]);
}

/// D199: choosing a sound keeps a latched write, by a held `sound`, a latched one and in tap mode;
/// any other press that ends lets it go (D60).
#[test]
fn choosing_a_sound_keeps_a_latched_write_and_any_other_press_lets_it_go() {
    let shift = |c| {
        let mut v = kitty_bytes(c, true, Kind::Press);
        v.extend(kitty_bytes(c, true, Kind::Release));
        v
    };
    let held = |c| {
        let mut v = kitty_bytes('7', false, Kind::Press);
        v.extend(kitty_bytes(c, false, Kind::Press));
        v.extend(kitty_bytes(c, false, Kind::Release));
        v.extend(kitty_bytes('7', false, Kind::Release));
        v
    };
    let mut latched = shift('7');
    latched.extend(kitty_bytes('r', false, Kind::Press));
    latched.extend(kitty_bytes('r', false, Kind::Release));
    let ways = [
        ("7 held", Mode::Hold, shift('p'), held('r')),
        ("7 latched", Mode::Hold, shift('p'), latched),
        ("tap", Mode::Tap, b"P".to_vec(), b"7r".to_vec()),
    ];
    for (way, mode, write, choose) in ways {
        let mut b = Band::new(mode);
        b.send(&write);
        b.send(&choose);
        assert_eq!(b.v()[PI_VIEW_SEL], 7, "{way}");
        assert!(b.t.host.is_latched(PI_KEY_WRITE), "{way}: write latched");
        assert!(!b.t.host.is_latched(PI_KEY_SOUND), "{way}: sound let go");
        let one = if mode == Mode::Tap {
            b"1".to_vec()
        } else {
            let mut v = kitty_bytes('1', false, Kind::Press);
            v.extend(kitty_bytes('1', false, Kind::Release));
            v
        };
        b.send(&one);
        assert!(
            !b.t.host.is_latched(PI_KEY_WRITE),
            "{way}: a step lets it go"
        );
    }
}

/// D199: with write mode on and write not down, a slider key's move is let go once a step has
/// arrived since; with write held, not at all.
#[test]
fn in_write_mode_a_slider_key_is_let_go_after_the_next_step() {
    let mut b = Band::new(Mode::Hold);
    b.key('p');
    b.key('o');
    b.run(100);
    assert_eq!(b.press('t').len(), 1);
    b.release('t');
    b.run(1000);
    assert_eq!(b.t.host.take_cmds(), vec![], "the same step");
    b.run(STEP_FRAMES);
    let end = Cmd::new(PI_CMD_PARAM_END, 0, 0, 0);
    let sent = b.t.host.take_cmds();
    assert_eq!(sent, vec![end], "the next step has it");
    b.cmds(&sent);
    b.run(2 * STEP_FRAMES);
    assert_eq!(b.t.host.take_cmds(), vec![], "once");
    b.press('p');
    b.press('y');
    b.run(3 * STEP_FRAMES);
    assert_eq!(
        b.t.host.take_cmds(),
        vec![],
        "write held: until it comes up"
    );
}

/// D219's table on the real engine, a frame of the program every 16 ms: write mode on, every step on
/// and keeping 10000, `t` down just after a step and up after 700 ms.
#[test]
fn a_held_slider_key_records_a_ramp_and_ends_a_step_after_it_comes_up() {
    let mut b = Band::new(Mode::Hold);
    let on: Vec<Cmd> = (0..16)
        .flat_map(|s| {
            let kept = 10000 << 16 | 10000;
            [
                Cmd::new(PI_CMD_STEP, 0, s, 1),
                Cmd::new(PI_CMD_KEEP, 0, s, kept),
            ]
        })
        .collect();
    b.cmds(&on);
    b.key('p');
    b.key('o');
    let mut now = 0;
    // One frame of the program: the view, the time, and what that sends.
    let mut frame = |b: &mut Band, bytes: &[u8]| {
        now += 16;
        b.t.host.see(b.e.view(), true);
        b.t.host.tick(now);
        let mut cmds = b.t.host.take_cmds();
        cmds.extend(b.t.bytes(bytes));
        let mut ev = [Event::default(); 256];
        b.e.process(768, &cmds, &mut ev, None, PI_AUDIO_NONE);
        cmds
    };
    while b.v()[PI_VIEW_STEP] != 3 {
        frame(&mut b, b"");
    }
    let mut sent = frame(&mut b, &kitty_bytes('t', false, Kind::Press));
    for _ in 0..43 {
        sent.extend(frame(&mut b, b""));
    }
    let end = Cmd::new(PI_CMD_PARAM_END, 0, 0, 0);
    assert!(
        !sent.contains(&end),
        "a hand is on it, at the end of the travel too"
    );
    assert!(
        (20..30).contains(&sent.len()),
        "one move a frame, till the end"
    );
    let mut after = frame(&mut b, &kitty_bytes('t', false, Kind::Release));
    for _ in 0..16 {
        after.extend(frame(&mut b, b""));
    }
    assert_eq!(after, vec![end], "let go: once, a step later");
    // Once round, and what each step keeps is what it is hit with.
    let mut kept = [0; 16];
    for _ in 0..16 * 8 {
        frame(&mut b, b"");
        kept[b.v()[PI_VIEW_STEP] as usize] = u16_at(b.v(), PI_VIEW_HIT_A) as i32;
    }
    // Step 4 was playing as it went down. This rig sees the step a frame late, presses a frame after
    // that, and a step keeps the frame before it: 48 ms at most, 3146.
    assert_eq!(kept[3], 10000);
    // The first may come within a tap's wait, and keep the sixteenth.
    assert!((36864..=40960).contains(&kept[4]), "step 4: {}", kept[4]);
    for (s, want) in [(5, 49152), (6, 57344), (7, 65535)] {
        assert!(
            (want - 3146..=want).contains(&kept[s]),
            "step {s}: {}",
            kept[s]
        );
    }
    assert_eq!(
        kept[8..11],
        [65535, 65535, 10000],
        "held at the end; let go; left alone"
    );
}

/// §20, D188 (issue 315): with write down while the beat plays, a slider key is recorded into the
/// steps that arrive. The host sends what it always did; a slider key lets no latch go. Held `p`,
/// Shift+`p` in hold, and Shift+`p` in tap, which has no key-up: there it stays until Shift+`p`
/// again or esc.
#[test]
fn write_held_or_latched_and_a_slider_key_records_into_the_steps_that_arrive() {
    let p = |shift, kind| kitty_bytes('p', shift, kind);
    let tapped = vec![b"P".to_vec()];
    let latched = vec![p(true, Kind::Press), p(true, Kind::Release)];
    type Bytes = Vec<Vec<u8>>;
    let ways: [(&str, Mode, Bytes, Bytes); 5] = [
        (
            "p held",
            Mode::Hold,
            vec![p(false, Kind::Press)],
            vec![p(false, Kind::Release)],
        ),
        (
            "Shift+p twice",
            Mode::Hold,
            latched.clone(),
            latched.clone(),
        ),
        ("Shift+p, esc", Mode::Hold, latched, vec![b"\x1b".to_vec()]),
        (
            "tap, Shift+p twice",
            Mode::Tap,
            tapped.clone(),
            tapped.clone(),
        ),
        (
            "tap, Shift+p, esc",
            Mode::Tap,
            tapped,
            vec![b"\x1b".to_vec()],
        ),
    ];
    for (way, mode, down_, up_) in ways {
        let mut b = Band::new(mode);
        let all: Vec<Cmd> = (0..16).map(|s| Cmd::new(PI_CMD_STEP, 0, s, 1)).collect();
        b.cmds(&all);
        b.cmds(&[Cmd::new(PI_CMD_PLAY, 0, 0, 1)]);
        let sent: Vec<Cmd> = down_.iter().flat_map(|x| b.send(x)).collect();
        assert_eq!(sent, vec![down(PI_KEY_WRITE)], "{way}");
        assert!(b.write(), "{way}: write flips on the press");
        let mid = u16_at(b.v(), PI_VIEW_A);
        assert_eq!(b.send(b"t").len(), 1, "{way}: the slider and no key up");
        assert!(
            !b.write(),
            "{way}: write mode as it was, once a slider moved"
        );
        b.run(STEP_FRAMES); // step 1 arrives (play waits for the clock's next step) and takes it
        b.send(b"t");
        b.run(STEP_FRAMES); // step 2
        let sent: Vec<Cmd> = up_.iter().flat_map(|x| b.send(x)).collect();
        assert_eq!(sent, vec![up(PI_KEY_WRITE)], "{way}");
        assert!(!b.write(), "{way}");
        for _ in 0..8 {
            b.send(b"g"); // the hand somewhere else
        }
        b.run(STEP_FRAMES); // step 3, not recorded
        let hand = u16_at(b.v(), PI_VIEW_A);
        assert_eq!(u16_at(b.v(), PI_VIEW_HIT_A), hand, "{way}: step 3");
        b.run(14 * STEP_FRAMES); // round to step 1
        let one = (b.v()[PI_VIEW_STEP], u16_at(b.v(), PI_VIEW_HIT_A));
        b.run(STEP_FRAMES);
        let two = (b.v()[PI_VIEW_STEP], u16_at(b.v(), PI_VIEW_HIT_A));
        assert_eq!((one, two), ((0, mid + 4096), (1, mid + 8192)), "{way}");
    }
}

/// D191, D195 (ENGINE.md §13; issue 322), by the bytes a terminal sends, in hold and in tap:
/// stopped, with write on, `q` turns step 5 on and sound 1 is hit once; `q` again turns it off and
/// it is hit once more. Playing, `z` turns step 13 on and off and nothing is hit by it. The host sends only the
/// key: the rule is the core's.
#[test]
fn a_step_written_while_stopped_is_heard_once_and_playing_it_is_silent() {
    for mode in [Mode::Hold, Mode::Tap] {
        let mut b = Band::new(mode);
        let key = |b: &mut Band, c: char| match mode {
            Mode::Hold => b.key(c),
            Mode::Tap => b.send(c.to_string().as_bytes()),
        };
        let state = |b: &Band| (u16_at(b.v(), PI_VIEW_FIELD), b.v()[PI_VIEW_FIRES]);
        key(&mut b, 'p');
        assert!(b.write());
        assert_eq!(state(&b), (0, 0));
        assert_eq!(key(&mut b, 'q'), vec![down(4), up(4)]);
        assert_eq!(state(&b), (1 << 4, 1), "stopped, on");
        key(&mut b, 'q');
        assert_eq!(state(&b), (0, 2), "stopped, off");
        b.cmds(&[Cmd::new(PI_CMD_PLAY, 0, 0, 1)]);
        assert_eq!(key(&mut b, 'z'), vec![down(12), up(12)]);
        assert_eq!(state(&b), (1 << 12, 2), "playing, on");
        key(&mut b, 'z');
        assert_eq!(state(&b), (0, 2), "playing, off");
    }
}

/// The bank's words (D141, D142, proposed; the words are for Kenny ⚠): `:bank` lists it,
/// `:bank <n>` loads one, `:new` empties; the list closes on esc and takes no key.
#[test]
fn colon_bank_bank_n_and_new() {
    let mut t = T::new(Mode::Tap);
    t.tap(':');
    t.bytes(b"bank\r");
    assert_eq!(t.host.take_actions(), vec![Action::Bank(None)]);
    t.bytes(b":bank 3\r");
    assert_eq!(t.host.take_actions(), vec![Action::Bank(Some(3))]);
    t.bytes(b":new\r");
    assert_eq!(t.host.take_actions(), vec![Action::New]);
    t.bytes(b":bank amen\r");
    assert!(matches!(&t.host.take_actions()[..], [Action::Say(m)] if m.starts_with("which beat?")));
    t.host.overlay = Overlay::Bank(vec!["1  Amen Break".into()]);
    t.tap('1');
    assert_eq!(
        t.host.take_cmds(),
        vec![],
        "keys do nothing under the bank's list"
    );
    t.bytes(b"\x1b[27u");
    assert_eq!(t.host.overlay, Overlay::None);
}

// ---- the colon's list: D155 item 3, D157 items 7 to 13 (issue 204; D157 proposed, O45) ----

use pi_term::host::Shown;

/// `:` opens the list and the line; a row's letter, typed first and alone, shows its row at
/// once; typed on, the line is a command again and the list comes back (D157 items 7 to 9).
#[test]
fn colon_opens_the_list_and_a_letter_alone_shows_its_row() {
    for mode in [Mode::Hold, Mode::Tap] {
        let mut t = T::new(mode);
        assert_eq!(t.host.shown(), None, "no list before the colon");
        if mode == Mode::Hold {
            t.shift(';')
        } else {
            t.tap(':')
        };
        assert_eq!(
            t.host.overlay,
            Overlay::Command(String::new()),
            "the line, as today"
        );
        assert_eq!(t.host.shown(), Some(Shown::List));
        for c in "pkbstlvq".chars() {
            let cmds = if mode == Mode::Hold {
                let mut v = t.press(c);
                v.extend(t.release(c));
                v
            } else {
                t.tap(c)
            };
            assert_eq!(cmds, vec![], "{c}: the keys go to the line");
            assert_eq!(
                t.host.shown(),
                Some(Shown::Row(c)),
                "{c} shows its row at once"
            );
            assert_eq!(
                t.host.overlay,
                Overlay::Command(c.to_string()),
                "the line holds the letter"
            );
            assert_eq!(
                t.host.take_actions(),
                vec![],
                "{c}: nothing happens before enter"
            );
            t.bytes(b"\x7f");
            assert_eq!(
                t.host.shown(),
                Some(Shown::List),
                "back to the list once the letter goes"
            );
        }
        // Not a row's letter: the list stays.
        t.tap('w');
        assert_eq!(t.host.shown(), Some(Shown::List));
        t.bytes(b"\x1b[27u");
        assert_eq!(
            (t.host.overlay.clone(), t.host.shown()),
            (Overlay::None, None),
            "esc shuts it all"
        );
    }
}

/// Enter does what docs/TERMINAL.md's table says: p, t, v keep their row until esc and do
/// nothing else; k is `?`'s helper; s the sounds sheet, as `m`; b the bank, as `:bank`; l the
/// link, as `:link`; q leaves, as `:q`.
#[test]
fn enter_on_a_row_does_what_the_table_says() {
    let mut t = T::new(Mode::Tap);
    for c in ['p', 't', 'v'] {
        t.bytes(format!(":{c}\r").as_bytes());
        assert_eq!(
            t.host.overlay,
            Overlay::Row(c),
            "{c}: the row stays, the line is closed"
        );
        assert_eq!(t.host.shown(), Some(Shown::Row(c)));
        assert_eq!(
            t.host.take_actions(),
            vec![],
            "{c} only shows: v opens nothing"
        );
        assert_eq!(t.tap('1'), vec![], "{c}: keys do nothing under the row");
        t.bytes(b"\x1b[27u");
        assert_eq!(t.host.overlay, Overlay::None, "{c}: esc shuts the row");
    }
    t.bytes(b":k\r");
    assert_eq!(t.host.overlay, Overlay::Helper, "k: the helper, as ?");
    t.bytes(b"\x1b[27u");
    t.bytes(b":s\r");
    assert_eq!(
        t.host.overlay,
        Overlay::Sheet,
        "s: the sounds sheet, to switch, as m"
    );
    assert_eq!(
        t.tap('w'),
        vec![
            Cmd::new(PI_CMD_VOICE, 5, 0, 1),
            Cmd::new(PI_CMD_FIRE, 5, 0, 0)
        ]
    );
    t.bytes(b"\x1b[27u");
    t.bytes(b":b\r");
    assert_eq!(
        t.host.take_actions(),
        vec![Action::Bank(None)],
        "b: the bank's list, as :bank"
    );
    t.bytes(b":b 2\r");
    assert_eq!(
        t.host.take_actions(),
        vec![Action::Bank(Some(2))],
        "b and a number loads that beat"
    );
    t.bytes(b":l\r");
    assert_eq!(
        t.host.take_actions(),
        vec![Action::Link],
        "l: copies the link, as :link"
    );
    t.bytes(b":q\r");
    assert_eq!(
        t.host.take_actions(),
        vec![Action::Quit],
        "q: leaves, as :q"
    );
    t.bytes(b":b\x1b[27u");
    assert_eq!(
        (t.host.overlay.clone(), t.host.take_actions()),
        (Overlay::None, vec![]),
        "esc before enter does nothing"
    );
}

/// A letter followed by more text is a command again: the row goes when the second
/// character comes, and enter does the command (D157 item 9).
#[test]
fn a_letter_typed_on_is_a_command_again() {
    let mut t = T::new(Mode::Tap);
    for (typed, then) in [
        ("bank 3", vec![Action::Bank(Some(3))]),
        ("save x", vec![Action::Save(Some("x".into()))]),
        ("link", vec![Action::Link]),
        ("quit", vec![Action::Quit]),
        ("wq", vec![Action::Save(None), Action::Quit]),
    ] {
        t.tap(':');
        let first = typed.chars().next().unwrap();
        t.tap(first);
        if "pkbstlvq".contains(first) {
            assert_eq!(t.host.shown(), Some(Shown::Row(first)), "{typed}");
        }
        t.bytes(&typed.as_bytes()[1..]);
        assert_eq!(
            t.host.shown(),
            Some(Shown::List),
            "{typed}: typed on, the list again"
        );
        t.bytes(b"\r");
        assert_eq!(t.host.take_actions(), then, "{typed}");
        assert_eq!(t.host.overlay, Overlay::None, "{typed}");
    }
}
