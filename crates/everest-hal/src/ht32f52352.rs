//! Holtek HT32F52352 memory map, peripheral bases, GPIO pin masks, and bus traits.

/// Internal flash start address (128 KB total).
pub const FLASH_BASE: u32 = 0x0000_0000;
pub const FLASH_SIZE: u32 = 0x0002_0000;

/// Reserved 15 KB IAP bootloader region (`0x0000..0x3BFF`).
pub const BOOTLOADER_END: u32 = 0x0000_3C00;

/// Bootloader app valid marker page right below application start.
pub const APP_VALID_PAGE: u32 = 0x0000_3800;

/// Application load address for both TKL and Media Dock firmware.
pub const APP_BASE: u32 = 0x0000_3C00;

/// Last 1 KB page of internal flash used for maintenance / config flags.
pub const CONFIG_PAGE: u32 = 0x0001_FC00;

/// Internal SRAM base address (16 KB total).
pub const SRAM_BASE: u32 = 0x2000_0000;
pub const SRAM_SIZE: u32 = 0x0000_4000;

/// Peripheral register base addresses confirmed in TKL `v57` and Media Dock `v24`.
pub mod periph {
    pub const UART0_BASE: u32 = 0x4000_0000;
    pub const SPI0_BASE: u32 = 0x4000_4000;
    pub const SPI1_BASE: u32 = 0x4004_4000;
    pub const FMC_BASE: u32 = 0x4008_0000;
    pub const CKCU_BASE: u32 = 0x4008_8000;
    pub const USB_BASE: u32 = 0x400A_8000;
    pub const GPIOA_BASE: u32 = 0x400B_0000;
    pub const GPIOB_BASE: u32 = 0x400B_2000;
    pub const GPIOC_BASE: u32 = 0x400B_4000;
    pub const GPIOD_BASE: u32 = 0x400B_6000;
}

/// Verified GPIO chip select and control pin masks.
pub mod pins {
    /// Media Dock external SPI NOR flash CS (`PA7`).
    pub const DOCK_FLASH_CS_PORT: u32 = super::periph::GPIOA_BASE;
    pub const DOCK_FLASH_CS_MASK: u16 = 1 << 7;

    /// Media Dock ST7789V TFT D/C (`PA8`).
    pub const DOCK_TFT_DC_PORT: u32 = super::periph::GPIOA_BASE;
    pub const DOCK_TFT_DC_MASK: u16 = 1 << 8;

    /// Media Dock ST7789V TFT CS (`PB15`).
    pub const DOCK_TFT_CS_PORT: u32 = super::periph::GPIOB_BASE;
    pub const DOCK_TFT_CS_MASK: u16 = 1 << 15;

    /// TKL `SPI0` master chip select to Media Dock `SPI1` slave (`PC15`).
    pub const TKL_DOCK_CS_PORT: u32 = super::periph::GPIOC_BASE;
    pub const TKL_DOCK_CS_MASK: u16 = 1 << 15;

    /// Media Dock diagnostic GPIO pins exposed by `AA 55 18`.
    pub const DOCK_DIAG_PB4_MASK: u16 = 1 << 4;
    pub const DOCK_DIAG_PC1_MASK: u16 = 1 << 1;
    pub const DOCK_DIAG_PC2_MASK: u16 = 1 << 2;
}

/// Minimal full-duplex byte SPI bus trait (`no_std`).
pub trait SpiBus {
    type Error;

    /// Write all bytes in `data` onto the SPI bus, discarding received bytes.
    fn write(&mut self, data: &[u8]) -> Result<(), Self::Error>;

    /// Transfer bytes from `tx` while storing received bytes into `rx`.
    fn transfer(&mut self, tx: &[u8], rx: &mut [u8]) -> Result<(), Self::Error>;
}

/// Minimal digital output pin trait (`no_std`).
pub trait OutputPin {
    type Error;

    fn set_low(&mut self) -> Result<(), Self::Error>;
    fn set_high(&mut self) -> Result<(), Self::Error>;
}
