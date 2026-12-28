//! USB VID/PID, `AA 55` feature report opcodes, and TKL 64 byte HID command opcodes.

/// Primary TKL keyboard USB Vendor ID and Product ID.
pub const TKL_VID: u16 = 0x3282;
pub const TKL_PID: u16 = 0x0001;

/// Sub-device USB Vendor ID and Product IDs reported via `AA 55 80`.
pub const SUBDEV_VID: u16 = 0x060B;
pub const MMDOCK_PID: u16 = 0x7A1F;
pub const NUMPAD_PID: u16 = 0x7A20;

/// Standard vendor HID report size (excluding leading `0x00` report ID on Linux `hidraw`).
pub const HID_REPORT_SIZE: usize = 64;

/// Size in bytes of the packed `FW_EXTEND_INFO` structure.
pub const FW_EXTEND_INFO_LEN: usize = 29;

/// Two byte sync header for vendor feature reports.
pub const FEATURE_MAGIC: [u8; 2] = [0xAA, 0x55];

/// Feature report status bytes.
pub const STATUS_OK_FA: u8 = 0xFA;
pub const STATUS_BUSY_FB: u8 = 0xFB;
pub const STATUS_OK_FC: u8 = 0xFC;
pub const STATUS_ERROR_FE: u8 = 0xFE;

/// `AA 55` feature report opcodes recovered from TKL `v57` (`0x04970`) and Media Dock `v24` (`0x048F8`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum FeatureOpcode {
    /// Setup SPI flash transfer (24 bit address + 16 bit count/checksum).
    FlashTransfer = 0x10,
    /// Undocumented maintenance unlock / config page (`0x1FC00`) erase.
    MaintenanceUnlock = 0x11,
    /// Undocumented exit / reset maintenance mode.
    MaintenanceExit = 0x12,
    /// Undocumented bootloader handoff (`sub = 0x02` erases app valid marker `0x03800`).
    BootloaderHandoff = 0x13,
    /// Undocumented diagnostic mode / GPIO pin control (`PB4`, `PC1`, `PC2` on dock).
    DiagnosticGpio = 0x18,
    /// Select active sub-device target (`0` TKL, `1/3` dock, `2/4` numpad). TKL only.
    SelectTarget = 0x21,
    /// Query status of selected sub-device target. TKL only.
    QueryTargetStatus = 0x22,
    /// Undocumented delayed soft reset trigger (`0x012C` tick countdown).
    DelayedSoftReset = 0x7F,
    /// Device and bootloader info query (`AA 55 80 FA` + VID/PID/versions).
    GetDeviceInfo = 0x80,
}

impl FeatureOpcode {
    pub const fn from_u8(val: u8) -> Option<Self> {
        match val {
            0x10 => Some(Self::FlashTransfer),
            0x11 => Some(Self::MaintenanceUnlock),
            0x12 => Some(Self::MaintenanceExit),
            0x13 => Some(Self::BootloaderHandoff),
            0x18 => Some(Self::DiagnosticGpio),
            0x21 => Some(Self::SelectTarget),
            0x22 => Some(Self::QueryTargetStatus),
            0x7F => Some(Self::DelayedSoftReset),
            0x80 => Some(Self::GetDeviceInfo),
            _ => None,
        }
    }
}

/// Top level TKL 64 byte HID Output Report opcodes (`0x0681A` jump table `0x11..0x1D`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HidOpcode {
    QueryAndTelemetry = 0x11,
    LiveSetting = 0x12,
    CommitOrReset = 0x13,
    ProfileKeyLighting = 0x14,
    RgbFrameStream = 0x15,
    LiveModeTrigger = 0x16,
    LaunchAuxConfig = 0x17,
    ColorParamUpdate = 0x18,
    MacroBankRead = 0x19,
    MacroBankWrite = 0x1A,
    MacroBankErase = 0x1B,
    DisplayKeySlots = 0x1C,
    FlashPayloadChunk = 0x1D,
}

impl HidOpcode {
    pub const fn from_u8(val: u8) -> Option<Self> {
        match val {
            0x11 => Some(Self::QueryAndTelemetry),
            0x12 => Some(Self::LiveSetting),
            0x13 => Some(Self::CommitOrReset),
            0x14 => Some(Self::ProfileKeyLighting),
            0x15 => Some(Self::RgbFrameStream),
            0x16 => Some(Self::LiveModeTrigger),
            0x17 => Some(Self::LaunchAuxConfig),
            0x18 => Some(Self::ColorParamUpdate),
            0x19 => Some(Self::MacroBankRead),
            0x1A => Some(Self::MacroBankWrite),
            0x1B => Some(Self::MacroBankErase),
            0x1C => Some(Self::DisplayKeySlots),
            0x1D => Some(Self::FlashPayloadChunk),
            _ => None,
        }
    }
}

/// Subcommands under `HidOpcode::QueryAndTelemetry` (`0x11`).
pub mod query_sub {
    pub const GET_FW_INFO: u8 = 0x00;
    pub const READ_FLASH_TABLE: u8 = 0x01;
    pub const READ_MACRO_OR_SLOT: u8 = 0x02;
    pub const GET_FW_LAYOUT: u8 = 0x12;
    pub const EXTEND_INFO: u8 = 0x14;
    pub const AP_ENABLE: u8 = 0x80;
    pub const SET_PC_INFO: u8 = 0x81;
    pub const SET_EQ_INFO: u8 = 0x82;
    pub const SET_VOLUME_INFO: u8 = 0x83;
    pub const CLOCK_INFO: u8 = 0x84;
}

/// Subcommands under `HidOpcode::CommitOrReset` (`0x13`).
pub mod commit_sub {
    pub const FACTORY_RESET_STATE: u8 = 0x40;
    pub const RESET_MMDOCK_PIC: u8 = 0x41;
    pub const RESET_NUMPAD_PIC: u8 = 0x42;
    pub const SAVE_FLASH: u8 = 0x55;
    pub const STATE_39: u8 = 0x60;
    pub const STATE_2B: u8 = 0x61;
}

/// Subcommands under `HidOpcode::ProfileKeyLighting` (`0x14`).
pub mod config_sub {
    pub const SWITCH_PROFILE: u8 = 0x00;
    pub const MACRO_HEADER: u8 = 0x18;
    pub const CHANGE_KEY: u8 = 0x20;
    pub const CHANGE_SHORTCUT: u8 = 0x21;
    pub const CHANGE_EFFECT: u8 = 0x2C;
    pub const CHANGE_BAR_EFFECT: u8 = 0x2D;
    pub const SET_CUSTOM_TABLE: u8 = 0xA0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opcodes_roundtrip() {
        for raw in [0x10, 0x11, 0x12, 0x13, 0x18, 0x21, 0x22, 0x7F, 0x80] {
            let op = FeatureOpcode::from_u8(raw).unwrap();
            assert_eq!(op as u8, raw);
        }
        assert_eq!(FeatureOpcode::from_u8(0x99), None);

        for raw in 0x11..=0x1D {
            let op = HidOpcode::from_u8(raw).unwrap();
            assert_eq!(op as u8, raw);
        }
        assert_eq!(HidOpcode::from_u8(0x10), None);
    }
}
