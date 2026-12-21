//! Integration tests for `asset.rs`

use anndyos_banner::asset::to_rgb565;
use anndyos_banner::assets::ASSET_HOUSE;
use anndyos_banner::palettes::NIGHT;

#[test]
fn slot_zero_becomes_magenta() {
    let colors = to_rgb565(&ASSET_HOUSE, &NIGHT);

    assert_eq!(colors[20][0], 0xF81F);
}

#[test]
fn a_slot_becomes_the_palette_color_one_before_it() {
    let colors = to_rgb565(&ASSET_HOUSE, &NIGHT);

    assert_eq!(colors[20][3], NIGHT[7]);
    assert_eq!(colors[20][8], NIGHT[28]);
    assert_eq!(colors[20][9], NIGHT[1]);
}

#[test]
fn slot_one_becomes_the_first_palette_color() {
    let colors = to_rgb565(&[[1]], &NIGHT);

    assert_eq!(colors[0][0], NIGHT[0]);
}

#[test]
fn slot_forty_becomes_the_last_palette_color() {
    let colors = to_rgb565(&[[40]], &NIGHT);

    assert_eq!(colors[0][0], NIGHT[39]);
}

#[test]
fn the_output_is_the_same_size_as_the_asset() {
    let colors = to_rgb565(&ASSET_HOUSE, &NIGHT);

    assert_eq!(colors.len(), 46);
    assert_eq!(colors[0].len(), 49);
}

#[test]
#[should_panic]
fn a_slot_past_the_palette_panics() {
    to_rgb565(&[[41]], &NIGHT);
}
