# everest-firmware-rs

Clean room open source Rust workspace for the **Mountain Everest Max** keyboard hardware, covering the **Holtek HT32F52352** TKL and Media Dock MCUs, the **ST7789V** 240x204 RGB565 display, the external SPI NOR flash layout, the inter-MCU SPI protocol, and offline `.solidyear` container inspection.

No proprietary Mountain binaries, firmware images, DLLs, or disassembly dumps are included in this repository.

## Workspace Layout

- `crates/everest-protocol` (`#![no_std]`, zero dependencies): `.solidyear` / `.solidyearCRC` unscrambling and CRC-16/XMODEM, `BIN/140/1033` bundle directory parsing, HID and `AA 55` opcode constants, TKL `SPI0` to Media Dock `SPI1` state codec (including the 20 byte `SetEQInfo` visualizer buffer), and verified Media Dock external SPI flash asset map
- `crates/everest-hal` (`#![no_std]`, zero dependencies): HT32F52352 register map and GPIO pin constants, `SpiBus` and `OutputPin` traits, Sitronix **ST7789V** 240x204 RGB565 driver (with live accent chroma substitution and 5 band EQ bar renderer), and JEDEC SPI NOR flash driver
- `tools/everest-fw-tool` (host CLI, zero external dependencies): Offline read only firmware bundle inspector (`inspect`), standalone container unscrambler (`unscramble`), and asset map printer (`flash-map`) with pure Rust SHA-256 digests
- `firmware/mmdock` (excluded from host workspace): Bare metal Cortex-M0+ (`thumbv6m-none-eabi`) Media Dock firmware skeleton linked at `0x00003C00` (112 KB flash, 16 KB SRAM) preserving the 15 KB IAP bootloader region
- `firmware/tkl` (excluded from host workspace): Bare metal Cortex-M0+ (`thumbv6m-none-eabi`) TKL firmware skeleton linked at `0x00003C00` (112 KB flash, 16 KB SRAM)

## Safety

This repository does **not** perform live USB firmware flashing, IAP handoffs, or destructive flash writes. Always read [docs/SAFETY.md](docs/SAFETY.md) before experimenting with custom MCU firmware on physical hardware.

## Documentation

- [docs/HARDWARE.md](docs/HARDWARE.md): MCU specs, memory maps, USB descriptors, ST7789V wiring, and Numpad co-processor notes
- [docs/PROTOCOL.md](docs/PROTOCOL.md): `AA 55`, TKL `0x11..0x1D`, inter-MCU SPI, and `SetEQInfo` findings
- [docs/FLASH_MAP.md](docs/FLASH_MAP.md): External SPI NOR flash asset layout and JEDEC opcodes
- [docs/SAFETY.md](docs/SAFETY.md): Bootloader boundaries, SWD recovery considerations, and bricking risks

## Host Verification

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p everest-fw-tool -- flash-map
cargo run -p everest-fw-tool -- inspect path/to/BIN_140_1033.bin
```

## Embedded Build (`firmware/mmdock` and `firmware/tkl`)

The bare metal crates target `thumbv6m-none-eabi` and depend on `cortex-m`, `cortex-m-rt`, and `panic-halt`. With `rustup target add thumbv6m-none-eabi` installed and network access for crates.io:

```bash
cd firmware/mmdock && cargo build --release
```

## Related Project

For the native Linux desktop companion app, daemon, and CLI, see `everest-basecamp-linux`.

## License

Copyright (c) 2026 Jørgen Erviksæter

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option (`MIT OR Apache-2.0`).
