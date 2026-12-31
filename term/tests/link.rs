//! The beat link in the terminal (docs/LINK.md, "Sharing"; D145 item 3, D147; issue 7): `:link`
//! and `:open <link>`, beside `:bank <n>` (bank.rs). The links are the page's byte for byte
//! (`harness/links.mjs`, which runs `web/pi_beat.wasm`, the copy the page runs); every designed
//! case of `fixtures/beat-links.txt` reads here as it does there; `:open` keeps the beat it
//! replaces in rhythm.previous.beat and a refusal changes and writes nothing; a link pasted with
//! its line ends arrives whole on the `:` line. No link's bytes are written here: they are read
//! from the fixture or made by the page's codec when the test runs.
//!
//! SPDX-License-Identifier: MIT
use pi_term::audio::{self, Backend, Shared};
use pi_term::bank::{self, Bank};
use pi_term::beat;
use pi_term::ffi::*;
use pi_term::host::{Action, Host, Mode, Overlay};
use pi_term::input::{Event, Input, Reader};
use pi_term::link::{self, Shown};
use pi_term::screen::{Scene, main_screen, pocket_screen};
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

/// A case of `fixtures/beat-links.txt`: its name, its link, and what it says.
#[derive(Debug, Default)]
struct Case {
    name: String,
    link: String,
    opens: bool,
    file: Option<String>,
    snapshot: Option<usize>,
    own: Option<u32>,
    refused: Option<i32>,
    msg: Option<String>,
}

/// The cases, read as harness/beat.test.mjs reads them ("wrapped" runs to the next blank line).
fn cases() -> Vec<Case> {
    let text = std::fs::read_to_string(repo("fixtures/beat-links.txt")).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<Case> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let l = lines[i];
        i += 1;
        if let Some(n) = l.strip_prefix("case ") {
            out.push(Case {
                name: n.into(),
                ..Case::default()
            });
            continue;
        }
        let Some(c) = out.last_mut() else { continue };
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let (word, rest) = l.split_once(' ').unwrap_or((l, ""));
        match word {
            "link" => {
                c.link = rest.into();
                if c.name == "wrapped" {
                    while i < lines.len() && !lines[i].is_empty() {
                        c.link += "\n";
                        c.link += lines[i];
                        i += 1;
                    }
                }
            }
            "opens" => c.opens = true,
            "text" if !rest.starts_with('|') => c.file = Some(rest.into()),
            "snapshot" => c.snapshot = Some(rest.parse().unwrap()),
            "own" => c.own = Some(rest.parse().unwrap()),
            "refused" => c.refused = Some(rest.parse().unwrap()),
            "msg" => c.msg = Some(rest.into()),
            _ => {}
        }
    }
    out
}

fn case(name: &str) -> Case {
    cases()
        .into_iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("no case {name}"))
}

/// The page's links, as `harness/links.mjs` prints them: (label, link). Node runs the page's own
/// `.wasm`; `make test` needs Node already.
fn page_links() -> Vec<(String, String)> {
    let out = std::process::Command::new("node")
        .arg(repo("harness/links.mjs"))
        .output()
        .expect("Node runs harness/links.mjs: the page's links (make test needs Node)");
    assert!(
        out.status.success(),
        "harness/links.mjs: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    text.lines()
        .map(|l| {
            let at = l.rfind(' ').unwrap();
            (l[..at].to_string(), l[at + 1..].to_string())
        })
        .collect()
}

fn page_link(label: &str) -> String {
    page_links()
        .into_iter()
        .find(|(l, _)| l == label)
        .unwrap_or_else(|| panic!("no page link for {label}"))
        .1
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

fn amen() -> Vec<u8> {
    beat::from_file(&std::fs::read(repo("beats/amen-break.beat")).unwrap())
        .unwrap()
        .snapshot
}

/// What D147's words must say of a beat, worked from its file and the core's view, not from the
/// snapshot bytes link.rs reads: its `name` line and the patterns the view says are used.
fn words_of(file: &str, shared: &Shared) -> (String, String) {
    let text = std::fs::read_to_string(repo(file)).unwrap();
    let name = text
        .lines()
        .find_map(|l| l.strip_prefix("name "))
        .unwrap()
        .trim()
        .to_string();
    let used = pi_term::ffi::u16_at(&shared.view(), PI_VIEW_USED).count_ones();
    let all = if used == 1 {
        "its one pattern".to_string()
    } else {
        format!("all {used} patterns")
    };
    (name, all)
}

#[test]
fn the_terminal_writes_the_page_s_links_byte_for_byte() {
    let page = page_links();
    let cs = cases();
    let order = Bank::compiled().order();
    assert_eq!(
        page.len(),
        cs.iter().filter(|c| c.opens).count() + order.len(),
        "every case that opens and every bank beat"
    );
    for (label, want) in &page {
        let snap = if let Some(name) = label.strip_prefix("case ") {
            let c = cs.iter().find(|c| c.name == name).unwrap();
            link::read(c.link.as_bytes()).unwrap().snapshot
        } else {
            let file = label.strip_prefix("bank ").unwrap();
            beat::from_file(&std::fs::read(repo(&format!("beats/{file}"))).unwrap())
                .unwrap()
                .snapshot
        };
        let got = link::write(&snap).unwrap();
        assert_eq!(&got, want, "{label}: the terminal's link is the page's");
        assert!(
            got.starts_with(
                "https://kinggs.github.io/pocket-instruments/web/rhythm.html#beat=rhythm.1."
            ),
            "{label}: the published address"
        );
        assert_eq!(
            link::read(got.as_bytes()).unwrap().snapshot,
            snap,
            "{label}: it reads back"
        );
    }
}

#[test]
fn every_designed_case_reads_here_as_it_was_worked() {
    let cs = cases();
    assert_eq!(cs.len(), 15, "the fifteen cases the design worked");
    for c in cs {
        match link::read(c.link.as_bytes()) {
            Ok(r) => {
                assert!(c.opens, "{}: opened, but the case is refused", c.name);
                assert_eq!(
                    Some(r.snapshot.len()),
                    c.snapshot,
                    "{}: the snapshot's length",
                    c.name
                );
                assert_eq!(Some(r.own), c.own, "{}: own", c.name);
                if let Some(f) = &c.file {
                    let want = beat::from_file(&std::fs::read(repo(f)).unwrap())
                        .unwrap()
                        .snapshot;
                    assert_eq!(r.snapshot, want, "{}: pib_read of {f}", c.name);
                }
            }
            Err(r) => {
                assert_eq!(Some(r.code), c.refused, "{}: the code ({})", c.name, r.msg);
                assert_eq!(Some(r.msg), c.msg, "{}: the message", c.name);
            }
        }
    }
}

#[test]
fn open_loads_the_link_s_beat_and_keeps_the_one_it_replaced() {
    let d = dir("link-open");
    let path = d.join("rhythm.beat");
    let prev = bank::previous_path(&path);
    let fill = std::fs::read(repo("fixtures/beat-four-and-a-fill.beat")).unwrap();
    let mine = beat::from_file(&fill).unwrap().snapshot;
    let (_out, shared) = running(&mine);
    // The page's link for the Amen (the fixture's link, written again by the page's codec).
    let said = link::open(&shared, Some(&path), &page_link("case amen"));
    assert_eq!(
        bank::snapshot_now(&shared).unwrap(),
        amen(),
        "the link's beat, pib_read of the file byte for byte"
    );
    assert_eq!(
        std::fs::read(&prev).unwrap(),
        fill,
        "the replaced beat kept first, its own text"
    );
    let (name, all) = words_of("beats/amen-break.beat", &shared);
    assert_eq!(
        said,
        format!(
            "opened from a link: the whole beat, {name}, {all} (yours is rhythm.previous.beat)"
        ),
        "D147's words"
    );
    // :e rhythm.previous.beat brings the player's beat back, as after :bank.
    assert_eq!(
        bank::load(
            &shared,
            beat::from_file(&std::fs::read(&prev).unwrap())
                .unwrap()
                .snapshot
        ),
        Some(PI_OK)
    );
    assert_eq!(bank::snapshot_now(&shared).unwrap(), mine);
    // A key in `own` is told as :e tells it.
    let own = case("own");
    let said = link::open(&shared, Some(&path), &own.link);
    assert!(said.starts_with("opened from a link: the whole beat, a beat with no name, no pattern written (yours is rhythm.previous.beat); key 9 used its writer's own sample"), "{said}");
    assert_eq!(
        std::fs::read(&prev).unwrap(),
        fill,
        "the four and a fill kept again"
    );
}

#[test]
fn a_refused_link_changes_nothing_writes_nothing_and_says_why() {
    let d = dir("link-refused");
    let path = d.join("rhythm.beat");
    let prev = bank::previous_path(&path);
    let fill = std::fs::read(repo("fixtures/beat-four-and-a-fill.beat")).unwrap();
    let mine = beat::from_file(&fill).unwrap().snapshot;
    let (_out, shared) = running(&mine);
    let refused: Vec<Case> = cases()
        .into_iter()
        .filter(|c| c.refused.is_some())
        .collect();
    assert_eq!(refused.len(), 8, "every refused case");
    for c in refused {
        let said = link::open(&shared, Some(&path), &c.link);
        assert_eq!(
            said,
            format!(
                "not opened, and nothing changed: {}",
                c.msg.as_ref().unwrap()
            ),
            "{}",
            c.name
        );
        assert_eq!(
            bank::snapshot_now(&shared).unwrap(),
            mine,
            "{}: the beat as it was",
            c.name
        );
        assert!(!prev.exists(), "{}: no previous file written", c.name);
    }
    // A good link with nowhere to keep the beat here: nothing loaded, as for :bank.
    let said = link::open(&shared, None, &case("amen").link);
    assert!(said.starts_with("not loaded: "), "{said}");
    assert_eq!(bank::snapshot_now(&shared).unwrap(), mine);
}

#[test]
fn link_gives_the_page_s_link_with_d147_s_heading_and_offers_it_by_osc_52() {
    let (_out, shared) = running(&amen());
    let shown = link::share(&shared).unwrap();
    assert_eq!(
        shown.link,
        page_link("bank amen-break.beat"),
        "the beat as it is now, as the page links it"
    );
    let (name, all) = words_of("beats/amen-break.beat", &shared);
    assert_eq!(
        shown.heading,
        format!("The whole beat as a link: {name}, {all}")
    );
    let osc = link::osc52(&shown.link);
    let b64 = osc
        .strip_prefix("\x1b]52;c;")
        .and_then(|s| s.strip_suffix('\x07'))
        .unwrap();
    assert_eq!(b64, link::base64(shown.link.as_bytes()));
    // RFC 4648 section 10's vectors.
    for (i, o) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(link::base64(i.as_bytes()), o);
    }
    // One pattern: "its one pattern" (D147).
    let one = beat::from_file(&std::fs::read(repo("beats/floor.beat")).unwrap())
        .unwrap()
        .snapshot;
    assert_eq!(link::all(&one), "its one pattern");
}

#[test]
fn the_round_trip_page_terminal_page() {
    // The page's link opened here, then :link: the page's link again, and the page's reader
    // (harness/links.mjs reads every case through pib_link_read in pi_beat.wasm) gives it back.
    let d = dir("link-round");
    let (_out, shared) = running(&beat::from_file(bank::EMPTY).unwrap().snapshot);
    let page = page_link("case amen");
    assert!(
        link::open(&shared, Some(&d.join("rhythm.beat")), &page).starts_with("opened from a link")
    );
    let ours = link::share(&shared).unwrap().link;
    assert_eq!(ours, page, "page, terminal, page: the same link");
    let out = std::process::Command::new("node")
        .arg(repo("beat/beat.mjs"))
        .arg("pack")
        .arg(&ours)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        out.stdout,
        beat::to_file(&amen()).unwrap(),
        "the page's codec reads the terminal's link to the Amen's text"
    );
}

// ---- the `:` line and the overlay ----

struct T {
    host: Host,
    reader: Reader,
}

impl T {
    fn new() -> T {
        T {
            host: Host::new(Mode::Tap),
            reader: Reader::new(),
        }
    }
    fn bytes(&mut self, b: &[u8]) -> Vec<Cmd> {
        for e in self.reader.feed_events(b) {
            match e {
                Event::Input(Input::Key(k)) => self.host.key(k),
                Event::Paste(p) => self.host.paste(&p.0),
                _ => {}
            }
        }
        self.host.take_cmds()
    }
}

#[test]
fn colon_link_and_colon_open_a_link_and_e_a_file_as_before() {
    let mut t = T::new();
    t.bytes(b":link\r");
    assert_eq!(t.host.take_actions(), vec![Action::Link]);
    let amen = case("amen").link;
    t.bytes(format!(":open {amen}\r").as_bytes());
    assert_eq!(t.host.take_actions(), vec![Action::OpenLink(amen.clone())]);
    t.bytes(format!(":e {amen}\r").as_bytes());
    assert_eq!(
        t.host.take_actions(),
        vec![Action::OpenLink(amen.clone())],
        ":e is :open"
    );
    let bare = case("bare").link;
    t.bytes(format!(":open {bare}\r").as_bytes());
    assert_eq!(
        t.host.take_actions(),
        vec![Action::OpenLink(bare)],
        "the fragment alone"
    );
    t.bytes(b":e mine.beat\r");
    assert_eq!(
        t.host.take_actions(),
        vec![Action::Open("mine.beat".into())],
        "a file, as before"
    );
    t.bytes(b":open\r");
    assert!(matches!(&t.host.take_actions()[..], [Action::Say(m)] if m.starts_with("open what?")));
}

#[test]
fn a_link_pasted_with_its_line_ends_arrives_whole_on_the_colon_line() {
    let mut t = T::new();
    let wrapped = case("wrapped").link;
    assert!(wrapped.contains('\n'));
    // ":open " typed, the link pasted (bracketed, line ends and all, split across two reads), enter.
    t.bytes(b":open ");
    let paste = format!("\x1b[200~{wrapped}\r\n\x1b[201~");
    let (a, b) = paste.as_bytes().split_at(paste.len() / 2);
    t.bytes(a);
    assert!(
        t.host.take_actions().is_empty(),
        "nothing until the paste ends"
    );
    t.bytes(b);
    assert!(
        matches!(&t.host.overlay, Overlay::Command(c) if !c.contains('\n') && c.len() > 480),
        "still on the line, its line ends dropped"
    );
    t.bytes(b"\r");
    let acts = t.host.take_actions();
    let [Action::OpenLink(l)] = &acts[..] else {
        panic!("{acts:?}")
    };
    assert_eq!(
        link::read(l.as_bytes()).unwrap().snapshot,
        amen(),
        "the whole link"
    );
    // The line shows its end while it is long: the cursor and the last characters in sight.
    t.bytes(b":open ");
    t.bytes(format!("\x1b[200~{}\x1b[201~", case("amen").link).as_bytes());
    let v = [0u8; PI_VIEW_SIZE];
    let weave = [0u8; PI_WEAVE_CELLS];
    let g = main_screen(&Scene {
        view: &v,
        weave: &weave,
        cores: 0,
        flicker: false,
        host: &t.host,
        message: None,
        pattern: None,
    });
    let row: String = (0..80).map(|x| g.at(x, 23).ch()).collect();
    let tail: String = case("amen")
        .link
        .chars()
        .rev()
        .take(20)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    assert!(row.starts_with(" :…") && row.contains(&tail), "{row}");
    // A paste outside the command line plays nothing.
    t.bytes(b"\x1b");
    t.host.overlay = Overlay::None;
    assert_eq!(
        t.bytes(b"\x1b[200~1234qwer\x1b[201~"),
        vec![],
        "a paste is not keys"
    );
}

#[test]
fn the_link_is_drawn_whole_for_a_selection_or_said_too_long_for_the_screen() {
    let v = [0u8; PI_VIEW_SIZE];
    let weave = [0u8; PI_WEAVE_CELLS];
    let mut h = Host::new(Mode::Hold);
    let page = page_link("bank amen-break.beat");
    let heading = format!("The whole beat as a link: {}", "Amen Break, all 4 patterns");
    h.overlay = Overlay::Link(Shown {
        heading: heading.clone(),
        link: page.clone(),
    });
    let s = Scene {
        view: &v,
        weave: &weave,
        cores: 0,
        flicker: false,
        host: &h,
        message: None,
        pattern: None,
    };
    let g = main_screen(&s);
    let text = g.plain();
    assert!(
        text.lines().nth(1).unwrap().contains(&heading) && text.contains("esc closes"),
        "{text}"
    );
    // Rows 3 on, the link's characters and nothing else: joined, they are the link.
    let joined: String = text.lines().skip(3).take(20).map(|l| l.trim()).collect();
    assert!(
        joined.starts_with(&page),
        "the link, whole, a row at a time:\n{text}"
    );
    let selected: String = text
        .lines()
        .skip(3)
        .take_while(|l| !l.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        link::read(selected.as_bytes()).unwrap().snapshot,
        amen(),
        "the rows as a selection copies them, line ends and margins, read"
    );
    // 48 by 10 has no room for the Amen's 542 characters (480 before D151): said, not shown in part.
    let p = pocket_screen(&s).plain();
    assert!(
        p.contains("more than this") && !p.contains("beat=rhythm"),
        "{p}"
    );
    // Over 2 000 characters, the length warning (the worst beat's link).
    let worst = link::write(&link::read(case("worst").link.as_bytes()).unwrap().snapshot).unwrap();
    h.overlay = Overlay::Link(Shown {
        heading,
        link: worst.clone(),
    });
    let text = main_screen(&Scene {
        view: &v,
        weave: &weave,
        cores: 0,
        flicker: false,
        host: &h,
        message: None,
        pattern: None,
    })
    .plain();
    assert!(
        text.contains(&format!("This link is long ({} characters)", worst.len()))
            && text.contains("more than this screen"),
        "{text}"
    );
    assert!(
        link::long_warning(&"x".repeat(2000)).is_none()
            && link::long_warning(&"x".repeat(2001)).is_some()
    );
}
