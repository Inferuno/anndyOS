//! Integration tests for `build.rs`

use anndyos_screen::palette::Color;
use anndyos_screen::palettes::DAWN;

#[test]
fn a_palette_in_palette_toml_is_the_same_in_the_const() {
    let text = std::fs::read_to_string("../res/palettes.toml").unwrap();
    let table: toml::Table = text.parse().unwrap();

    let hex = table["dawn"][11].as_str().unwrap(); // "#ac5213"

    let rgb_565 = Color::hex_to_rgb(hex).rgb_to_u16();

    assert_eq!(rgb_565, DAWN[11]);
}
