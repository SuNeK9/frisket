//! Pure-Rust deterministic ZIP archive writer (Store/Deflate, fixed DOS timestamp, IEEE CRC-32).

use std::io::Write;

use flate2::Compression;
use flate2::write::DeflateEncoder;

/// One archived entry with deterministic path and raw payload.
struct Entry {
    name: String,
    crc32: u32,
    compressed: Vec<u8>,
    uncompressed_len: u32,
    method: u16,
    local_offset: u32,
}

/// Deterministic ZIP builder producing byte-identical `.pptx` archives across runs.
#[derive(Default)]
pub(crate) struct ZipBuilder {
    entries: Vec<(String, Vec<u8>, bool)>,
}

impl ZipBuilder {
    pub(crate) fn add_deflated(&mut self, path: impl Into<String>, data: Vec<u8>) {
        self.entries.push((path.into(), data, true));
    }

    pub(crate) fn add_stored(&mut self, path: impl Into<String>, data: Vec<u8>) {
        self.entries.push((path.into(), data, false));
    }

    #[must_use]
    pub(crate) fn finish(mut self) -> Vec<u8> {
        self.entries.sort_by(|a, b| a.0.cmp(&b.0));
        let mut out = Vec::new();
        let mut written = Vec::with_capacity(self.entries.len());

        for (name, data, deflate) in self.entries {
            let crc = crc32(&data);
            let uncompressed_len = data.len() as u32;
            let (method, payload) = if deflate {
                (8u16, deflate_raw(&data))
            } else {
                (0u16, data)
            };
            let local_offset = out.len() as u32;
            write_local_header(
                &mut out,
                &name,
                method,
                crc,
                payload.len() as u32,
                uncompressed_len,
            );
            out.extend_from_slice(&payload);
            written.push(Entry {
                name,
                crc32: crc,
                compressed: payload,
                uncompressed_len,
                method,
                local_offset,
            });
        }

        let cd_offset = out.len() as u32;
        for entry in &written {
            write_central_header(&mut out, entry);
        }
        let cd_size = (out.len() as u32).saturating_sub(cd_offset);
        write_eocd(&mut out, written.len() as u16, cd_size, cd_offset);
        out
    }
}

fn deflate_raw(data: &[u8]) -> Vec<u8> {
    let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
    let _ = enc.write_all(data);
    enc.finish().unwrap_or_else(|_| data.to_vec())
}

fn write_local_header(
    out: &mut Vec<u8>,
    name: &str,
    method: u16,
    crc: u32,
    comp_len: u32,
    uncomp_len: u32,
) {
    out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
    out.extend_from_slice(&20u16.to_le_bytes()); // version needed
    out.extend_from_slice(&0u16.to_le_bytes()); // flags
    out.extend_from_slice(&method.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // fixed DOS time
    out.extend_from_slice(&0x0021u16.to_le_bytes()); // fixed DOS date 1980-01-01
    out.extend_from_slice(&crc.to_le_bytes());
    out.extend_from_slice(&comp_len.to_le_bytes());
    out.extend_from_slice(&uncomp_len.to_le_bytes());
    out.extend_from_slice(&(name.len() as u16).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // extra len
    out.extend_from_slice(name.as_bytes());
}

fn write_central_header(out: &mut Vec<u8>, e: &Entry) {
    out.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
    out.extend_from_slice(&20u16.to_le_bytes()); // version made by
    out.extend_from_slice(&20u16.to_le_bytes()); // version needed
    out.extend_from_slice(&0u16.to_le_bytes()); // flags
    out.extend_from_slice(&e.method.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0x0021u16.to_le_bytes());
    out.extend_from_slice(&e.crc32.to_le_bytes());
    out.extend_from_slice(&(e.compressed.len() as u32).to_le_bytes());
    out.extend_from_slice(&e.uncompressed_len.to_le_bytes());
    out.extend_from_slice(&(e.name.len() as u16).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // extra len
    out.extend_from_slice(&0u16.to_le_bytes()); // comment len
    out.extend_from_slice(&0u16.to_le_bytes()); // disk start
    out.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
    out.extend_from_slice(&0u32.to_le_bytes()); // external attrs
    out.extend_from_slice(&e.local_offset.to_le_bytes());
    out.extend_from_slice(e.name.as_bytes());
}

fn write_eocd(out: &mut Vec<u8>, count: u16, cd_size: u32, cd_offset: u32) {
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}
