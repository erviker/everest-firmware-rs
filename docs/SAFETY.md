# Safety & Bricking Risks

> [!WARNING]
> This project does **not** ship a live USB flasher, and you should never flash experimental firmware to your only Mountain Everest Max or Media Dock without hardware recovery.

## Bootloader Boundaries

Both HT32F52352 MCUs reserve `0x00000..0x03BFF` (15 KB) for the factory IAP bootloader. The bootloader is **not** included in the public firmware updater package, so its verification logic and hardware recovery button behavior remain unverified.

## Risk Summary

- **External SPI flash asset reskinning (Medium risk)**: Always read and back up the full external SPI flash first, respect 64 KB (`0xD8`) block erase boundaries, and preserve the `0xF664` accent chroma key where dynamic recoloring is expected.
- **Custom HT32F52352 Media Dock firmware (High risk)**: Flashing code that fails before USB/HID initialization can render the dock unreachable over USB. MCU readout/debug protection may also be enabled, preventing bootloader backup over SWD. Only attempt custom firmware flashing on spare hardware with physical SWD access.
- **TKL keyboard firmware (Very high risk)**: Stock `tkl_v57.bin` leaves only `2,320` bytes of flash free and manages the USB host bridge, key matrix, and sub-device power/reset logic.

## Offline Design

`everest-fw-tool` is intentionally strictly offline and read only. It opens local files only and never communicates with USB or `hidraw` devices.
