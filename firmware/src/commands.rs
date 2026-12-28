//! Run what's typed, and replies to it

use anndyos_core::{
    command::{
        Command,
        credits::{CREDITS_GENERIC, CREDITS_SCREENSHOT},
        help,
        theme::{self, Theme},
    },
    error::Error,
};
use anndyos_text_engine::grid::Grid;
use core::fmt::Write;
use heapless::String;

use crate::thermometer::Thermometer;

fn help_text(topic: help::Topic, kind: &str) -> &'static str {
    let list: &[(&str, &'static str)] = match topic {
        help::Topic::Help => &help::HELP_HELP,
        help::Topic::Pin => &help::PIN_HELP,
        help::Topic::Theme => &help::THEME_HELP,
        help::Topic::Temp => &help::TEMP_HELP,
        help::Topic::Credits => &help::CREDITS_HELP,
    };

    for &(name, text) in list {
        if name == kind {
            return text;
        }
    }

    "this command doesn't have any help yet"
}

pub fn run(grid: &mut Grid, thermometer: &mut Thermometer, theme: &mut Theme) {
    match grid.parse_input() {
        // help
        Ok(Command::ShowHelp(None)) => grid.reply(help::HELP_GENERIC),
        Err(Error::Help(help::HelpError::InvalidCommand)) => {
            grid.reply("Unknown command, try `help PIN`")
        }
        Ok(Command::ShowHelp(Some(topic))) => grid.reply(help_text(topic, "help")),

        // temp
        Ok(Command::ReadTemp) => {
            let degrees = thermometer.read();

            let mut text: String<32> = String::new();
            write!(text, "chip temp: {degrees:.1} F").expect("the text is too long");

            grid.reply(&text);
        }

        // credits
        Ok(Command::ShowCredits(flags)) => {
            if flags.screenshot {
                grid.reply(CREDITS_SCREENSHOT);
            } else {
                grid.reply(CREDITS_GENERIC);
            }
        }

        // theme
        Ok(Command::SetTheme(new_theme, flags)) => {
            if flags.options {
                grid.reply(help_text(help::Topic::Theme, "options"));
            } else {
                *theme = new_theme;
            }
        }
        Err(Error::Theme(theme::ThemeError::InvalidTheme)) => {
            grid.reply("Invalid theme, try `theme NIGHT`")
        }

        // pin

        // flags flag
        Ok(Command::ShowFlags(topic)) => grid.reply(help_text(topic, "flags")),

        //
        Ok(_) => grid.reply("not ready yet"),
        Err(_) => grid.reply("unknown command"),
    }

    grid.new_prompt();
}
