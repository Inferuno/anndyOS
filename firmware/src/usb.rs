//! Get the keys from a computer over USB

use embassy_futures::join::join;
use embassy_rp::{
    Peri, bind_interrupts,
    peripherals::USB,
    usb::{Driver, InterruptHandler},
};
use embassy_sync::{blocking_mutex::raw::NoopRawMutex, channel::Channel};
use embassy_usb::{
    Builder, Config,
    class::cdc_acm::{CdcAcmClass, State},
};

/// The letters that came in that are waiting to be drawn
pub type Keys = Channel<NoopRawMutex, u8, 64>;

bind_interrupts!(struct Interrupts {
    USBCTRL_IRQ => InterruptHandler<USB>;
});

pub async fn read_keys(usb: Peri<'static, USB>, keys: &Keys) {
    let mut config = Config::new(0xC0DE, 0xCAFE);
    config.manufacturer = Some("inferuno");
    config.product = Some("anndyOS");

    let mut about = [0; 256];
    let mut extras = [0; 256];
    let mut questions = [0; 64];
    let mut state = State::new();

    let mut builder = Builder::new(
        Driver::new(usb, Interrupts),
        config,
        &mut about,
        &mut extras,
        &mut [],
        &mut questions,
    );

    let mut port = CdcAcmClass::new(&mut builder, &mut state, 64);
    let mut device = builder.build();

    let read = async {
        let mut packet = [0; 64];

        loop {
            port.wait_connection().await;

            while let Ok(length) = port.read_packet(&mut packet).await {
                for &letter in &packet[..length] {
                    keys.send(letter).await;
                }
            }
        }
    };

    join(device.run(), read).await;
}
