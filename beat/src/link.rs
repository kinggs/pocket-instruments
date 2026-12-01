//! The beat link (`docs/LINK.md`; D143): the beat file's canonical text as a zlib stream
//! (RFC 1950, deflate inside, RFC 1951), in base64url without padding (RFC 4648 section 5),
//! after `beat=rhythm.1.`. A link is input from anyone: every length is capped before work is
//! done, and decoding stops at the text's cap.
//!
//! Both halves are written for this crate (D143 item 4; D67 item 3: nothing ported). The
//! inflater follows RFC 1951 to the letter and takes any valid stream, whoever's encoder made
//! it: what it refuses, zlib's own inflate refuses too (the same Huffman checks: a code-lengths
//! code complete, a literal or distance code complete or a single one-bit code, an end-of-block
//! code present, no distance before the start). The encoder is small and its own: LZ77 on hash
//! chains with one step of lazy matching, then one block, fixed or dynamic Huffman codes,
//! whichever is shorter. Its bytes are its own choices: what it gives is held by a round trip
//! and by a stock inflater (`harness/beat.test.mjs`, Node's zlib), not by fixed bytes.
//!
//! No allocator, no globals. The reader needs the caller's work buffer for the text; the writer
//! the same, and about 96 KiB of stack for its match tables (never on the audio path).

use crate::text::Msg;
use crate::{ERR_NEWER, ERR_ROOM, TEXT_MAX, read, write};

/// `PIB_ERR_LINK`: not a link, another instrument's, too long, damaged, or a text past the cap.
pub const ERR_LINK: i32 = -5;
/// `PIB_ERR_LONG`: `pib_link_write`, the data would pass `DATA_MAX` characters.
pub const ERR_LONG: i32 = -6;
/// The most characters of data a link may carry (`docs/LINK.md`, step 6).
pub const DATA_MAX: usize = 32_768;
/// What `pib_link_write` puts before the data: the fragment, without its `#`.
pub const PREFIX: &[u8] = b"beat=rhythm.1.";
/// The longest fragment `pib_link_write` gives: the prefix and `DATA_MAX` characters.
pub const LINK_MAX: usize = PREFIX.len() + DATA_MAX;

/// The instrument's word, and the one form this build reads and writes.
const NAME: &[u8] = b"rhythm";
const FORM: u32 = 1;

type Refusal = (i32, Msg);

fn link_err(m: Msg) -> Refusal {
    (ERR_LINK, m)
}

const fn white(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r')
}

/// Step 1: the bytes with every space, tab and line end dropped.
#[derive(Clone)]
struct Clean<'a> {
    b: &'a [u8],
    i: usize,
}

impl Iterator for Clean<'_> {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        while let Some(&c) = self.b.get(self.i) {
            self.i += 1;
            if !white(c) {
                return Some(c);
            }
        }
        None
    }
}

/// Steps 1 to 6: the link's envelope. Returns the data, still with its spaces in it.
fn envelope(link: &[u8]) -> Result<Clean<'_>, Refusal> {
    // Step 2: what follows the first `#`, or the whole. A space is never a `#`, so the first in
    // the bytes is the first in the cleaned text.
    let frag = match link.iter().position(|c| *c == b'#') {
        Some(i) => &link[i + 1..],
        None => link,
    };
    let mut c = Clean { b: frag, i: 0 };
    let not_a_link = || link_err(Msg::new().s(b"not a beat link: no \"#beat=\" in it"));
    // Step 3: `beat=`, a name of 1 to 16 lower-case letters, `.`, a form of 1 to 4 digits, `.`.
    for want in b"beat=" {
        if c.next() != Some(*want) {
            return Err(not_a_link());
        }
    }
    let mut name = [0u8; 16];
    let mut n = 0;
    loop {
        match c.next() {
            Some(x) if x.is_ascii_lowercase() && n < 16 => {
                name[n] = x;
                n += 1;
            }
            Some(b'.') if n > 0 => break,
            _ => return Err(not_a_link()),
        }
    }
    let (mut form, mut digits) = (0u32, 0);
    loop {
        match c.next() {
            // A form is a whole number as it is written: no leading zero, so not 0 either.
            Some(d) if d.is_ascii_digit() && digits < 4 && !(digits == 0 && d == b'0') => {
                form = form * 10 + (d - b'0') as u32;
                digits += 1;
            }
            Some(b'.') if digits > 0 => break,
            _ => return Err(not_a_link()),
        }
    }
    // Step 4: the instrument.
    if &name[..n] != NAME {
        return Err(link_err(
            Msg::new()
                .s(b"this link is for ")
                .s(&name[..n])
                .s(b", not rhythm"),
        ));
    }
    // Step 5: the form.
    if form != FORM {
        let m = Msg::new()
            .s(b"this link is form ")
            .n(form)
            .s(b"; this build reads form 1. A newer Pocket Instruments opens it");
        return Err((ERR_NEWER, m));
    }
    // Step 6: the data's length, before any decoding.
    let len = c.clone().count();
    if len > DATA_MAX {
        let m = Msg::new()
            .s(b"the link is too long: ")
            .n(len.min(u32::MAX as usize) as u32)
            .s(b" characters of beat, at most 32768");
        return Err(link_err(m));
    }
    Ok(c)
}

/// Why a stream did not decode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    /// Step 7: not base64url, not a valid zlib stream, its check wrong, or more after it.
    Damaged,
    /// Step 8: the text would pass `TEXT_MAX` bytes.
    Long,
}

fn b64_value(c: u8) -> Option<u32> {
    Some(match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'-' => 62,
        b'_' => 63,
        _ => return None,
    } as u32)
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// base64url to bytes, one at a time; and the bits of the deflate stream from them.
struct Input<'a> {
    src: Clean<'a>,
    acc: u32,
    nacc: u32,
    bits: u32,
    nbits: u32,
}

impl Input<'_> {
    /// The next byte, or `None` at the end of the data. A character that is not base64url is
    /// damage; so is a last character that leaves bits set or holds half a byte.
    fn byte(&mut self) -> Result<Option<u8>, Fail> {
        while self.nacc < 8 {
            match self.src.next() {
                Some(c) => {
                    self.acc = (self.acc << 6 | b64_value(c).ok_or(Fail::Damaged)?) & 0xFFF;
                    self.nacc += 6;
                }
                None => {
                    // 0, 2 or 4 bits left over, all zero (RFC 4648 section 3.5); 6 is a length
                    // no encoder gives.
                    if self.nacc == 6 || self.acc & ((1 << self.nacc) - 1) != 0 {
                        return Err(Fail::Damaged);
                    }
                    return Ok(None);
                }
            }
        }
        self.nacc -= 8;
        Ok(Some((self.acc >> self.nacc) as u8))
    }

    fn need_byte(&mut self) -> Result<u8, Fail> {
        self.byte()?.ok_or(Fail::Damaged)
    }

    /// `n` bits of the deflate stream (n at most 16), first bit lowest.
    fn take(&mut self, n: u32) -> Result<u32, Fail> {
        while self.nbits < n {
            self.bits |= (self.need_byte()? as u32) << self.nbits;
            self.nbits += 8;
        }
        let v = self.bits & ((1u32 << n) - 1);
        self.bits >>= n;
        self.nbits -= n;
        Ok(v)
    }

    /// To the next byte's start: what is left of this one is dropped (a stored block, the end).
    fn align(&mut self) {
        self.bits = 0;
        self.nbits = 0;
    }
}

/// The text as it is written, held to the cap.
struct Out<'a> {
    buf: &'a mut [u8],
    len: usize,
}

impl Out<'_> {
    fn put(&mut self, b: u8) -> Result<(), Fail> {
        if self.len >= TEXT_MAX || self.len >= self.buf.len() {
            return Err(Fail::Long);
        }
        self.buf[self.len] = b;
        self.len += 1;
        Ok(())
    }
}

const MAX_BITS: usize = 15;

/// A canonical Huffman code as RFC 1951 section 3.2.2 builds it from its lengths: how many codes
/// of each length, and the symbols in code order.
struct Huff {
    count: [u16; MAX_BITS + 1],
    symbol: [u16; 288],
}

impl Huff {
    /// From the lengths. Returns the code and what is left unused of the code space: 0
    /// complete, above 0 incomplete; over-subscribed is an error.
    fn new(lengths: &[u8]) -> Result<(Huff, i32), Fail> {
        let mut h = Huff {
            count: [0; MAX_BITS + 1],
            symbol: [0; 288],
        };
        for &l in lengths {
            h.count[l as usize] += 1;
        }
        if h.count[0] as usize == lengths.len() {
            return Ok((h, 0)); // no codes: complete, and any decode with it fails
        }
        let mut left: i32 = 1;
        for len in 1..=MAX_BITS {
            left <<= 1;
            left -= h.count[len] as i32;
            if left < 0 {
                return Err(Fail::Damaged);
            }
        }
        let mut offs = [0u16; MAX_BITS + 1];
        for len in 1..MAX_BITS {
            offs[len + 1] = offs[len] + h.count[len];
        }
        for (s, &l) in lengths.iter().enumerate() {
            if l != 0 {
                h.symbol[offs[l as usize] as usize] = s as u16;
                offs[l as usize] += 1;
            }
        }
        Ok((h, left))
    }

    /// The next symbol: the code read a bit at a time, as RFC 1951 writes it (first bit highest).
    fn decode(&self, inp: &mut Input) -> Result<usize, Fail> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for len in 1..=MAX_BITS {
            code |= inp.take(1)? as i32;
            let count = self.count[len] as i32;
            if code - count < first {
                return Ok(self.symbol[(index + code - first) as usize] as usize);
            }
            index += count;
            first += count;
            first <<= 1;
            code <<= 1;
        }
        Err(Fail::Damaged)
    }
}

// RFC 1951 section 3.2.5: lengths 3 to 258 and distances 1 to 32 768, a base and extra bits.
const LBASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LEXT: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DBASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DEXT: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
/// The order the code-length code's lengths come in (section 3.2.7).
const ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

fn fixed_lengths() -> [u8; 318] {
    let mut l = [0u8; 318];
    for (s, x) in l.iter_mut().enumerate() {
        *x = match s {
            0..=143 => 8,
            144..=255 => 9,
            256..=279 => 7,
            280..=287 => 8,
            _ => 5, // the 30 distance codes
        };
    }
    l
}

/// One block's literals, lengths and distances, until its end-of-block code.
fn codes(inp: &mut Input, out: &mut Out, lit: &Huff, dist: &Huff) -> Result<(), Fail> {
    loop {
        let s = lit.decode(inp)?;
        if s < 256 {
            out.put(s as u8)?;
        } else if s == 256 {
            return Ok(());
        } else {
            let s = s - 257;
            if s >= 29 {
                return Err(Fail::Damaged); // 286 and 287, in the fixed code only
            }
            let len = LBASE[s] as usize + inp.take(LEXT[s] as u32)? as usize;
            let d = dist.decode(inp)?;
            if d >= 30 {
                return Err(Fail::Damaged);
            }
            let back = DBASE[d] as usize + inp.take(DEXT[d] as u32)? as usize;
            if back > out.len {
                return Err(Fail::Damaged);
            }
            for _ in 0..len {
                let b = out.buf[out.len - back];
                out.put(b)?;
            }
        }
    }
}

fn dynamic(inp: &mut Input, out: &mut Out) -> Result<(), Fail> {
    let nlen = inp.take(5)? as usize + 257;
    let ndist = inp.take(5)? as usize + 1;
    let ncode = inp.take(4)? as usize + 4;
    if nlen > 286 || ndist > 30 {
        return Err(Fail::Damaged);
    }
    let mut lengths = [0u8; 316];
    for &o in &ORDER[..ncode] {
        lengths[o] = inp.take(3)? as u8;
    }
    let (lencode, left) = Huff::new(&lengths[..19])?;
    if left != 0 {
        return Err(Fail::Damaged); // the code-lengths code must be complete
    }
    let mut index = 0;
    while index < nlen + ndist {
        let s = lencode.decode(inp)?;
        if s < 16 {
            lengths[index] = s as u8;
            index += 1;
            continue;
        }
        let (len, times) = match s {
            16 => {
                if index == 0 {
                    return Err(Fail::Damaged); // a repeat with nothing before it
                }
                (lengths[index - 1], 3 + inp.take(2)? as usize)
            }
            17 => (0, 3 + inp.take(3)? as usize),
            _ => (0, 11 + inp.take(7)? as usize),
        };
        if index + times > nlen + ndist {
            return Err(Fail::Damaged);
        }
        lengths[index..index + times].fill(len);
        index += times;
    }
    if lengths[256] == 0 {
        return Err(Fail::Damaged); // no end-of-block code
    }
    // Incomplete codes are refused but for a single code of one bit, as zlib's inflate does.
    let (lit, left) = Huff::new(&lengths[..nlen])?;
    if left > 0 && nlen != (lit.count[0] + lit.count[1]) as usize {
        return Err(Fail::Damaged);
    }
    let (dist, left) = Huff::new(&lengths[nlen..nlen + ndist])?;
    if left > 0 && ndist != (dist.count[0] + dist.count[1]) as usize {
        return Err(Fail::Damaged);
    }
    codes(inp, out, &lit, &dist)
}

/// The text of a zlib stream in base64url, into `out` (at most `TEXT_MAX` bytes of it): its
/// length, or why not. Exposed to the tests, which read the text back.
fn inflate(data: Clean, out: &mut [u8]) -> Result<usize, Fail> {
    let mut inp = Input {
        src: data,
        acc: 0,
        nacc: 0,
        bits: 0,
        nbits: 0,
    };
    let mut out = Out { buf: out, len: 0 };
    // RFC 1950: deflate (8), a window of at most 32 KiB, its check, no preset dictionary.
    let (cmf, flg) = (inp.need_byte()?, inp.need_byte()?);
    if cmf & 0x0F != 8
        || cmf >> 4 > 7
        || (cmf as u32 * 256 + flg as u32) % 31 != 0
        || flg & 0x20 != 0
    {
        return Err(Fail::Damaged);
    }
    let fixed = fixed_lengths();
    loop {
        let last = inp.take(1)?;
        match inp.take(2)? {
            0 => {
                inp.align();
                let (a, b, c, d) = (
                    inp.need_byte()?,
                    inp.need_byte()?,
                    inp.need_byte()?,
                    inp.need_byte()?,
                );
                let len = u16::from_le_bytes([a, b]);
                if len != !u16::from_le_bytes([c, d]) {
                    return Err(Fail::Damaged);
                }
                for _ in 0..len {
                    let x = inp.need_byte()?;
                    out.put(x)?;
                }
            }
            1 => {
                let (lit, _) = Huff::new(&fixed[..288])?;
                let (dist, _) = Huff::new(&fixed[288..])?;
                codes(&mut inp, &mut out, &lit, &dist)?;
            }
            2 => dynamic(&mut inp, &mut out)?,
            _ => return Err(Fail::Damaged),
        }
        if last == 1 {
            break;
        }
    }
    inp.align();
    let mut sum = 0u32;
    for _ in 0..4 {
        sum = sum << 8 | inp.need_byte()? as u32;
    }
    if sum != adler32(&out.buf[..out.len]) {
        return Err(Fail::Damaged);
    }
    if inp.byte()?.is_some() {
        return Err(Fail::Damaged); // something after the stream
    }
    Ok(out.len)
}

/// Adler-32 (RFC 1950 section 8.2).
pub fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in bytes.chunks(5552) {
        for &x in chunk {
            a += x as u32;
            b += a;
        }
        a %= 65_521;
        b %= 65_521;
    }
    b << 16 | a
}

/// Steps 1 to 8: the link's text, decoded into `work`. Its length, or the refusal.
pub fn link_text(link: &[u8], work: &mut [u8]) -> Result<usize, Refusal> {
    let data = envelope(link)?;
    if work.len() < TEXT_MAX {
        let m = Msg::new()
            .s(b"the work buffer takes ")
            .n(TEXT_MAX as u32)
            .s(b" bytes; the room given is ")
            .n(work.len() as u32);
        return Err((ERR_ROOM, m));
    }
    match inflate(data, work) {
        Ok(n) => Ok(n),
        Err(Fail::Damaged) => Err(link_err(
            Msg::new().s(b"the link is damaged: it does not decode. Copy all of it again"),
        )),
        Err(Fail::Long) => Err(link_err(
            Msg::new().s(b"the link's beat is longer than a beat file can be (98304 bytes)"),
        )),
    }
}

/// `pib_link_read`: a link, a fragment, or `beat=...` alone, to snapshot version 5 by `read`.
/// Nothing is written to `out` unless it succeeds; `work` is scratch.
pub fn link_read(link: &[u8], work: &mut [u8], out: &mut [u8]) -> Result<crate::Read, Refusal> {
    let n = link_text(link, work)?;
    read(&work[..n], out)
        .map_err(|(code, m)| (code, Msg::new().s(b"in the link's beat, ").s(m.as_bytes())))
}

// --- The encoder. ---

/// A token of LZ77: a literal byte, or a length (3 to 258) and a distance (1 to 32 768) back.
#[derive(Clone, Copy)]
enum Token {
    Lit(u8),
    Copy(u16, u16),
}

const WINDOW: usize = 32_768;
const HASH_BITS: u32 = 13;
const MIN_MATCH: usize = 3;
const MAX_MATCH: usize = 258;
/// As zlib's level 6: candidates looked at a position, a match long enough not to look further,
/// and the length under which the next position is tried first.
const MAX_CHAIN: usize = 128;
const NICE: usize = 128;
const LAZY: usize = 16;

/// Hash chains: each position's 3 bytes hashed; `head` the latest position + 1 for a hash,
/// `prev` how far back the one before it is (0: none, or out of the window).
struct Chains {
    head: [u32; 1 << HASH_BITS],
    prev: [u16; WINDOW],
}

fn hash(t: &[u8], i: usize) -> usize {
    ((t[i] as usize) << 10 ^ (t[i + 1] as usize) << 5 ^ t[i + 2] as usize) & ((1 << HASH_BITS) - 1)
}

impl Chains {
    fn insert(&mut self, t: &[u8], i: usize) {
        if i + MIN_MATCH > t.len() {
            return;
        }
        let h = hash(t, i);
        let last = self.head[h] as usize;
        let back = if last == 0 { 0 } else { i + 1 - last };
        self.prev[i % WINDOW] = if back < WINDOW { back as u16 } else { 0 };
        self.head[h] = (i + 1) as u32;
    }

    /// The longest match for position `i` among the earlier positions of its hash: (length,
    /// distance), length 0 if none of 3 or more. Call before `insert(i)`.
    fn longest(&self, t: &[u8], i: usize) -> (usize, usize) {
        if i + MIN_MATCH > t.len() {
            return (0, 0);
        }
        let most = (t.len() - i).min(MAX_MATCH);
        let (mut best, mut at) = (0, 0);
        let last = self.head[hash(t, i)] as usize;
        if last == 0 {
            return (0, 0);
        }
        let mut j = last - 1;
        for _ in 0..MAX_CHAIN {
            let dist = i - j;
            if dist > WINDOW {
                break;
            }
            if t[j + best.min(most - 1)] == t[i + best.min(most - 1)] {
                let mut n = 0;
                while n < most && t[j + n] == t[i + n] {
                    n += 1;
                }
                if n > best {
                    best = n;
                    at = dist;
                    if n >= NICE || n == most {
                        break;
                    }
                }
            }
            let back = self.prev[j % WINDOW] as usize;
            if back == 0 || back > j {
                break;
            }
            j -= back;
        }
        if best >= MIN_MATCH {
            (best, at)
        } else {
            (0, 0)
        }
    }
}

/// The text's tokens, in order, to `f`: greedy with one step of lazy matching. The same text
/// gives the same tokens every time it is run.
fn lz77(t: &[u8], ch: &mut Chains, f: &mut impl FnMut(Token)) {
    ch.head.fill(0);
    ch.prev.fill(0);
    let mut i = 0;
    let mut pending: Option<(usize, usize)> = None; // the match found at i, carried from i - 1
    while i < t.len() {
        let (len, dist) = match pending.take() {
            Some(m) => m,
            None => ch.longest(t, i),
        };
        ch.insert(t, i);
        if len >= MIN_MATCH && len < LAZY && i + 1 < t.len() {
            let next = ch.longest(t, i + 1);
            if next.0 > len {
                f(Token::Lit(t[i]));
                pending = Some(next);
                i += 1;
                continue;
            }
        }
        if len >= MIN_MATCH {
            f(Token::Copy(len as u16, dist as u16));
            for k in i + 1..i + len {
                ch.insert(t, k);
            }
            i += len;
        } else {
            f(Token::Lit(t[i]));
            i += 1;
        }
    }
}

fn len_code(len: usize) -> usize {
    let mut s = 28;
    while LBASE[s] as usize > len {
        s -= 1;
    }
    s
}

fn dist_code(dist: usize) -> usize {
    let mut s = 29;
    while DBASE[s] as usize > dist {
        s -= 1;
    }
    s
}

/// Code lengths for `freq`, none over `limit` bits: Huffman's, then held to the limit by moving
/// codes down a level until the code space is exactly full. Symbols of frequency 0 get 0, but
/// at least two symbols get a code (as zlib's encoder: some inflaters want two).
fn lengths(freq: &[u32], limit: usize, out: &mut [u8]) {
    let n = freq.len();
    out[..n].fill(0);
    // Leaves and inner nodes: weight and parent. At most 2n - 1 of them.
    let mut weight = [0u64; 2 * 320];
    let mut parent = [usize::MAX; 2 * 320];
    let mut live = [false; 2 * 320];
    let mut leaf = [usize::MAX; 320]; // node of symbol
    let mut nodes = 0;
    for (s, &f) in freq.iter().enumerate() {
        if f > 0 {
            weight[nodes] = f as u64;
            live[nodes] = true;
            leaf[s] = nodes;
            nodes += 1;
        }
    }
    let mut s = 0;
    while nodes < 2 {
        if leaf[s] == usize::MAX {
            weight[nodes] = 1;
            live[nodes] = true;
            leaf[s] = nodes;
            nodes += 1;
        }
        s += 1;
    }
    let leaves = nodes;
    // Join the two lightest until one is left (ties: the earlier node first).
    let lightest = |live: &[bool], weight: &[u64], nodes: usize| -> usize {
        let mut pick = usize::MAX;
        for x in 0..nodes {
            if live[x] && (pick == usize::MAX || weight[x] < weight[pick]) {
                pick = x;
            }
        }
        pick
    };
    for _ in 1..leaves {
        let a = lightest(&live, &weight, nodes);
        live[a] = false;
        let b = lightest(&live, &weight, nodes);
        live[b] = false;
        weight[nodes] = weight[a] + weight[b];
        live[nodes] = true;
        parent[a] = nodes;
        parent[b] = nodes;
        nodes += 1;
    }
    // Each leaf's depth, counted by length, held to the limit.
    let mut count = [0u32; 64];
    for s in 0..n {
        if leaf[s] != usize::MAX {
            let (mut d, mut x) = (0, leaf[s]);
            while parent[x] != usize::MAX {
                x = parent[x];
                d += 1;
            }
            count[d.min(limit)] += 1;
        }
    }
    let mut total: u64 = (1..=limit).map(|l| (count[l] as u64) << (limit - l)).sum();
    while total > 1 << limit {
        count[limit] -= 1;
        for l in (1..limit).rev() {
            if count[l] != 0 {
                count[l] -= 1;
                count[l + 1] += 2;
                break;
            }
        }
        total -= 1;
    }
    // The shortest lengths to the most frequent symbols (ties: the lower symbol).
    let mut order = [0u16; 320];
    let mut m = 0;
    for s in 0..n {
        if leaf[s] != usize::MAX {
            order[m] = s as u16;
            m += 1;
        }
    }
    let key = |s: u16| freq[s as usize];
    // Insertion sort, most frequent first: n is at most 286.
    for a in 1..m {
        let mut b = a;
        while b > 0 && key(order[b - 1]) < key(order[b]) {
            order.swap(b - 1, b);
            b -= 1;
        }
    }
    let mut at = 0;
    for l in 1..=limit {
        for _ in 0..count[l] {
            out[order[at] as usize] = l as u8;
            at += 1;
        }
    }
}

/// Canonical codes for lengths (section 3.2.2), each bit-reversed, ready to be sent low bit first.
fn canonical(len: &[u8], code: &mut [u16]) {
    let mut count = [0u16; MAX_BITS + 1];
    for &l in len {
        count[l as usize] += 1;
    }
    count[0] = 0;
    let mut next = [0u16; MAX_BITS + 1];
    let mut c = 0u16;
    for bits in 1..=MAX_BITS {
        c = (c + count[bits - 1]) << 1;
        next[bits] = c;
    }
    for (s, &l) in len.iter().enumerate() {
        if l != 0 {
            let v = next[l as usize];
            next[l as usize] += 1;
            code[s] = v.reverse_bits() >> (16 - l as u32);
        }
    }
}

/// Where the stream's bits go: counted only, or written as base64url too.
struct Bits<'a> {
    out: Option<&'a mut [u8]>,
    chars: usize,
    bits: u64,
    nbits: u32,
    acc: u32,
    nacc: u32,
}

impl<'a> Bits<'a> {
    fn new(out: Option<&'a mut [u8]>) -> Bits<'a> {
        Bits {
            out,
            chars: 0,
            bits: 0,
            nbits: 0,
            acc: 0,
            nacc: 0,
        }
    }

    fn char(&mut self, v: u32) {
        if let Some(o) = self.out.as_deref_mut() {
            if let Some(c) = o.get_mut(self.chars) {
                *c = B64[(v & 63) as usize];
            }
        }
        self.chars += 1;
    }

    fn byte(&mut self, b: u8) {
        self.acc = (self.acc << 8 | b as u32) & 0xFFFF;
        self.nacc += 8;
        while self.nacc >= 6 {
            self.nacc -= 6;
            self.char(self.acc >> self.nacc);
        }
    }

    fn put(&mut self, v: u32, n: u32) {
        self.bits |= (v as u64) << self.nbits;
        self.nbits += n;
        while self.nbits >= 8 {
            self.byte(self.bits as u8);
            self.bits >>= 8;
            self.nbits -= 8;
        }
    }

    /// The last bits to a byte, then the last byte's bits to a character.
    fn flush(&mut self) {
        if self.nbits > 0 {
            self.byte(self.bits as u8);
            self.bits = 0;
            self.nbits = 0;
        }
    }

    fn finish(&mut self) {
        if self.nacc > 0 {
            self.char(self.acc << (6 - self.nacc));
            self.nacc = 0;
        }
    }
}

/// One block's plan: its codes, fixed or dynamic, and the code-length code's run of lengths.
struct Plan {
    dynamic: bool,
    lit_len: [u8; 288],
    dist_len: [u8; 30],
    lit_code: [u16; 288],
    dist_code: [u16; 30],
    hlit: usize,
    hdist: usize,
    cl_len: [u8; 19],
    cl_code: [u16; 19],
    hclen: usize,
}

/// The code-length code's run: (symbol, extra bits' value) for the lengths, as section 3.2.7
/// allows: 16 repeats the last length 3 to 6 times, 17 a zero 3 to 10 times, 18 11 to 138.
fn runs(lens: &[u8], f: &mut impl FnMut(u8, u32)) {
    let mut i = 0;
    while i < lens.len() {
        let l = lens[i];
        let mut run = 1;
        while i + run < lens.len() && lens[i + run] == l {
            run += 1;
        }
        i += run;
        if l == 0 {
            while run >= 11 {
                let k = run.min(138);
                f(18, (k - 11) as u32);
                run -= k;
            }
            if run >= 3 {
                f(17, (run - 3) as u32);
                run = 0;
            }
        } else {
            f(l, 0);
            run -= 1;
            while run >= 3 {
                let k = run.min(6);
                f(16, (k - 3) as u32);
                run -= k;
            }
        }
        for _ in 0..run {
            f(l, 0);
        }
    }
}

fn send(b: &mut Bits, p: &Plan, tok: Token) {
    match tok {
        Token::Lit(x) => b.put(p.lit_code[x as usize] as u32, p.lit_len[x as usize] as u32),
        Token::Copy(len, dist) => {
            let (len, dist) = (len as usize, dist as usize);
            let s = len_code(len);
            b.put(p.lit_code[257 + s] as u32, p.lit_len[257 + s] as u32);
            b.put((len - LBASE[s] as usize) as u32, LEXT[s] as u32);
            let d = dist_code(dist);
            b.put(p.dist_code[d] as u32, p.dist_len[d] as u32);
            b.put((dist - DBASE[d] as usize) as u32, DEXT[d] as u32);
        }
    }
}

/// The whole zlib stream for `text`, to `b`.
fn stream(text: &[u8], ch: &mut Chains, p: &Plan, b: &mut Bits) {
    b.put(0x78, 8); // deflate, a 32 KiB window
    b.put(0x9C, 8); // the default level's flag, as zlib writes it; (0x78 << 8 | 0x9C) % 31 == 0
    b.put(1, 1); // the last block
    if p.dynamic {
        b.put(2, 2);
        b.put((p.hlit - 257) as u32, 5);
        b.put((p.hdist - 1) as u32, 5);
        b.put((p.hclen - 4) as u32, 4);
        for &o in &ORDER[..p.hclen] {
            b.put(p.cl_len[o] as u32, 3);
        }
        let mut lens = [0u8; 316];
        lens[..p.hlit].copy_from_slice(&p.lit_len[..p.hlit]);
        lens[p.hlit..p.hlit + p.hdist].copy_from_slice(&p.dist_len[..p.hdist]);
        runs(&lens[..p.hlit + p.hdist], &mut |s, extra| {
            b.put(p.cl_code[s as usize] as u32, p.cl_len[s as usize] as u32);
            match s {
                16 => b.put(extra, 2),
                17 => b.put(extra, 3),
                18 => b.put(extra, 7),
                _ => {}
            }
        });
    } else {
        b.put(1, 2);
    }
    lz77(text, ch, &mut |t| send(b, p, t));
    b.put(p.lit_code[256] as u32, p.lit_len[256] as u32);
    b.flush();
    let sum = adler32(text);
    for k in (0..4).rev() {
        b.byte((sum >> (8 * k)) as u8);
    }
    b.finish();
}

/// The plan for `text`: each code's lengths from its tokens' counts, and fixed codes if they
/// come out no longer.
fn plan(text: &[u8], ch: &mut Chains) -> Plan {
    let mut lit = [0u32; 286];
    let mut dist = [0u32; 30];
    lz77(text, ch, &mut |t| match t {
        Token::Lit(x) => lit[x as usize] += 1,
        Token::Copy(len, d) => {
            lit[257 + len_code(len as usize)] += 1;
            dist[dist_code(d as usize)] += 1;
        }
    });
    lit[256] = 1;
    let mut p = Plan {
        dynamic: true,
        lit_len: [0; 288],
        dist_len: [0; 30],
        lit_code: [0; 288],
        dist_code: [0; 30],
        hlit: 257,
        hdist: 1,
        cl_len: [0; 19],
        cl_code: [0; 19],
        hclen: 4,
    };
    lengths(&lit, 15, &mut p.lit_len);
    lengths(&dist, 15, &mut p.dist_len);
    p.hlit = 257.max(p.lit_len.iter().rposition(|l| *l != 0).map_or(0, |i| i + 1));
    p.hdist = 1.max(
        p.dist_len
            .iter()
            .rposition(|l| *l != 0)
            .map_or(0, |i| i + 1),
    );
    let mut lens = [0u8; 316];
    lens[..p.hlit].copy_from_slice(&p.lit_len[..p.hlit]);
    lens[p.hlit..p.hlit + p.hdist].copy_from_slice(&p.dist_len[..p.hdist]);
    let mut cl = [0u32; 19];
    runs(&lens[..p.hlit + p.hdist], &mut |s, _| cl[s as usize] += 1);
    lengths(&cl, 7, &mut p.cl_len);
    p.hclen = 4.max(
        ORDER
            .iter()
            .rposition(|o| p.cl_len[*o] != 0)
            .map_or(0, |i| i + 1),
    );
    // The two blocks' bits after the header, from the counts.
    let extra: u64 = (0..29)
        .map(|s| lit[257 + s] as u64 * LEXT[s] as u64)
        .sum::<u64>()
        + (0..30)
            .map(|d| dist[d] as u64 * DEXT[d] as u64)
            .sum::<u64>();
    let body = |ll: &[u8], dl: &[u8]| -> u64 {
        (0..286).map(|s| lit[s] as u64 * ll[s] as u64).sum::<u64>()
            + (0..30).map(|d| dist[d] as u64 * dl[d] as u64).sum::<u64>()
            + extra
    };
    let mut head = 5 + 5 + 4 + 3 * p.hclen as u64;
    runs(&lens[..p.hlit + p.hdist], &mut |s, _| {
        head += p.cl_len[s as usize] as u64
            + [2, 3, 7]
                .get((s as usize).wrapping_sub(16))
                .copied()
                .unwrap_or(0)
    });
    let fixed = fixed_lengths();
    if body(&fixed[..286], &fixed[288..]) <= head + body(&p.lit_len, &p.dist_len) {
        p.dynamic = false;
        p.lit_len.copy_from_slice(&fixed[..288]);
        p.dist_len.copy_from_slice(&fixed[288..]);
    }
    canonical(&p.lit_len, &mut p.lit_code);
    canonical(&p.dist_len, &mut p.dist_code);
    canonical(&p.cl_len, &mut p.cl_code);
    p
}

/// The data part for `text`: base64url of its zlib stream, written into `out` from `at` if it
/// fits there and is no longer than `most`. Its length in characters, counted before anything is
/// written.
fn encode(text: &[u8], out: &mut [u8], at: usize, most: usize) -> usize {
    let mut ch = Chains {
        head: [0; 1 << HASH_BITS],
        prev: [0; WINDOW],
    };
    let p = plan(text, &mut ch);
    let mut count = Bits::new(None);
    stream(text, &mut ch, &p, &mut count);
    if count.chars <= most {
        if let Some(o) = out.get_mut(at..at + count.chars) {
            let mut b = Bits::new(Some(o));
            stream(text, &mut ch, &p, &mut b);
            debug_assert_eq!(b.chars, count.chars);
        }
    }
    count.chars
}

/// The inflater alone on base64url data, for the tests: no envelope and no cap on the data.
#[cfg(test)]
pub fn inflate_b64(data: &[u8], out: &mut [u8]) -> Result<usize, Fail> {
    inflate(Clean { b: data, i: 0 }, out)
}

/// The data part for `text` alone, for the tests: its characters, if `out` holds them.
#[cfg(test)]
pub fn data_of(text: &[u8], out: &mut [u8]) -> usize {
    encode(text, out, 0, usize::MAX)
}

/// `pib_link_write`: the snapshot as `beat=rhythm.1.<data>`, into `out`. `work` holds the text.
/// Its length, or `ERR_SNAPSHOT`, `ERR_ROOM` (`work` or `out` short) or `ERR_LONG`; nothing is
/// written to `out` unless it succeeds.
pub fn link_write(snap: &[u8], own: u16, work: &mut [u8], out: &mut [u8]) -> Result<usize, i32> {
    link_write_capped(snap, own, work, out, DATA_MAX)
}

/// `link_write` with the data's cap given: the tests reach `ERR_LONG` with a small one.
pub fn link_write_capped(
    snap: &[u8],
    own: u16,
    work: &mut [u8],
    out: &mut [u8],
    most: usize,
) -> Result<usize, i32> {
    let n = write(snap, own, work)?;
    let room = out.len().saturating_sub(PREFIX.len());
    let chars = encode(&work[..n], out, PREFIX.len(), room.min(most));
    if chars > most {
        return Err(ERR_LONG);
    }
    if chars > room {
        return Err(ERR_ROOM);
    }
    out[..PREFIX.len()].copy_from_slice(PREFIX);
    Ok(PREFIX.len() + chars)
}
