//! A command to give directions to the Pico to set the GP Pin to either HIGH or LOW

use crate::{command::Command, error::Error};
use core::str::SplitWhitespace;

// GP23: power
// GP24: data transfer
// GP25: chip select
// GP29: clock
const VALID_PINS: [u8; 26] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 26, 27, 28,
];

/// The possible states for a pin to be at
#[derive(Debug, PartialEq)]
pub enum State {
    /// Logic High (3.3 V on the Pico 2 W)
    High,
    /// Logic Low (0 V on the Pico 2 W)
    Low,
}

/// The specific errors that the `pin` command can have
#[derive(PartialEq, Debug)]
pub enum PinError {
    /// Pins like: 4.0, -2, abc, 24, 50
    InvalidPin,
    /// An unknown state, like "medium"
    UnknownState,
}

// pin GP<pin> <state>
pub(super) fn parse(mut words: SplitWhitespace<'_>) -> Result<Command, Error> {
    let Some(word) = words.next() else {
        return Err(Error::MissingArgument);
    };

    let Some(pin) = word.strip_prefix("GP") else {
        return Err(Error::Pin(PinError::InvalidPin));
    };

    let Ok(pin_num) = pin.parse::<u8>() else {
        return Err(Error::Pin(PinError::InvalidPin));
    };

    if !VALID_PINS.contains(&pin_num) {
        return Err(Error::Pin(PinError::InvalidPin));
    }

    let state = match words.next() {
        Some("HIGH") => State::High,
        Some("LOW") => State::Low,
        Some(_) => return Err(Error::Pin(PinError::UnknownState)),
        None => return Err(Error::MissingArgument),
    };

    if words.next() != None {
        return Err(Error::TooManyArguments);
    };

    Ok(Command::SetPin(pin_num, state))
}
