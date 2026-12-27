//! Draw each asset onto a canvas

use crate::{
    asset::to_color,
    assets::{
        ASSET_CAMPFIRE_WITHOUT_FLAME, ASSET_CLOUD, ASSET_FIELD, ASSET_FLAME_FLAME01,
        ASSET_FLAME_FLAME02, ASSET_FLAME_FLAME03, ASSET_FLAME_FLAME04, ASSET_GLOW, ASSET_GROUND,
        ASSET_HALO, ASSET_HOUSE, ASSET_LAKE_LAKE01, ASSET_LAKE_LAKE02, ASSET_LAKE_LAKE03,
        ASSET_LAKE_LAKE04, ASSET_MOON, ASSET_SKY, ASSET_STREAKS, ASSET_SUN, ASSET_TREE,
    },
    font::FONT,
    palettes,
    placements::{CAMPFIRE_WITHOUT_FLAME, FIELD, FLAME, GROUND, HOUSE, LAKE, SKY, TREE},
};
use anndyos_text_engine::{
    formatter::{Character, Kind},
    grid::HEADER,
};

const FLAMES: [&[[u8; 16]; 16]; 4] = [
    &ASSET_FLAME_FLAME01,
    &ASSET_FLAME_FLAME02,
    &ASSET_FLAME_FLAME03,
    &ASSET_FLAME_FLAME04,
];

const LAKES: [&[[u8; 124]; 48]; 4] = [
    &ASSET_LAKE_LAKE01,
    &ASSET_LAKE_LAKE02,
    &ASSET_LAKE_LAKE03,
    &ASSET_LAKE_LAKE04,
];

// How far down the divider is at each x, repeated across the screen
const DIVIDER: [usize; 8] = [1, 2, 2, 2, 1, 0, 0, 0];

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
    pixels: [[u16; 320]; 240],
}

impl Canvas {
    /// Creates a new, empty canvas (all black)
    pub const fn new() -> Self {
        Self {
            pixels: [[0u16; 320]; 240],
        }
    }

    /// draws assets to the canvas
    pub fn draw(
        &mut self,
        palette: &[u16; 40],
        light_center: [i16; 2],
        light: Light,
        drift: i16,
        campfire_state: Campfire,
        lake_state: usize,
        window_color: Option<u16>,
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
            &light_asset,
            palette,
            &[Self::place(light_center, light_asset)],
        );

        self.slide(&ASSET_STREAKS, palette, drift / 2);
        self.slide(&ASSET_CLOUD, palette, drift);
        self.draw_asset(&ASSET_GROUND, palette, &GROUND);
        self.draw_asset(&ASSET_FIELD, palette, &FIELD);
        self.draw_asset(LAKES[lake_state % LAKES.len()], palette, &LAKE);
        self.draw_asset(&ASSET_TREE, palette, &TREE);

        let mut house_palette = *palette;
        if let Some(color) = window_color {
            house_palette[22] = color;
        }

        self.draw_asset(&ASSET_HOUSE, &house_palette, &HOUSE);

        self.draw_campfire(campfire_state, palette);

        self.draw_curtain(palette);
    }

    /// gives you back the pixels of a canvas
    pub fn pixels(&self) -> &[[u16; 320]; 240] {
        &self.pixels
    }

    /// Draws all text onto the screen
    pub fn draw_text(&mut self, lines: &[[Character; 51]; 13]) {
        self.darken(lines);

        for (y, line) in lines.iter().enumerate() {
            self.draw_line(line, [7, (y * 13 + 67) as i16]);
        }
    }

    /// Draws the cursor
    pub fn draw_cursor(&mut self, line: usize, letter: usize) {
        for y in 0..10 {
            self.pixels[67 + line * 13 + y][7 + (letter + HEADER.len()) * 6] = 0xFE8C;
        }
    }

    fn draw_asset<const W: usize, const H: usize>(
        &mut self,
        asset: &[[u8; W]; H],
        palette: &palettes::Palette,
        placement: &[[i16; 2]],
    ) {
        for pos in placement {
            for (y, row) in asset.iter().enumerate() {
                for (x, slot) in row.iter().enumerate() {
                    if slot == &0 {
                        continue;
                    }
                    let draw_pixel: [i16; 2] = [pos[0] + x as i16, pos[1] + y as i16];

                    if !(0..320).contains(&draw_pixel[0]) || !(0..240).contains(&draw_pixel[1]) {
                        continue;
                    }

                    self.pixels[draw_pixel[1] as usize][draw_pixel[0] as usize] =
                        to_color(*slot, palette);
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

    fn draw_letter(&mut self, letter: &[u8; 12], pos: [i16; 2], color: u16) {
        for (y, &row) in letter.iter().enumerate() {
            for x in 0..6 {
                let bit = (row >> (7 - x)) & 1;

                if bit == 0 {
                    continue;
                }

                let draw_pixel: [i16; 2] = [pos[0] + x, pos[1] + y as i16];

                if !(0..320).contains(&draw_pixel[0]) || !(0..240).contains(&draw_pixel[1]) {
                    continue;
                }

                let pixel = &mut self.pixels[draw_pixel[1] as usize][draw_pixel[0] as usize];

                *pixel = color;
            }
        }
    }

    fn draw_line(&mut self, line: &[Character; 51], pos: [i16; 2]) {
        for (index, character) in line.iter().enumerate() {
            let ch = character.code;

            let color = match character.kind {
                Kind::Handle => 0x96DA,
                Kind::Arrow => 0xFE8C,
                Kind::Command => 0x874E,
                Kind::UnknownCommand => 0xFCEE,
                Kind::Flag => 0xD61A,
                Kind::Argument => 0xFFBA,
                Kind::Reply => 0xDEB8,
                Kind::Error => 0xFCB0,
                Kind::NoColor => 65525,
                Kind::Empty => continue,
            };

            self.draw_letter(
                &FONT[(ch - 32) as usize],
                [pos[0] + index as i16 * 6, pos[1]],
                color,
            );
        }
    }

    fn darken(&mut self, lines: &[[Character; 51]; 13]) {
        for y in 65..235 {
            for x in 5..313 {
                let near_text = has_char(lines, x - 2, y - 2)
                    || has_char(lines, x + 2, y - 2)
                    || has_char(lines, x - 2, y + 2)
                    || has_char(lines, x + 2, y + 2);

                if !near_text {
                    continue;
                }

                let pixel = &mut self.pixels[y][x];

                *pixel = (*pixel >> 1) & 0x7BEF;
            }
        }
    }

    fn draw_curtain(&mut self, palette: &[u16; 40]) {
        let color = to_color(30, palette);

        for x in 0..320 {
            let y = 59 + DIVIDER[x % DIVIDER.len()];

            self.pixels[y][x] = color;

            for row in (y + 1)..240 {
                let pixel = &mut self.pixels[row][x];

                let red = ((*pixel >> 11) * 11 + 8) / 16;
                let green = (((*pixel >> 5) & 0b111111) * 11 + 8) / 16;
                let blue = ((*pixel & 0b11111) * 11 + 8) / 16;

                *pixel = (red << 11) | (green << 5) | blue;
            }
        }
    }
}

fn has_char(lines: &[[Character; 51]; 13], x: usize, y: usize) -> bool {
    if !(7..313).contains(&x) || !(67..236).contains(&y) {
        return false;
    }

    if (y - 67) % 13 >= 10 {
        return false;
    }

    let column = (x - 7) / 6;
    let line = (y - 67) / 13;

    lines[line][column].kind != Kind::Empty
}
