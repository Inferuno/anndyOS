//! Draw each asset onto a canvas

use crate::{
    asset,
    assets::{
        ASSET_CAMPFIRE_WITHOUT_FLAME, ASSET_CLOUD, ASSET_FLAME_FLAME01, ASSET_FLAME_FLAME02,
        ASSET_FLAME_FLAME03, ASSET_FLAME_FLAME04, ASSET_GLOW, ASSET_GROUND, ASSET_HALO,
        ASSET_HOUSE, ASSET_MOON, ASSET_SKY, ASSET_STREAKS, ASSET_SUN, ASSET_TREE,
    },
    canvas::Campfire::Lit,
    palettes,
    placements::{CAMPFIRE_WITHOUT_FLAME, FLAME, GROUND, HOUSE, SKY, TREE},
};

const FLAMES: [&[[u8; 16]; 16]; 4] = [
    &ASSET_FLAME_FLAME01,
    &ASSET_FLAME_FLAME02,
    &ASSET_FLAME_FLAME03,
    &ASSET_FLAME_FLAME04,
];

/// The state of the campfire
pub enum Campfire {
    /// No campfire
    Hidden,
    /// No fire in campfire
    Unlit,
    /// Yes fire, which frame
    Lit(usize), // which flame frame
}

/// The light in the sky
pub enum Light {
    /// The sun, for day
    Sun,
    /// The moon, for night
    Moon,
}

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
    pub fn draw(
        &mut self,
        palette: &[u16; 40],
        light_center: [i16; 2],
        light: Light,
        drift: i16,
        flame_frame: usize,
        campfire_state: Campfire,
    ) {
        self.draw_asset(&ASSET_SKY, palette, &SKY);

        self.draw_asset(
            &ASSET_GLOW,
            palette,
            &[Self::place([light_center[0], 47], &ASSET_GLOW)],
        );
        self.draw_asset(
            &ASSET_HALO,
            palette,
            &[Self::place(light_center, &ASSET_HALO)],
        );

        let light_asset = match light {
            Light::Sun => &ASSET_SUN,
            Light::Moon => &ASSET_MOON,
        };

        self.draw_asset(
            &ASSET_SUN,
            palette,
            &[Self::place(light_center, light_asset)],
        );

        self.slide(&ASSET_STREAKS, palette, drift / 2);
        self.slide(&ASSET_CLOUD, palette, drift);
        self.draw_asset(&ASSET_GROUND, palette, &GROUND);
        self.draw_asset(&ASSET_TREE, palette, &TREE);
        self.draw_asset(&ASSET_HOUSE, palette, &HOUSE);
        self.draw_campfire(campfire_state, palette);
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

    fn place<const W: usize, const H: usize>(
        light_center: [i16; 2],
        _asset: &[[u8; W]; H],
    ) -> [i16; 2] {
        [
            (light_center[0] - W as i16 / 2) as i16,
            (light_center[1] - H as i16 / 2) as i16,
        ]
    }

    fn slide<const W: usize, const H: usize>(
        &mut self,
        asset: &[[u8; W]; H],
        palette: &palettes::Palette,
        moved_right: i16,
    ) {
        let moved_right = moved_right.rem_euclid(320);

        self.draw_asset(&asset, palette, &[[moved_right, 0], [moved_right - 320, 0]]);
    }

    fn draw_campfire(&mut self, campfire_state: Campfire, palette: &[u16; 40]) {
        match campfire_state {
            Campfire::Hidden => {}
            Campfire::Unlit => {
                self.draw_asset(
                    &ASSET_CAMPFIRE_WITHOUT_FLAME,
                    palette,
                    &CAMPFIRE_WITHOUT_FLAME,
                );
            }
            Campfire::Lit(flame_frame) => {
                self.draw_asset(
                    &ASSET_CAMPFIRE_WITHOUT_FLAME,
                    palette,
                    &CAMPFIRE_WITHOUT_FLAME,
                );
                self.draw_asset(FLAMES[flame_frame % FLAMES.len()], palette, &FLAME);
            }
        }
    }
}
