//! Calibrated HTML preview renderer (foundation for M2 Diff-Hunk Clipboard Workbench).

#![forbid(unsafe_code)]

use frisket_model::layout::{PlacedDoc, PlacedKind};

/// Render a kernel-validated [`PlacedDoc`] into a standalone, calibrated HTML preview.
#[must_use]
pub fn render_html(doc: &PlacedDoc) -> String {
    let kit = &doc.kit;
    let mut out = String::new();
    out.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    out.push_str(&format!(
        "<title>{}</title>\n",
        escape_html(doc.title.as_deref().unwrap_or("Frisket Document"))
    ));
    out.push_str("<style>\n");
    out.push_str(&format!(
        "body {{ font-family: '{}', system-ui, sans-serif; color: {}; background: #f2f4f8; margin: 32px; line-height: 1.48; }}\n",
        kit.body_font, kit.ink_hex
    ));
    out.push_str(".page { max-width: 624px; margin: 0 auto; background: #fff; padding: 64px 72px; border-radius: 6px; box-shadow: 0 2px 16px rgba(0,0,0,.06); }\n");
    out.push_str(&format!(
        ".callout {{ background: {}; border-left: 3px solid {}; padding: 12px 16px; margin: 16px 0; }}\n",
        kit.surface_hex, kit.accent_hex
    ));
    out.push_str(&format!(
        "pre {{ font-family: '{}', monospace; background: {}; padding: 12px 14px; border-radius: 4px; font-size: 9.25pt; overflow-x: auto; }}\n",
        kit.mono_font, kit.surface_hex
    ));
    out.push_str("</style>\n</head>\n<body>\n<main class=\"page\">\n");

    for block in &doc.blocks {
        match &block.kind {
            PlacedKind::Heading { level: 0, text } => {
                out.push_str(&format!("<h1>{}</h1>\n", escape_html(text)));
                if let Some(sub) = &doc.subtitle {
                    out.push_str(&format!(
                        "<p style=\"color:{};font-size:12.5pt;\">{}</p>\n",
                        kit.muted_hex,
                        escape_html(sub)
                    ));
                }
            }
            PlacedKind::Heading { level, text } => {
                let tag = match level {
                    1 => "h2",
                    2 => "h3",
                    _ => "h4",
                };
                out.push_str(&format!("<{tag}>{}</{tag}>\n", escape_html(text)));
            }
            PlacedKind::Paragraph { text } => {
                out.push_str(&format!("<p>{}</p>\n", escape_html(text)));
            }
            PlacedKind::Code { text, .. } => {
                out.push_str(&format!("<pre><code>{}</code></pre>\n", escape_html(text)));
            }
            PlacedKind::Math { text } => {
                out.push_str(&format!(
                    "<pre class=\"math\">{}</pre>\n",
                    escape_html(text)
                ));
            }
            PlacedKind::Callout { label, text } => {
                out.push_str(&format!(
                    "<div class=\"callout\"><strong>{}</strong>: {}</div>\n",
                    escape_html(label),
                    escape_html(text)
                ));
            }
            PlacedKind::Table { rows, cols } => {
                out.push_str(&format!(
                    "<p><em>[Table: {rows} rows × {cols} cols]</em></p>\n"
                ));
            }
            PlacedKind::Figure { id, caption } => {
                out.push_str(&format!(
                    "<figure><figcaption>Figure {}: {}</figcaption></figure>\n",
                    escape_html(id.as_deref().unwrap_or("unnamed")),
                    escape_html(caption)
                ));
            }
            PlacedKind::List { items, .. } => {
                out.push_str(&format!("<p><em>[List: {items} items]</em></p>\n"));
            }
            PlacedKind::Divider => out.push_str("<hr>\n"),
        }
    }

    out.push_str("</main>\n</body>\n</html>\n");
    out
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
