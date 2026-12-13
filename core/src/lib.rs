//! The core of anndyOS: it turns an input into a direction for the Pico.
//!
//! It never touches the hardware, so it can be tested directly from your device.
//! Start with [`command::Command::parse`].

#![no_std]
#![warn(missing_docs)]

pub mod command;
pub mod error;
