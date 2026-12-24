#![no_std]
#![no_main]

use defmt::info;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_rp::gpio::{Level, Output};
use embassy_time::Timer;
use panic_probe as _;

#[embassy_executor::main(
    executor = "embassy_rp::executor::Executor",
    entry = "cortex_m_rt::entry"
)]
async fn main(_spawner: Spawner) {
    let pico = embassy_rp::init(Default::default());

    let mut led = Output::new(pico.PIN_14, Level::Low);

    loop {
        led.set_high();
        info!("on");
        Timer::after_millis(500).await;

        led.set_low();
        info!("off");
        Timer::after_millis(500).await;
    }
}
