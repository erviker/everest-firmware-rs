# Firmware Protocol & Container Notes

## Container Formats

### Standalone `.solidyear` / `.solidyearCRC`

1. Swap `buf[i]` and `buf[i + 4]` stepping by 5 while `i + 4 < n`.
2. Swap `buf[i]` and `buf[i + 1]` stepping by 2 while `i + 1 < n`.
3. Transform each byte `x` to `(((x - 7) << 4) + (x >> 4)) & 0xFF`.

The `.solidyearCRC\0` footer is preceded by a little endian CRC-16/XMODEM (`poly = 0x1021`, `init = 0x0000`) and a 4 byte metadata length.

### Multi-Image Bundle (`BIN/140/1033`)

The updater bundle is already unscrambled and ends with `.solidyear\0\0`. Directory entries reside at `0x48B48` (TKL), `0x48B7C` (Media Dock), and `0x48BB0` (Numpad).

## `AA 55` Feature Reports

| Opcode | Target | Purpose |
| :--- | :--- | :--- |
| `0x10` | TKL, Dock | SPI flash transfer setup (24 bit address, 16 bit length/checksum) |
| `0x11` | TKL, Dock | Maintenance unlock and config page (`0x1FC00`) erase |
| `0x12` | TKL, Dock | Exit / reset maintenance mode |
| `0x13` | TKL, Dock | Bootloader handoff (`sub = 0x02` erases app valid page `0x03800`) |
| `0x18` | TKL, Dock | Diagnostic mode / GPIO control (`PB4`, `PC1`, `PC2` on dock) |
| `0x21` | TKL | Select active sub-device target (`0..4`) |
| `0x22` | TKL | Query target status |
| `0x7F` | TKL, Dock | Delayed soft reset (`0x012C` tick countdown) |
| `0x80` | TKL, Dock | Device and bootloader info query |

## `SetEQInfo` (`0x11 0x82`) Finding

TKL copies 21 bytes into RAM `0x20002943` and forwards bytes `0..19` over `SPI1` as opcodes `0xE0..0xF3` (plus byte `20` as `0xF4`). Media Dock writes bytes `0..19` into SRAM `0x20000960..0x20000973` and drops `0xF4`, **but no display routine in stock `v24` ever reads that buffer**. Custom Media Dock firmware can read those 20 bytes directly to drive a live 5 band audio visualizer.

## Inter-MCU `SPI1` Opcodes (TKL to Media Dock)

- `0x51..0x55`: PC Info metrics (CPU, GPU, Disk, Net, RAM)
- `0x60..0x63`: APM counter (clamped to `999`)
- `0xC0..0xC4`: Menu flags, dynamic RGB565 accent color, and display status
- `0xE0..0xF3`: `SetEQInfo` payload bytes `0..19`
- `0xF8..0xFD`: Date/time sync and clock flags

Media Dock notifies TKL on `0x80` (profile change), `0x81` (lighting effect change), and `0x82` (keyboard brightness change).
