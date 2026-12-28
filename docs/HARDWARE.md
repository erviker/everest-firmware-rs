# Hardware Architecture

Clean room hardware summary for the **Mountain Everest Max** family (`Mountain_Everest_57.24.20`).

## Microcontrollers & Memory Maps

| Component | MCU / Core | Flash / SRAM | App Region | USB VID:PID | Version |
| :--- | :--- | :--- | :--- | :--- | :--- |
| TKL Keyboard | Holtek **HT32F52352** (Cortex-M0+) | 128 KB / 16 KB | `0x03C00..0x1F6F0` (`2,320` B free) | `3282:0001` | `0x0057` |
| Media Dock | Holtek **HT32F52352** (Cortex-M0+) | 128 KB / 16 KB | `0x03C00..0x10EEC` (`61,716` B free) | `060B:7A1F` | `0x0024` |
| Numpad | Nuvoton **N9H20 / N3290x** (ARM926EJ-S) | External SPI flash | `0x00000..0x10E00` code | Co-processor | `0x0020` |

Both HT32F52352 devices reserve `0x00000..0x03BFF` (15 KB) for a vendor IAP bootloader. Page `0x03800` stores the app valid marker and page `0x1FC00` stores trailing config flags.

## Inter-MCU Bus

TKL `SPI0` master (`0x4000_4000`, CS `PC15` at `0x400B_4000` mask `0x8000`) communicates with Media Dock `SPI1` slave (`0x4004_4000`). Media Dock responds with header byte `0xA3`.

## Media Dock Shared `SPI0` & Display

Media Dock drives two devices on `SPI0` (`0x4000_4000`):

- **External SPI NOR Flash**: CS on `PA7` (`0x400B_0000`, mask `0x0080`)
- **Sitronix ST7789V TFT (`240x204` RGB565)**: CS on `PB15` (`0x400B_2000`, mask `0x8000`), D/C on `PA8` (`0x400B_0000`, mask `0x0100`)

The blitter supports live RGB565 chroma substitution: mode `1` replaces `0xF664` with the active accent color, and mode `2` replaces non-`0xFFFF` pixels.

## Numpad Co-Processor

The Numpad image targets a Nuvoton ARM926EJ-S SoC with hardware JPEG decoding and SPI flash access to drive the four `D1..D4` LCD display keys. No USB device descriptor is embedded inside the Numpad application image itself.
