//! Saves the banner as many images in a row, to join into a GIF

use anndyos_screen::canvas::{Campfire, Canvas, Light};
use anndyos_screen::palettes;
use std::fs;
use std::hash::{BuildHasher, Hasher, RandomState};

const FOLDER: &str = "target/animation";
const FRAMES_PER_THEME: usize = 40;

fn to_rgb888(color: u16) -> [u8; 3] {
    let red = color >> 11;
    let green = (color >> 5) & 0b111111;
    let blue = color & 0b11111;

    [(red << 3) as u8, (green << 2) as u8, (blue << 3) as u8]
}

/// Gives a random number from 0 up to (not including) `below`
fn random(below: u64) -> u64 {
    RandomState::new().build_hasher().finish() % below
}

fn save(canvas: &Canvas, path: &str) {
    let pixels = canvas.pixels();

    let mut image = format!("P6\n{} {}\n255\n", pixels[0].len(), pixels.len()).into_bytes();

    for row in pixels {
        for &color in row {
            image.extend(to_rgb888(color));
        }
    }

    fs::write(path, image).expect("couldn't write the frame");
}

fn main() {
    // the first 3 have the sun, and the last 3 have the moon
    let themes = [
        &palettes::SUNRISE,
        &palettes::DAY,
        &palettes::SUNSET,
        &palettes::DUSK,
        &palettes::NIGHT,
        &palettes::DAWN,
    ];

    // how many frames the sun (or moon) takes to cross the sky
    let crossing = FRAMES_PER_THEME * 3;

    fs::create_dir_all(FOLDER).expect("couldn't make the folder");

    let mut canvas = Canvas::new();
    let mut campfire_state = 0;

    for frame in 0..FRAMES_PER_THEME * themes.len() {
        let palette = themes[frame / FRAMES_PER_THEME];
        let light = if frame < crossing {
            Light::Sun
        } else {
            Light::Moon
        };
        let light_x = (frame % crossing * 320 / crossing) as i16;
        let from_middle = light_x as i32 - 160;
        let light_y = (16 + from_middle * from_middle * 56 / 25600) as i16;

        if frame % 20 == 0 {
            campfire_state = random(3);
        }

        let campfire = match campfire_state {
            0 => Campfire::Hidden,
            1 => Campfire::Unlit,
            _ => Campfire::Lit(frame / 2),
        };

        canvas.draw(palette, [light_x, light_y], light, frame as i16, campfire);

        save(&canvas, &format!("{FOLDER}/{frame:03}.ppm"));
    }
}
