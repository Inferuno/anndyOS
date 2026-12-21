//! Turns an asset's palette slots into RGB565 colors

use crate::palettes;

/// Converts an asset's palette slots into RGB565 colors,
/// uses the given palette. Slot 0 (transparent) becomes `63519` (magenta).
pub fn to_rgb565<const W: usize, const H: usize>(
    asset: &[[u8; W]; H],
    palette: &palettes::Palette,
) -> [[u16; W]; H] {
    let mut colors = [[0u16; W]; H];

    for (y, row) in asset.iter().enumerate() {
        for (x, &idx) in row.iter().enumerate() {
            colors[y][x] = match idx {
                0 => 63519,
                _ => *palette
                    .get((idx - 1) as usize)
                    .expect("unknown palette / index"),
            }
        }
    }

    colors
}
