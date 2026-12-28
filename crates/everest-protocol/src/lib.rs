//! Clean room `no_std` protocol library for the Mountain Everest Max keyboard family.
//!
//! Covers:
//! - Solidyear container unscrambling (`.solidyear` / `.solidyearCRC`) and CRC-16/XMODEM
//! - Multi-image `BIN/140/1033` bundle directory parsing
//! - USB HID and `AA 55` feature report opcodes
//! - TKL (`SPI0`) to Media Dock (`SPI1`) inter-MCU protocol and state codec
//! - Verified Media Dock external SPI NOR flash asset map

#![no_std]
#![forbid(unsafe_code)]

pub mod flash_map;
pub mod hid;
pub mod inter_mcu;
pub mod solidyear;
