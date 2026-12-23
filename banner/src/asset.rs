//! Turns an asset's palette slots into RGB565 colors

use crate::palettes;

/// Converts a single asset palette slot into one RGB565 color,
/// uses the given palette. Slot 0 (transparent) becomes `63519` (magenta).
pub fn to_color(slot: u8, palette: &palettes::Palette) -> u16 {
    *palette
        .get((slot - 1) as usize)
        .expect("slot should be 0 to 40")
}
