//! The banner functionality of anndyOS

#![no_std]
#![warn(missing_docs)]
pub mod palette;

include!(concat!(env!("OUT_DIR"), "/palettes.rs"));
include!(concat!(env!("OUT_DIR"), "/assets.rs"));
