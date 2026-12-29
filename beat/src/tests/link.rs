//! The beat link (`docs/LINK.md`, D143): the cases worked by hand before any code
//! (`fixtures/beat-links.txt`, made by a stock zlib, not by this crate), a round trip for every
//! beat this crate can write, the encoder's lengths beside the design's, and a fuzz of the
//! reader, which takes input from anyone.

use super::fuzz::{Rng, random_snapshot};
use super::*;
use crate::link::{PREFIX, adler32, data_of, inflate_b64, link_write_capped};
use crate::{
    DATA_MAX, ERR_LINK, ERR_LONG, ERR_NEWER, ERR_ROOM, ERR_SNAPSHOT, ERR_TEXT, LINK_MAX, link_read,
    link_text, link_write,
};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const CASES: &str = include_str!("../../../fixtures/beat-links.txt");

/// One case of `fixtures/beat-links.txt`, as its header says.
#[derive(Default, Debug)]
struct Case {
    name: String,
    link: String,
    opens: bool,
    text_file: Option<String>,
    text_lines: Vec<String>,
    text_bytes: Option<usize>,
    text_sha256: Option<String>,
    snapshot: Option<usize>,
    own: Option<u32>,
    says: Option<String>,
    refused: Option<i32>,
    msg: Option<String>,
}

fn cases() -> Vec<Case> {
    let mut out: Vec<Case> = Vec::new();
    let mut lines = CASES.lines().peekable();
    while let Some(l) = lines.next() {
        if let Some(name) = l.strip_prefix("case ") {
            out.push(Case {
                name: name.to_string(),
                ..Case::default()
            });
            continue;
        }
        let Some(c) = out.last_mut() else { continue };
        let (word, rest) = l.split_once(' ').unwrap_or((l, ""));
        match word {
            "link" => {
                let mut link = rest.to_string();
                if c.name == "wrapped" {
                    // Its line ends are part of the case: the link runs to the next blank line.
                    while let Some(more) = lines.peek() {
                        if more.is_empty() {
                            break;
                        }
                        link.push('\n');
                        link.push_str(lines.next().unwrap());
                    }
                }
                c.link = link;
            }
            "opens" => c.opens = true,
            "text" if rest.starts_with('|') => c.text_lines.push(rest[1..].to_string()),
            "text" => c.text_file = Some(rest.to_string()),
            "text-bytes" => c.text_bytes = Some(rest.parse().unwrap()),
            "text-sha256" => c.text_sha256 = Some(rest.to_string()),
            "snapshot" => c.snapshot = Some(rest.parse().unwrap()),
            "own" => c.own = Some(rest.parse().unwrap()),
            "says" => c.says = Some(rest.to_string()),
            "refused" => c.refused = Some(rest.parse().unwrap()),
            "msg" => c.msg = Some(rest.to_string()),
            _ => assert!(
                l.is_empty() || l.starts_with('#'),
                "beat-links.txt: a line no case takes: {l}"
            ),
        }
    }
    out
}

/// SHA-256 (FIPS 180-4), for the one case that names its text by its hash. Test code only.
fn sha256(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 {
        m.push(0);
    }
    m.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for block in m.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(block[4 * i..4 * i + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [
                t1.wrapping_add(t2),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[test]
fn sha256_is_sha256() {
    assert_eq!(
        sha256(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

/// What a host says on opening for each key in `own` (`pi_beat.h`'s words, D34).
fn says_for(own: u32) -> String {
    (0..16)
        .filter(|k| own >> k & 1 == 1)
        .map(|k| {
            format!(
                "key {} used its writer's own sample; playing the starter pack's",
                k + 1
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// Through the C ABI, as a host calls it: the code, the snapshot, own and the message, and
/// whether a refusal left the snapshot and own as they were.
fn through_abi(link: &[u8]) -> (i32, Vec<u8>, u32, String, bool) {
    let mut work = vec![0u8; 2 * TEXT_MAX]; // more room than it needs: the cap, not the room, stops a long text
    let mut snap = vec![0xEEu8; SIZE];
    let mut own = 0xDEAD_BEEFu32;
    let mut msg = vec![0xEEu8; MSG_MAX];
    // SAFETY: each buffer is the length given.
    let n = unsafe {
        crate::pib_link_read(
            link.as_ptr(),
            link.len() as u32,
            work.as_mut_ptr(),
            work.len() as u32,
            snap.as_mut_ptr(),
            snap.len() as u32,
            &mut own,
            msg.as_mut_ptr(),
            msg.len() as u32,
        )
    };
    let end = msg
        .iter()
        .position(|b| *b == 0)
        .expect("the message ends with a zero byte");
    let m = String::from_utf8(msg[..end].to_vec()).expect("a message is UTF-8");
    let untouched = snap.iter().all(|b| *b == 0xEE) && own == 0xDEAD_BEEF;
    if n >= 0 {
        snap.truncate(n as usize);
    }
    (n, snap, own, m, untouched)
}

#[test]
fn every_designed_case_reads_as_worked_by_hand() {
    let all = cases();
    let names: Vec<&str> = all.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "amen",
            "empty",
            "own",
            "worst",
            "newer-form",
            "newer-beat",
            "damaged",
            "cut",
            "sampler",
            "not-a-beat",
            "too-long",
            "bomb",
            "wrapped",
            "bare",
            "elsewhere"
        ],
        "the cases the design worked"
    );
    for c in &all {
        let (n, snap, own, msg, untouched) = through_abi(c.link.as_bytes());
        let name = &c.name;
        if c.opens {
            assert!(n > 0, "{name}: refused {n}: {msg}");
            assert!(msg.is_empty(), "{name}: no message when it opens");
            // The text it decoded.
            let mut work = vec![0u8; TEXT_MAX];
            let len = link_text(c.link.as_bytes(), &mut work).unwrap_or_else(|(_, m)| {
                panic!("{name}: {}", String::from_utf8_lossy(m.as_bytes()))
            });
            let text = &work[..len];
            if let Some(f) = &c.text_file {
                assert_eq!(
                    text,
                    std::fs::read(format!("{ROOT}/{f}")).unwrap().as_slice(),
                    "{name}: the text is {f}, byte for byte"
                );
            }
            if !c.text_lines.is_empty() {
                let want: String = c.text_lines.iter().map(|l| format!("{l}\n")).collect();
                assert_eq!(
                    String::from_utf8_lossy(text),
                    want,
                    "{name}: the text's lines"
                );
            }
            if let Some(b) = c.text_bytes {
                assert_eq!(text.len(), b, "{name}: the text's length");
            }
            if let Some(h) = &c.text_sha256 {
                assert_eq!(&sha256(text), h, "{name}: the text's hash");
            }
            assert_eq!(
                Some(snap.len()),
                c.snapshot,
                "{name}: the snapshot's length"
            );
            // The bytes are pib_read's of that text.
            let mut direct = vec![0u8; SIZE];
            let r = read(text, &mut direct)
                .unwrap_or_else(|_| panic!("{name}: pib_read refused the text"));
            assert_eq!(snap, &direct[..r.len], "{name}: pib_read's bytes");
            assert_eq!(Some(own), c.own, "{name}: own");
            if let Some(s) = &c.says {
                assert_eq!(&says_for(own), s, "{name}: what a host says");
            }
        } else {
            assert_eq!(Some(n), c.refused, "{name}: the code ({msg})");
            assert_eq!(Some(&msg), c.msg.as_ref(), "{name}: the message");
            assert!(
                untouched,
                "{name}: a refusal writes nothing to the snapshot or own"
            );
            assert!(msg.len() < MSG_MAX, "{name}: the message fits PIB_MSG_MAX");
        }
    }
}

/// The links `link_write` gives: read back to the same bytes, and the data what `data_of` says.
fn link_of(snap: &[u8], own: u16) -> String {
    let mut work = vec![0u8; TEXT_MAX];
    let mut out = vec![0u8; LINK_MAX];
    let n = link_write(snap, own, &mut work, &mut out)
        .unwrap_or_else(|e| panic!("pib_link_write refused: {e}"));
    out.truncate(n);
    String::from_utf8(out).unwrap()
}

fn reads_back(link: &str, snap: &[u8], own: u16, what: &str) {
    let mut work = vec![0u8; TEXT_MAX];
    let mut back = vec![0u8; SIZE];
    let r = link_read(link.as_bytes(), &mut work, &mut back).unwrap_or_else(|(_, m)| {
        panic!("{what}: {}\n{link}", String::from_utf8_lossy(m.as_bytes()))
    });
    assert_eq!(&back[..r.len], snap, "{what}: the same snapshot");
    assert_eq!(
        r.own,
        own & u16::from_le_bytes([snap[88], snap[89]]),
        "{what}: own, for the keys that play a sample"
    );
}

fn bank() -> Vec<(String, Vec<u8>)> {
    let list = std::fs::read_to_string(format!("{ROOT}/beats/bank.txt")).unwrap();
    let mut out: Vec<(String, Vec<u8>)> = list
        .lines()
        .map(|f| {
            (
                f.to_string(),
                bytes_of(&std::fs::read_to_string(format!("{ROOT}/beats/{f}")).unwrap()),
            )
        })
        .collect();
    out.push(("the worked example".into(), bytes_of(EXAMPLE)));
    out.push((
        "empty".into(),
        bytes_of("pocket-instruments beat 1\nseed 1\n"),
    ));
    out.push(("the worst".into(), super::size::worst()));
    out
}

#[test]
fn every_bank_beat_and_the_worst_make_a_link_that_reads_back_and_its_lengths_are_said() {
    // The design's lengths (docs/LINK.md, "Lengths"): Node's zlib at its default level. Beside
    // them, this encoder's. Not a bar: LINK.md says the build measures its own and reports it.
    let designed = [
        ("amen-break.beat", 482), // 420 as designed, before D151 made it the closer candidate (LINK.md)
        ("floor.beat", 256),
        ("boom-bap.beat", 266),
        ("two-step.beat", 242),
        ("half-time.beat", 329),
        ("stutter.beat", 241),
        ("backbeat-and-fill.beat", 297),
        ("psy-roller.beat", 772), // these two measured 2026-12-29, by the same tools
        ("slow-bloom.beat", 733),
        ("the worked example", 348),
        ("empty", 66),
        ("the worst", 17_514),
    ];
    let address = "https://kinggs.github.io/pocket-instruments/web/rhythm.html#".len();
    println!("beat                     text  zlib-designed  ours: fragment  whole link");
    for (name, snap) in bank() {
        let own = if name == "the worst" { 0xffff } else { 0 };
        let link = link_of(&snap, own);
        assert!(link.starts_with("beat=rhythm.1."), "{name}: {link}");
        reads_back(&link, &snap, own, &name);
        // Every beat makes a link (D143 item 5): the worst there can be is under the cap.
        assert!(
            link.len() - PREFIX.len() <= DATA_MAX,
            "{name}: {} characters of data",
            link.len() - PREFIX.len()
        );
        let text = text_of(&snap, own);
        let want = designed.iter().find(|(n, _)| *n == name).map(|(_, f)| *f);
        println!(
            "{name:24} {:6} {:>8}       {:>8}  {:>8}",
            text.len(),
            want.map_or("-".into(), |f| f.to_string()),
            link.len(),
            address + link.len()
        );
        // The same link from the same snapshot, every time.
        assert_eq!(link_of(&snap, own), link, "{name}: the same link again");
    }
}

#[test]
fn random_snapshots_make_links_that_read_back_and_survive_line_ends() {
    for seed in 1..=1500u64 {
        let mut r = Rng::new(seed);
        let s = random_snapshot(&mut r);
        let own = r.next() as u16;
        let link = link_of(&s, own);
        reads_back(&link, &s, own, &format!("seed {seed}"));
        // Wrapped as a mail program wraps it, behind an address, with a query.
        let mut wrapped = String::from("http://127.0.0.1:8417/web/rhythm.html?auto=1#");
        for (i, c) in link.chars().enumerate() {
            if i > 0 && i % (20 + seed as usize % 60) == 0 {
                wrapped.push_str(if seed % 2 == 0 { "\r\n" } else { "\n " });
            }
            wrapped.push(c);
        }
        reads_back(&wrapped, &s, own, &format!("seed {seed}, wrapped"));
    }
}

#[test]
fn any_bytes_deflate_and_inflate_back_to_themselves() {
    // The encoder and the inflater on what is not a beat: runs, noise, a few letters, long and
    // short, so every kind of block and match is reached.
    let mut r = Rng::new(7);
    let mut out = vec![0u8; 4 * TEXT_MAX];
    for round in 0..400 {
        let len = match round % 4 {
            0 => r.below(40) as usize,
            1 => r.below(2000) as usize,
            2 => r.below(40_000) as usize,
            _ => TEXT_MAX - r.below(3) as usize,
        };
        let kind = r.below(4);
        let t: Vec<u8> = (0..len)
            .map(|i| match kind {
                0 => r.next() as u8,
                1 => b"abc"[r.below(3) as usize],
                2 => {
                    if r.chance(50) {
                        r.next() as u8
                    } else {
                        (i / 300) as u8
                    }
                }
                _ => b"pattern 1\n1  kick  x...x...x...x...\n"[i % 36],
            })
            .collect();
        let n = data_of(&t, &mut out);
        // The inflater alone: noise this long passes the link's cap, which is not what is tried.
        let mut work = vec![0u8; TEXT_MAX];
        let got = inflate_b64(&out[..n], &mut work)
            .unwrap_or_else(|e| panic!("round {round}, {len} bytes of kind {kind}: {e:?}"));
        assert_eq!(&work[..got], &t[..], "round {round}");
        if n <= DATA_MAX {
            let link = format!("beat=rhythm.1.{}", core::str::from_utf8(&out[..n]).unwrap());
            assert_eq!(
                link_text(link.as_bytes(), &mut work).map_err(|e| e.0),
                Ok(len),
                "round {round}, as a link"
            );
        }
    }
}

/// A zlib stream by hand: stored blocks, which this encoder never writes, and two of them.
fn stored(text: &[u8], split: usize) -> Vec<u8> {
    let mut z = vec![0x78, 0x01];
    for (i, part) in [&text[..split], &text[split..]].iter().enumerate() {
        z.push(if i == 1 { 1 } else { 0 });
        let n = part.len() as u16;
        z.extend_from_slice(&n.to_le_bytes());
        z.extend_from_slice(&(!n).to_le_bytes());
        z.extend_from_slice(part);
    }
    z.extend_from_slice(&adler32(text).to_be_bytes());
    z
}

fn b64url(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut s = String::new();
    for c in bytes.chunks(3) {
        let v = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..c.len() + 1 {
            s.push(A[(v >> (18 - 6 * k) & 63) as usize] as char);
        }
    }
    s
}

#[test]
fn stored_blocks_and_every_refusal_of_the_envelope() {
    let text = EXAMPLE.as_bytes();
    let link = format!("beat=rhythm.1.{}", b64url(&stored(text, 100)));
    let mut work = vec![0u8; TEXT_MAX];
    let n = link_text(link.as_bytes(), &mut work)
        .unwrap_or_else(|(_, m)| panic!("{}", String::from_utf8_lossy(m.as_bytes())));
    assert_eq!(&work[..n], text, "two stored blocks read");
    let refused = |l: &str| -> (i32, String) {
        let (n, _, _, m, untouched) = through_abi(l.as_bytes());
        assert!(n < 0 && untouched, "{l}: {n}");
        (n, m)
    };
    let not_a_link = (ERR_LINK, "not a beat link: no \"#beat=\" in it".to_string());
    let damaged = (
        ERR_LINK,
        "the link is damaged: it does not decode. Copy all of it again".to_string(),
    );
    for l in [
        "",
        "#",
        "beat",
        "#beat=",
        "beat=.1.x",
        "beat=rhythm1.x",
        "beat=Rhythm.1.x",
        "beat=rhythm..x",
        "beat=rhythm.01.x",
        "beat=rhythm.0.x",
        "beat=rhythm.12345.x",
        "beat=rhythm.1x",
        "beat=abcdefghijklmnopq.1.x",
        "x#beat=rhythm.1.",
        "##beat=rhythm.1.x",
    ] {
        if l == "x#beat=rhythm.1." {
            assert_eq!(refused(l), damaged, "{l:?}: no data at all is damage");
        } else {
            assert_eq!(refused(l), not_a_link, "{l:?}");
        }
    }
    assert_eq!(
        refused("beat=abcdefghijklmnop.1.x"),
        (
            ERR_LINK,
            "this link is for abcdefghijklmnop, not rhythm".into()
        ),
        "sixteen letters: a name"
    );
    assert_eq!(
        refused("beat=rhythm.9999.x"),
        (
            ERR_NEWER,
            "this link is form 9999; this build reads form 1. A newer Pocket Instruments opens it"
                .into()
        )
    );
    // The cap, exactly: 32 768 characters are decoded (and are damage here), 32 769 are not.
    let at_cap = format!("beat=rhythm.1.{}", "A".repeat(DATA_MAX));
    assert_eq!(refused(&at_cap), damaged);
    let past = format!("beat=rhythm.1.{}", "A ".repeat(DATA_MAX + 1));
    assert_eq!(
        refused(&past),
        (
            ERR_LINK,
            "the link is too long: 32769 characters of beat, at most 32768".into()
        ),
        "spaces are not counted, letters are"
    );
    // base64url only, and its last character exact.
    let good = link_of(&bytes_of(EXAMPLE), 0);
    for bad in [
        format!("{good}="),
        format!("{good}A"),
        good.replace('-', "+").replace('_', "/") + "+",
        format!("{good}AA"),
    ] {
        assert_eq!(refused(&bad), damaged, "{bad}");
    }
    // A last character whose bits past the stream are not all zero (RFC 4648 section 3.5).
    let mut r = Rng::new(3);
    let odd = loop {
        let l = link_of(&random_snapshot(&mut r), 0);
        if !(l.len() - PREFIX.len()).is_multiple_of(4) {
            break l;
        }
    };
    let mut bytes = odd.clone().into_bytes();
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let v = A.iter().position(|c| c == bytes.last().unwrap()).unwrap();
    *bytes.last_mut().unwrap() = A[v | 1];
    assert_eq!(v & 1, 0, "a stock encoder leaves the spare bits zero");
    assert_eq!(
        refused(core::str::from_utf8(&bytes).unwrap()),
        damaged,
        "the same bytes, one spare bit set"
    );
    // Room: a short work buffer, a short snapshot buffer.
    let mut short = vec![0u8; TEXT_MAX - 1];
    let mut snap = vec![0u8; SIZE];
    assert_eq!(
        link_read(good.as_bytes(), &mut short, &mut snap)
            .map(|r| r.len)
            .map_err(|e| e.0),
        Err(ERR_ROOM)
    );
    let mut tiny = vec![0u8; 100];
    let mut work = vec![0u8; TEXT_MAX];
    let e = link_read(good.as_bytes(), &mut work, &mut tiny)
        .map(|r| r.len)
        .map_err(|(c, m)| (c, String::from_utf8_lossy(m.as_bytes()).into_owned()));
    assert_eq!(e.map_err(|x| x.0), Err(ERR_ROOM));
    // A refusal of the text inside, with its code: in the link's beat, then pib_read's words.
    let bad_text = b"pocket-instruments beat 1\ntempo 999\n";
    let inner = format!("beat=rhythm.1.{}", b64url(&stored(bad_text, 3)));
    assert_eq!(refused(&inner), (ERR_TEXT, "in the link's beat, line 2, column 7: tempo takes 30 to 300, up to three decimals; found '999'".into()));
}

#[test]
fn the_writer_s_refusals_write_nothing() {
    let s = bytes_of(EXAMPLE);
    let link = link_of(&s, 0);
    let mut work = vec![0u8; TEXT_MAX];
    // One byte short of the link: room, and nothing written.
    let mut out = vec![0xEEu8; link.len() - 1];
    assert_eq!(link_write(&s, 0, &mut work, &mut out), Err(ERR_ROOM));
    assert!(out.iter().all(|b| *b == 0xEE));
    let mut out = vec![0xEEu8; link.len()];
    assert_eq!(link_write(&s, 0, &mut work, &mut out), Ok(link.len()));
    // A cap under the data: too long for a link, whatever the room.
    let mut out = vec![0xEEu8; LINK_MAX];
    let data = link.len() - PREFIX.len();
    assert_eq!(
        link_write_capped(&s, 0, &mut work, &mut out, data - 1),
        Err(ERR_LONG)
    );
    assert!(out.iter().all(|b| *b == 0xEE));
    assert_eq!(
        link_write_capped(&s, 0, &mut work, &mut out, data),
        Ok(link.len()),
        "the cap itself is allowed"
    );
    // Not a snapshot; a work buffer too short for the text.
    assert_eq!(
        link_write(&s[..s.len() - 1], 0, &mut work, &mut out),
        Err(ERR_SNAPSHOT)
    );
    let mut short = vec![0u8; 100];
    let mut out = vec![0xEEu8; LINK_MAX];
    assert_eq!(link_write(&s, 0, &mut short, &mut out), Err(ERR_ROOM));
    assert!(out.iter().all(|b| *b == 0xEE));
}

#[test]
fn the_longest_message_through_a_link_is_cut_to_fit_on_a_character_boundary() {
    // pib_read's longest words, after "in the link's beat, ": every message is cut to
    // PIB_MSG_MAX, as pib_read's own are, never inside a character.
    let text = format!(
        "pocket-instruments beat 1\n{}{} 1\n",
        "\n".repeat(99_000 / 100),
        "z".repeat(40)
    );
    let link = format!("beat=rhythm.1.{}", b64url(&stored(text.as_bytes(), 10)));
    let (n, _, _, m, untouched) = through_abi(link.as_bytes());
    assert!(n == ERR_TEXT && untouched, "{n} {m}");
    assert!(m.starts_with("in the link's beat, line "), "{m}");
    assert!(m.len() < MSG_MAX, "{} bytes: {m}", m.len());
    println!(
        "the longest message through a link, cut to PIB_MSG_MAX: {} bytes: {m}",
        m.len()
    );
}

/// Edits of a good link a messenger or a hand might make.
fn mutate(r: &mut Rng, l: &mut Vec<u8>) {
    const ALPHABET: &[u8] = b"AZaz09-_+/=#. \n\r\t%\xc3\xa9";
    for _ in 0..1 + r.below(3) {
        let at = r.below(l.len() as u32 + 1) as usize;
        match r.below(6) {
            0 if at < l.len() => {
                l.remove(at);
            }
            1 => l.insert(at, ALPHABET[r.below(ALPHABET.len() as u32) as usize]),
            2 if at < l.len() => l[at] = ALPHABET[r.below(ALPHABET.len() as u32) as usize],
            3 => l.truncate(at),
            4 if at < l.len() => l[at] ^= 1 << r.below(8),
            _ => {
                let from = r.below(l.len() as u32 + 1) as usize;
                let piece: Vec<u8> = l[from.min(at)..from.max(at)].to_vec();
                l.splice(at..at, piece);
            }
        }
    }
}

#[test]
fn random_edits_of_good_links_and_random_bytes_never_panic_and_a_refusal_writes_nothing() {
    let (mut opened, mut refused) = (0, 0);
    let mut codes = std::collections::BTreeMap::new();
    for seed in 1..=6000u64 {
        let mut r = Rng::new(seed);
        let mut l = match r.below(4) {
            0 => link_of(&bytes_of(EXAMPLE), 0).into_bytes(),
            1 => link_of(&random_snapshot(&mut r), r.next() as u16).into_bytes(),
            2 => format!(
                "https://kinggs.github.io/pocket-instruments/web/rhythm.html#{}",
                link_of(&random_snapshot(&mut r), 0)
            )
            .into_bytes(),
            _ => {
                let mut v = b"beat=rhythm.1.".to_vec();
                v.extend((0..r.below(400)).map(|_| r.next() as u8));
                v
            }
        };
        mutate(&mut r, &mut l);
        let (n, snap, own, m, untouched) = through_abi(&l);
        if n > 0 {
            opened += 1;
            // What opens is a beat this crate reads, and writes back to the same bytes.
            let text = text_of(&snap, own as u16);
            assert_eq!(bytes_of(&text), snap, "seed {seed}");
        } else {
            refused += 1;
            assert!(
                untouched,
                "seed {seed}: a refusal wrote to the snapshot or own"
            );
            assert!(
                [ERR_LINK, ERR_NEWER, ERR_TEXT].contains(&n),
                "seed {seed}: {n} {m}"
            );
            assert!(!m.is_empty() && m.len() < MSG_MAX, "seed {seed}: {m}");
            *codes
                .entry(m.split(':').next().unwrap().to_string())
                .or_insert(0) += 1;
        }
    }
    println!("random edits of links: {opened} opened, {refused} refused: {codes:?}");
    assert!(
        opened > 40 && refused > 3000,
        "both kinds reached: {opened} opened, {refused} refused"
    );
}

#[test]
fn a_decompression_bomb_stops_at_the_cap_whatever_its_length() {
    // A text of every length round the cap, as one run: decoding stops at TEXT_MAX + 1.
    let mut out = vec![0u8; 4 * TEXT_MAX];
    for len in [TEXT_MAX - 1, TEXT_MAX, TEXT_MAX + 1, 10 * TEXT_MAX] {
        let t = vec![b'#'; len];
        let n = data_of(&t, &mut out);
        let link = format!("beat=rhythm.1.{}", core::str::from_utf8(&out[..n]).unwrap());
        let mut work = vec![0u8; 2 * TEXT_MAX]; // the cap, not the room, stops it
        let got = link_text(link.as_bytes(), &mut work)
            .map_err(|(c, m)| (c, String::from_utf8_lossy(m.as_bytes()).into_owned()));
        if len <= TEXT_MAX {
            assert_eq!(got, Ok(len), "{len} bytes are a text");
        } else {
            assert_eq!(
                got,
                Err((
                    ERR_LINK,
                    "the link's beat is longer than a beat file can be (98304 bytes)".into()
                )),
                "{len} bytes ({n} characters)"
            );
        }
    }
}
