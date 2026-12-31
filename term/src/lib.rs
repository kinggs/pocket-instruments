//! Pocket Instruments' terminal host: one command, `pocket-instruments`, with a menu of
//! instruments; today Rhythm (docs/TERMINAL.md; D123, D125). It sends what a finger did and
//! draws the view, from the core's static library through its C ABI.
//!
//! SPDX-License-Identifier: MIT
pub mod audio;
pub mod bank;
pub mod beat;
pub mod ffi;
pub mod host;
pub mod input;
pub mod link;
pub mod menu;
pub mod pattern;
pub mod samples;
pub mod scale;
pub mod screen;
pub mod settings;
pub mod signals;
pub mod words;

/// `--help`, and `?` on the menu: at most 22 lines of at most 78 characters, so it fits the
/// menu's frame (a test holds it to that). The keys' lines are `host::help_keys`, drawn from
/// the key table (D165 item 3).
pub static HELP: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| format!("{HELP_OPTIONS}\n\n{}", host::help_keys(78)));

const HELP_OPTIONS: &str = "\
pocket-instruments: small instruments, played in a terminal.
usage: pocket-instruments [rhythm] [options]   (no instrument: a menu)

  --keys auto|hold|tap  hold: a key is down until it comes up (foot, kitty,
                        Ghostty, WezTerm). tap: a tap latches a function key;
                        with fx latched a tap starts an effect, a second stops
                        it. auto (the default): hold where key-up is real
  --pocket              the 48 by 10 screen, whatever the size
  --no-color, --color   no colour, or truecolour forced (TERM=dumb: none)
  --audio default|pipewire|none   where sound goes; none runs silent
  --beat FILE           the beat (in ~/.local/share/pocket-instruments/)
  --reduced-motion      the weave's shuttle jumps; nothing flashes
  -h, --help   -V, --version

config: ~/.config/pocket-instruments/config.toml, a key a line: scale = \"off\"
  keys = \"auto\"  colour = true  audio = \"default\"  reduced_motion = false
  an option wins over the file, the file over NO_COLOR, that over COLORTERM";
