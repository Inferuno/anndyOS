//! Integration tests for `build.rs`

use anndyos_core::command::credits::CREDITS_GENERIC;
use anndyos_core::command::help::HELP_GENERIC;

#[test]
fn generic_credits_are_the_same() {
    let text = std::fs::read_to_string("../res/credits.toml").unwrap();
    let table: toml::Table = text.parse().unwrap();

    let generic = table["generic"].as_str().unwrap();

    assert_eq!(generic, CREDITS_GENERIC);
}

#[test]
fn generic_help_are_the_same() {
    let text = std::fs::read_to_string("../res/help.toml").unwrap();
    let table: toml::Table = text.parse().unwrap();

    let generic = table["generic"].as_str().unwrap();

    assert_eq!(generic, HELP_GENERIC);
}
