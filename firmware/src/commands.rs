//! Run what's typed, and replies to it

use anndyos_core::{
    command::{Command, credits, help},
    error::Error,
};
use anndyos_text_engine::grid::Grid;
use core::fmt::Write;
use heapless::String;

use crate::thermometer::Thermometer;

fn help_text(topic: help::Topic) -> &'static str {
    let list: &[(&str, &'static str)] = match topic {
        help::Topic::Help => &help::HELP_HELP,
        help::Topic::Pin => &help::PIN_HELP,
        help::Topic::Theme => &help::THEME_HELP,
        help::Topic::Temp => &help::TEMP_HELP,
        help::Topic::Credits => &help::CREDITS_HELP,
        help::Topic::Banner => &help::BANNER_HELP,
    };

    for &(name, text) in list {
        if name == "help" {
            return text;
        }
    }

    "this command doesn't have any help yet"
}

pub fn run(grid: &mut Grid, thermometer: &mut Thermometer) {
    match grid.parse_input() {
        // help
        Ok(Command::ShowHelp(None)) => grid.reply(help::HELP_GENERIC),
        Err(Error::Help(help::HelpError::InvalidCommand)) => {
            grid.reply("Unknown command, try something like `help PIN")
        }
        Ok(Command::ShowHelp(Some(topic))) => grid.reply(help_text(topic)),

        // temp
        Ok(Command::ReadTemp) => {
            let degrees = thermometer.read();

            let mut text: String<32> = String::new();
            write!(text, "chip temp: {degrees:.1} F").expect("the text is too long");

            grid.reply(&text);
        }

        // credits
        Ok(Command::ShowCredits) => grid.reply(credits::CREDITS_GENERIC),

        Ok(_) => grid.reply("not ready yet"),
        Err(_) => grid.reply("unknown command"),
    }

    grid.new_prompt();
}
