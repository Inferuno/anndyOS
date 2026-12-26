//! Reads the thermometer inside the chio

use embassy_rp::{
    Peri,
    adc::{Adc, Blocking, Channel, Config},
    peripherals::{ADC, ADC_TEMP_SENSOR},
};

pub struct Thermometer {
    adc: Adc<'static, Blocking>,
    sensor: Channel<'static>,
}

impl Thermometer {
    pub fn new(adc: Peri<'static, ADC>, sensor: Peri<'static, ADC_TEMP_SENSOR>) -> Self {
        Self {
            adc: Adc::new_blocking(adc, Config::default()),
            sensor: Channel::new_temp_sensor(sensor),
        }
    }

    pub fn read(&mut self) -> f32 {
        let raw = self
            .adc
            .blocking_read(&mut self.sensor)
            .expect("couldn't read the thermometer");

        let volts = raw as f32 * 3.3 / 4096.0;
        let celsius = 27.0 - (volts - 0.706) / 0.001721;
        let fahrenheit = celsius * 9.0 / 5.0 + 32.0;

        fahrenheit
    }
}
