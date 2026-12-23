//! The screen drawing functionality of anndyOS

#![no_std]
#![warn(missing_docs)]

pub mod asset;
pub mod canvas;
pub mod palette;

/// Every palette (findable in `res/palette.toml`), in RGB565
pub mod palettes {
    include!(concat!(env!("OUT_DIR"), "/palettes.rs"));
}

/// Every asset (findable in `assets/encoded`), in index format
pub mod assets {
    include!(concat!(env!("OUT_DIR"), "/assets.rs"));
}

/// Every placement (findable in `res/placement.toml`), in [ x, y ]
pub mod placements {
    include!(concat!(env!("OUT_DIR"), "/placement.rs"));
}

/// Every character in the font (findable in `res/font/spleen-6x12.bdf`), as 12 rows of bits
pub mod font {
    include!(concat!(env!("OUT_DIR"), "/font.rs"));
}
