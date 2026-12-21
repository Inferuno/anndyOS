//! The banner functionality of anndyOS

#![no_std]
#![warn(missing_docs)]

pub mod asset;
pub mod palette;

/// Every palette (findable in `res/palette.toml`), in RGB565
pub mod palettes {
    include!(concat!(env!("OUT_DIR"), "/palettes.rs"));
}

/// Every assets (findable in `assets/encoded`), in index format
pub mod assets {
    include!(concat!(env!("OUT_DIR"), "/assets.rs"));
}
