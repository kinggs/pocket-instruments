//! `pocket-instruments`: the instruments, played in a terminal (docs/TERMINAL.md; D123, D125).
//!
//! SPDX-License-Identifier: MIT
use pi_term::audio::{self, Shared};
use pi_term::bank::{self, Bank};
use pi_term::ffi::*;
use pi_term::host::{self, Action, Host, Mode, Overlay, Room};
use pi_term::input::{Event, Input, KITTY_FLAGS, Reader};
use pi_term::menu::{self, Choice, Intro, Menu};
use pi_term::settings::{self, Settings};
use pi_term::signals::{self, Signal};
use pi_term::words::words;
use pi_term::{beat, link, pattern, screen};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use pi_term::HELP;

/// The terminal, set up once for the menu and every instrument it starts.
struct Term {
    out: std::io::Stdout,
    rx: mpsc::Receiver<Vec<u8>>,
    reader: Reader,
    pending: Vec<Event>,
    mode: Mode,
    why: &'static str,
    painter: screen::Painter,
    /// A signal said to leave: the exit status.
    leave: Option<i32>,
}

impl Term {
    fn take_input(&mut self) {
        match signals::take() {
            Some(Signal::Leave(status)) => self.leave = Some(status),
            Some(Signal::Stop) => {
                let keys = KEYS_PUSHED.load(Ordering::SeqCst);
                restore();
                signals::stop();
                let _ = crossterm::terminal::enable_raw_mode();
                set_up(&mut self.out);
                if keys {
                    push_keys(&mut self.out);
                }
                self.painter.invalidate();
                // What was held came up somewhere else.
                self.pending.push(Event::Input(Input::FocusOut));
            }
            None => {}
        }
        while let Ok(bytes) = self.rx.try_recv() {
            self.pending.extend(self.reader.feed_events(&bytes));
        }
    }
    fn draw(&mut self, grid: screen::Grid) {
        if !SET_UP.load(Ordering::SeqCst) {
            return; // a panic elsewhere put the terminal back: it is not ours to draw on
        }
        let s = self.painter.paint(grid);
        if s.len() > "\x1b[0m".len() {
            let _ = self.out.write_all(s.as_bytes());
            let _ = self.out.flush();
        }
    }
}

/// How an instrument was left (D125 item 3).
enum Left {
    Menu,
    Quit,
}

/// Whether the terminal is set up, and whether its key reports were asked for: what there is to undo.
static SET_UP: AtomicBool = AtomicBool::new(false);
static KEYS_PUSHED: AtomicBool = AtomicBool::new(false);

/// The other screen, the cursor hidden, and focus in and out and pastes bracketed asked for (a link
/// pasted on the `:` line arrives whole, its line ends not read as enter: docs/LINK.md, `:open`).
fn set_up(out: &mut std::io::Stdout) {
    SET_UP.store(true, Ordering::SeqCst);
    let _ = crossterm::execute!(out, crossterm::terminal::EnterAlternateScreen);
    let _ = out.write_all(b"\x1b[?25l\x1b[?1004h\x1b[?2004h");
    let _ = out.flush();
}

/// The kitty keyboard protocol, on the other screen's own stack.
fn push_keys(out: &mut std::io::Stdout) {
    KEYS_PUSHED.store(true, Ordering::SeqCst);
    let _ = out.write_all(format!("\x1b[>{KITTY_FLAGS}u").as_bytes());
    let _ = out.flush();
}

/// Puts the terminal back however we leave: once, and only what was set. The key reports are a stack,
/// and one pop too many would take the shell's or another program's.
fn restore() {
    if !SET_UP.swap(false, Ordering::SeqCst) {
        let _ = crossterm::terminal::disable_raw_mode();
        return;
    }
    let mut out = std::io::stdout();
    if KEYS_PUSHED.swap(false, Ordering::SeqCst) {
        let _ = out.write_all(b"\x1b[<u");
    }
    let _ = out.write_all(b"\x1b[?1004l\x1b[?2004l\x1b[0m\x1b[?25h");
    let _ = crossterm::execute!(out, crossterm::terminal::LeaveAlternateScreen);
    let _ = crossterm::terminal::disable_raw_mode();
}

fn fail(e: impl std::fmt::Display, code: i32) -> ! {
    eprintln!("pocket-instruments: {}", screen::printable(&e.to_string()));
    std::process::exit(code);
}

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let args = settings::parse_args(&argv).unwrap_or_else(|e| fail(e, 2));
    if args.help {
        println!("{}", *HELP);
        return;
    }
    if args.version {
        println!(
            "pocket-instruments {} (commit {}, engine ABI {})",
            env!("PI_VERSION"),
            env!("PI_COMMIT"),
            unsafe { pi_abi_version() }
        );
        return;
    }
    if unsafe { pi_abi_version() } != PI_ABI_VERSION {
        fail(
            format!(
                "the engine's ABI is {}, this host's {PI_ABI_VERSION}",
                unsafe { pi_abi_version() }
            ),
            1,
        );
    }
    let config_path = settings::config_path();
    let config = match &config_path {
        Some(p) => settings::read_config(p).unwrap_or_else(|e| fail(e, 2)),
        None => settings::Config::default(),
    };
    let s = settings::resolve(&args, &config, &settings::Env::read());

    signals::watch();
    if let Err(e) = crossterm::terminal::enable_raw_mode() {
        fail(format!("not a terminal ({e})"), 1);
    }
    let prev = std::panic::take_hook();
    let main_thread = std::thread::current().id();
    std::panic::set_hook(Box::new(move |info| {
        restore();
        prev(info);
        if std::thread::current().id() != main_thread {
            signals::panicked();
        }
    }));
    let mut out = std::io::stdout();
    set_up(&mut out);
    // Ask whether the kitty keyboard protocol is on (its query, then the device attributes).
    let _ = out.write_all(b"\x1b[?u\x1b[c");
    let _ = out.flush();

    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin();
        let mut buf = [0u8; 4096];
        while let Ok(n) = stdin.read(&mut buf) {
            if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                break;
            }
        }
    });

    // The protocol's answer: its flags before the device attributes, within half a second.
    let mut reader = Reader::new();
    let mut early = Vec::new();
    let mut protocol = false;
    let deadline = Instant::now() + Duration::from_millis(500);
    'ask: while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        let Ok(bytes) = rx.recv_timeout(left) else {
            break;
        };
        for i in reader.feed_events(&bytes) {
            match i {
                Event::Input(Input::Flags(_)) => protocol = true,
                Event::Input(Input::DeviceAttributes) => break 'ask,
                other => early.push(other),
            }
        }
    }
    let herdr = std::env::var_os("HERDR_ENV").is_some_and(|v| v == "1");
    let mode = s.keys.0.unwrap_or(if protocol && !herdr {
        Mode::Hold
    } else {
        Mode::Tap
    });
    if protocol {
        push_keys(&mut out);
    }
    let why = match (s.keys.0, protocol, herdr) {
        (Some(_), ..) => "as asked",
        (None, true, false) => "this terminal reports key-up",
        (None, true, true) => "herdr's key-up is not real",
        (None, false, _) => "this terminal reports no key-up",
    };
    let mut t = Term {
        out,
        rx,
        reader,
        pending: early,
        mode,
        why,
        painter: screen::Painter::new(s.mono.0),
        leave: None,
    };
    let mut report = Vec::new();

    match args.instrument {
        Some(_) => {
            if let Err(e) = rhythm(&mut t, &s, false, &mut report) {
                restore();
                fail(e, 1);
            }
        }
        None => {
            let path = config_path.as_ref().map(|p| p.display().to_string());
            let there = config_path.as_ref().is_some_and(|p| p.exists());
            let mut m = Menu::default();
            let mut note: Option<String> = None;
            'menu: loop {
                t.take_input();
                if t.leave.is_some() {
                    break;
                }
                for i in std::mem::take(&mut t.pending) {
                    let Event::Input(Input::Key(e)) = i else {
                        continue;
                    };
                    match m.key(e) {
                        Choice::Stay => {}
                        Choice::Quit => break 'menu,
                        Choice::Start(_) => {
                            t.painter.invalidate();
                            match rhythm(&mut t, &s, true, &mut report) {
                                Ok(Left::Quit) => break 'menu,
                                Ok(Left::Menu) => note = None,
                                Err(e) => note = Some(e),
                            }
                            t.painter.invalidate();
                        }
                    }
                }
                let intro = Intro {
                    settings: &s,
                    mode: t.mode,
                    why: t.why,
                    config: path.as_deref().map(|p| (p, there)),
                    note: note.as_deref(),
                    version: env!("PI_VERSION"),
                    help: &HELP,
                };
                let (w, h) = crossterm::terminal::size()
                    .map(|(w, h)| (w as usize, h as usize))
                    .unwrap_or((80, 24));
                let grid = if w >= 80 && h >= 24 && !s.pocket {
                    menu::intro_screen(&m, &intro)
                } else if w >= 48 && h >= 10 {
                    menu::intro_pocket(&m, &intro)
                } else {
                    menu::intro_tiny(w, h)
                };
                t.draw(grid);
                std::thread::sleep(Duration::from_millis(16));
            }
        }
    }
    restore();
    // Said on the terminal itself, outside the grid, and a beat's name or a path may be among
    // them: printable only, as the grid draws them.
    for line in report {
        // Not eprintln, which panics when the terminal is gone (SIGHUP).
        let _ = writeln!(
            std::io::stderr(),
            "pocket-instruments: {}",
            screen::printable(&line)
        );
    }
    if let Some(status) = t.leave {
        std::process::exit(status);
    }
}

/// Rhythm, until it is left. Lines for the terminal after it is put back go in `report`.
fn rhythm(
    t: &mut Term,
    s: &Settings,
    from_menu: bool,
    report: &mut Vec<String>,
) -> Result<Left, String> {
    let beat_path: Option<PathBuf> = s.beat.clone().or_else(beat::default_path);
    // D142 (proposed): with no file at the beat's path, a new player, so the bank's first beat.
    let bank_ = Bank::compiled();
    let opened = Some(beat::open_or_default(beat_path.as_deref(), &bank_));
    let shared = Shared::new();
    let mut load_note = opened.as_ref().and_then(|o| o.note.clone());
    let mut refused = false;
    let (output, sound) = audio::start(s.audio.0, 1, shared.clone(), |e| {
        if let Some(b) = opened.as_ref().and_then(|o| o.snapshot.as_ref()) {
            let r = e.load(b);
            if r != PI_OK {
                refused = true;
            }
        }
    })?;
    if refused && let Some(p) = &beat_path {
        load_note = Some(beat::left_alone(p, "the engine refused it"));
    }
    // The file the beat is saved to by itself: not one that is there and was not read, which is
    // left alone (docs/TERMINAL.md, "The beat"). `:w FILE` still saves anywhere asked.
    let autosave: Option<PathBuf> = beat_path
        .clone()
        .filter(|_| !refused && opened.as_ref().is_none_or(|o| o.writable));
    // The footer has 78 cells and a refusal's line and column can run past them: the whole
    // line is said again on the terminal after leaving.
    if autosave.is_none() {
        if let (Some(p), Some(n)) = (&beat_path, &load_note) {
            report.push(format!("{n} ({})", p.display()));
        }
    } else if let Some(n) = load_note
        .as_ref()
        .filter(|n| n.starts_with("started empty"))
    {
        report.push(n.clone()); // the bank's default did not open: the whole line, after leaving
    }

    let mut host = Host::new(t.mode);
    host.scale = s.scale;
    // The colon's list (D157 items 8 and 10, proposed): `q`'s words, the bank, what is in force.
    let config = settings::config_path().map(|p| (p.display().to_string(), p.exists()));
    host.menu = host::menu_info(
        s,
        t.mode,
        t.why,
        config.as_ref().map(|(p, there)| (p.as_str(), *there)),
        from_menu,
        bank_.menu(),
    );
    // A test aid, not an option: Hyprland's `send_key_state` moves focus to the window and back
    // around every event it sends, and foot says so, which lets every held key go (as the page
    // does on blur). The end-to-end check sets this to hold keys across its events.
    let keep_on_blur = std::env::var_os("PI_RHYTHM_TEST_IGNORE_FOCUS").is_some();
    let mut cores = screen::Cores::default();
    let t0 = Instant::now();
    let leave = if from_menu { ":q menu" } else { ":q quits" };
    let mode_word = if t.mode == Mode::Hold { "hold" } else { "tap" };
    // The status line has 78 cells: the sound's name goes when the line would not fit.
    let opening = [
        format!(
            "{mode_word} keys: {}. sound: {sound}. ? every key, {leave}",
            t.why
        ),
        format!("{mode_word} keys: {}. ? every key, {leave}", t.why),
    ]
    .into_iter()
    .find(|m| m.chars().count() <= 78)
    .unwrap_or_else(|| format!("{mode_word} keys. ? every key, {leave}"));
    let mut message: Option<(String, Instant)> = Some((
        load_note.unwrap_or(opening),
        Instant::now() + Duration::from_secs(6),
    ));
    let mut last_gen = shared.generation.load(Ordering::Acquire);
    let mut save_due: Option<Instant> = None;
    let mut left: Option<Left> = None;

    let save_now = |shared: &Shared, path: &PathBuf| -> Result<(), String> {
        let b = bank::snapshot_now(shared)?;
        let bytes = beat::to_file(&b)?;
        beat::write(path, &bytes).map_err(|e| format!("could not write {}: {e}", path.display()))
    };

    let mut watch = pattern::Watch::default();
    while left.is_none() {
        let (w, h) = crossterm::terminal::size()
            .map(|(w, h)| (w as usize, h as usize))
            .unwrap_or((80, 24));
        host.room = Room::of(w, h, s.pocket);
        t.take_input();
        if t.leave.is_some() {
            break; // a signal: as Ctrl+Q, below
        }
        let (view, all) = shared.view_held();
        host.see(view, all);
        host.tick(t0.elapsed().as_millis() as u64);
        for c in host.take_cmds() {
            shared.push(c);
        }
        for i in std::mem::take(&mut t.pending) {
            match i {
                Event::Input(Input::Key(e)) => {
                    let said = words(&host.view, &host, 78);
                    host.key(e);
                    // The words a press changes come before a message that was there (⚠ D225 item 8).
                    let now = words(&host.view, &host, 78);
                    if now != said && !now.1.is_empty() {
                        message = None;
                    }
                }
                Event::Input(Input::FocusOut) if !keep_on_blur => host.focus_lost(),
                Event::Paste(p) => host.paste(&p.0),
                _ => {}
            }
            for c in host.take_cmds() {
                shared.push(c);
            }
        }
        for a in host.take_actions() {
            match a {
                Action::Quit => left = Some(if from_menu { Left::Menu } else { Left::Quit }),
                Action::QuitAll => left = Some(Left::Quit),
                Action::Say(m) => message = Some((m, Instant::now() + Duration::from_secs(4))),
                Action::Save(file) => {
                    let path = file.map(PathBuf::from).or_else(|| autosave.clone());
                    let said = match path {
                        Some(p) => match save_now(&shared, &p) {
                            Ok(()) => format!("saved {}", p.display()),
                            Err(e) => e,
                        },
                        None if beat_path.is_some() => {
                            "the beat file was not read, so it is left alone: save with :w FILE"
                                .into()
                        }
                        None => "nowhere to save: give a file, :w FILE".into(),
                    };
                    message = Some((said, Instant::now() + Duration::from_secs(4)));
                }
                Action::Open(file) => {
                    let said = match std::fs::read(&file)
                        .map_err(|e| e.to_string())
                        .and_then(|b| beat::from_file(&b))
                    {
                        Ok(beat::Read {
                            snapshot: bytes,
                            own,
                        }) => match bank::load(&shared, bytes) {
                            Some(PI_OK) => {
                                beat::own_note(own).unwrap_or_else(|| format!("opened {file}"))
                            }
                            Some(code) => {
                                format!("{file} is not a beat this engine reads ({code})")
                            }
                            None => "the engine did not answer".into(),
                        },
                        Err(e) => format!("{file} not opened: {e}"),
                    };
                    host.beat_opened();
                    message = Some((said, Instant::now() + Duration::from_secs(4)));
                }
                // The bank (docs/BANK.md; D141, D142, proposed): `:bank` lists it on the display;
                // `:bank <n>` and `:new` load through the same load `:e` uses, after the beat
                // here is kept in rhythm.previous.beat (`:e` opens it again).
                Action::Bank(None) => host.overlay = Overlay::Bank(bank_.menu()),
                // The link (docs/LINK.md, "Sharing"; D145 item 3, D147). `:link` shows it over the
                // display and offers it to the terminal's clipboard by OSC 52 ⚠; `:open <link>`
                // loads as `:bank <n>` does, after the beat here is kept in rhythm.previous.beat.
                Action::Link => match link::share(&shared) {
                    Ok(shown) => {
                        let _ = t.out.write_all(link::osc52(&shown.link).as_bytes());
                        let _ = t.out.flush();
                        host.overlay = Overlay::Link(shown);
                    }
                    Err(e) => {
                        message = Some((
                            format!("no link: {e}"),
                            Instant::now() + Duration::from_secs(6),
                        ))
                    }
                },
                Action::OpenLink(l) => {
                    let said = link::open(&shared, beat_path.as_deref(), &l);
                    if said.starts_with("opened") {
                        host.beat_opened();
                    }
                    // The footer has 78 cells: a longer line is said again after leaving, whole.
                    if said.chars().count() > 78 {
                        report.push(said.clone());
                    }
                    message = Some((said, Instant::now() + Duration::from_secs(6)));
                }
                Action::Bank(Some(_)) | Action::New => {
                    let got = match &a {
                        Action::Bank(Some(n)) => bank_
                            .read(*n)
                            .map(|(file, r)| (bank::name_of(&r.snapshot), file, r.snapshot)),
                        _ => beat::from_file(bank::EMPTY)
                            .map(|r| ("the empty beat".to_string(), String::new(), r.snapshot)),
                    };
                    let said = match (got, &beat_path) {
                        (Err(why), _) => format!("not loaded: {why}"),
                        (Ok(_), None) => {
                            "not loaded: there is nowhere to keep the beat here (no beat file)"
                                .into()
                        }
                        (Ok((name, file, snap)), Some(p)) => {
                            let prev = bank::previous_path(p);
                            match bank::replace(&shared, &prev, snap) {
                                Ok(()) => {
                                    host.beat_opened();
                                    let what = if name.is_empty() { file } else { name };
                                    let kept = prev
                                        .file_name()
                                        .map(|n| n.to_string_lossy().into_owned())
                                        .unwrap_or_default();
                                    format!("{what}; the last beat kept: :e {kept}")
                                }
                                Err(e) => e,
                            }
                        }
                    };
                    message = Some((said, Instant::now() + Duration::from_secs(6)));
                }
            }
        }
        // Save a second after the beat last changed.
        let g = shared.generation.load(Ordering::Acquire);
        if g != last_gen {
            last_gen = g;
            save_due = Some(Instant::now() + Duration::from_secs(1));
        }
        if save_due.is_some_and(|t| Instant::now() >= t) {
            save_due = None;
            if let Some(p) = &autosave
                && let Err(e) = save_now(&shared, p)
            {
                message = Some((e, Instant::now() + Duration::from_secs(4)));
            }
        }

        let (view, taken) = shared.view_taken();
        let now_ms = t0.elapsed().as_millis() as u64;
        let lit = cores.update(&view, now_ms);
        let woven = weave(&view, s.reduced.0);
        if message.as_ref().is_some_and(|(_, t)| Instant::now() >= *t) {
            message = None;
        }
        let flicker = screen::flicker_lit(now_ms, s.reduced.0);
        // Only while it is shown: a snapshot is work for the audio thread.
        let up = host.pattern_up();
        let seen = up.then(|| watch.look(&shared, &view, taken, now_ms));
        let seen = seen.flatten();
        let scene = screen::Scene {
            view: &view,
            weave: &woven,
            cores: lit,
            flicker,
            host: &host,
            message: message.as_ref().map(|(m, _)| m.as_str()),
            pattern: seen.as_ref(),
        };
        let grid = match host.room {
            Room::Wide => screen::wide_screen(&scene),
            Room::Main => screen::main_screen(&scene),
            Room::Pocket => screen::pocket_screen(&scene),
            Room::Tiny => screen::tiny_screen(w, h),
        };
        t.draw(grid);
        std::thread::sleep(Duration::from_millis(16));
    }

    // Let every key go, save, and stop the sound.
    host.let_go();
    host.release_all_keys();
    for c in host.take_cmds() {
        shared.push(c);
    }
    std::thread::sleep(Duration::from_millis(60));
    if let Some(p) = &autosave
        && let Err(e) = save_now(&shared, p)
    {
        report.push(e);
    }
    drop(output);
    let x = shared.xruns.load(Ordering::Relaxed);
    if x > 0 {
        report.push(format!("{x} sound dropouts (xruns) while playing rhythm"));
    }
    Ok(left.unwrap_or(Left::Quit))
}
