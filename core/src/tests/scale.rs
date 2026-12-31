//! §23 (D227): `pi_snap` against `fixtures/snap.txt`, worked by hand, and its rules over every value.
use crate::abi::pi_snap;
use crate::scale::{SNAP_DOWN, SNAP_NONE, SNAP_UP};

#[test]
fn every_position_worked_by_hand() {
    let mut rows = 0;
    for l in include_str!("../../../fixtures/snap.txt").lines() {
        if l.starts_with('#') || l.is_empty() {
            continue;
        }
        let w: Vec<u32> = l
            .split(' ')
            .map(|w| {
                if w == "none" {
                    SNAP_NONE
                } else {
                    w.parse().unwrap()
                }
            })
            .collect();
        assert_eq!(w.len(), 7, "{l}");
        assert_eq!(pi_snap(w[0], w[1], w[5], w[2], w[3], w[4]), w[6], "{l}");
        rows += 1;
    }
    assert_eq!(rows, 49);
}

/// A key's press is heard as another note, in the scale, while one is left that way; and a key held
/// past a tap (D219: 7864 at 120 ms) is never behind the note its press went to.
#[test]
fn a_press_always_moves_a_note_and_a_held_key_never_goes_back() {
    let plays = |v: u32| v * 24 / 65_535;
    for scale in 1..6 {
        for root in 0..12 {
            for v in (0..=65_535).step_by(13).chain([65_535]) {
                let snap = |value, way| pi_snap(14, 0, value, root, scale, way);
                let (up, down) = (snap(v, SNAP_UP), snap(v, SNAP_DOWN));
                let (top, low) = (snap(65_535, 0), snap(0, 0));
                assert!(plays(up) > plays(v) || up == top, "{scale} {root} {v}");
                assert!(plays(down) < plays(v) || down == low, "{scale} {root} {v}");
                for at in [up, down, snap(v, 0)] {
                    assert_eq!(snap(at, 0), at, "{scale} {root} {v}: {at} is in the scale");
                }
                assert!(snap((v + 7864).min(65_535), 0) >= up, "{scale} {root} {v}");
                assert!(
                    snap(v.saturating_sub(7864), 0) <= down,
                    "{scale} {root} {v}"
                );
            }
        }
    }
}
