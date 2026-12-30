//! The pattern, all sixteen sounds at once: what the screen draws of it (D206; D190; ENGINE.md
//! §22, E2), read from the view and the engine's snapshot and nothing else. The page's reader is
//! `web/patterns.mjs`; this is the same read.
//!
//! The chosen sound's row and the playhead are the view's, live; the other fifteen rows are the
//! snapshot's, up to 250 ms late. The snapshot is the save's own (`Shared::saved`), so the audio
//! thread has one way to give the beat out and waits for nobody.
//!
//! SPDX-License-Identifier: MIT
use crate::audio::Shared;
use crate::ffi::*;
use std::sync::atomic::Ordering;

/// The pattern playing, as a screen draws it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// Which of the sixteen, from 0.
    pub pattern: u8,
    /// A row a sound; bit s: step s is on, past the length too (a step kept there).
    pub rows: [u16; 16],
    pub length: u8,
    pub chosen: u8,
    /// The playhead's step; none while stopped.
    pub step: Option<u8>,
    /// Bit p: pattern p is used.
    pub used: u16,
}

// Snapshot version 5 (`core/src/snapshot_layout.rs`): which patterns are written, and a written
// pattern's block, its sixteen rows first. One not written is a cleared one.
const AT_WRITTEN: usize = 92;
const AT_BLOCKS: usize = 272;
const BLOCK: usize = 1364;

/// The sixteen rows of pattern `p` in a snapshot.
fn rows_in(snapshot: &[u8], p: u8) -> [u16; 16] {
    let written = u16_at(snapshot, AT_WRITTEN);
    if written >> p & 1 == 0 {
        return [0; 16];
    }
    let before = (written & ((1 << p) - 1)).count_ones() as usize;
    std::array::from_fn(|t| u16_at(snapshot, AT_BLOCKS + BLOCK * before + 2 * t))
}

/// At most one snapshot is asked for in this many milliseconds, and none while the beat has not
/// changed: a save is work for the audio thread.
pub const EVERY_MS: u64 = 250;

/// A row seen live: whose pattern it was, its steps, and how many commands the engine had taken.
#[derive(Clone, Copy)]
struct Live {
    pattern: u8,
    steps: u16,
    taken: usize,
}

struct Kept {
    bytes: Vec<u8>,
    taken: usize,
    generation: u32,
}

/// Reads the pattern for the screen, a look a frame. It never waits.
#[derive(Default)]
pub struct Watch {
    kept: Option<Kept>,
    asked: Option<u64>,
    /// A row just edited and then left would show its old steps until the next snapshot, so it is
    /// remembered until a snapshot at least as new has it.
    live: [Option<Live>; 16],
}

impl Watch {
    /// The picture for `view`, which holds the first `taken` commands (`Shared::view_taken`).
    /// None until the engine has answered once.
    pub fn look(
        &mut self,
        shared: &Shared,
        view: &[u8; PI_VIEW_SIZE],
        taken: usize,
        now_ms: u64,
    ) -> Option<Picture> {
        self.fetch(shared, now_ms);
        let kept = self.kept.as_ref()?;
        let (active, chosen) = (view[PI_VIEW_PATTERN], view[PI_VIEW_SEL]);
        // While sound, pattern or bpm is held the view's field is not the chosen sound's steps.
        let holds = 1 << PI_KEY_SOUND | 1 << PI_KEY_PATTERN | 1 << PI_KEY_BPM;
        if u32_at(view, PI_VIEW_HELD) & holds == 0 {
            self.live[chosen as usize] = Some(Live {
                pattern: active,
                steps: u16_at(view, PI_VIEW_FIELD),
                taken,
            });
        }
        let mut rows = rows_in(&kept.bytes, active);
        for (t, live) in self.live.iter().enumerate() {
            let Some(l) = live.filter(|l| l.pattern == active) else {
                continue;
            };
            let newer = l.taken.wrapping_sub(kept.taken) as isize > 0;
            // The chosen row is live whatever the counts say: this view is not the older.
            if newer || (t == chosen as usize && l.taken == taken) {
                rows[t] = l.steps;
            }
        }
        let on = PI_VIEW_FLAG_PLAYING | PI_VIEW_FLAG_STEP;
        Some(Picture {
            pattern: active,
            rows,
            length: view[PI_VIEW_LENGTH],
            chosen,
            step: (view[PI_VIEW_FLAGS] & on == on).then_some(view[PI_VIEW_STEP]),
            used: u16_at(view, PI_VIEW_USED),
        })
    }

    /// Takes the snapshot if a newer one is there, and asks for one if the beat has changed.
    fn fetch(&mut self, shared: &Shared, now_ms: u64) {
        if let Ok(s) = shared.saved.try_lock()
            && s.len > 0
            && self
                .kept
                .as_ref()
                .is_none_or(|k| (k.taken, k.generation) != (s.taken, s.generation))
        {
            self.kept = Some(Kept {
                bytes: s.bytes[..s.len].to_vec(),
                taken: s.taken,
                generation: s.generation,
            });
        }
        let now = shared.generation.load(Ordering::Acquire);
        let changed = self.kept.as_ref().is_none_or(|k| k.generation != now);
        let due = self
            .asked
            .is_none_or(|at| now_ms.saturating_sub(at) >= EVERY_MS);
        if changed && due {
            self.asked = Some(now_ms);
            shared.want_save.store(true, Ordering::Release);
        }
    }
}
