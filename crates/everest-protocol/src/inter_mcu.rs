//! TKL (`SPI0` master, CS `PC15`) to Media Dock (`SPI1` slave) inter-MCU protocol codec.

/// Reply header byte emitted by Media Dock `SPI1` slave handler (`0x085D0`).
pub const REPLY_MAGIC: u8 = 0xA3;

/// Maximum APM counter displayed by Media Dock (`0x03E7` clamped at `0x08E98`).
pub const MAX_APM: u16 = 999;

/// Number of `SetEQInfo` bytes forwarded over `SPI1` as opcodes `0xE0..=0xF3`.
pub const EQ_BAND_BYTES: usize = 20;

/// Notifications sent from Media Dock back to TKL (`TKL 0x10BC6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DockNotification {
    /// Dial changed active keyboard profile (`0x80`).
    ProfileChanged = 0x80,
    /// Dial changed active lighting effect (`0x81`).
    EffectChanged = 0x81,
    /// Dial changed keyboard LED brightness (`0x82`).
    BrightnessChanged = 0x82,
}

impl DockNotification {
    pub const fn from_u8(val: u8) -> Option<Self> {
        match val {
            0x80 => Some(Self::ProfileChanged),
            0x81 => Some(Self::EffectChanged),
            0x82 => Some(Self::BrightnessChanged),
            _ => None,
        }
    }
}

/// Decoded TKL to Media Dock `SPI1` command (`Media Dock 0x08D6C`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiCommand {
    /// PC Info metric `0x51..=0x55` (`0` CPU, `1` GPU, `2` Disk, `3` Net, `4` RAM).
    PcInfo { metric_index: u8, value: u8 },
    /// APM counter byte `0x60..=0x63` (high/low nibbles packed into `u16`).
    ApmByte { slot: u8, value: u8 },
    /// Menu visibility flags (`0xC0`).
    MenuFlags(u8),
    /// Accent color RGB565 high byte component (`0xC1`).
    AccentRgb565High(u8),
    /// Accent color RGB565 middle byte component (`0xC2`).
    AccentRgb565Mid(u8),
    /// Accent color RGB565 low byte component (`0xC3`).
    AccentRgb565Low(u8),
    /// Display status / redraw flag (`0xC4`).
    DisplayStatus(u8),
    /// `SetEQInfo` payload byte `0..19` (`0xE0..=0xF3`).
    EqByte { index: u8, value: u8 },
    /// Trailing `SetEQInfo` byte `20` (`0xF4`, ignored by stock `v24`).
    EqTrailing(u8),
    /// Clock hours (`mod 24`, `0xF9` area).
    ClockHour(u8),
    /// Clock minutes (`mod 60`).
    ClockMinute(u8),
    /// Clock seconds (`mod 60`).
    ClockSecond(u8),
    /// Clock style flags (bit 0 digital, bit 1 12 hour).
    ClockFlags(u8),
}

/// Live state maintained by Media Dock from incoming `SPI1` commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DockState {
    /// `[CPU, GPU, Disk, Net, RAM]` percentages (`0..=100`).
    pub pc_info: [u8; 5],
    /// Clamped APM counter (`0..=999`).
    pub apm: u16,
    /// Menu visibility bitmask (`0xC0`).
    pub menu_flags: u8,
    /// Dynamic RGB565 accent color (`0xC1..=0xC3`).
    pub accent_rgb565: u16,
    /// Display status byte (`0xC4`).
    pub display_status: u8,
    /// 20 byte `SetEQInfo` buffer (`0x20000960..=0x20000973` on stock `v24`).
    ///
    /// Stock `v24` writes into this buffer without rendering it. Custom firmware
    /// can read these bytes directly to draw a live 5 band audio visualizer.
    pub eq_bytes: [u8; EQ_BAND_BYTES],
    /// Clock hour (`0..=23`), minute (`0..=59`), second (`0..=59`).
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    /// Bit 0 digital style, bit 1 12 hour format.
    pub clock_flags: u8,
}

impl Default for DockState {
    fn default() -> Self {
        Self {
            pc_info: [0; 5],
            apm: 0,
            menu_flags: 0xFF,
            accent_rgb565: 0xF664,
            display_status: 0,
            eq_bytes: [0; EQ_BAND_BYTES],
            hour: 0,
            minute: 0,
            second: 0,
            clock_flags: 0x01,
        }
    }
}

impl DockState {
    /// Apply one `(opcode, value)` pair received on Media Dock `SPI1` (`0x08D6C`).
    pub fn apply_spi_command(&mut self, opcode: u8, value: u8) {
        match opcode {
            0x51..=0x55 => {
                self.pc_info[(opcode - 0x51) as usize] = value.min(100);
            }
            0x60..=0x63 => {
                if opcode == 0x60 {
                    let combined = ((self.apm >> 8) << 8) | (value as u16);
                    self.apm = combined.min(MAX_APM);
                } else {
                    let hi = ((opcode as u16 & 0x03) << 8) | (value as u16);
                    self.apm = hi.min(MAX_APM);
                }
            }
            0xC0 => self.menu_flags = value,
            0xC1 => {
                let high = ((value & 0xF8) as u16) << 8;
                self.accent_rgb565 = (self.accent_rgb565 & 0x07FF) | high;
            }
            0xC2 => {
                let mid = ((value & 0xFC) as u16) << 3;
                self.accent_rgb565 = (self.accent_rgb565 & 0xF81F) | mid;
            }
            0xC3 => {
                let low = (value >> 3) as u16;
                self.accent_rgb565 = (self.accent_rgb565 & 0xFFE0) | low;
            }
            0xC4 => self.display_status = value,
            0xE0..=0xF3 => {
                self.eq_bytes[(opcode - 0xE0) as usize] = value;
            }
            0xF9 => self.hour = value % 24,
            0xFA => self.minute = value % 60,
            0xFB => self.second = value % 60,
            0xFC => self.clock_flags = value & 0x03,
            _ => {}
        }
    }

    /// Decode the 20 `eq_bytes` into 5 little endian `u32` band levels.
    pub fn eq_bands_u32(&self) -> [u32; 5] {
        let mut bands = [0u32; 5];
        for (i, slot) in bands.iter_mut().enumerate() {
            let base = i * 4;
            *slot = u32::from_le_bytes([
                self.eq_bytes[base],
                self.eq_bytes[base + 1],
                self.eq_bytes[base + 2],
                self.eq_bytes[base + 3],
            ]);
        }
        bands
    }

    /// Convenience helper matching `apply_spi_command` for strongly typed commands.
    pub fn apply(&mut self, cmd: SpiCommand) {
        match cmd {
            SpiCommand::PcInfo {
                metric_index,
                value,
            } if metric_index < 5 => self.pc_info[metric_index as usize] = value.min(100),
            SpiCommand::ApmByte { slot, value } => self.apply_spi_command(0x60 + (slot & 3), value),
            SpiCommand::MenuFlags(v) => self.menu_flags = v,
            SpiCommand::AccentRgb565High(v) => self.apply_spi_command(0xC1, v),
            SpiCommand::AccentRgb565Mid(v) => self.apply_spi_command(0xC2, v),
            SpiCommand::AccentRgb565Low(v) => self.apply_spi_command(0xC3, v),
            SpiCommand::DisplayStatus(v) => self.display_status = v,
            SpiCommand::EqByte { index, value } if (index as usize) < EQ_BAND_BYTES => {
                self.eq_bytes[index as usize] = value;
            }
            SpiCommand::EqTrailing(_) => {}
            SpiCommand::ClockHour(h) => self.hour = h % 24,
            SpiCommand::ClockMinute(m) => self.minute = m % 60,
            SpiCommand::ClockSecond(s) => self.second = s % 60,
            SpiCommand::ClockFlags(f) => self.clock_flags = f & 0x03,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_state_decodes_pc_info_accent_eq_and_clock() {
        let mut st = DockState::default();
        st.apply_spi_command(0x51, 45);
        st.apply_spi_command(0x52, 120); // clamped to 100
        assert_eq!(st.pc_info[0], 45);
        assert_eq!(st.pc_info[1], 100);

        // Pure cyan RGB (0, 255, 255) -> RGB565 0x07FF
        st.apply_spi_command(0xC1, 0x00);
        st.apply_spi_command(0xC2, 0xFF);
        st.apply_spi_command(0xC3, 0xFF);
        assert_eq!(st.accent_rgb565, 0x07FF);

        // EQ band 0 = 75, band 4 = 100
        let b0 = 75u32.to_le_bytes();
        for (i, byte) in b0.iter().enumerate() {
            st.apply_spi_command(0xE0 + i as u8, *byte);
        }
        let b4 = 100u32.to_le_bytes();
        for (i, byte) in b4.iter().enumerate() {
            st.apply_spi_command(0xF0 + i as u8, *byte);
        }
        assert_eq!(st.eq_bands_u32()[0], 75);
        assert_eq!(st.eq_bands_u32()[4], 100);

        st.apply_spi_command(0xF9, 25); // mod 24 -> 1
        st.apply_spi_command(0xFA, 61); // mod 60 -> 1
        st.apply_spi_command(0xFB, 59);
        assert_eq!((st.hour, st.minute, st.second), (1, 1, 59));
    }

    #[test]
    fn dock_notifications_match_tkl() {
        assert_eq!(
            DockNotification::from_u8(0x80),
            Some(DockNotification::ProfileChanged)
        );
        assert_eq!(
            DockNotification::from_u8(0x81),
            Some(DockNotification::EffectChanged)
        );
        assert_eq!(
            DockNotification::from_u8(0x82),
            Some(DockNotification::BrightnessChanged)
        );
        assert_eq!(DockNotification::from_u8(0x83), None);
    }
}
