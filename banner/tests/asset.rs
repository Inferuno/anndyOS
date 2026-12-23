//! Integration tests for `asset.rs`

use anndyos_banner::asset::to_color;
use anndyos_banner::palettes::NIGHT;

#[test]
fn a_slot_becomes_the_palette_color_one_before_it() {
    assert_eq!(to_color(8, &NIGHT), NIGHT[7]);
    assert_eq!(to_color(29, &NIGHT), NIGHT[28]);
    assert_eq!(to_color(20, &NIGHT), NIGHT[19]);
}

#[test]
fn slot_one_becomes_the_first_palette_color() {
    assert_eq!(to_color(1, &NIGHT), NIGHT[0]);
}

#[test]
fn slot_forty_becomes_the_last_palette_color() {
    assert_eq!(to_color(40, &NIGHT), NIGHT[39]);
}

#[test]
#[should_panic]
fn a_slot_past_the_palette_panics() {
    to_color(41, &NIGHT);
}

#[test]
#[should_panic]
fn slot_zero_panics() {
    to_color(0, &NIGHT);
}
