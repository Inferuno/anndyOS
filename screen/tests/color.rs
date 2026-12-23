//! Integration tests for struct `Color`

use anndyos_screen::palette::Color;

// --------- hex_to_rgb --------- //
#[test]
fn hex_becomes_rgb() {
    assert_eq!(
        Color::hex_to_rgb("#ac5213"),
        Color {
            red: 172,
            green: 82,
            blue: 19
        }
    );
}

#[test]
#[should_panic]
fn missing_a_hashtag_panics() {
    Color::hex_to_rgb("ac5213");
}

#[test]
#[should_panic]
fn too_large_hex_panics() {
    Color::hex_to_rgb("#ac5213ff");
}

#[test]
#[should_panic]
fn too_short_hex_panics() {
    Color::hex_to_rgb("#ac52");
}

#[test]
#[should_panic]
fn bad_hex_panics() {
    Color::hex_to_rgb("#hf236cz");
}

// --------- rgb_to_u16 --------- //

#[test]
fn rgb_becomes_u16_properly() {
    assert_eq!(Color::hex_to_rgb("#ac5213").rgb_to_u16(), 43650);
}
