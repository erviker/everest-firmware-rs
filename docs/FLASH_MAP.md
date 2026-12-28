# Media Dock External SPI NOR Flash Asset Map

Media Dock accesses external SPI NOR flash over `SPI0` (`0x4000_4000`, CS `PA7`) using standard JEDEC opcodes: `0x03` (Read Data), `0x90` (Read ID), `0x06` (Write Enable), `0x50` (Enable Write Status Register), `0x02` (Page Program), and `0xD8` (64 KB Block Erase).

Full screen backgrounds are raw `240x204` RGB565 (`0x017E80` bytes) on a `0x18000` byte stride. Profile name banners are `128x32` RGB565 (`0x2000` bytes).

Run `cargo run -p everest-fw-tool -- flash-map` to print the complete table defined in `crates/everest-protocol/src/flash_map.rs`.

| Region | Address | Size | Notes |
| :--- | :--- | :--- | :--- |
| `profile_backgrounds` | `0x0C0000` | `5 * 0x18000` | Profiles `1..5` |
| `lighting_previews` | `0x138000` | `0x18000+` | Lighting effect previews |
| `pc_info_subscreens` | `0x240000` | `0x18000+` | PC Info metric backgrounds |
| `pc_info_main` | `0x258000` | `0x017E80` | PC Info main screen |
| `volume_screen` | `0x2D0000` | `0x017E80` | Volume menu |
| `brightness_screen` | `0x2E8000` | `0x017E80` | Brightness menu |
| `apm_screen` | `0x300000` | `0x017E80` | APM counter menu |
| `custom_mode_a` / `b` | `0x360000` / `0x378000` | `0x017E80` | Custom Mode screens |
| `clock_digital` / `analog` | `0x3B0000` / `0x3C8000` | `0x017E80` | Digital and Analog clock faces |
| `timer_screen` / `stopwatch_screen` | `0x3E0000` / `0x3F8000` | `0x017E80` | Timer and Stopwatch backgrounds |
| `timer_digits` | `0x52E000` | `10 * 0x2000` | Timer and Stopwatch digits |
| `clock_digits` | `0x55A000` | `0x0DAC` | Clock digit glyphs |
| `screensaver_slot` | `0x576000` | `0x017E80` | User screensaver / logo slot |
| `profile_banners` | `0x58E000..0x597FFF` | `5 * 0x2000` | `128x32` profile banners (`x = 55, y = 108`) |
