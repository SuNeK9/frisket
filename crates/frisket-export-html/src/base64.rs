//! Pure Base64 encoder (RFC 4648) for embedding 3x PNG figures in calibrated HTML workbenches.

use crate::gdocs_runs::{heading_font, mono_font};

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Encode raw bytes as standard Base64 without line breaks.
#[must_use]
pub(crate) fn encode_base64(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let (chunks, rem) = input.as_chunks::<3>();
    for chunk in chunks {
        let n = (u32::from(chunk[0]) << 16) | (u32::from(chunk[1]) << 8) | u32::from(chunk[2]);
        out.push(ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(ALPHABET[((n >> 12) & 63) as usize] as char);
        out.push(ALPHABET[((n >> 6) & 63) as usize] as char);
        out.push(ALPHABET[(n & 63) as usize] as char);
    }
    if rem.len() == 1 {
        let n = u32::from(rem[0]) << 16;
        out.push(ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(ALPHABET[((n >> 12) & 63) as usize] as char);
        out.push('=');
        out.push('=');
    } else if rem.len() == 2 {
        let n = (u32::from(rem[0]) << 16) | (u32::from(rem[1]) << 8);
        out.push(ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(ALPHABET[((n >> 12) & 63) as usize] as char);
        out.push(ALPHABET[((n >> 6) & 63) as usize] as char);
        out.push('=');
    }
    out
}

/// Read `(width, height)` in pixels from a PNG IHDR header (returns `None` on invalid bytes).
fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    (w > 0 && h > 0).then_some((w, h))
}

/// Render a Google-Docs-compatible figure (`<p><img></p>` + styled caption `<p>`) embedding
/// calibrated 3x PNG bytes at exact printable CSS pixel dimensions (`<= 624px = 6.5 in`).
pub(crate) fn render_figure_html(
    number: &str,
    src: &str,
    caption: &str,
    frame: frisket_model::layout::FigureFrame,
    kit: &frisket_model::layout::KitSpec,
    assets: &frisket_model::layout::AssetMap,
    out: &mut String,
) {
    let hf = heading_font(kit);
    let mf = mono_font(kit);
    let border = match frame {
        frisket_model::layout::FigureFrame::Hairline | frisket_model::layout::FigureFrame::Mat => {
            format!("border:0.75pt solid {};", kit.palette.rule_hex)
        }
        frisket_model::layout::FigureFrame::None => String::new(),
    };
    out.push_str("<p dir=\"ltr\" style=\"margin-top:10pt;margin-bottom:4pt;text-align:center;\">");
    if let Some(png_bytes) = assets.pngs.get(src) {
        let b64 = encode_base64(png_bytes);
        let max_px = ((((kit.page.width_sub - 2 * kit.page.margin_x_sub).max(1) as u64) * 96)
            / (u64::from(frisket_kernel::SUB_PER_PT as u32) * 72))
            .clamp(480, 1120) as u32;
        let dims = png_dimensions(png_bytes).map_or_else(String::new, |(pw, ph)| {
            // Assets are rendered at 3x scale; clamp display width to active printable measure (624px Letter, 816px Pageless).
            let mut dw = (pw / 3).max(120);
            let mut dh = (ph / 3).max(60);
            if dw > max_px {
                dh = (dh * max_px / dw).max(40);
                dw = max_px;
            }
            format!(" width=\"{dw}\" height=\"{dh}\"")
        });
        out.push_str(&format!(
            "<img src=\"data:image/png;base64,{b64}\" alt=\"{}\"{dims} style=\"max-width:100%;height:auto;{border}\">",
            escape_attr(caption)
        ));
    } else {
        out.push_str(&format!(
            "<span style=\"font-family:{mf};font-size:9pt;color:{};background-color:{};\">[Figure: {}]</span>",
            kit.palette.muted_hex,
            kit.palette.surface_hex,
            escape_attr(src)
        ));
    }
    out.push_str("</p>");
    if !caption.is_empty() {
        out.push_str(&format!(
            "<p dir=\"ltr\" style=\"margin-top:0pt;margin-bottom:14pt;text-align:center;\"><span style=\"font-family:{hf};font-size:9pt;font-weight:600;color:{};background-color:transparent;\">{}:&#160;</span><span style=\"font-family:{hf};font-size:9pt;font-style:italic;color:{};background-color:transparent;\">{}</span></p>",
            kit.palette.muted_hex,
            escape_attr(number),
            kit.palette.muted_hex,
            escape_attr(caption)
        ));
    }
}

fn escape_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
