//! The directions the core gives the Pico, and the [`function`](Command::parse) that turns an input into a direction.
use crate::error::Error::{MissingArgument, UnknownCommand};

pub mod banner;
pub mod credits;
pub mod help;
pub mod pin;
pub mod temp;
pub mod theme;

/// The directions that each command gives to the Pico
#[derive(Debug, PartialEq)]
pub enum Command {
    /// Directs the Pico to set a valid pin to a [`state`](pin::State)
    SetPin(u8, pin::State),
    /// Directs the Pico to read the chip's temperature
    ReadTemp,
    /// Directs the Pico to set the theme to a [`theme`]
    SetTheme(theme::Theme),
    /// Directs the Pico to show a list of commands or information about a specific command
    ShowHelp(Option<help::Topic>),
    /// Directs the Pico to show the project credits
    ShowCredits,
    /// Directs the Pico to toggle the banners visibillity
    ToggleBanner,
}

impl Command {
    /// Parses an input into the form of a [`Command`]
    pub fn parse(input: &str) -> Result<Command, crate::error::Error> {
        let mut words = input.split_whitespace();

        match words.next() {
            Some("pin") => pin::parse(words),
            Some("theme") => theme::parse(words),
            Some("temp") => temp::parse(words),
            Some("help") => help::parse(words),
            Some("credits") => credits::parse(words),
            Some("banner") => banner::parse(words),
            Some(_) => Err(UnknownCommand),
            None => Err(MissingArgument),
        }
    }
}
