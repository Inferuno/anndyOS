//! A command to give directions to the Pico to set the GP Pin to either HIGH or LOW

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
