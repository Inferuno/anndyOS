use anndyos_banner::canvas::{Campfire, Canvas, Light};
use anndyos_banner::palettes;

fn to_rgb888(color: u16) -> [u8; 3] {
    let red = color >> 11;
    let green = (color >> 5) & 0b111111;
    let blue = color & 0b11111;

    [(red << 3) as u8, (green << 2) as u8, (blue << 3) as u8]
}

fn main() {
    let mut canvas = Canvas::new();
    canvas.draw(
        &palettes::SUNRISE,
        [40, 28],
        Light::Sun,
        650,
        3,
        Campfire::Unlit,
    );

    let pixels = canvas.pixels();

    let mut image = format!("P6\n{} {}\n255\n", pixels[0].len(), pixels.len()).into_bytes();

    for row in pixels {
        for &color in row {
            image.extend(to_rgb888(color));
        }
    }

    std::fs::write("target/preview.ppm", image).expect("couldn't write preview.ppm");
}
