#![no_std]
#![no_main]

use anndyos_core::command::theme::Theme;
use anndyos_screen::{
    canvas::{Campfire, Canvas, Light},
    palettes,
};
use anndyos_text_engine::grid::Grid;

use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_futures::{join::join, yield_now};
use embassy_rp::gpio::{Level, Output};
use embassy_rp::spi::{Config, Spi};
use embassy_time::Delay;
use embedded_graphics_core::{
    draw_target::DrawTarget,
    pixelcolor::{Rgb565, RgbColor, raw::RawU16},
};
use embedded_hal_bus::spi::ExclusiveDevice;
use mipidsi::interface::SpiInterface;
use mipidsi::{
    Builder,
    dcs::InterfaceExt,
    models::ST7789,
    options::{ColorInversion, Orientation, Rotation},
};
use panic_probe as _;
use thermometer::Thermometer;

mod commands;
mod thermometer;
mod usb;

/// Waveshare's own settings for this screen
const SCREEN_SETTINGS: [(u8, &[u8]); 12] = [
    (0xB2, &[0x0C, 0x0C, 0x00, 0x33, 0x33]),
    (0xB7, &[0x35]),
    (0xBB, &[0x28]),
    (0xC0, &[0x2C]),
    (0xC2, &[0x01]),
    (0xC3, &[0x0B]),
    (0xC4, &[0x20]),
    (0xC6, &[0x0F]),
    (0xD0, &[0xA4, 0xA1]),
    (
        0xE0,
        &[
            0xD0, 0x01, 0x08, 0x0F, 0x11, 0x2A, 0x36, 0x55, 0x44, 0x3A, 0x0B, 0x06, 0x11, 0x20,
        ],
    ),
    (
        0xE1,
        &[
            0xD0, 0x02, 0x07, 0x0A, 0x0B, 0x18, 0x34, 0x43, 0x4A, 0x2B, 0x1B, 0x1C, 0x22, 0x1F,
        ],
    ),
    (0x55, &[0x80]),
];

fn warm(color: u16) -> u16 {
    let red = color >> 11;
    let green = (color >> 5) & 0b111111;
    let blue = color & 0b11111;

    let red = red + (red * (31 - red) + 45) / 90;
    let green = ((green * (green + 60) + 50) / 100).min(green);
    let blue = ((blue * (blue + 10) + 19) / 39).min(31);

    (red << 11) | (green << 5) | blue
}

#[embassy_executor::main(
    executor = "embassy_rp::executor::Executor",
    entry = "cortex_m_rt::entry"
)]
async fn main(_spawner: Spawner) {
    let pico = embassy_rp::init(Default::default());

    let _light = Output::new(pico.PIN_13, Level::High);
    let cs = Output::new(pico.PIN_9, Level::High);
    let dc = Output::new(pico.PIN_8, Level::Low);
    let reset = Output::new(pico.PIN_15, Level::High);

    let mut config = Config::default();
    config.frequency = 40_000_000;

    let spi = Spi::new_blocking_txonly(pico.SPI1, pico.PIN_10, pico.PIN_11, config);

    let device = ExclusiveDevice::new_no_delay(spi, cs).expect("couldn't set up the wire");

    let mut buffer = [0; 512];
    let wire = SpiInterface::new(device, dc, &mut buffer);

    let mut display = Builder::new(ST7789, wire)
        .reset_pin(reset)
        .orientation(Orientation::new().rotate(Rotation::Deg90))
        .invert_colors(ColorInversion::Inverted)
        .init(&mut Delay)
        .expect("couldn't start the screen");

    for (command, values) in SCREEN_SETTINGS {
        // SAFETY: none of these touch anything the crate keeps track of
        unsafe { display.dcs() }
            .write_raw(command, values)
            .expect("couldn't set up the colors");
    }

    display.clear(Rgb565::RED).expect("couldn't draw");

    let mut canvas = Canvas::new();

    let mut frame: usize = 0;

    let mut grid = Grid::new();

    grid.new_prompt();

    let keys = usb::Keys::new();

    let mut thermometer = Thermometer::new(pico.ADC, pico.ADC_TEMP_SENSOR);
    let mut theme: Theme = Theme::Sunrise;

    let mut pins = [
        (0, Output::new(pico.PIN_0, Level::Low)),
        (1, Output::new(pico.PIN_1, Level::Low)),
        (2, Output::new(pico.PIN_2, Level::Low)),
        (3, Output::new(pico.PIN_3, Level::Low)),
        (4, Output::new(pico.PIN_4, Level::Low)),
        (5, Output::new(pico.PIN_5, Level::Low)),
        (6, Output::new(pico.PIN_6, Level::Low)),
        (7, Output::new(pico.PIN_7, Level::Low)),
        (14, Output::new(pico.PIN_14, Level::Low)),
        (16, Output::new(pico.PIN_16, Level::Low)),
        (17, Output::new(pico.PIN_17, Level::Low)),
        (18, Output::new(pico.PIN_18, Level::Low)),
        (19, Output::new(pico.PIN_19, Level::Low)),
        (20, Output::new(pico.PIN_20, Level::Low)),
        (21, Output::new(pico.PIN_21, Level::Low)),
        (22, Output::new(pico.PIN_22, Level::Low)),
        (26, Output::new(pico.PIN_26, Level::Low)),
        (27, Output::new(pico.PIN_27, Level::Low)),
        (28, Output::new(pico.PIN_28, Level::Low)),
    ];

    let draw = async {
        loop {
            while let Ok(letter) = keys.try_receive() {
                match letter {
                    127 => grid.remove_character(),
                    13 => commands::run(&mut grid, &mut thermometer, &mut theme, &mut pins),
                    (32..=126) => grid.add_character(letter),
                    2 => embassy_rp::rom_data::reset_to_usb_boot(0, 0),
                    3 => grid.new_prompt(),
                    12 => {
                        grid = Grid::new();
                        grid.new_prompt();
                    }
                    _ => {}
                }
            }

            let shown = match theme {
                Theme::Dynamic => match frame / 1200 % 6 {
                    0 => Theme::Sunrise,
                    1 => Theme::Day,
                    2 => Theme::Sunset,
                    3 => Theme::Dusk,
                    4 => Theme::Night,
                    _ => Theme::Dawn,
                },
                other => other,
            };

            let (palette, spot, light, campfire_state, window_color) = match shown {
                Theme::Sunrise => (
                    &palettes::SUNRISE,
                    [40, 28],
                    Light::Sun,
                    Campfire::Hidden,
                    None,
                ),
                Theme::Day | Theme::Dynamic => (
                    &palettes::DAY,
                    [130, 16],
                    Light::Sun,
                    Campfire::Hidden,
                    None,
                ),
                Theme::Sunset => (
                    &palettes::SUNSET,
                    [286, 28],
                    Light::Sun,
                    Campfire::Unlit,
                    None,
                ),
                Theme::Dusk => (
                    &palettes::DUSK,
                    [40, 28],
                    Light::Moon,
                    Campfire::Lit(frame / 4),
                    Some(0xECC9),
                ),
                Theme::Night => (
                    &palettes::NIGHT,
                    [130, 16],
                    Light::Moon,
                    Campfire::Lit(frame / 4),
                    Some(0xF58A),
                ),
                Theme::Dawn => (
                    &palettes::DAWN,
                    [286, 28],
                    Light::Moon,
                    Campfire::Lit(frame / 4),
                    Some(0xF671),
                ),
            };

            canvas.draw(
                palette,
                spot,
                light,
                (frame / 3) as i16,
                campfire_state,
                frame / 8,
                window_color,
            );

            canvas.draw_text(grid.read_lines());

            // Every other 10 frames
            if frame / 6 % 2 == 0 {
                let (line, letter) = grid.read_cursor();

                canvas.draw_cursor(line, letter);
            }

            for (y, row) in canvas.pixels().iter().enumerate() {
                let colors = row
                    .iter()
                    .map(|&color| Rgb565::from(RawU16::new(warm(color))));

                display
                    .set_pixels(0, y as u16, 319, y as u16, colors)
                    .expect("couldn't draw");

                yield_now().await;
            }

            frame += 1;
        }
    };

    join(usb::read_keys(pico.USB, &keys), draw).await;
}
