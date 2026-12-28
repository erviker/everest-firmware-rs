//! Offline read-only CLI tool for Mountain Everest Max firmware containers.
//!
//! Intentionally performs zero USB or live hardware operations.

mod sha256;

use std::env;
use std::fs;
use std::process::ExitCode;

use everest_protocol::flash_map::FLASH_REGIONS;
use everest_protocol::solidyear::{
    parse_bundle_directory, unscramble_in_place, verify_crc, ContainerFooter,
};

fn print_usage() {
    eprintln!("everest-fw-tool - Offline Mountain Everest Max firmware analyzer");
    eprintln!("Usage:");
    eprintln!("  everest-fw-tool inspect <file>");
    eprintln!("  everest-fw-tool unscramble <input> <output>");
    eprintln!("  everest-fw-tool flash-map");
}

fn cmd_inspect(path: &str) -> Result<(), String> {
    let data = fs::read(path).map_err(|e| format!("failed to read {path}: {e}"))?;
    println!("File: {path}");
    println!("Size: {} bytes (0x{:x})", data.len(), data.len());
    println!("SHA-256: {}", sha256::hex_digest(&data));

    match verify_crc(&data) {
        Ok(ContainerFooter::SolidyearCrc {
            payload_end,
            metadata_len,
            crc16_xmodem,
        }) => {
            println!("Container: .solidyearCRC (CRC valid)");
            println!("  payload_end:  0x{payload_end:x}");
            println!("  metadata_len: {metadata_len} bytes");
            println!("  crc16_xmodem: 0x{crc16_xmodem:04x}");
        }
        Ok(ContainerFooter::Solidyear {
            payload_end,
            metadata_len,
        }) => {
            println!("Container: .solidyear");
            println!("  payload_end:  0x{payload_end:x}");
            println!("  metadata_len: {metadata_len} bytes");
        }
        Err(err) => {
            println!("Container footer: {err:?}");
        }
    }

    if let Ok(images) = parse_bundle_directory(&data) {
        println!("\nBundle images:");
        for img in images {
            let slice = &data[img.offset..img.offset + img.length];
            println!(
                "  {:<8} offset=0x{:05x} len={:>6} (0x{:05x}) ver=0x{:02x} sha256={}",
                img.role.as_str(),
                img.offset,
                img.length,
                img.length,
                img.version_bcd,
                sha256::hex_digest(slice),
            );
        }
    }

    Ok(())
}

fn cmd_unscramble(in_path: &str, out_path: &str) -> Result<(), String> {
    let mut data = fs::read(in_path).map_err(|e| format!("failed to read {in_path}: {e}"))?;
    unscramble_in_place(&mut data);
    fs::write(out_path, &data).map_err(|e| format!("failed to write {out_path}: {e}"))?;
    println!(
        "Unscrambled {} bytes -> {out_path} (sha256={})",
        data.len(),
        sha256::hex_digest(&data)
    );
    Ok(())
}

fn cmd_flash_map() {
    println!("Media Dock External SPI NOR Flash Asset Map (mmdock_v24)");
    println!(
        "{:<22} {:<10} {:<10} {:<12} Notes",
        "Region", "Address", "Size", "Dimensions"
    );
    println!("{}", "-".repeat(90));
    for r in FLASH_REGIONS {
        println!(
            "{:<22} 0x{:06x}   0x{:06x}   {:<12} {}",
            r.name, r.address, r.size_bytes, r.dimensions, r.notes
        );
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        return ExitCode::from(2);
    }

    let result = match args[1].as_str() {
        "inspect" if args.len() == 3 => cmd_inspect(&args[2]),
        "unscramble" if args.len() == 4 => cmd_unscramble(&args[2], &args[3]),
        "flash-map" if args.len() == 2 => {
            cmd_flash_map();
            Ok(())
        }
        _ => {
            print_usage();
            return ExitCode::from(2);
        }
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}
