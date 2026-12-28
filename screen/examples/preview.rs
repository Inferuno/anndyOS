use anndyos_core::command::help;
use anndyos_screen::canvas::{Campfire, Canvas, Light};
use anndyos_screen::palettes;
use anndyos_text_engine::grid::Grid;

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
        Campfire::Unlit,
        3,
        None,
    );

    let mut grid = Grid::new();

    grid.new_prompt();
    for code in b"temp" {
        grid.add_character(*code);
    }

    println!("{:?}", grid.parse_input());

    grid.reply("chip temp: 24.3 C");

    grid.new_prompt();
    for code in b"explination" {
        grid.add_character(*code);
    }

    grid.reply("This is only display");

    grid.new_prompt();
    for code in b"help" {
        grid.add_character(*code);
    }

    grid.reply(help::HELP_GENERIC);
    grid.new_prompt();

    canvas.draw_text(grid.read_lines());

    let pixels = canvas.pixels();

    let mut image = format!("P6\n{} {}\n255\n", pixels[0].len(), pixels.len()).into_bytes();

    for row in pixels {
        for &color in row {
            image.extend(to_rgb888(color));
        }
    }

    std::fs::write("target/preview.ppm", image).expect("couldn't write preview.ppm");
}
