use crate::command::theme::Theme;

pub mod pin;
pub mod temp;
pub mod theme;

#[derive(Debug, PartialEq)]
pub enum Command {
    SetPin(u8, State),
    ReadTemp,
    SetTheme(Theme),
}

#[derive(Debug, PartialEq)]
pub enum State {
    On,
    Off,
}

impl Command {
    pub fn parse(input: &str) -> Result<Command, crate::error::Error> {
        todo!()
    }
}
