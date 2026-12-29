//! Calibrated HTML preview & Google-Docs-compatible rich clipboard workbench.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;

use frisket_kernel::SUB_PER_PT;
use frisket_model::ast::TableAlign;
use frisket_model::layout::{
    FigureFrame, KitSpec, PlacedDoc, PlacedKind, PlacedLine, PlacedRow, RunStyle,
};

/// Render a kernel-validated [`PlacedDoc`] into a standalone, calibrated HTML preview with
/// per-section **Copy for Google Docs** buttons (`ClipboardItem` `text/html` + `text/plain`).
#[must_use]
pub fn render_html(doc: &PlacedDoc) -> String {
    let kit = &doc.kit;
    let col_px = ((kit.page.width_sub - 2 * kit.page.margin_x_sub) as f64 / f64::from(SUB_PER_PT))
        * (96.0 / 72.0);
    let mut out = String::new();
    out.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    out.push_str(&format!(
        "<title>{}</title>\n",
        escape_html(doc.title.as_deref().unwrap_or("Frisket Document"))
    ));
    out.push_str("<style>\n");
    out.push_str(&format!(
        "body {{ font-family: '{}', system-ui, sans-serif; color: {}; background: #eef1f6; margin: 28px; line-height: 1.48; font-size: 10.5pt; }}\n",
        kit.fonts.body, kit.palette.ink_hex
    ));
    out.push_str(&format!(
        ".page {{ max-width: {col_px:.0}px; margin: 0 auto; background: #fff; padding: 56px 72px; border-radius: 6px; box-shadow: 0 2px 18px rgba(0,0,0,.07); }}\n"
    ));
    out.push_str(".hunk { position: relative; }\n");
    out.push_str(".copy-btn { position: absolute; right: -56px; top: 0; font-size: 11px; padding: 2px 6px; border: 1px solid #d7dbe4; background: #fff; color: #454d61; border-radius: 4px; cursor: pointer; opacity: 0.25; }\n");
    out.push_str(".hunk:hover .copy-btn { opacity: 1; }\n");
    out.push_str("</style>\n</head>\n<body>\n<main class=\"page\">\n");

    for (idx, block) in doc.blocks.iter().enumerate() {
        out.push_str(&format!("<div class=\"hunk\" data-hunk=\"{idx}\">"));
        out.push_str(&format!(
            "<button class=\"copy-btn\" onclick=\"copyHunk({idx})\" title=\"Copy rich HTML for Google Docs\">Copy</button>"
        ));
        out.push_str(&format!("<div class=\"hunk-body\" id=\"hunk-{idx}\">"));
        render_block_html(&block.kind, kit, &mut out);
        out.push_str("</div></div>\n");
    }

    out.push_str("</main>\n<script>\n");
    out.push_str("async function copyHunk(i){const el=document.getElementById('hunk-'+i);const html=el.innerHTML;const txt=el.innerText;await navigator.clipboard.write([new ClipboardItem({'text/html':new Blob([html],{type:'text/html'}),'text/plain':new Blob([txt],{type:'text/plain'})})]);}\n");
    out.push_str("</script>\n</body>\n</html>\n");
    out
}

fn render_block_html(kind: &PlacedKind, kit: &KitSpec, out: &mut String) {
    match kind {
        PlacedKind::TitleBanner {
            title,
            subtitle,
            meta,
        } => {
            render_banner_html(title, subtitle.as_deref(), meta, kit, out);
        }
        PlacedKind::Heading {
            level,
            number,
            text,
            ..
        } => {
            render_heading_html(*level, number, text, kit, out);
        }
        PlacedKind::Paragraph { lines } => {
            out.push_str("<p style=\"margin:0 0 7.5pt 0;line-height:1.48;\">");
            render_lines_html(lines, kit, out);
            out.push_str("</p>");
        }
        PlacedKind::Code { lines, .. } => {
            out.push_str(&format!(
                "<pre style=\"font-family:'{}',monospace;font-size:9.25pt;background:{};border:0.75pt solid {};padding:10pt 12pt;border-radius:4pt;margin:6pt 0 10pt 0;overflow-x:auto;\"><code>{}</code></pre>",
                kit.fonts.mono,
                kit.palette.surface_hex,
                kit.palette.rule_hex,
                escape_html(&lines.join("\n"))
            ));
        }
        PlacedKind::Math { number, body, .. } => {
            let num = number.as_deref().unwrap_or("");
            out.push_str(&format!(
                "<p style=\"font-family:'{}',monospace;background:{};padding:10pt 14pt;margin:8pt 0;\">{} <span style=\"float:right;color:{};\">{}</span></p>",
                kit.fonts.mono,
                kit.palette.surface_hex,
                escape_html(body),
                kit.palette.muted_hex,
                escape_html(num)
            ));
        }
        PlacedKind::Callout {
            role,
            title,
            paragraphs,
        } => {
            render_callout_html(role, title, paragraphs, kit, out);
        }
        PlacedKind::Table {
            col_widths_sub,
            rows,
            ..
        } => {
            render_table_html(col_widths_sub, rows, kit, out);
        }
        PlacedKind::Figure {
            number,
            src,
            caption,
            frame,
            ..
        } => {
            render_figure_html(number, src, caption, *frame, kit, out);
        }
        PlacedKind::List { ordered, items } => {
            render_list_html(*ordered, items, kit, out);
        }
        PlacedKind::Divider => {
            out.push_str(&format!(
                "<hr style=\"border:0;border-top:0.75pt solid {};margin:12pt 0;\">",
                kit.palette.rule_hex
            ));
        }
    }
}

fn render_banner_html(
    title: &str,
    subtitle: Option<&str>,
    meta: &BTreeMap<String, String>,
    kit: &KitSpec,
    out: &mut String,
) {
    out.push_str(&format!(
        "<h1 style=\"font-family:'{}',sans-serif;font-size:21pt;font-weight:700;margin:0 0 6pt 0;color:{};\">{}</h1>",
        kit.fonts.heading,
        kit.palette.ink_hex,
        escape_html(title)
    ));
    if let Some(sub) = subtitle {
        out.push_str(&format!(
            "<p style=\"font-size:12pt;color:{};margin:0 0 12pt 0;\">{}</p>",
            kit.palette.muted_hex,
            escape_html(sub)
        ));
    }
    if !meta.is_empty() {
        out.push_str(&format!(
            "<table style=\"width:100%;border-collapse:collapse;border-top:1pt solid {};border-bottom:1pt solid {};margin:0 0 16pt 0;\"><tr>",
            kit.palette.rule_hex, kit.palette.rule_hex
        ));
        for (k, v) in meta {
            out.push_str(&format!(
                "<td style=\"padding:6pt 8pt;font-size:9pt;\"><span style=\"color:{};font-weight:600;text-transform:uppercase;\">{}:</span> {}</td>",
                kit.palette.muted_hex,
                escape_html(k),
                escape_html(v)
            ));
        }
        out.push_str("</tr></table>");
    }
}

fn render_heading_html(level: u8, number: &str, text: &str, kit: &KitSpec, out: &mut String) {
    let (tag, sz, mt) = match level {
        1 => ("h2", "15pt", "22pt"),
        2 => ("h3", "12.5pt", "16pt"),
        _ => ("h4", "10.5pt", "12pt"),
    };
    out.push_str(&format!(
        "<{tag} style=\"font-family:'{}',sans-serif;font-size:{sz};font-weight:600;margin:{mt} 0 6pt 0;color:{};\"><span style=\"color:{};margin-right:8pt;\">{}</span>{}</{tag}>",
        kit.fonts.heading,
        kit.palette.ink_hex,
        kit.palette.muted_hex,
        escape_html(number),
        escape_html(text)
    ));
}

fn render_callout_html(
    role: &str,
    title: &str,
    paragraphs: &[Vec<PlacedLine>],
    kit: &KitSpec,
    out: &mut String,
) {
    let role_key = match role {
        "decision" | "note" => "blue",
        "warning" => "orange",
        "risk" => "red",
        "tip" => "jade",
        other => other,
    };
    let (wash, accent, txt) = kit
        .role(role_key)
        .map(|r| {
            (
                r.wash_hex.as_str(),
                r.solid_hex.as_str(),
                r.text_hex.as_str(),
            )
        })
        .unwrap_or((
            kit.palette.surface_hex.as_str(),
            kit.palette.accent_hex.as_str(),
            kit.palette.ink_hex.as_str(),
        ));
    out.push_str(
        "<table style=\"width:100%;border-collapse:collapse;margin:8pt 0 12pt 0;border:0;\"><tr>",
    );
    out.push_str(&format!(
        "<td style=\"width:4pt;background:{accent};padding:0;border:0;\"></td>"
    ));
    out.push_str(&format!(
        "<td style=\"background:{wash};padding:10pt 14pt;border:0;\"><p style=\"margin:0 0 4pt 0;font-weight:600;font-size:9.5pt;color:{txt};\">{}</p>",
        escape_html(title)
    ));
    for p in paragraphs {
        out.push_str("<p style=\"margin:0 0 4pt 0;font-size:9.5pt;line-height:1.4;\">");
        render_lines_html(p, kit, out);
        out.push_str("</p>");
    }
    out.push_str("</td></tr></table>");
}

fn render_table_html(col_widths_sub: &[i32], rows: &[PlacedRow], kit: &KitSpec, out: &mut String) {
    out.push_str("<table style=\"width:100%;border-collapse:collapse;margin:8pt 0 12pt 0;font-size:9.5pt;\">");
    for row in rows {
        out.push_str("<tr>");
        for (ci, cell) in row.cells.iter().enumerate() {
            let align = match cell.align {
                TableAlign::Right => "right",
                TableAlign::Center => "center",
                TableAlign::Left => "left",
            };
            let w_pt = col_widths_sub.get(ci).map_or(80, |w| w / SUB_PER_PT);
            let (tag, bg, border) = if row.is_header {
                (
                    "th",
                    kit.palette.surface_hex.as_str(),
                    format!("1pt solid {}", kit.palette.muted_hex),
                )
            } else {
                (
                    "td",
                    "#ffffff",
                    format!("0.5pt solid {}", kit.palette.rule_hex),
                )
            };
            out.push_str(&format!(
                "<{tag} style=\"width:{w_pt}pt;text-align:{align};background:{bg};border-bottom:{border};padding:5pt 6pt;font-variant-numeric:tabular-nums;\"><p style=\"margin:0;line-height:1.38;\">"
            ));
            render_lines_html(&cell.lines, kit, out);
            out.push_str(&format!("</p></{tag}>"));
        }
        out.push_str("</tr>");
    }
    out.push_str("</table>");
}

fn render_figure_html(
    number: &str,
    src: &str,
    caption: &str,
    frame: FigureFrame,
    kit: &KitSpec,
    out: &mut String,
) {
    let border = match frame {
        FigureFrame::Hairline | FigureFrame::Mat => {
            format!(
                "border:0.75pt solid {};border-radius:4pt;",
                kit.palette.rule_hex
            )
        }
        FigureFrame::None => String::new(),
    };
    out.push_str(&format!(
        "<figure style=\"margin:10pt 0 14pt 0;text-align:center;\"><div style=\"padding:16pt;background:{};{border}font-family:'{}',monospace;font-size:9pt;color:{};\">[Figure: {}]</div>",
        kit.palette.surface_hex,
        kit.fonts.mono,
        kit.palette.muted_hex,
        escape_html(src)
    ));
    if !caption.is_empty() {
        out.push_str(&format!(
            "<figcaption style=\"font-size:9pt;color:{};margin-top:6pt;\">{}: {}</figcaption>",
            kit.palette.muted_hex,
            escape_html(number),
            escape_html(caption)
        ));
    }
    out.push_str("</figure>");
}

fn render_list_html(ordered: bool, items: &[Vec<PlacedLine>], kit: &KitSpec, out: &mut String) {
    let tag = if ordered { "ol" } else { "ul" };
    out.push_str(&format!(
        "<{tag} style=\"margin:0 0 8pt 0;padding-left:18pt;\">"
    ));
    for item in items {
        out.push_str("<li style=\"margin:0 0 3pt 0;\">");
        render_lines_html(item, kit, out);
        out.push_str("</li>");
    }
    out.push_str(&format!("</{tag}>"));
}

fn render_lines_html(lines: &[PlacedLine], kit: &KitSpec, out: &mut String) {
    for (li, line) in lines.iter().enumerate() {
        if li > 0 {
            out.push(' ');
        }
        for run in &line.runs {
            render_run_html(run, kit, out);
        }
    }
}

fn render_run_html(run: &frisket_model::layout::PlacedRun, kit: &KitSpec, out: &mut String) {
    match run.style {
        RunStyle::Bold => out.push_str(&format!("<strong>{}</strong>", escape_html(&run.text))),
        RunStyle::Italic => out.push_str(&format!("<em>{}</em>", escape_html(&run.text))),
        RunStyle::Code => out.push_str(&format!(
            "<code style=\"font-family:'{}',monospace;font-size:9.25pt;background:{};padding:1pt 3pt;border-radius:3pt;\">{}</code>",
            kit.fonts.mono,
            kit.palette.surface_hex,
            escape_html(&run.text)
        )),
        RunStyle::Badge => {
            let role = run.role.as_deref().unwrap_or("slate");
            let (wash, txt) = kit
                .role(role)
                .map(|r| (r.wash_hex.as_str(), r.text_hex.as_str()))
                .unwrap_or((kit.palette.surface_hex.as_str(), kit.palette.ink_hex.as_str()));
            out.push_str(&format!(
                "<span style=\"background:{wash};color:{txt};font-weight:600;font-size:8.5pt;padding:1.5pt 5pt;border-radius:3pt;\">{}</span>",
                escape_html(&run.text)
            ));
        }
        RunStyle::Link => out.push_str(&format!(
            "<span style=\"color:{};\">{}</span>",
            kit.palette.accent_hex,
            escape_html(&run.text)
        )),
        RunStyle::Math => out.push_str(&format!(
            "<code style=\"font-family:'{}',monospace;\">{}</code>",
            kit.fonts.mono,
            escape_html(&run.text)
        )),
        RunStyle::Regular => out.push_str(&escape_html(&run.text)),
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
