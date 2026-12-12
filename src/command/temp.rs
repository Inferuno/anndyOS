//! A command to give directions to the Pico to give back the chip's temperature
//!
use crate::{command::Command, error::Error};
use core::str::SplitWhitespace;

// temp
pub(super) fn parse(mut words: SplitWhitespace<'_>) -> Result<Command, Error> {
    if words.next() != None {
        return Err(Error::TooManyArguments);
    }

    Ok(Command::ReadTemp)
}
