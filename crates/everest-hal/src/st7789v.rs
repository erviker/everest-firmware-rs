//! Sitronix ST7789V `240x204` RGB565 SPI display driver matching Media Dock `v24`.

use crate::ht32f52352::{OutputPin, SpiBus};

/// Active display panel dimensions configured in `mmdock_v24.bin` (`0x09428..0x096CC`).
pub const WIDTH: u16 = 240;
pub const HEIGHT: u16 = 204;

/// Default Mountain accent color key substituted by mode `1` of the stock blitter (`0x09BAC`).
pub const CHROMA_KEY_ACCENT: u16 = 0xF664;

/// ST7789V command bytes.
pub mod cmd {
    pub const SLPOUT: u8 = 0x11;
    pub const INVON: u8 = 0x21;
    pub const CASET: u8 = 0x2A;
    pub const RASET: u8 = 0x2B;
    pub const RAMWR: u8 = 0x2C;
    pub const TEON: u8 = 0x35;
    pub const MADCTL: u8 = 0x36;
    pub const COLMOD: u8 = 0x3A;
    pub const STE: u8 = 0x44;
    pub const RAMCTRL: u8 = 0xB0;
    pub const PORCTRL: u8 = 0xB2;
    pub const GCTRL: u8 = 0xB7;
    pub const VCOMS: u8 = 0xBB;
    pub const VDVVRHEN: u8 = 0xC2;
    pub const VRHS: u8 = 0xC3;
    pub const VDVS: u8 = 0xC4;
    pub const FRCTRL2: u8 = 0xC6;
    pub const PWCTRL1: u8 = 0xD0;
    pub const PANEL_D6: u8 = 0xD6;
    pub const PVGAMCTRL: u8 = 0xE0;
    pub const NVGAMCTRL: u8 = 0xE1;
    pub const GATE_E4: u8 = 0xE4;
    pub const EQ_E9: u8 = 0xE9;
}

/// One ST7789V command followed by zero or more parameter bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitStep {
    pub command: u8,
    pub params: &'static [u8],
}

/// Exact initialization sequence recovered from `mmdock_v24.bin` (`0x09428..0x096CC`).
pub const INIT_SEQUENCE: &[InitStep] = &[
    InitStep {
        command: cmd::SLPOUT,
        params: &[],
    },
    InitStep {
        command: cmd::MADCTL,
        params: &[0x00],
    },
    InitStep {
        command: cmd::COLMOD,
        params: &[0x05], // 16 bit RGB565
    },
    InitStep {
        command: cmd::INVON,
        params: &[],
    },
    InitStep {
        command: cmd::CASET,
        params: &[0x00, 0x00, 0x00, 0xEF], // 0..239
    },
    InitStep {
        command: cmd::RASET,
        params: &[0x00, 0x00, 0x00, 0xCB], // 0..203
    },
    InitStep {
        command: cmd::RAMCTRL,
        params: &[0x00, 0xD0],
    },
    InitStep {
        command: cmd::PORCTRL,
        params: &[0x0C, 0x0C, 0x00, 0x33, 0x33],
    },
    InitStep {
        command: cmd::GCTRL,
        params: &[0x74],
    },
    InitStep {
        command: cmd::VCOMS,
        params: &[0x3B],
    },
    InitStep {
        command: cmd::VDVVRHEN,
        params: &[0x01],
    },
    InitStep {
        command: cmd::VRHS,
        params: &[0x19],
    },
    InitStep {
        command: cmd::VDVS,
        params: &[0x20],
    },
    InitStep {
        command: cmd::FRCTRL2,
        params: &[0x0F],
    },
    InitStep {
        command: cmd::PWCTRL1,
        params: &[0xA4, 0xA1],
    },
    InitStep {
        command: cmd::PANEL_D6,
        params: &[0xA1],
    },
    InitStep {
        command: cmd::GATE_E4,
        params: &[0x1D],
    },
    InitStep {
        command: cmd::EQ_E9,
        params: &[0x07, 0x07, 0x03],
    },
    InitStep {
        command: cmd::PVGAMCTRL,
        params: &[
            0x70, 0x16, 0x1B, 0x04, 0x03, 0x22, 0x41, 0x54, 0x54, 0x15, 0x12, 0x13, 0x2C, 0x2E,
        ],
    },
    InitStep {
        command: cmd::NVGAMCTRL,
        params: &[
            0x70, 0x22, 0x27, 0x0F, 0x0F, 0x0A, 0x40, 0x44, 0x53, 0x3F, 0x1C, 0x1B, 0x2E, 0x30,
        ],
    },
    InitStep {
        command: cmd::TEON,
        params: &[0x00],
    },
    InitStep {
        command: cmd::STE,
        params: &[0x00, 0x60],
    },
    InitStep {
        command: cmd::RAMWR,
        params: &[],
    },
];

/// Rectangular region on the ST7789V screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub w: u16,
    pub h: u16,
}

/// Chroma replacement mode matching the stock Media Dock blitter (`0x09BAC`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChromaMode {
    /// Stream pixels unchanged.
    None,
    /// Replace RGB565 `0xF664` pixels with `accent_color`.
    ReplaceAccentKey,
    /// Replace all non-`0xFFFF` pixels with `accent_color`.
    ReplaceNonWhite,
}

/// Apply the stock Media Dock chroma key substitution to one RGB565 pixel.
#[inline]
pub const fn apply_chroma(pixel: u16, mode: ChromaMode, accent_color: u16) -> u16 {
    match mode {
        ChromaMode::None => pixel,
        ChromaMode::ReplaceAccentKey => {
            if pixel == CHROMA_KEY_ACCENT {
                accent_color
            } else {
                pixel
            }
        }
        ChromaMode::ReplaceNonWhite => {
            if pixel != 0xFFFF {
                accent_color
            } else {
                pixel
            }
        }
    }
}

/// Pack 8 bit RGB into big endian RGB565 wire word.
#[inline]
pub const fn rgb_to_565(r: u8, g: u8, b: u8) -> u16 {
    (((r as u16) >> 3) << 11) | (((g as u16) >> 2) << 5) | ((b as u16) >> 3)
}

/// Generic `no_std` ST7789V display driver.
pub struct St7789v<SPI, CS, DC> {
    spi: SPI,
    cs: CS,
    dc: DC,
}

impl<SPI, CS, DC, E> St7789v<SPI, CS, DC>
where
    SPI: SpiBus<Error = E>,
    CS: OutputPin<Error = E>,
    DC: OutputPin<Error = E>,
{
    pub const fn new(spi: SPI, cs: CS, dc: DC) -> Self {
        Self { spi, cs, dc }
    }

    pub fn release(self) -> (SPI, CS, DC) {
        (self.spi, self.cs, self.dc)
    }

    pub fn send_command(&mut self, command: u8) -> Result<(), E> {
        self.cs.set_low()?;
        self.dc.set_low()?;
        let res = self.spi.write(&[command]);
        self.cs.set_high()?;
        res
    }

    pub fn send_data(&mut self, data: &[u8]) -> Result<(), E> {
        if data.is_empty() {
            return Ok(());
        }
        self.cs.set_low()?;
        self.dc.set_high()?;
        let res = self.spi.write(data);
        self.cs.set_high()?;
        res
    }

    /// Execute the complete `mmdock_v24.bin` ST7789V initialization sequence.
    pub fn init(&mut self) -> Result<(), E> {
        for step in INIT_SEQUENCE {
            self.send_command(step.command)?;
            self.send_data(step.params)?;
        }
        Ok(())
    }

    /// Configure the active RAM write window (`x0..=x1`, `y0..=y1`) and issue `RAMWR`.
    pub fn set_window(&mut self, x0: u16, y0: u16, x1: u16, y1: u16) -> Result<(), E> {
        let col = [
            (x0 >> 8) as u8,
            (x0 & 0xFF) as u8,
            (x1 >> 8) as u8,
            (x1 & 0xFF) as u8,
        ];
        let row = [
            (y0 >> 8) as u8,
            (y0 & 0xFF) as u8,
            (y1 >> 8) as u8,
            (y1 & 0xFF) as u8,
        ];
        self.send_command(cmd::CASET)?;
        self.send_data(&col)?;
        self.send_command(cmd::RASET)?;
        self.send_data(&row)?;
        self.send_command(cmd::RAMWR)
    }

    /// Stream raw RGB565 little endian bytes with optional chroma replacement.
    pub fn blit_chroma(
        &mut self,
        rect: Rect,
        rgb565_le: &[u8],
        mode: ChromaMode,
        accent_color: u16,
    ) -> Result<(), E> {
        if rect.w == 0 || rect.h == 0 {
            return Ok(());
        }
        self.set_window(rect.x, rect.y, rect.x + rect.w - 1, rect.y + rect.h - 1)?;
        self.cs.set_low()?;
        self.dc.set_high()?;
        let mut res = Ok(());
        for pair in rgb565_le.chunks_exact(2) {
            let px = u16::from_le_bytes([pair[0], pair[1]]);
            let out = apply_chroma(px, mode, accent_color);
            if let Err(err) = self.spi.write(&out.to_be_bytes()) {
                res = Err(err);
                break;
            }
        }
        let _ = self.cs.set_high();
        res
    }

    /// Fill a rectangular region with a solid RGB565 color.
    pub fn fill_rect(&mut self, x: u16, y: u16, w: u16, h: u16, color: u16) -> Result<(), E> {
        if w == 0 || h == 0 {
            return Ok(());
        }
        self.set_window(x, y, x + w - 1, y + h - 1)?;
        let bytes = color.to_be_bytes();
        let total = (w as usize) * (h as usize);
        self.cs.set_low()?;
        self.dc.set_high()?;
        let mut res = Ok(());
        for _ in 0..total {
            if let Err(err) = self.spi.write(&bytes) {
                res = Err(err);
                break;
            }
        }
        let _ = self.cs.set_high();
        res
    }

    /// Render a 5 band audio EQ visualizer using the 20 byte `SetEQInfo` levels (`0..=100`).
    pub fn render_eq_bars(
        &mut self,
        bands: &[u32; 5],
        bg_color: u16,
        bar_color: u16,
    ) -> Result<(), E> {
        let bar_w: u16 = 32;
        let gap: u16 = 10;
        let max_h: u16 = 140;
        let base_y: u16 = 172;
        let start_x: u16 = 20;

        for (i, &raw) in bands.iter().enumerate() {
            let level = raw.min(100) as u16;
            let bar_h = (max_h * level) / 100;
            let x = start_x + (i as u16) * (bar_w + gap);
            let empty_h = max_h - bar_h;
            if empty_h > 0 {
                self.fill_rect(x, base_y - max_h, bar_w, empty_h, bg_color)?;
            }
            if bar_h > 0 {
                self.fill_rect(x, base_y - bar_h, bar_w, bar_h, bar_color)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern crate std;
    use std::vec;
    use std::vec::Vec;

    struct MockSpi {
        writes: Vec<u8>,
    }

    impl SpiBus for MockSpi {
        type Error = ();

        fn write(&mut self, data: &[u8]) -> Result<(), ()> {
            self.writes.extend_from_slice(data);
            Ok(())
        }

        fn transfer(&mut self, tx: &[u8], rx: &mut [u8]) -> Result<(), ()> {
            self.writes.extend_from_slice(tx);
            rx.fill(0);
            Ok(())
        }
    }

    struct MockPin {
        high: bool,
        transitions: u32,
    }

    impl OutputPin for MockPin {
        type Error = ();

        fn set_low(&mut self) -> Result<(), ()> {
            self.high = false;
            self.transitions += 1;
            Ok(())
        }

        fn set_high(&mut self) -> Result<(), ()> {
            self.high = true;
            self.transitions += 1;
            Ok(())
        }
    }

    #[test]
    fn init_sequence_sets_240x204_rgb565() {
        let spi = MockSpi { writes: vec![] };
        let cs = MockPin {
            high: true,
            transitions: 0,
        };
        let dc = MockPin {
            high: true,
            transitions: 0,
        };
        let mut tft = St7789v::new(spi, cs, dc);
        tft.init().unwrap();
        assert_eq!(INIT_SEQUENCE[0].command, cmd::SLPOUT);
        assert_eq!(INIT_SEQUENCE[2].command, cmd::COLMOD);
        assert_eq!(INIT_SEQUENCE[2].params, &[0x05]);
        assert_eq!(INIT_SEQUENCE[4].params, &[0x00, 0x00, 0x00, 0xEF]);
        assert_eq!(INIT_SEQUENCE[5].params, &[0x00, 0x00, 0x00, 0xCB]);
        let (spi, cs, _dc) = tft.release();
        assert!(cs.high);
        assert!(spi
            .writes
            .starts_with(&[0x11, 0x36, 0x00, 0x3A, 0x05, 0x21]));
    }

    #[test]
    fn chroma_modes_match_stock_blitter() {
        assert_eq!(apply_chroma(0xF664, ChromaMode::None, 0x07FF), 0xF664);
        assert_eq!(
            apply_chroma(0xF664, ChromaMode::ReplaceAccentKey, 0x07FF),
            0x07FF
        );
        assert_eq!(
            apply_chroma(0x1234, ChromaMode::ReplaceAccentKey, 0x07FF),
            0x1234
        );
        assert_eq!(
            apply_chroma(0xFFFF, ChromaMode::ReplaceNonWhite, 0x07FF),
            0xFFFF
        );
        assert_eq!(
            apply_chroma(0x0000, ChromaMode::ReplaceNonWhite, 0x07FF),
            0x07FF
        );
    }

    #[test]
    fn eq_bar_renderer_draws_five_bands() {
        let spi = MockSpi { writes: vec![] };
        let cs = MockPin {
            high: true,
            transitions: 0,
        };
        let dc = MockPin {
            high: true,
            transitions: 0,
        };
        let mut tft = St7789v::new(spi, cs, dc);
        tft.render_eq_bars(&[0, 25, 50, 75, 100], 0x0000, 0x07FF)
            .unwrap();
        let (spi, cs, _dc) = tft.release();
        assert!(cs.high);
        // 5 bands * 32 px wide * 140 px tall * 2 bytes/px = 44,800 pixel bytes plus window headers
        assert!(spi.writes.len() >= 5 * 32 * 140 * 2);
    }
}
