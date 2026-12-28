//! Clean room `no_std` HAL and drivers for Mountain Everest Max HT32F52352 hardware.

#![no_std]
#![forbid(unsafe_code)]

pub mod ht32f52352;
pub mod spi_flash;
pub mod st7789v;
