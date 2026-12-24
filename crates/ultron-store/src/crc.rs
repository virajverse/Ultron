//! Pure IEEE Castagnoli CRC-32C checksum (polynomial `0x82F63B78`, zero external crates).
//!
//! Uses a compile-time generated 256-entry lookup table for fast deterministic framing
//! checks on WAL headers, WAL records, and snapshot headers.

const CRC32C_POLY_REFLECTED: u32 = 0x82F6_3B78;

const fn build_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i = 0usize;
    while i < 256 {
        let mut crc = i as u32;
        let mut bit = 0;
        while bit < 8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ CRC32C_POLY_REFLECTED;
            } else {
                crc >>= 1;
            }
            bit += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
}

const CRC32C_TABLE: [u32; 256] = build_table();

/// Computes Castagnoli CRC-32C over `data` (standard vector: `crc32c(b"123456789") == 0xE3069283`).
pub fn crc32c(data: &[u8]) -> u32 {
    crc32c_update(0, data)
}

/// Incrementally updates a Castagnoli CRC-32C accumulator over `data`.
pub fn crc32c_update(current_crc: u32, data: &[u8]) -> u32 {
    let mut crc = !current_crc;
    for &byte in data {
        let idx = ((crc ^ (byte as u32)) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32C_TABLE[idx];
    }
    !crc
}
