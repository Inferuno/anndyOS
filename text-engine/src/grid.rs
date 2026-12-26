//! Every line on the screen under the banner, and the line being typed

use crate::formatter::{Character, Kind};
use anndyos_core::{command::Command, error::Error};

/// What every line starts with: the handle and arrow
pub const HEADER: &[u8] = b"inferuno@anndyOS \x7F\x80 ";

/// A 13 line grid of 51 characters
pub struct Grid {
    lines: [[Character; 51]; 13],
    used_lines: usize,

    input: [u8; 31],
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

            input: [0u8; 31],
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
        for line in reply_text.lines() {
            self.new_line();

            self.lines[self.used_lines] = Character::format(line, b"\0\0", Some(Kind::Reply));
        }
    }

    /// Adds a single character to the grid
    pub fn add_character(&mut self, character_code: u8) {
        if self.input_length >= self.input.len() {
            return;
        }
        self.input[self.input_length] = character_code;

        self.input_length += 1;

        let text = core::str::from_utf8(&self.input[..self.input_length])
            .expect("input should be normal text");

        self.lines[self.used_lines] = Character::format(text, HEADER, None);
    }

    /// Removes a single character to the grid
    pub fn remove_character(&mut self) {
        if self.input_length == 0 {
            return;
        }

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

    /// Creates a new line with the header and returns the parsed command
    pub fn parse_input(&mut self) -> Result<Command, Error> {
        let text = core::str::from_utf8(&self.input[..self.input_length])
            .expect("input should be normal text");

        Command::parse(text)
    }

    /// Reads the locations needed for the cursor
    pub fn read_cursor(&self) -> (usize, usize) {
        (self.used_lines, self.input_length)
    }

    fn new_line(&mut self) {
        if self.used_lines == 12 {
            for line in 0..12 {
                self.lines[line] = self.lines[line + 1];
            }
            self.lines[12] = Character::format("", b"", None);
        } else {
            self.used_lines += 1;
        }

        self.input = [0u8; 31];
        self.input_length = 0;
    }
}
