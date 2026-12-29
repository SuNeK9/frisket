//! Pure Base64 encoder (RFC 4648) for embedding 3x PNG figures in calibrated HTML workbenches.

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

/// Render an HTML `<figure>` embedding inline base64 PNG bytes when present in `assets`.
pub(crate) fn render_figure_html(
    number: &str,
    src: &str,
    caption: &str,
    frame: frisket_model::layout::FigureFrame,
    kit: &frisket_model::layout::KitSpec,
    assets: &frisket_model::layout::AssetMap,
    out: &mut String,
) {
    let border = match frame {
        frisket_model::layout::FigureFrame::Hairline | frisket_model::layout::FigureFrame::Mat => {
            format!(
                "border:0.75pt solid {};border-radius:4pt;",
                kit.palette.rule_hex
            )
        }
        frisket_model::layout::FigureFrame::None => String::new(),
    };
    out.push_str("<figure style=\"margin:10pt 0 14pt 0;text-align:center;\">");
    if let Some(png_bytes) = assets.pngs.get(src) {
        let b64 = encode_base64(png_bytes);
        out.push_str(&format!(
            "<img src=\"data:image/png;base64,{b64}\" alt=\"{}\" style=\"max-width:100%;height:auto;{border}\">",
            escape_attr(caption)
        ));
    } else {
        out.push_str(&format!(
            "<div style=\"padding:16pt;background:{};{border}font-family:'{}',monospace;font-size:9pt;color:{};\">[Figure: {}]</div>",
            kit.palette.surface_hex,
            kit.fonts.mono,
            kit.palette.muted_hex,
            escape_attr(src)
        ));
    }
    if !caption.is_empty() {
        out.push_str(&format!(
            "<figcaption style=\"font-size:9pt;color:{};margin-top:6pt;\">{}: {}</figcaption>",
            kit.palette.muted_hex,
            escape_attr(number),
            escape_attr(caption)
        ));
    }
    out.push_str("</figure>");
}

fn escape_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
