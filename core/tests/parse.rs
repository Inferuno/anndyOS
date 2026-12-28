//! Integration tests for `Command::parse()`

use anndyos_core::command::Command;
use anndyos_core::command::credits::CreditsFlags;
use anndyos_core::command::help;
use anndyos_core::command::pin::PinError;
use anndyos_core::command::pin::State;
use anndyos_core::command::theme::Theme::{Dawn, Day, Dusk, Dynamic, Night, Sunrise, Sunset};
use anndyos_core::command::theme::ThemeError;
use anndyos_core::command::theme::ThemeFlags;
use anndyos_core::error::Error;
use anndyos_core::error::Error::MissingArgument;
use anndyos_core::error::Error::TooManyArguments;
use anndyos_core::error::Error::UnknownCommand;

// --------- pin ---------- //

#[test]
fn parse_pin_high() {
    assert_eq!(
        Command::parse("pin GP14 HIGH"),
        Ok(Command::SetPin(14, State::High))
    );
}

#[test]
fn parse_pin_low() {
    assert_eq!(
        Command::parse("pin GP14 LOW"),
        Ok(Command::SetPin(14, State::Low))
    );
}

#[test]
fn out_of_bounds() {
    assert_eq!(
        Command::parse("pin GP50 HIGH"),
        Err(Error::Pin(PinError::InvalidPin))
    );
}

#[test]
fn invalid_pin_happens_instead_of_integer_overflow() {
    assert_eq!(
        Command::parse("pin GP5000 HIGH"),
        Err(Error::Pin(PinError::InvalidPin))
    );
}

#[test]
fn decimals_are_an_error() {
    assert_eq!(
        Command::parse("pin GP0.1 HIGH"),
        Err(Error::Pin(PinError::InvalidPin))
    );
}

#[test]
fn medium_is_an_unknown_state() {
    assert_eq!(
        Command::parse("pin GP14 MEDIUM"),
        Err(Error::Pin(PinError::UnknownState))
    );
}

#[test]
fn missing_gp() {
    assert_eq!(
        Command::parse("pin 10 HIGH"),
        Err(Error::Pin(PinError::InvalidPin))
    );
}

// --------- temp --------- //

#[test]
fn parse_temp() {
    assert_eq!(Command::parse("temp"), Ok(Command::ReadTemp));
}

// --------- theme --------- //

#[test]
fn theme_directs_correctly() {
    assert_eq!(
        Command::parse("theme NIGHT"),
        Ok(Command::SetTheme(Night, ThemeFlags { options: false }))
    );
    assert_eq!(
        Command::parse("theme DAWN"),
        Ok(Command::SetTheme(Dawn, ThemeFlags { options: false }))
    );
    assert_eq!(
        Command::parse("theme SUNRISE"),
        Ok(Command::SetTheme(Sunrise, ThemeFlags { options: false }))
    );
    assert_eq!(
        Command::parse("theme DAY"),
        Ok(Command::SetTheme(Day, ThemeFlags { options: false }))
    );
    assert_eq!(
        Command::parse("theme SUNSET"),
        Ok(Command::SetTheme(Sunset, ThemeFlags { options: false }))
    );
    assert_eq!(
        Command::parse("theme DUSK"),
        Ok(Command::SetTheme(Dusk, ThemeFlags { options: false }))
    );
    assert_eq!(
        Command::parse("theme DYNAMIC"),
        Ok(Command::SetTheme(Dynamic, ThemeFlags { options: false }))
    );
}

#[test]
fn bad_theme() {
    assert_eq!(
        Command::parse("theme PURPLE"),
        Err(Error::Theme(ThemeError::InvalidTheme))
    );
}

// --------- help --------- //

#[test]
fn help_with_no_topic_is_general() {
    assert_eq!(Command::parse("help"), Ok(Command::ShowHelp(None)));
}

#[test]
fn help_with_a_topic_is_specific() {
    assert_eq!(
        Command::parse("help HELP"),
        Ok(Command::ShowHelp(Some(help::Topic::Help)))
    );
}

#[test]
fn an_unknown_topic_is_an_error() {
    assert_eq!(
        Command::parse("help BANANA"),
        Err(Error::Help(help::HelpError::InvalidCommand))
    );
}

#[test]
fn topic_is_case_sensitive() {
    assert_eq!(
        Command::parse("help help"),
        Err(Error::Help(help::HelpError::InvalidCommand))
    );
}

// --------- credits --------- //

#[test]
fn parse_credit() {
    assert_eq!(
        Command::parse("credits"),
        Ok(Command::ShowCredits(CreditsFlags { screenshot: false }))
    );
}

// --------- generic errors --------- //

#[test]
fn unknown_command() {
    assert_eq!(Command::parse("unknown_command"), Err(UnknownCommand));
}

#[test]
fn missing_arguments() {
    assert_eq!(Command::parse("pin GP14"), Err(MissingArgument));
    assert_eq!(Command::parse("theme"), Err(MissingArgument));
}

#[test]
fn too_many_arguments() {
    assert_eq!(Command::parse("temp ON"), Err(TooManyArguments));
    assert_eq!(Command::parse("pin GP3 HIGH NOW"), Err(TooManyArguments));
    assert_eq!(Command::parse("theme NIGHT DARK"), Err(TooManyArguments));
    assert_eq!(Command::parse("help PIN HELP"), Err(TooManyArguments));
    assert_eq!(Command::parse("credits ON"), Err(TooManyArguments));
}
