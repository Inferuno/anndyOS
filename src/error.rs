#[derive(PartialEq, Debug)]
pub enum Error {
    // Command specific errors
    Pin(crate::command::pin::PinError),
    Theme(crate::command::theme::ThemeError),

    // generic errors
    UnknownCommand,
    MissingArgument,
    TooManyArguments,
}
