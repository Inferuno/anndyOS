//! A command to give directions to the Pico to give show the project credits
include!(concat!(env!("OUT_DIR"), "/credits.rs"));

use crate::{command::Command, error::Error};
use core::str::SplitWhitespace;

/// The flags that the credits command has
#[derive(Debug, PartialEq)]
pub struct CreditsFlags {
    /// The flag that shows the screenshot version of credits
    pub screenshot: bool,
}
// credit
pub(super) fn parse(words: SplitWhitespace<'_>) -> Result<Command, Error> {
    let mut flags = CreditsFlags { screenshot: false };

    for word in words {
        match word {
            "-s" | "--screenshot" => flags.screenshot = true,
            word if word.starts_with('-') => return Err(Error::InvalidFlag),
            _ => return Err(Error::TooManyArguments),
        }
    }

    Ok(Command::ShowCredits(flags))
}
