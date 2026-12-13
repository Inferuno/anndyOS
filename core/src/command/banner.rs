//! A command to give directions to the Pico to toggle the banners visibility

use crate::{command::Command, error::Error};
use core::str::SplitWhitespace;

// banner
pub(super) fn parse(mut words: SplitWhitespace<'_>) -> Result<Command, Error> {
    if words.next() != None {
        return Err(Error::TooManyArguments);
    }

    Ok(Command::ToggleBanner)
}
