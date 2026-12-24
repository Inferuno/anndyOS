//! A single spot on the line: it's character code and the kind it is

use anndyos_core::{command::Command, error::Error};

/// The possibilities of a word
#[derive(Clone, Copy, PartialEq)]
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
    /// An error of a command/prompt/reply
    Error,
    /// An empty type, like a space or empty character
    NoColor,
    /// Nothing to draw
    Empty,
}

/// Each individual character, contatining its type and ch code
#[derive(Clone, Copy, PartialEq)]
pub struct Character {
    /// character code
    pub code: u8,
    /// its type
    pub kind: Kind,
}

impl Character {
    /// Takes an input and turns it into 51 characters
    pub fn format(input: &str, header: &[u8], forced_kind: Option<Kind>) -> [Self; 51] {
        let mut characters = [Self {
            code: 0,
            kind: Kind::Empty,
        }; 51];

        let mut spot = header.len();

        for (idx, &code) in header.iter().enumerate() {
            if code == 0 {
                continue;
            }

            let kind = if code >= 127 {
                Kind::Arrow
            } else {
                Kind::Handle
            };

            characters[idx] = Self { code, kind };
        }

        if let Some(kind) = forced_kind {
            for code in input.bytes() {
                if spot >= characters.len() {
                    break;
                }

                characters[spot] = Self { code, kind };
                spot += 1;
            }

            return characters;
        }

        for (idx, word) in input.split_whitespace().enumerate() {
            let kind = if forced_kind == None {
                if word.starts_with('-') {
                    Kind::Flag
                } else if idx == 0 {
                    if Command::parse(word) == Err(Error::UnknownCommand) {
                        Kind::UnknownCommand
                    } else {
                        Kind::Command
                    }
                } else {
                    Kind::Argument
                }
            } else {
                forced_kind.expect("unknown kind")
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
