//! A command to give directions to the Pico to give back information on other commands
include!(concat!(env!("OUT_DIR"), "/help.rs"));

use crate::{command::Command, error::Error};
use core::str::SplitWhitespace;

/// The available commands that `help`` can explain
#[derive(PartialEq, Debug)]
pub enum Topic {
    /// Documentation for the "help" command
    Help,
    /// Documentation for the "pin" command
    Pin,
    /// Documentation for the "temp" command
    Temp,
    /// Documentation for the "theme" command
    Theme,
    /// Documentation for the "banner" command
    Banner,
    /// Documentation for the "credits" command
    Credits,
}

/// The specific errors that the `help` command can have
#[derive(PartialEq, Debug)]
pub enum HelpError {
    /// Invalid commands like "banana"
    InvalidCommand,
}

// help [command]
pub(super) fn parse(mut words: SplitWhitespace<'_>) -> Result<Command, Error> {
    let topic = match words.next() {
        Some("HELP") => Topic::Help,
        Some("PIN") => Topic::Pin,
        Some("TEMP") => Topic::Temp,
        Some("THEME") => Topic::Theme,
        Some("BANNER") => Topic::Banner,
        Some("CREDITS") => Topic::Credits,
        Some(_) => return Err(Error::Help(HelpError::InvalidCommand)),
        None => return Ok(Command::ShowHelp(None)),
    };

    if words.next() != None {
        return Err(Error::TooManyArguments);
    }

    Ok(Command::ShowHelp(Some(topic)))
}
