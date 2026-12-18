//! A command to give directions to the Pico to give show the project credits
include!(concat!(env!("OUT_DIR"), "/credits.rs"));

use crate::{command::Command, error::Error};
use core::str::SplitWhitespace;

// credit
pub(super) fn parse(mut words: SplitWhitespace<'_>) -> Result<Command, Error> {
    if words.next() != None {
        return Err(Error::TooManyArguments);
    }

    Ok(Command::ShowCredits)
}
