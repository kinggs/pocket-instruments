//! What the line's label and sentence say (D222, "The words"): one function, from the state and the
//! view. The same sentence at the same moment as the page and Rack. Never two sentences, and never a
//! sentence cut: the label is.
//!
//! SPDX-License-Identifier: MIT
use crate::ffi::*;
use crate::host::{Host, Pick, chain_shown, loop_asked, pattern_at, waits};

/// The label, at most `width` characters, and the sentence. Empty where there is none.
pub fn words(v: &[u8; PI_VIEW_SIZE], h: &Host, width: usize) -> (String, String) {
    let label = match h.picking() {
        None => String::new(),
        Some(Pick::New) => "new chain".into(),
        Some(Pick::Add) => chain_label(v, width),
        Some(Pick::Copy { from, .. }) => format!("copy pattern {} to", from + 1),
    };
    (label, sentence(v, h))
}

/// The first row of D222's table that holds.
fn sentence(v: &[u8; PI_VIEW_SIZE], h: &Host) -> String {
    let len = chain_shown(v).1;
    let asked = loop_asked(v);
    if h.warns() {
        return "keep holding to clear".into();
    }
    if let Some((a, b)) = h.range() {
        // Finishing it is one `LOOP`, which lets go of what loops already; every place is no loop.
        return if (a, b) == (0, len - 1) || asked == Some((a, b)) {
            "let go for the whole chain".into()
        } else if a == b {
            format!("let go to loop place {}", a + 1)
        } else {
            format!("let go to loop places {} to {}", a + 1, b + 1)
        };
    }
    match h.picking() {
        Some(Pick::Copy { asked: Some(n), .. }) => {
            return format!("{} is used. Press it again", n + 1);
        }
        Some(Pick::Copy { .. }) => return "press where the copy goes".into(),
        Some(Pick::New) => return "press patterns in order".into(),
        Some(Pick::Add) if len == 16 => return "the chain is full. Press done".into(),
        Some(Pick::Add) => return "press to add, then done".into(),
        None => {}
    }
    if let Some(answer) = h.answer() {
        return answer.into();
    }
    if v[PI_VIEW_FLAGS] & PI_VIEW_FLAG_PLAYING != 0 && waits(v) {
        return "Lands at the end of the bar".into();
    }
    match asked {
        Some((a, b)) if a == b => format!("looping place {}. Again for all", a + 1),
        Some((a, b)) => format!("looping {} to {}. Again for all", a + 1, b + 1),
        None => String::new(),
    }
}

/// `chain 1 1 2`, or `chain … 15 16`: places dropped from the front until it fits.
fn chain_label(v: &[u8; PI_VIEW_SIZE], width: usize) -> String {
    let places: Vec<String> = (0..chain_shown(v).1)
        .map(|i| format!("{}", pattern_at(v, i) + 1))
        .collect();
    let whole = format!("chain {}", places.join(" "));
    if whole.chars().count() <= width {
        return whole;
    }
    (1..places.len())
        .map(|from| format!("chain … {}", places[from..].join(" ")))
        .find(|t| t.chars().count() <= width)
        .unwrap_or_else(|| "chain".into())
}
