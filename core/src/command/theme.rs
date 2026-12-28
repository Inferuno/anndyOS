//! A command to give directions to the Pico to change the theme

use crate::{command::Command, error::Error};
use core::str::SplitWhitespace;

/// The theme options for when the banner is shown
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Theme {
    /// The default theme. The dead of the night, near-black colors with blue undertones fading towards [`Dawn`](Theme::Dawn)
    Night,
    /// The first light before sunrise, soft greys fading towards [`Sunrise`](Theme::Sunrise)
    Dawn,
    /// The sun rising from the horizon, warm colors against deep blues fading towards [`Day`](Theme::Day)
    Sunrise,
    /// Full daylight, bright skys and rich colors fading towards [`Sunset`](Theme::Sunset)
    Day,
    /// The sun going down, rich reds and deep oranges fading towards [`Dusk`](Theme::Dusk)
    Sunset,
    /// The blue hour after sunset, deep blues fading towards [`Night`](Theme::Night)
    Dusk,

    /// Dynamically follows the color palettes, moon phase, time, and weather
    Dynamic,
}

/// The specific errors that the `theme` command can have
#[derive(PartialEq, Debug)]
pub enum ThemeError {
    /// A bad theme, like "PURPLE"
    InvalidTheme,
}

/// The flags that the theme command has
#[derive(Debug, PartialEq)]
pub struct ThemeFlags {
    /// The flag that shows all theme options
    pub options: bool,
}

// theme <theme>
pub(super) fn parse(mut words: SplitWhitespace<'_>) -> Result<Command, Error> {
    let mut flags = ThemeFlags { options: false };

    for word in words.clone() {
        match word {
            "-o" | "--options" => {
                flags.options = true;

                return Ok(Command::SetTheme(Theme::Dynamic, flags));
            }
            word if word.starts_with('-') => return Err(Error::InvalidFlag),
            _ => {}
        }
    }

    let theme = match words.next() {
        Some("NIGHT") => Theme::Night,
        Some("DAWN") => Theme::Dawn,
        Some("SUNRISE") => Theme::Sunrise,
        Some("DAY") => Theme::Day,
        Some("SUNSET") => Theme::Sunset,
        Some("DUSK") => Theme::Dusk,
        Some("DYNAMIC") => Theme::Dynamic,
        Some(_) => return Err(Error::Theme(ThemeError::InvalidTheme)),
        None => return Err(Error::MissingArgument),
    };

    if words.next() != None {
        return Err(Error::TooManyArguments);
    }

    Ok(Command::SetTheme(theme, flags))
}
