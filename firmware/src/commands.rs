//! Run what's typed, and replies to it

use anndyos_core::{
    command::{Command, help},
    error::Error,
};
use anndyos_text_engine::grid::Grid;

pub fn run(grid: &mut Grid) {
    match grid.parse_input() {
        // help
        Ok(Command::ShowHelp(None)) => grid.reply(help::HELP_GENERIC),
        Err(Error::Help(help::HelpError::InvalidCommand)) => grid.reply("Unknown command"),

        // etc
        Ok(_) => grid.reply("not ready yet"),
        Err(_) => grid.reply("unknown command"),
    }

    grid.new_prompt();
}
