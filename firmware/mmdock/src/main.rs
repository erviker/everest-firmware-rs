//! Bare metal Rust firmware skeleton for the Mountain Everest Max Media Dock (`HT32F52352`).
//!
//! Linked at `0x00003C00` so the vendor 15 KB IAP bootloader region (`0x0000..0x3BFF`)
//! and the trailing 1 KB config page (`0x1FC00..0x1FFFF`) remain untouched.
//!
//! Read `docs/SAFETY.md` before attempting to flash any custom build onto live hardware.

#![no_std]
#![no_main]

use core::ptr::{read_volatile, write_volatile};
use cortex_m_rt::entry;
use everest_hal::ht32f52352::{periph, pins, OutputPin, SpiBus};
use everest_hal::st7789v::{rgb_to_565, St7789v, HEIGHT, WIDTH};
use everest_protocol::inter_mcu::DockState;
use panic_halt as _;

/// Minimal polled HT32F52352 SPI peripheral wrapper (register offsets from `mmdock_v24.bin`).
struct Ht32Spi {
    base: u32,
}

impl Ht32Spi {
    const SR_OFFSET: u32 = 0x14;
    const DR_OFFSET: u32 = 0x10;
    const SR_TXBE: u32 = 1 << 0;
    const SR_RXBNE: u32 = 1 << 2;

    const fn new(base: u32) -> Self {
        Self { base }
    }

    fn byte_transfer(&mut self, byte: u8) -> u8 {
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

impl SpiBus for Ht32Spi {
    type Error = core::convert::Infallible;

    fn write(&mut self, data: &[u8]) -> Result<(), Self::Error> {
        for &b in data {
            let _ = self.byte_transfer(b);
        }
        Ok(())
    }

    fn transfer(&mut self, tx: &[u8], rx: &mut [u8]) -> Result<(), Self::Error> {
        for (i, slot) in rx.iter_mut().enumerate() {
            let out = tx.get(i).copied().unwrap_or(0);
            *slot = self.byte_transfer(out);
        }
        Ok(())
    }
}

/// Minimal HT32F52352 GPIO output pin driven through `SRR` (`+0x1C`) and `RR` (`+0x20`).
struct Ht32Pin {
    port_base: u32,
    mask: u16,
}

impl Ht32Pin {
    const SRR_OFFSET: u32 = 0x1C;
    const RR_OFFSET: u32 = 0x20;

    const fn new(port_base: u32, mask: u16) -> Self {
        Self { port_base, mask }
    }
}

impl OutputPin for Ht32Pin {
    type Error = core::convert::Infallible;

    fn set_low(&mut self) -> Result<(), Self::Error> {
        unsafe {
            write_volatile(
                (self.port_base + Self::RR_OFFSET) as *mut u32,
                self.mask as u32,
            );
        }
        Ok(())
    }

    fn set_high(&mut self) -> Result<(), Self::Error> {
        unsafe {
            write_volatile(
                (self.port_base + Self::SRR_OFFSET) as *mut u32,
                self.mask as u32,
            );
        }
        Ok(())
    }
}

#[entry]
fn main() -> ! {
    // Clock tree (`CKCU`), AFIO pin mux, and SPI0/SPI1 peripheral enable must be initialized
    // before live hardware bring-up.
    let spi0 = Ht32Spi::new(periph::SPI0_BASE);
    let tft_cs = Ht32Pin::new(pins::DOCK_TFT_CS_PORT, pins::DOCK_TFT_CS_MASK);
    let tft_dc = Ht32Pin::new(pins::DOCK_TFT_DC_PORT, pins::DOCK_TFT_DC_MASK);

    let mut tft = St7789v::new(spi0, tft_cs, tft_dc);
    let _ = tft.init();

    let bg = rgb_to_565(11, 16, 24);
    let _ = tft.fill_rect(0, 0, WIDTH, HEIGHT, bg);

    let mut state = DockState::default();
    let mut spi1 = Ht32Spi::new(periph::SPI1_BASE);

    loop {
        let mut rx = [0u8; 2];
        let _ = spi1.transfer(&[everest_protocol::inter_mcu::REPLY_MAGIC, 0x00], &mut rx);
        if rx[0] != 0 {
            state.apply_spi_command(rx[0], rx[1]);
            if (0xE0..=0xF3).contains(&rx[0]) {
                let bands = state.eq_bands_u32();
                let _ = tft.render_eq_bars(&bands, bg, state.accent_rgb565);
            }
        }
    }
}
