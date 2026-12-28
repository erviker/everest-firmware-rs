//! Verified Media Dock external SPI NOR flash asset map (`mmdock_v24.bin`).

/// Full screen `240x204` RGB565 asset byte size.
pub const FULLSCREEN_RGB565_BYTES: u32 = 240 * 204 * 2; // 0x017E80

/// Full screen slot stride in external SPI flash.
pub const FULLSCREEN_STRIDE: u32 = 0x18000;

/// Profile banner `128x32` RGB565 asset byte size.
pub const BANNER_RGB565_BYTES: u32 = 128 * 32 * 2; // 0x2000

/// Base address for profile name banners (`slot 1..=5` at `0x58E000..=0x597FFF`).
pub const PROFILE_BANNER_BASE: u32 = 0x58C000;

/// One verified asset region in the Media Dock external SPI NOR flash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlashRegion {
    pub name: &'static str,
    pub address: u32,
    pub size_bytes: u32,
    pub dimensions: &'static str,
    pub notes: &'static str,
}

/// Asset regions traced across the 90 callers of `bl 0x0978C` in `mmdock_v24.bin`.
pub const FLASH_REGIONS: &[FlashRegion] = &[
    FlashRegion {
        name: "profile_backgrounds",
        address: 0x0C0000,
        size_bytes: 5 * FULLSCREEN_STRIDE,
        dimensions: "240x204 x5",
        notes: "Profile 1..5 full screen backgrounds (0x017E80 each on 0x18000 stride)",
    },
    FlashRegion {
        name: "lighting_previews",
        address: 0x138000,
        size_bytes: FULLSCREEN_STRIDE,
        dimensions: "240x204+",
        notes: "Lighting effect preview backgrounds (0x27 << 15)",
    },
    FlashRegion {
        name: "pc_info_subscreens",
        address: 0x240000,
        size_bytes: FULLSCREEN_STRIDE,
        dimensions: "240x204+",
        notes: "Sub menu and PC Info metric screens (9 << 18)",
    },
    FlashRegion {
        name: "pc_info_main",
        address: 0x258000,
        size_bytes: FULLSCREEN_RGB565_BYTES,
        dimensions: "240x204",
        notes: "PC Info main screen (0x4B << 15)",
    },
    FlashRegion {
        name: "volume_screen",
        address: 0x2D0000,
        size_bytes: FULLSCREEN_RGB565_BYTES,
        dimensions: "240x204",
        notes: "Volume menu background (0x2D << 16, menu 0x41)",
    },
    FlashRegion {
        name: "brightness_screen",
        address: 0x2E8000,
        size_bytes: FULLSCREEN_RGB565_BYTES,
        dimensions: "240x204",
        notes: "Brightness menu background (0x5D << 15, menu 0x51)",
    },
    FlashRegion {
        name: "apm_screen",
        address: 0x300000,
        size_bytes: FULLSCREEN_RGB565_BYTES,
        dimensions: "240x204",
        notes: "APM counter background (3 << 20, menu 0x71)",
    },
    FlashRegion {
        name: "utility_screen",
        address: 0x348000,
        size_bytes: FULLSCREEN_RGB565_BYTES,
        dimensions: "240x204",
        notes: "Clock / utility background (0x69 << 15)",
    },
    FlashRegion {
        name: "custom_mode_a",
        address: 0x360000,
        size_bytes: FULLSCREEN_RGB565_BYTES,
        dimensions: "240x204",
        notes: "Custom Mode background (0x1B << 17, menus 0x81/0x82)",
    },
    FlashRegion {
        name: "custom_mode_b",
        address: 0x378000,
        size_bytes: FULLSCREEN_RGB565_BYTES,
        dimensions: "240x204",
        notes: "Custom Mode secondary background (0x6F << 15)",
    },
    FlashRegion {
        name: "large_glyphs_a",
        address: 0x39A000,
        size_bytes: 0x12C0,
        dimensions: "glyph",
        notes: "Large numeric glyphs and unit icons (y = 0x53)",
    },
    FlashRegion {
        name: "large_glyphs_b",
        address: 0x3AE000,
        size_bytes: 0x1D10,
        dimensions: "glyph",
        notes: "Large numeric glyphs for Volume / APM / PC Info",
    },
    FlashRegion {
        name: "clock_digital",
        address: 0x3B0000,
        size_bytes: FULLSCREEN_RGB565_BYTES,
        dimensions: "240x204",
        notes: "Digital clock background (0x3B << 16, menu 0x14)",
    },
    FlashRegion {
        name: "clock_analog",
        address: 0x3C8000,
        size_bytes: FULLSCREEN_RGB565_BYTES,
        dimensions: "240x204",
        notes: "Analog clock face (0x79 << 15, menu 0x15)",
    },
    FlashRegion {
        name: "timer_screen",
        address: 0x3E0000,
        size_bytes: FULLSCREEN_RGB565_BYTES,
        dimensions: "240x204",
        notes: "Timer background (0x1F << 17, menu 0x16)",
    },
    FlashRegion {
        name: "stopwatch_screen",
        address: 0x3F8000,
        size_bytes: FULLSCREEN_RGB565_BYTES,
        dimensions: "240x204",
        notes: "Stopwatch background (0x7F << 15, menu 0x17)",
    },
    FlashRegion {
        name: "timer_digits",
        address: 0x52E000,
        size_bytes: 10 * 0x2000,
        dimensions: "0x06C0 ea",
        notes: "Stopwatch / Timer digits (y = 0x64)",
    },
    FlashRegion {
        name: "clock_digits",
        address: 0x55A000,
        size_bytes: 0x0DAC,
        dimensions: "glyph",
        notes: "Clock digit glyphs (y = 0x5D)",
    },
    FlashRegion {
        name: "screensaver_slot",
        address: 0x576000,
        size_bytes: FULLSCREEN_RGB565_BYTES,
        dimensions: "240x204",
        notes: "User screensaver / logo slot",
    },
    FlashRegion {
        name: "profile_banners",
        address: PROFILE_BANNER_BASE + BANNER_RGB565_BYTES,
        size_bytes: 5 * BANNER_RGB565_BYTES,
        dimensions: "128x32 x5",
        notes: "Profile name banners drawn at x = 55, y = 108 (slots 1..5)",
    },
];

/// Compute the external SPI flash address of a profile background (`profile 1..=5`).
pub const fn profile_background_addr(profile: u8) -> Option<u32> {
    if profile >= 1 && profile <= 5 {
        Some(0x0C0000 + (profile as u32) * FULLSCREEN_STRIDE)
    } else {
        None
    }
}

/// Compute the external SPI flash address of a `128x32` profile banner (`profile 1..=5`).
pub const fn profile_banner_addr(profile: u8) -> Option<u32> {
    if profile >= 1 && profile <= 5 {
        Some(PROFILE_BANNER_BASE + (profile as u32) * BANNER_RGB565_BYTES)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_banner_addresses_match_disassembly() {
        assert_eq!(profile_banner_addr(1), Some(0x58E000));
        assert_eq!(profile_banner_addr(2), Some(0x590000));
        assert_eq!(profile_banner_addr(3), Some(0x592000));
        assert_eq!(profile_banner_addr(4), Some(0x594000));
        assert_eq!(profile_banner_addr(5), Some(0x596000));
        assert_eq!(profile_banner_addr(0), None);
        assert_eq!(profile_banner_addr(6), None);
    }

    #[test]
    fn flash_regions_are_sorted() {
        for pair in FLASH_REGIONS.windows(2) {
            assert!(pair[0].address < pair[1].address);
        }
    }
}
