//! §23 (D227): slider A held to a scale's notes, by the hosts. Nothing in the engine calls it.
//! SPDX-License-Identifier: MIT

/// `pi_snap`'s answer where the hand's own value stands.
pub const SNAP_NONE: u32 = u32::MAX;
pub const SNAP_UP: u32 = 1;
pub const SNAP_DOWN: u32 = 2;

/// The semitones above the root, bit 0 the root: none, major, minor, their pentatonics, all.
const SCALES: [u16; 6] = [0, 0xab5, 0x5ad, 0x295, 0x4a9, 0xfff];

/// §23: where slider A goes for `value`, on sounds 15 and 16 alone.
pub fn snap(sound: u32, sampled: bool, value: u32, root: u32, scale: u32, way: u32) -> u32 {
    // Note 0's name, from C: an A, but a C on 16's sample.
    let bottom = match (sound, sampled) {
        (14, _) | (15, false) => 9,
        (15, true) => 0,
        _ => return SNAP_NONE,
    };
    let mask = match SCALES.get(scale as usize) {
        Some(&m) if m != 0 && root < 12 && way <= SNAP_DOWN => m,
        _ => return SNAP_NONE,
    };
    let value = value.min(65_535);
    let plays = value * 24 / 65_535;
    let mut best = SNAP_NONE;
    for n in 0..=24 {
        if mask >> ((bottom + n + 12 - root) % 12) & 1 == 0 {
            continue;
        }
        let at = (65_535 * n).div_ceil(24);
        // The first in the scale stands until a better one; the notes rise, so going up each
        // is better until one is past `plays`, and going down each that is under it.
        let better = match way {
            SNAP_UP => best == SNAP_NONE || best * 24 / 65_535 <= plays,
            SNAP_DOWN => n < plays,
            _ => at.abs_diff(value) < best.abs_diff(value),
        };
        if best == SNAP_NONE || better {
            best = at;
        }
    }
    best
}
