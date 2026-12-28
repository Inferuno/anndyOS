//! The directions the core gives the Pico, and the [`function`](Command::parse) that turns an input into a direction.
use crate::command::help::Topic;
use crate::error::Error::{EmptyInput, MissingArgument, UnknownCommand};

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
    SetTheme(theme::Theme, theme::ThemeFlags),
    /// Directs the Pico to show a list of commands or information about a specific command
    ShowHelp(Option<help::Topic>),
    /// Directs the Pico to show the project credits
    ShowCredits(credits::CreditsFlags),
    /// Directs the Pico to show a flag for a topic
    ShowFlags(Topic),
}

fn topic(name: Option<&str>) -> Result<Topic, crate::error::Error> {
    match name {
        Some("help") => Ok(Topic::Help),
        Some("pin") => Ok(Topic::Pin),
        Some("temp") => Ok(Topic::Temp),
        Some("theme") => Ok(Topic::Theme),
        Some("credits") => Ok(Topic::Credits),
        None => return Err(EmptyInput),
        _ => return Err(UnknownCommand),
    }
}
impl Command {
    /// Parses an input into the form of a [`Command`]
    pub fn parse(input: &str) -> Result<Command, crate::error::Error> {
        let mut words = input.split_whitespace();

        let name = words.next();

        for word in words.clone() {
            match word {
                "-h" | "--help" => return Ok(Command::ShowHelp(Some(topic(name)?))),
                "-f" | "--flags" => return Ok(Command::ShowFlags(topic(name)?)),
                _ => {}
            }
        }

        match name {
            Some("pin") => pin::parse(words),
            Some("theme") => theme::parse(words),
            Some("temp") => temp::parse(words),
            Some("help") => help::parse(words),
            Some("credits") => credits::parse(words),
            Some(_) => Err(UnknownCommand),
            None => Err(MissingArgument),
        }
    }
}
