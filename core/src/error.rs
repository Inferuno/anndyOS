//! Errors that can happen while parsing
//!
//! Command specific errors are findable inside of that command
//! Generic errors can be found right here

/// The errors that you can hit from parsing a command
#[derive(PartialEq, Debug)]
pub enum Error {
    // Command specific errors
    /// error messages from the command `pin`
    Pin(crate::command::pin::PinError),
    /// error messages from the command `theme`
    Theme(crate::command::theme::ThemeError),
    /// error messages from the command `help`
    Help(crate::command::help::HelpError),

    // generic errors
    /// command not from the list of [`Commands`(Command::Command)
    UnknownCommand,
    /// an argument is missing from a command
    MissingArgument,
    /// there is too many arguments in the command
    TooManyArguments,
    /// a flag that does not exist or is invalid
    InvalidFlag,
    /// when there is no input
    EmptyInput,
}
