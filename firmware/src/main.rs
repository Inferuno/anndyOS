#![no_std]
#![no_main]

use defmt::info;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_rp::gpio::{Level, Output};
use embassy_rp::spi::{Config, Spi};
use embassy_time::{Delay, Timer};
use embedded_graphics_core::{
    draw_target::DrawTarget,
    pixelcolor::{Rgb565, RgbColor},
};
use embedded_hal_bus::spi::ExclusiveDevice;
use mipidsi::interface::SpiInterface;
use mipidsi::{
    Builder,
    models::ST7789,
    options::{ColorInversion, Orientation, Rotation},
};
use panic_probe as _;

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

    display.clear(Rgb565::RED).expect("couldn't draw");

    loop {
        info!("running");
        Timer::after_secs(1).await;
    }
}
