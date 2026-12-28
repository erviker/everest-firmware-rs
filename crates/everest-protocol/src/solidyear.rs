//! Solidyear firmware container unscrambling, CRC-16/XMODEM, and bundle directory parsing.

/// Magic footer for standalone CRC-protected firmware images (14 bytes incl. NUL).
pub const MAGIC_SOLIDYEAR_CRC: &[u8] = b".solidyearCRC\0";

/// Magic footer for unscrambled firmware bundles (11 bytes incl. NUL).
pub const MAGIC_SOLIDYEAR: &[u8] = b".solidyear\0";

/// Trailing magic inside `BIN/140/1033` (12 bytes incl. double NUL).
pub const MAGIC_SOLIDYEAR_BUNDLE: &[u8] = b".solidyear\0\0";

/// Directory entry offsets inside the `Mountain_Everest_57.24.20` `BIN/140/1033` resource.
pub const BUNDLE_DIR_TKL_OFFSET: usize = 0x48B48;
pub const BUNDLE_DIR_MMDOCK_OFFSET: usize = 0x48B7C;
pub const BUNDLE_DIR_NUMPAD_OFFSET: usize = 0x48BB0;

/// Known payload gap between Numpad (`0x00000..0x1F114`) and Media Dock (`0x1F514..0x2C800`).
pub const BUNDLE_NUMPAD_GAP: usize = 0x400;

/// Identifier for one sub-device firmware image inside a multi-image bundle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageRole {
    Numpad,
    MediaDock,
    TklKeyboard,
}

impl ImageRole {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Numpad => "numpad",
            Self::MediaDock => "mmdock",
            Self::TklKeyboard => "tkl",
        }
    }
}

/// Metadata parsed from a bundle directory record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BundleImage {
    pub role: ImageRole,
    pub offset: usize,
    pub length: usize,
    pub version_bcd: u8,
}

/// Footer information detected at the end of a Solidyear file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerFooter {
    SolidyearCrc {
        payload_end: usize,
        metadata_len: u32,
        crc16_xmodem: u16,
    },
    Solidyear {
        payload_end: usize,
        metadata_len: u32,
    },
}

/// Error returned while inspecting or validating a container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerError {
    TooShort,
    UnknownFooter,
    CrcMismatch { expected: u16, actual: u16 },
    InvalidDirectory,
}

/// Compute CRC-16/XMODEM (`poly = 0x1021`, `init = 0x0000`, non-reflected).
pub fn crc16_xmodem(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for &byte in data {
        crc ^= (byte as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

/// Unscramble a standalone Solidyear firmware buffer in place.
///
/// Reverses the three step byte transform observed in `SDKDLL.dll`:
/// 1. Swap `buf[i]` and `buf[i + 4]` stepping by 5 while `i + 4 < n`
/// 2. Swap `buf[i]` and `buf[i + 1]` stepping by 2 while `i + 1 < n`
/// 3. Map each byte `x` to `(((x - 7) << 4) + (x >> 4)) & 0xFF`
pub fn unscramble_in_place(buf: &mut [u8]) {
    let n = buf.len();
    let mut i = 0;
    while i + 4 < n {
        buf.swap(i, i + 4);
        i += 5;
    }

    let mut j = 0;
    while j + 1 < n {
        buf.swap(j, j + 1);
        j += 2;
    }

    for byte in buf.iter_mut() {
        let x = *byte;
        *byte = (x.wrapping_sub(7) << 4).wrapping_add(x >> 4);
    }
}

/// Inverse of [`unscramble_in_place`] (used for roundtrip tests).
pub fn scramble_in_place(buf: &mut [u8]) {
    for byte in buf.iter_mut() {
        let y = *byte;
        let x = y.rotate_right(4);
        *byte = x.wrapping_add(7);
    }

    let n = buf.len();
    let mut j = 0;
    while j + 1 < n {
        buf.swap(j, j + 1);
        j += 2;
    }

    let mut i = 0;
    while i + 4 < n {
        buf.swap(i, i + 4);
        i += 5;
    }
}

/// Inspect the footer of a standalone `.solidyear` or `.solidyearCRC` file.
pub fn parse_footer(buf: &[u8]) -> Result<ContainerFooter, ContainerError> {
    if buf.ends_with(MAGIC_SOLIDYEAR_CRC) {
        let tail = MAGIC_SOLIDYEAR_CRC.len() + 2 + 4;
        if buf.len() < tail {
            return Err(ContainerError::TooShort);
        }
        let crc_off = buf.len() - MAGIC_SOLIDYEAR_CRC.len() - 2;
        let mlen_off = crc_off - 4;
        let crc16_xmodem = u16::from_le_bytes([buf[crc_off], buf[crc_off + 1]]);
        let metadata_len = u32::from_le_bytes([
            buf[mlen_off],
            buf[mlen_off + 1],
            buf[mlen_off + 2],
            buf[mlen_off + 3],
        ]);
        return Ok(ContainerFooter::SolidyearCrc {
            payload_end: mlen_off,
            metadata_len,
            crc16_xmodem,
        });
    }

    if buf.ends_with(MAGIC_SOLIDYEAR_BUNDLE) {
        let tail = MAGIC_SOLIDYEAR_BUNDLE.len() + 4;
        if buf.len() < tail {
            return Err(ContainerError::TooShort);
        }
        let mlen_off = buf.len() - MAGIC_SOLIDYEAR_BUNDLE.len() - 4;
        let metadata_len = u32::from_le_bytes([
            buf[mlen_off],
            buf[mlen_off + 1],
            buf[mlen_off + 2],
            buf[mlen_off + 3],
        ]);
        return Ok(ContainerFooter::Solidyear {
            payload_end: mlen_off,
            metadata_len,
        });
    }

    if buf.ends_with(MAGIC_SOLIDYEAR) {
        let tail = MAGIC_SOLIDYEAR.len() + 4;
        if buf.len() < tail {
            return Err(ContainerError::TooShort);
        }
        let mlen_off = buf.len() - MAGIC_SOLIDYEAR.len() - 4;
        let metadata_len = u32::from_le_bytes([
            buf[mlen_off],
            buf[mlen_off + 1],
            buf[mlen_off + 2],
            buf[mlen_off + 3],
        ]);
        return Ok(ContainerFooter::Solidyear {
            payload_end: mlen_off,
            metadata_len,
        });
    }

    Err(ContainerError::UnknownFooter)
}

/// Validate the CRC-16/XMODEM checksum if the container carries a `.solidyearCRC` footer.
pub fn verify_crc(buf: &[u8]) -> Result<ContainerFooter, ContainerError> {
    let footer = parse_footer(buf)?;
    if let ContainerFooter::SolidyearCrc {
        crc16_xmodem: expected,
        ..
    } = footer
    {
        let crc_off = buf.len() - MAGIC_SOLIDYEAR_CRC.len() - 2;
        let actual = crc16_xmodem(&buf[..crc_off]);
        if actual != expected {
            return Err(ContainerError::CrcMismatch { expected, actual });
        }
    }
    Ok(footer)
}

fn read_u32_le(buf: &[u8], off: usize) -> Result<u32, ContainerError> {
    if off + 4 > buf.len() {
        return Err(ContainerError::InvalidDirectory);
    }
    Ok(u32::from_le_bytes([
        buf[off],
        buf[off + 1],
        buf[off + 2],
        buf[off + 3],
    ]))
}

/// Parse the 3 firmware image descriptors inside an unscrambled `BIN/140/1033` bundle.
pub fn parse_bundle_directory(buf: &[u8]) -> Result<[BundleImage; 3], ContainerError> {
    if !buf.ends_with(MAGIC_SOLIDYEAR_BUNDLE) || buf.len() < 0x48C64 {
        return Err(ContainerError::InvalidDirectory);
    }

    let tkl_len = read_u32_le(buf, BUNDLE_DIR_TKL_OFFSET)? as usize;
    let tkl_ver = read_u32_le(buf, BUNDLE_DIR_TKL_OFFSET + 8)? as u8;

    let dock_len = read_u32_le(buf, BUNDLE_DIR_MMDOCK_OFFSET)? as usize;
    let dock_ver = read_u32_le(buf, BUNDLE_DIR_MMDOCK_OFFSET + 8)? as u8;

    let numpad_len = read_u32_le(buf, BUNDLE_DIR_NUMPAD_OFFSET)? as usize;
    let numpad_ver = read_u32_le(buf, BUNDLE_DIR_NUMPAD_OFFSET + 8)? as u8;

    let numpad_off = 0usize;
    let dock_off = numpad_off
        .checked_add(numpad_len)
        .and_then(|v| v.checked_add(BUNDLE_NUMPAD_GAP))
        .ok_or(ContainerError::InvalidDirectory)?;
    let tkl_off = dock_off
        .checked_add(dock_len)
        .ok_or(ContainerError::InvalidDirectory)?;
    let tkl_end = tkl_off
        .checked_add(tkl_len)
        .ok_or(ContainerError::InvalidDirectory)?;

    if tkl_end > BUNDLE_DIR_TKL_OFFSET {
        return Err(ContainerError::InvalidDirectory);
    }

    Ok([
        BundleImage {
            role: ImageRole::Numpad,
            offset: numpad_off,
            length: numpad_len,
            version_bcd: numpad_ver,
        },
        BundleImage {
            role: ImageRole::MediaDock,
            offset: dock_off,
            length: dock_len,
            version_bcd: dock_ver,
        },
        BundleImage {
            role: ImageRole::TklKeyboard,
            offset: tkl_off,
            length: tkl_len,
            version_bcd: tkl_ver,
        },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc16_xmodem_known_vector() {
        assert_eq!(crc16_xmodem(b"123456789"), 0x31C3);
    }

    #[test]
    fn scramble_unscramble_roundtrip() {
        let original = *b"MountainEverestMaxHT32F52352!";
        let mut buf = original;
        scramble_in_place(&mut buf);
        assert_ne!(buf, original);
        unscramble_in_place(&mut buf);
        assert_eq!(buf, original);
    }

    #[test]
    fn parse_and_verify_solidyear_crc_footer() {
        let mut buf = [0u8; 32];
        buf[..8].copy_from_slice(b"PAYLOAD!");
        buf[8..12].copy_from_slice(&4u32.to_le_bytes());
        let crc = crc16_xmodem(&buf[..12]);
        buf[12..14].copy_from_slice(&crc.to_le_bytes());
        buf[14..28].copy_from_slice(MAGIC_SOLIDYEAR_CRC);
        let slice = &buf[..28];
        let footer = verify_crc(slice).unwrap();
        assert_eq!(
            footer,
            ContainerFooter::SolidyearCrc {
                payload_end: 8,
                metadata_len: 4,
                crc16_xmodem: crc,
            }
        );

        let mut bad = [0u8; 28];
        bad.copy_from_slice(slice);
        bad[0] ^= 0x01;
        assert!(matches!(
            verify_crc(&bad),
            Err(ContainerError::CrcMismatch { .. })
        ));
    }
}
