//! Every line on the screen under the banner, and the line being typed

use crate::formatter::{Character, Kind};

/// What every line starts with: the handle and arrow
pub const HEADER: &[u8] = b"@inferuno \x7F\x80 ";

/// A 13 line grid of 51 characters
pub struct Grid {
    lines: [[Character; 51]; 13],
    used_lines: usize,

    input: [u8; 38],
    input_length: usize,
}

impl Grid {
    /// Create a new, blank grid and then add a greeting
    pub fn new() -> Self {
        let mut grid = Self {
            lines: [[Character {
                code: 0,
                kind: Kind::Empty,
            }; 51]; 13],
            used_lines: 0,

            input: [0u8; 38],
            input_length: 0,
        };

        grid.lines[0] = Character::format("Welcome, inferuno!", b"", Some(Kind::Reply));
        grid.new_line();

        grid
    }

    /// Returns every line as individual Characters in a 2d array
    pub fn read_lines(&self) -> &[[Character; 51]; 13] {
        &self.lines
    }

    /// Replies with your input
    pub fn reply(&mut self, reply_text: &str) {
        self.new_line();

        self.lines[self.used_lines] =
            Character::format(reply_text, b"\0\0\0\0\0\0", Some(Kind::Reply));
    }

    /// Adds a single character to the grid
    pub fn add_character(&mut self, character_code: u8) {
        self.input[self.input_length] = character_code;

        self.input_length += 1;

        let text = core::str::from_utf8(&self.input[..self.input_length])
            .expect("input should be normal text");

        self.lines[self.used_lines] = Character::format(text, HEADER, None);

        // TODO: 40th letter creates a new line
    }

    /// Removes a single character to the grid
    pub fn remove_character(&mut self) {
        self.input_length -= 1;

        let text = core::str::from_utf8(&self.input[..self.input_length])
            .expect("input should be normal text");

        self.lines[self.used_lines] = Character::format(text, HEADER, None);
    }

    /// Creates a new, empty line with a header
    pub fn new_prompt(&mut self) {
        self.new_line();

        self.lines[self.used_lines] = Character::format("", HEADER, None);
    }

    fn new_line(&mut self) {
        self.used_lines += 1;
        self.input = [0u8; 38];
        self.input_length = 0;

        // TODO: scroll everything up when all lines are used
    }
}
