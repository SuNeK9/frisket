//! PNG decoding (alpha-composited onto white paper) and zlib stream compression for PDF.

use std::io::Write;

use flate2::Compression;
use flate2::write::ZlibEncoder;

pub(crate) struct DecodedImage {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgb_compressed: Vec<u8>,
}

pub(crate) fn decode_png_rgb(raw: &[u8]) -> Option<DecodedImage> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(raw));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let bpp = color_bpp(info.color_type);
    let mut rgb = Vec::with_capacity((info.width as usize) * (info.height as usize) * 3);
    for y in 0..info.height as usize {
        for x in 0..info.width as usize {
            let off = y * info.line_size + x * bpp;
            push_rgb_pixel(info.color_type, &buf[off..], &mut rgb);
        }
    }
    Some(DecodedImage {
        width: info.width,
        height: info.height,
        rgb_compressed: zlib_compress(&rgb),
    })
}

fn color_bpp(ct: png::ColorType) -> usize {
    match ct {
        png::ColorType::Grayscale | png::ColorType::Indexed => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
    }
}

fn push_rgb_pixel(ct: png::ColorType, px: &[u8], rgb: &mut Vec<u8>) {
    match ct {
        png::ColorType::Rgb if px.len() >= 3 => rgb.extend_from_slice(&px[..3]),
        png::ColorType::Rgba if px.len() >= 4 => {
            let a = u16::from(px[3]);
            let inv = 255 - a;
            for &ch in &px[..3] {
                rgb.push(((u16::from(ch) * a + 255 * inv) / 255) as u8);
            }
        }
        png::ColorType::GrayscaleAlpha if px.len() >= 2 => {
            let a = u16::from(px[1]);
            let v = ((u16::from(px[0]) * a + 255 * (255 - a)) / 255) as u8;
            rgb.extend_from_slice(&[v, v, v]);
        }
        _ if !px.is_empty() => rgb.extend_from_slice(&[px[0], px[0], px[0]]),
        _ => rgb.extend_from_slice(&[255, 255, 255]),
    }
}

pub(crate) fn zlib_compress(data: &[u8]) -> Vec<u8> {
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
    let _ = enc.write_all(data);
    enc.finish().unwrap_or_else(|_| data.to_vec())
}
