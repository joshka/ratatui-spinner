//! Presets adapted from the Zlib-licensed `throbber-widgets-tui` symbol catalog.
//!
//! The source catalog has no per-set cadence. These presets use the demo cadence of 250 ms.

use core::time::Duration;

use crate::Preset;

const INTERVAL: Duration = Duration::from_millis(250);

/// The `ASCII` throbber symbol set (4 frames).
pub const ASCII: Preset = Preset::new("ASCII", &["|", "/", "-", "\\"], INTERVAL);

/// The `BOX_DRAWING` throbber symbol set (4 frames).
pub const BOX_DRAWING: Preset = Preset::new("BOX_DRAWING", &["│", "╱", "─", "╲"], INTERVAL);

/// The `ARROW` throbber symbol set (8 frames).
pub const ARROW: Preset = Preset::new("ARROW", &["↑", "↗", "→", "↘", "↓", "↙", "←", "↖"], INTERVAL);

/// The `DOUBLE_ARROW` throbber symbol set (8 frames).
pub const DOUBLE_ARROW: Preset = Preset::new(
    "DOUBLE_ARROW",
    &["⇑", "⇗", "⇒", "⇘", "⇓", "⇙", "⇐", "⇖"],
    INTERVAL,
);

/// The `VERTICAL_BLOCK` throbber symbol set (8 frames).
pub const VERTICAL_BLOCK: Preset = Preset::new(
    "VERTICAL_BLOCK",
    &["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"],
    INTERVAL,
);

/// The `HORIZONTAL_BLOCK` throbber symbol set (8 frames).
pub const HORIZONTAL_BLOCK: Preset = Preset::new(
    "HORIZONTAL_BLOCK",
    &["▏", "▎", "▍", "▌", "▋", "▊", "▉", "█"],
    INTERVAL,
);

/// The `QUADRANT_BLOCK` throbber symbol set (4 frames).
pub const QUADRANT_BLOCK: Preset = Preset::new("QUADRANT_BLOCK", &["▝", "▗", "▖", "▘"], INTERVAL);

/// The `QUADRANT_BLOCK_CRACK` throbber symbol set (4 frames).
pub const QUADRANT_BLOCK_CRACK: Preset =
    Preset::new("QUADRANT_BLOCK_CRACK", &["▙", "▛", "▜", "▟"], INTERVAL);

/// The `WHITE_SQUARE` throbber symbol set (4 frames).
pub const WHITE_SQUARE: Preset = Preset::new("WHITE_SQUARE", &["◳", "◲", "◱", "◰"], INTERVAL);

/// The `WHITE_CIRCLE` throbber symbol set (4 frames).
pub const WHITE_CIRCLE: Preset = Preset::new("WHITE_CIRCLE", &["◷", "◶", "◵", "◴"], INTERVAL);

/// The `BLACK_CIRCLE` throbber symbol set (4 frames).
pub const BLACK_CIRCLE: Preset = Preset::new("BLACK_CIRCLE", &["◑", "◒", "◐", "◓"], INTERVAL);

/// The `CLOCK` throbber symbol set (24 frames).
pub const CLOCK: Preset = Preset::new(
    "CLOCK",
    &[
        "🕛", "🕧", "🕐", "🕜", "🕑", "🕝", "🕒", "🕞", "🕓", "🕟", "🕔", "🕠", "🕕", "🕡", "🕖",
        "🕢", "🕗", "🕣", "🕘", "🕤", "🕙", "🕥", "🕚", "🕦",
    ],
    INTERVAL,
);

/// The `BRAILLE_ONE` throbber symbol set (6 frames).
pub const BRAILLE_ONE: Preset =
    Preset::new("BRAILLE_ONE", &["⠈", "⠐", "⠠", "⠄", "⠂", "⠁"], INTERVAL);

/// The `BRAILLE_DOUBLE` throbber symbol set (6 frames).
pub const BRAILLE_DOUBLE: Preset =
    Preset::new("BRAILLE_DOUBLE", &["⠘", "⠰", "⠤", "⠆", "⠃", "⠉"], INTERVAL);

/// The `BRAILLE_SIX` throbber symbol set (6 frames).
pub const BRAILLE_SIX: Preset =
    Preset::new("BRAILLE_SIX", &["⠷", "⠯", "⠟", "⠻", "⠽", "⠾"], INTERVAL);

/// The `BRAILLE_SIX_DOUBLE` throbber symbol set (6 frames).
pub const BRAILLE_SIX_DOUBLE: Preset = Preset::new(
    "BRAILLE_SIX_DOUBLE",
    &["⠧", "⠏", "⠛", "⠹", "⠼", "⠶"],
    INTERVAL,
);

/// The `BRAILLE_EIGHT` throbber symbol set (8 frames).
pub const BRAILLE_EIGHT: Preset = Preset::new(
    "BRAILLE_EIGHT",
    &["⣷", "⣯", "⣟", "⡿", "⢿", "⣻", "⣽", "⣾"],
    INTERVAL,
);

/// The `BRAILLE_EIGHT_DOUBLE` throbber symbol set (8 frames).
pub const BRAILLE_EIGHT_DOUBLE: Preset = Preset::new(
    "BRAILLE_EIGHT_DOUBLE",
    &["⣧", "⣏", "⡟", "⠿", "⢻", "⣹", "⣼", "⣶"],
    INTERVAL,
);

/// The `OGHAM_A` throbber symbol set (6 frames).
pub const OGHAM_A: Preset = Preset::new("OGHAM_A", &[" ", "ᚐ", "ᚑ", "ᚒ", "ᚓ", "ᚔ"], INTERVAL);

/// The `OGHAM_B` throbber symbol set (6 frames).
pub const OGHAM_B: Preset = Preset::new("OGHAM_B", &[" ", "ᚁ", "ᚂ", "ᚃ", "ᚄ", "ᚅ"], INTERVAL);

/// The `OGHAM_C` throbber symbol set (6 frames).
pub const OGHAM_C: Preset = Preset::new("OGHAM_C", &[" ", "ᚆ", "ᚇ", "ᚈ", "ᚉ", "ᚊ"], INTERVAL);

/// The `PARENTHESIS` throbber symbol set (6 frames).
pub const PARENTHESIS: Preset =
    Preset::new("PARENTHESIS", &["⎛", "⎜", "⎝", "⎞", "⎟", "⎠"], INTERVAL);

/// The `CANADIAN` throbber symbol set (4 frames).
pub const CANADIAN: Preset = Preset::new("CANADIAN", &["ᔐ", "ᯇ", "ᔑ", "ᯇ"], INTERVAL);

/// Every preset in this source catalog, in its original order.
pub const ALL: &[Preset] = &[
    ASCII,
    BOX_DRAWING,
    ARROW,
    DOUBLE_ARROW,
    VERTICAL_BLOCK,
    HORIZONTAL_BLOCK,
    QUADRANT_BLOCK,
    QUADRANT_BLOCK_CRACK,
    WHITE_SQUARE,
    WHITE_CIRCLE,
    BLACK_CIRCLE,
    CLOCK,
    BRAILLE_ONE,
    BRAILLE_DOUBLE,
    BRAILLE_SIX,
    BRAILLE_SIX_DOUBLE,
    BRAILLE_EIGHT,
    BRAILLE_EIGHT_DOUBLE,
    OGHAM_A,
    OGHAM_B,
    OGHAM_C,
    PARENTHESIS,
    CANADIAN,
];

/// Finds a preset by its original, case-sensitive name.
#[must_use]
pub fn find(name: &str) -> Option<Preset> {
    ALL.iter().copied().find(|preset| preset.name() == name)
}
