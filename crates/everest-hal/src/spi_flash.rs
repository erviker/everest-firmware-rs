//! JEDEC SPI NOR flash driver matching the opcodes observed in `mmdock_v24.bin`.

use crate::ht32f52352::{OutputPin, SpiBus};

/// Standard JEDEC SPI NOR opcodes verified in `mmdock_v24.bin`.
pub mod opcode {
    /// Page Program (`0x0AC02`).
    pub const PAGE_PROGRAM: u8 = 0x02;
    /// Read Data (`0x07FBE`).
    pub const READ_DATA: u8 = 0x03;
    /// Write Enable (`0x0ABA2`).
    pub const WRITE_ENABLE: u8 = 0x06;
    /// Enable Write Status Register (`0x0ABCE`).
    pub const ENABLE_WRITE_STATUS: u8 = 0x50;
    /// Read Manufacturer / Device ID (`0x07FFE`).
    pub const READ_ID: u8 = 0x90;
    /// 64 KB Block Erase (`0x04DCC`).
    pub const BLOCK_ERASE_64K: u8 = 0xD8;
}

/// Generic `no_std` JEDEC SPI NOR flash wrapper over `SPI0` + CS `PA7`.
pub struct SpiFlash<SPI, CS> {
    spi: SPI,
    cs: CS,
}

impl<SPI, CS, E> SpiFlash<SPI, CS>
where
    SPI: SpiBus<Error = E>,
    CS: OutputPin<Error = E>,
{
    pub const fn new(spi: SPI, cs: CS) -> Self {
        Self { spi, cs }
    }

    pub fn release(self) -> (SPI, CS) {
        (self.spi, self.cs)
    }

    /// Issue opcode `0x90` and read `[manufacturer_id, device_id]`.
    pub fn read_id(&mut self) -> Result<[u8; 2], E> {
        let cmd = [opcode::READ_ID, 0x00, 0x00, 0x00];
        let mut rx = [0u8; 2];
        self.cs.set_low()?;
        let res = self
            .spi
            .write(&cmd)
            .and_then(|_| self.spi.transfer(&[0x00, 0x00], &mut rx));
        self.cs.set_high()?;
        res?;
        Ok(rx)
    }

    /// Read bytes starting at a 24 bit SPI flash address (`0x03`).
    pub fn read(&mut self, addr: u32, out: &mut [u8]) -> Result<(), E> {
        let header = [
            opcode::READ_DATA,
            ((addr >> 16) & 0xFF) as u8,
            ((addr >> 8) & 0xFF) as u8,
            (addr & 0xFF) as u8,
        ];
        self.cs.set_low()?;
        let mut res = self.spi.write(&header);
        if res.is_ok() {
            for slot in out.iter_mut() {
                let mut rx = [0u8; 1];
                if let Err(err) = self.spi.transfer(&[0x00], &mut rx) {
                    res = Err(err);
                    break;
                }
                *slot = rx[0];
            }
        }
        let _ = self.cs.set_high();
        res
    }

    /// Send Write Enable (`0x06`).
    pub fn write_enable(&mut self) -> Result<(), E> {
        self.cs.set_low()?;
        let res = self.spi.write(&[opcode::WRITE_ENABLE]);
        self.cs.set_high()?;
        res
    }

    /// Send Enable Write Status Register (`0x50`).
    pub fn enable_write_status(&mut self) -> Result<(), E> {
        self.cs.set_low()?;
        let res = self.spi.write(&[opcode::ENABLE_WRITE_STATUS]);
        self.cs.set_high()?;
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern crate std;
    use std::vec;
    use std::vec::Vec;

    struct MockSpi {
        tx_log: Vec<u8>,
        rx_data: Vec<u8>,
    }

    impl SpiBus for MockSpi {
        type Error = ();

        fn write(&mut self, data: &[u8]) -> Result<(), ()> {
            self.tx_log.extend_from_slice(data);
            Ok(())
        }

        fn transfer(&mut self, tx: &[u8], rx: &mut [u8]) -> Result<(), ()> {
            self.tx_log.extend_from_slice(tx);
            for slot in rx.iter_mut() {
                *slot = if self.rx_data.is_empty() {
                    0
                } else {
                    self.rx_data.remove(0)
                };
            }
            Ok(())
        }
    }

    struct MockPin {
        high: bool,
    }

    impl OutputPin for MockPin {
        type Error = ();

        fn set_low(&mut self) -> Result<(), ()> {
            self.high = false;
            Ok(())
        }

        fn set_high(&mut self) -> Result<(), ()> {
            self.high = true;
            Ok(())
        }
    }

    #[test]
    fn read_id_and_read_emit_exact_jedec_headers() {
        let spi = MockSpi {
            tx_log: vec![],
            rx_data: vec![0xEF, 0x16, 0xDE, 0xAD, 0xBE, 0xEF],
        };
        let cs = MockPin { high: true };
        let mut flash = SpiFlash::new(spi, cs);
        let id = flash.read_id().unwrap();
        assert_eq!(id, [0xEF, 0x16]);

        let mut buf = [0u8; 4];
        flash.read(0x58E000, &mut buf).unwrap();
        assert_eq!(buf, [0xDE, 0xAD, 0xBE, 0xEF]);

        let (spi, cs) = flash.release();
        assert!(cs.high);
        assert_eq!(&spi.tx_log[..4], &[0x90, 0x00, 0x00, 0x00]);
        assert_eq!(&spi.tx_log[6..10], &[0x03, 0x58, 0xE0, 0x00]);
    }
}
