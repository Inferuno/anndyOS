//! Draw each asset onto a canvas

use crate::{
    asset,
    assets::{
        ASSET_CAMPFIRE_WITHOUT_FLAME, ASSET_CLOUD, ASSET_FLAME_FLAME02, ASSET_GLOW, ASSET_GROUND,
        ASSET_HALO, ASSET_HOUSE, ASSET_MOON, ASSET_SKY, ASSET_STREAKS, ASSET_TREE,
    },
    palettes,
    placements::{
        CAMPFIRE_WITHOUT_FLAME, CLOUD, FLAME, GLOW, GROUND, HALO, HOUSE, MOON, SKY, STREAKS, TREE,
    },
};

/// A 320 x 60 pixel image
pub struct Canvas {
    pixels: [[u16; 320]; 60],
}

impl Canvas {
    /// Creates a new, empty canvas (all black)
    pub fn new() -> Self {
        Self {
            pixels: [[0u16; 320]; 60],
        }
    }

    /// draws assets to the canvas
    pub fn draw(&mut self) {
        let palette = &palettes::NIGHT;

        self.draw_asset(&ASSET_SKY, palette, &SKY);
        // remove later
        self.draw_asset(&ASSET_HALO, palette, &HALO);
        self.draw_asset(&ASSET_GLOW, palette, &GLOW);
        self.draw_asset(&ASSET_MOON, palette, &MOON);

        //
        self.draw_asset(&ASSET_STREAKS, palette, &STREAKS);
        self.draw_asset(&ASSET_GROUND, palette, &GROUND);
        self.draw_asset(&ASSET_TREE, palette, &TREE);
        self.draw_asset(&ASSET_HOUSE, palette, &HOUSE);
        self.draw_asset(
            &ASSET_CAMPFIRE_WITHOUT_FLAME,
            palette,
            &CAMPFIRE_WITHOUT_FLAME,
        );
        self.draw_asset(&ASSET_FLAME_FLAME02, palette, &FLAME);
        self.draw_asset(&ASSET_CLOUD, palette, &CLOUD);
    }

    /// gives you back the pixels of a canvas
    pub fn pixels(&self) -> &[[u16; 320]; 60] {
        &self.pixels
    }

    fn draw_asset<const W: usize, const H: usize>(
        &mut self,
        asset: &[[u8; W]; H],
        palette: &palettes::Palette,
        placement: &[[i16; 2]],
    ) {
        let asset = asset::to_rgb565(asset, palette);

        for (y, row) in asset.iter().enumerate() {
            for (x, color) in row.iter().enumerate() {
                if color == &63519 {
                    continue;
                }

                for pos in placement {
                    let draw_pixel: [i16; 2] = [pos[0] + x as i16, pos[1] + y as i16];

                    if !(0..320).contains(&draw_pixel[0]) || !(0..60).contains(&draw_pixel[1]) {
                        continue;
                    }

                    self.pixels[draw_pixel[1] as usize][draw_pixel[0] as usize] = *color;
                }
            }
        }
    }
}
