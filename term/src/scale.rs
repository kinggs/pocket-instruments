//! The scale slider A of sounds 15 and 16 is held to (`docs/ENGINE.md` §23, D227): the names; the rule
//! is the core's, `pi_snap`.
//!
//! SPDX-License-Identifier: MIT
use crate::ffi::{PI_SNAP_NONE, pi_snap};

pub const ROOTS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
/// In the order of the core's `PI_SCALE_*`.
pub const KINDS: [&str; 6] = [
    "off",
    "major",
    "minor",
    "major pentatonic",
    "minor pentatonic",
    "semitones",
];

/// Which note `Scale::snap` asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Go {
    Nearest,
    Up,
    Down,
}

/// A root, 0 to 11 from C, and a scale, a place in `KINDS`. Off, the default, on C.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scale {
    pub root: u8,
    pub kind: u8,
}

impl Scale {
    /// `off`, `semitones`, or a root and a scale: `E minor`. Capitals or not.
    pub fn parse(s: &str) -> Option<Scale> {
        let is = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
        let kind = |k: &str| KINDS.iter().position(|n| is(n, k)).map(|k| k as u8);
        let (root, kind) = match s.split_once(' ') {
            Some((r, k)) => (ROOTS.iter().position(|n| is(n, r))? as u8, kind(k.trim())?),
            None => (0, kind(s).filter(|&k| k == 0 || k == 5)?),
        };
        Some(Scale { root, kind })
    }

    /// Another root, or another scale, round and round.
    pub fn turn(&mut self, root: i32, kind: i32) {
        self.root = (self.root as i32 + root).rem_euclid(12) as u8;
        self.kind = (self.kind as i32 + kind).rem_euclid(KINDS.len() as i32) as u8;
    }

    /// Where slider A of `sound` goes for `value`; None where the value stands.
    pub fn snap(self, sound: u8, sampled: bool, value: u16, way: Go) -> Option<u16> {
        // SAFETY: a pure function of its arguments (pi_engine.h).
        let at = unsafe {
            pi_snap(
                sound as u32,
                sampled as u32,
                value as u32,
                self.root as u32,
                self.kind as u32,
                way as u32,
            )
        };
        (at != PI_SNAP_NONE).then_some(at as u16)
    }
}

impl std::fmt::Display for Scale {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let (root, kind) = (ROOTS[self.root as usize], KINDS[self.kind as usize]);
        match self.kind {
            0 => write!(f, "off ({root})"),
            _ => write!(f, "{root} {kind}"),
        }
    }
}
