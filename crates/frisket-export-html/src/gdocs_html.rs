//! Google-Docs-calibrated inline HTML block & run emitters.
//!
//! Google Docs' clipboard HTML importer ignores external `<style>` rules and falls back to
//! Arial 11pt whenever `font-family`, `font-size`, and `color` are not declared inline on
//! individual `<span>` runs. Every helper here emits explicit inline styles on both block
//! containers and inner `<span>` runs so copied hunks preserve exact kit typography, colors,
//! callouts, shaded code blocks, hairline tables, and status pills on paste.

use std::collections::BTreeMap;

use frisket_kernel::SUB_PER_PT;
use frisket_model::ast::TableAlign;
use frisket_model::layout::{
    AssetMap, KitSpec, PlacedKind, PlacedLine, PlacedRow, PlacedRun, RunStyle,
};

use crate::base64::render_figure_html;

/// CSS `font-family` stack for body prose matching Google Docs' native font registry.
pub(crate) fn body_font(kit: &KitSpec) -> String {
    let fallback = if kit.fonts.body.contains("Serif") || kit.fonts.body == "Newsreader" {
        "serif"
    } else {
        "sans-serif"
    };
    format!("'{}',{fallback}", kit.fonts.body)
}

/// CSS `font-family` stack for headings matching Google Docs' native font registry.
pub(crate) fn heading_font(kit: &KitSpec) -> String {
    format!("'{}',sans-serif", kit.fonts.heading)
}

/// CSS `font-family` stack for monospace code & math.
pub(crate) fn mono_font(kit: &KitSpec) -> String {
    format!("'{}',monospace", kit.fonts.mono)
}

pub(crate) fn render_block_html(
    kind: &PlacedKind,
    kit: &KitSpec,
    assets: &AssetMap,
    out: &mut String,
) {
    match kind {
        PlacedKind::TitleBanner {
            title,
            subtitle,
            meta,
        } => render_banner_html(title, subtitle.as_deref(), meta, kit, out),
        PlacedKind::Heading {
            level,
            number,
            text,
            ..
        } => render_heading_html(*level, number, text, kit, out),
        PlacedKind::Paragraph { lines } => {
            let bf = body_font(kit);
            out.push_str(&format!(
                "<p dir=\"ltr\" style=\"font-family:{bf};font-size:10.5pt;color:{};line-height:1.48;margin-top:0pt;margin-bottom:7.5pt;\">",
                kit.palette.ink_hex
            ));
            render_lines_html(lines, "10.5pt", kit, out);
            out.push_str("</p>");
        }
        PlacedKind::Code { lines, .. } => render_code_html(lines, kit, out),
        PlacedKind::Math { number, body, .. } => {
            render_math_html(number.as_deref(), body, kit, out)
        }
        PlacedKind::Callout {
            role,
            title,
            paragraphs,
        } => render_callout_html(role, title, paragraphs, kit, out),
        PlacedKind::Table {
            col_widths_sub,
            rows,
            ..
        } => render_table_html(col_widths_sub, rows, kit, out),
        PlacedKind::Figure {
            number,
            src,
            caption,
            frame,
            ..
        } => render_figure_html(number, src, caption, *frame, kit, assets, out),
        PlacedKind::List { ordered, items } => render_list_html(*ordered, items, kit, out),
        PlacedKind::Divider => {
            out.push_str(&format!(
                "<hr style=\"border:none;border-top:0.75pt solid {};margin:12pt 0;\">",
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
    let hf = heading_font(kit);
    let bf = body_font(kit);
    out.push_str(&format!(
        "<h1 dir=\"ltr\" style=\"font-family:{hf};font-size:21pt;font-weight:700;line-height:1.2;margin-top:0pt;margin-bottom:6pt;color:{};\"><span style=\"font-family:{hf};font-size:21pt;font-weight:700;color:{};background-color:transparent;\">{}</span></h1>",
        kit.palette.ink_hex,
        kit.palette.ink_hex,
        escape_html(title)
    ));
    if let Some(sub) = subtitle {
        out.push_str(&format!(
            "<p dir=\"ltr\" style=\"font-family:{bf};font-size:12pt;line-height:1.4;margin-top:0pt;margin-bottom:12pt;color:{};\"><span style=\"font-family:{bf};font-size:12pt;font-weight:400;color:{};background-color:transparent;\">{}</span></p>",
            kit.palette.muted_hex,
            kit.palette.muted_hex,
            escape_html(sub)
        ));
    }
    if !meta.is_empty() {
        out.push_str(&format!(
            "<table style=\"width:100%;border-collapse:collapse;border:none;border-top:0.75pt solid {};border-bottom:0.75pt solid {};margin:0 0 16pt 0;\"><tr>",
            kit.palette.rule_hex, kit.palette.rule_hex
        ));
        for (k, v) in meta {
            out.push_str(&format!(
                "<td style=\"padding:6pt 8pt;border:none;border-top:0.75pt solid {};border-bottom:0.75pt solid {};vertical-align:top;\"><p dir=\"ltr\" style=\"margin:0;line-height:1.35;\"><span style=\"font-family:{hf};font-size:8.5pt;font-weight:600;color:{};\">{}</span><span style=\"font-family:{hf};font-size:9pt;font-weight:400;color:{};\">&#160;{}</span></p></td>",
                kit.palette.rule_hex,
                kit.palette.rule_hex,
                kit.palette.muted_hex,
                escape_html(&format!("{}:", k.to_uppercase())),
                kit.palette.ink_hex,
                escape_html(v)
            ));
        }
        out.push_str("</tr></table>");
    }
}

fn render_heading_html(level: u8, number: &str, text: &str, kit: &KitSpec, out: &mut String) {
    let hf = heading_font(kit);
    let (tag, sz, mt) = match level {
        1 => ("h2", "15pt", "20pt"),
        2 => ("h3", "12.5pt", "14pt"),
        _ => ("h4", "10.5pt", "10pt"),
    };
    let rendered = text
        .lines()
        .map(escape_html)
        .collect::<Vec<_>>()
        .join("<br>");
    out.push_str(&format!(
        "<{tag} dir=\"ltr\" style=\"font-family:{hf};font-size:{sz};font-weight:700;line-height:1.3;margin-top:{mt};margin-bottom:6pt;color:{};\">",
        kit.palette.ink_hex
    ));
    if !number.is_empty() {
        out.push_str(&format!(
            "<span style=\"font-family:{hf};font-size:{sz};font-weight:600;color:{};background-color:transparent;\">{}&#160;&#160;</span>",
            kit.palette.muted_hex,
            escape_html(number)
        ));
    }
    out.push_str(&format!(
        "<span style=\"font-family:{hf};font-size:{sz};font-weight:700;color:{};background-color:transparent;\">{rendered}</span></{tag}>",
        kit.palette.ink_hex
    ));
}

fn render_code_html(lines: &[String], kit: &KitSpec, out: &mut String) {
    let mf = mono_font(kit);
    let body = lines
        .iter()
        .map(|l| escape_html(l))
        .collect::<Vec<_>>()
        .join("<br>");
    out.push_str("<table style=\"width:100%;border-collapse:collapse;margin:6pt 0 10pt 0;\"><tr>");
    out.push_str(&format!(
        "<td style=\"background-color:{};border:0.75pt solid {};padding:10pt 12pt;\"><p dir=\"ltr\" style=\"margin:0;line-height:1.42;font-family:{mf};font-size:9.25pt;color:{};\"><span style=\"font-family:{mf};font-size:9.25pt;font-weight:400;color:{};white-space:pre-wrap;\">{body}</span></p></td>",
        kit.palette.surface_hex,
        kit.palette.rule_hex,
        kit.palette.ink_hex,
        kit.palette.ink_hex
    ));
    out.push_str("</tr></table>");
}

fn render_math_html(number: Option<&str>, body: &str, kit: &KitSpec, out: &mut String) {
    let mf = mono_font(kit);
    let hf = heading_font(kit);
    out.push_str(
        "<table style=\"width:100%;border-collapse:collapse;border:none;margin:8pt 0;\"><tr>",
    );
    out.push_str(&format!(
        "<td style=\"background-color:{};border:none;padding:10pt 14pt;\"><p dir=\"ltr\" style=\"margin:0;\"><span style=\"font-family:{mf};font-size:10pt;color:{};\">{}</span></p></td>",
        kit.palette.surface_hex,
        kit.palette.ink_hex,
        escape_html(body)
    ));
    if let Some(num) = number {
        out.push_str(&format!(
            "<td style=\"width:44pt;background-color:{};border:none;padding:10pt 12pt;text-align:right;\"><p dir=\"ltr\" style=\"margin:0;text-align:right;\"><span style=\"font-family:{hf};font-size:9.5pt;color:{};\">{}</span></p></td>",
            kit.palette.surface_hex,
            kit.palette.muted_hex,
            escape_html(num)
        ));
    }
    out.push_str("</tr></table>");
}

fn render_callout_html(
    role: &str,
    title: &str,
    paragraphs: &[Vec<PlacedLine>],
    kit: &KitSpec,
    out: &mut String,
) {
    let hf = heading_font(kit);
    let bf = body_font(kit);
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
    out.push_str("<table style=\"width:100%;border-collapse:collapse;border:none;margin:8pt 0 12pt 0;\"><tr>");
    out.push_str(&format!(
        "<td style=\"background-color:{wash};border-top:none;border-right:none;border-bottom:none;border-left:3.5pt solid {accent};padding:10pt 14pt;\">"
    ));
    out.push_str(&format!(
        "<p dir=\"ltr\" style=\"font-family:{hf};font-size:9.5pt;font-weight:700;margin-top:0pt;margin-bottom:4pt;color:{txt};\"><span style=\"font-family:{hf};font-size:9.5pt;font-weight:700;color:{txt};background-color:transparent;\">{}</span></p>",
        escape_html(title)
    ));
    for p in paragraphs {
        out.push_str(&format!(
            "<p dir=\"ltr\" style=\"font-family:{bf};font-size:9.5pt;line-height:1.42;margin-top:0pt;margin-bottom:4pt;color:{};\">",
            kit.palette.ink_hex
        ));
        render_lines_html(p, "9.5pt", kit, out);
        out.push_str("</p>");
    }
    out.push_str("</td></tr></table>");
}

fn render_table_html(col_widths_sub: &[i32], rows: &[PlacedRow], kit: &KitSpec, out: &mut String) {
    let hf = heading_font(kit);
    out.push_str(
        "<table style=\"width:100%;border-collapse:collapse;border:none;margin:8pt 0 12pt 0;\">",
    );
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
                "<{tag} style=\"width:{w_pt}pt;text-align:{align};background-color:{bg};border-top:none;border-left:none;border-right:none;border-bottom:{border};padding:5pt 6pt;vertical-align:middle;\"><p dir=\"ltr\" style=\"margin:0;text-align:{align};font-family:{hf};font-size:9.5pt;line-height:1.38;\">"
            ));
            render_lines_html(&cell.lines, "9.5pt", kit, out);
            out.push_str(&format!("</p></{tag}>"));
        }
        out.push_str("</tr>");
    }
    out.push_str("</table>");
}

fn render_list_html(ordered: bool, items: &[Vec<PlacedLine>], kit: &KitSpec, out: &mut String) {
    let bf = body_font(kit);
    let tag = if ordered { "ol" } else { "ul" };
    out.push_str(&format!(
        "<{tag} style=\"margin-top:0pt;margin-bottom:8pt;padding-left:20pt;\">"
    ));
    for item in items {
        out.push_str(&format!(
            "<li dir=\"ltr\" style=\"font-family:{bf};font-size:10.5pt;color:{};line-height:1.48;margin-bottom:3pt;\"><p dir=\"ltr\" style=\"margin:0;line-height:1.48;\">",
            kit.palette.ink_hex
        ));
        render_lines_html(item, "10.5pt", kit, out);
        out.push_str("</p></li>");
    }
    out.push_str(&format!("</{tag}>"));
}

fn render_lines_html(lines: &[PlacedLine], size_pt: &str, kit: &KitSpec, out: &mut String) {
    for (li, line) in lines.iter().enumerate() {
        if li > 0 {
            out.push(' ');
        }
        for run in &line.runs {
            render_run_html(run, size_pt, kit, out);
        }
    }
}

fn render_run_html(run: &PlacedRun, size_pt: &str, kit: &KitSpec, out: &mut String) {
    let bf = body_font(kit);
    let hf = heading_font(kit);
    let mf = mono_font(kit);
    let ink = &kit.palette.ink_hex;
    match run.style {
        RunStyle::Bold => out.push_str(&format!(
            "<span style=\"font-family:{bf};font-size:{size_pt};font-weight:700;font-style:normal;color:{ink};background-color:transparent;\">{}</span>",
            escape_html(&run.text)
        )),
        RunStyle::Italic => out.push_str(&format!(
            "<span style=\"font-family:{bf};font-size:{size_pt};font-weight:400;font-style:italic;color:{ink};background-color:transparent;\">{}</span>",
            escape_html(&run.text)
        )),
        RunStyle::Code => out.push_str(&format!(
            "<span style=\"font-family:{mf};font-size:9.25pt;font-weight:400;color:{ink};background-color:{};\">&#160;{}&#160;</span>",
            kit.palette.surface_hex,
            escape_html(&run.text)
        )),
        RunStyle::Badge => {
            let role = run.role.as_deref().unwrap_or("slate");
            let (wash, txt) = kit
                .role(role)
                .map(|r| (r.wash_hex.as_str(), r.text_hex.as_str()))
                .unwrap_or((kit.palette.surface_hex.as_str(), ink.as_str()));
            out.push_str(&format!(
                "<span style=\"font-family:{hf};font-size:8.5pt;font-weight:600;color:{txt};background-color:{wash};\">&#160;{}&#160;</span>",
                escape_html(&run.text)
            ));
        }
        RunStyle::Link => out.push_str(&format!(
            "<span style=\"font-family:{bf};font-size:{size_pt};font-weight:400;color:{};text-decoration:underline;background-color:transparent;\">{}</span>",
            kit.palette.accent_hex,
            escape_html(&run.text)
        )),
        RunStyle::Math => out.push_str(&format!(
            "<span style=\"font-family:{mf};font-size:9.5pt;font-weight:400;color:{ink};background-color:transparent;\">{}</span>",
            escape_html(&run.text)
        )),
        RunStyle::Regular => out.push_str(&format!(
            "<span style=\"font-family:{bf};font-size:{size_pt};font-weight:400;font-style:normal;color:{ink};background-color:transparent;\">{}</span>",
            escape_html(&run.text)
        )),
    }
}

pub(crate) fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
