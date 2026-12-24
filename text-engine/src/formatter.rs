//!

use crate::grid::HEADER;
use anndyos_core::{command::Command, error::Error};

/// The possibilities of a word
#[derive(Clone, Copy)]
pub enum Kind {
    /// The username of the user
    Handle,
    /// The prompt arrow
    Arrow,
    /// A proper command
    Command,
    /// An unknown command
    UnknownCommand,
    /// A flag in the prompt
    Flag,
    /// An arg in the prompt
    Argument,
    /// A reply to a command
    Reply,
    /// An error of a command/prompt
    Error,
    /// An empty type, like a space or empty character
    NoColor,
    /// Nothing to draw
    Empty,
}

/// Each individual character, contatining its type and ch code
#[derive(Clone, Copy)]
pub struct Character {
    /// character code
    pub code: u8,
    /// its type
    pub kind: Kind,
}

impl Character {
    /// Takes an input and turns it into 53 characters
    pub fn format(input: &str) -> [Self; 53] {
        let mut characters = [Self {
            code: 0,
            kind: Kind::Empty,
        }; 53];

        let mut spot = HEADER.len();

        for (idx, word) in input.split_whitespace().enumerate() {
            let kind = if word.starts_with('-') {
                Kind::Flag
            } else if idx == 1 {
                if Command::parse(word) == Err(Error::UnknownCommand) {
                    Kind::UnknownCommand
                } else {
                    Kind::Command
                }
            } else {
                Kind::Argument
            };

            if idx > 0 {
                characters[spot] = Self { code: b' ', kind };
                spot += 1;
            }

            for code in word.bytes() {
                characters[spot] = Self { code, kind };
                spot += 1;
            }
        }

        characters
    }
}
