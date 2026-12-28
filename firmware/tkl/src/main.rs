//! Bare metal Rust firmware skeleton for the Mountain Everest Max TKL keyboard (`HT32F52352`).
//!
//! Demonstrates the `SPI0` master bridge with chip select on `PC15` communicating with the
//! Media Dock `SPI1` slave (`0xA3` reply header). Linked at `0x00003C00`.
//!
//! Read `docs/SAFETY.md` before attempting to flash any custom build onto live hardware.

#![no_std]
#![no_main]

use core::ptr::{read_volatile, write_volatile};
use cortex_m_rt::entry;
use everest_hal::ht32f52352::{periph, pins, OutputPin, SpiBus};
use everest_protocol::inter_mcu::REPLY_MAGIC;
use panic_halt as _;

struct Ht32Spi0 {
    base: u32,
}

impl Ht32Spi0 {
    const DR_OFFSET: u32 = 0x10;
    const SR_OFFSET: u32 = 0x14;
    const SR_TXBE: u32 = 1 << 0;
    const SR_RXBNE: u32 = 1 << 2;

    const fn new(base: u32) -> Self {
        Self { base }
    }

    fn xfer(&mut self, byte: u8) -> u8 {
        unsafe {
            while (read_volatile((self.base + Self::SR_OFFSET) as *const u32) & Self::SR_TXBE) == 0
            {
            }
            write_volatile((self.base + Self::DR_OFFSET) as *mut u32, byte as u32);
            while (read_volatile((self.base + Self::SR_OFFSET) as *const u32) & Self::SR_RXBNE) == 0
            {
            }
            read_volatile((self.base + Self::DR_OFFSET) as *const u32) as u8
        }
    }
}

impl SpiBus for Ht32Spi0 {
    type Error = core::convert::Infallible;

    fn write(&mut self, data: &[u8]) -> Result<(), Self::Error> {
        for &b in data {
            let _ = self.xfer(b);
        }
        Ok(())
    }

    fn transfer(&mut self, tx: &[u8], rx: &mut [u8]) -> Result<(), Self::Error> {
        for (i, slot) in rx.iter_mut().enumerate() {
            let out = tx.get(i).copied().unwrap_or(0);
            *slot = self.xfer(out);
        }
        Ok(())
    }
}

struct Pc15Cs;

impl OutputPin for Pc15Cs {
    type Error = core::convert::Infallible;

    fn set_low(&mut self) -> Result<(), Self::Error> {
        unsafe {
            write_volatile(
                (pins::TKL_DOCK_CS_PORT + 0x20) as *mut u32,
                pins::TKL_DOCK_CS_MASK as u32,
            );
        }
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        unsafe {
            write_volatile(
                (pins::TKL_DOCK_CS_PORT + 0x1C) as *mut u32,
                pins::TKL_DOCK_CS_MASK as u32,
            );
        }
        Ok(())
    }
}

#[entry]
fn main() -> ! {
    let mut spi0 = Ht32Spi0::new(periph::SPI0_BASE);
    let mut cs = Pc15Cs;
    let _ = cs.set_high();

    loop {
        let mut rx = [0u8; 2];
        let _ = cs.set_low();
        let _ = spi0.transfer(&[0x51, 50], &mut rx);
        let _ = cs.set_high();
        if rx[0] == REPLY_MAGIC {
            // `rx[1]` carries pending dial notification byte (`0x80` profile, `0x81` effect, `0x82` brightness).
            let _ = rx[1];
        }
        cortex_m::asm::nop();
    }
}
