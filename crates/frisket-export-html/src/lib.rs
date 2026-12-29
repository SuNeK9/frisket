//! Calibrated HTML preview & Google-Docs-compatible rich clipboard workbench.

#![forbid(unsafe_code)]

mod base64;
mod deck;

use std::collections::BTreeMap;

pub use deck::render_deck_html;

use frisket_kernel::SUB_PER_PT;
use frisket_model::ast::TableAlign;
use frisket_model::layout::{
    AssetMap, KitSpec, PlacedDoc, PlacedKind, PlacedLine, PlacedRow, RunStyle,
};

use crate::base64::render_figure_html;

/// Render a kernel-validated [`PlacedDoc`] into a standalone, calibrated HTML preview with
/// per-section **Copy for Google Docs** buttons (`ClipboardItem` `text/html` + `text/plain`).
#[must_use]
pub fn render_html(doc: &PlacedDoc) -> String {
    render_html_workbench_with_assets(doc, &AssetMap::default(), &[], None)
}

/// Render a calibrated HTML preview with embedded base64 PNGs / 3x Tympan figures.
#[must_use]
pub fn render_html_with_assets(doc: &PlacedDoc, assets: &AssetMap) -> String {
    render_html_workbench_with_assets(doc, assets, &[], None)
}

/// Render a standalone HTML Diff-Hunk Clipboard Workbench highlighting `changed_hunks`.
#[must_use]
pub fn render_html_workbench(
    doc: &PlacedDoc,
    changed_hunks: &[usize],
    before_label: Option<&str>,
) -> String {
    render_html_workbench_with_assets(doc, &AssetMap::default(), changed_hunks, before_label)
}

/// Render a standalone HTML Diff-Hunk Clipboard Workbench with inline 3x PNG figure assets.
#[must_use]
pub fn render_html_workbench_with_assets(
    doc: &PlacedDoc,
    assets: &AssetMap,
    changed_hunks: &[usize],
    before_label: Option<&str>,
) -> String {
    let kit = &doc.kit;
    let col_px = ((kit.page.width_sub - 2 * kit.page.margin_x_sub) as f64 / f64::from(SUB_PER_PT))
        * (96.0 / 72.0);
    let mut out = String::new();
    out.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    out.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    out.push_str(&format!(
        "<title>{}</title>\n",
        escape_html(doc.title.as_deref().unwrap_or("Frisket Document"))
    ));
    write_workbench_styles(&mut out, kit, col_px);
    out.push_str("</head>\n<body>\n");
    write_workbench_toolbar(&mut out, doc, changed_hunks.len(), before_label);
    out.push_str("<main class=\"page\" id=\"doc-root\">\n");

    for (idx, block) in doc.blocks.iter().enumerate() {
        let is_changed = changed_hunks.contains(&idx);
        let cls = if is_changed {
            "hunk hunk-changed"
        } else {
            "hunk"
        };
        out.push_str(&format!("<div class=\"{cls}\" data-hunk=\"{idx}\">"));
        out.push_str("<div class=\"hunk-bar\">");
        if is_changed {
            out.push_str("<span class=\"hunk-badge\">Changed</span>");
        }
        out.push_str(&format!(
            "<button class=\"copy-btn\" onclick=\"copyHunk({idx},this)\" title=\"Copy rich HTML for Google Docs\">Copy hunk</button>"
        ));
        out.push_str("</div>");
        out.push_str(&format!("<div class=\"hunk-body\" id=\"hunk-{idx}\">"));
        render_block_html(&block.kind, kit, assets, &mut out);
        out.push_str("</div></div>\n");
    }

    out.push_str("</main>\n<div id=\"toast\" class=\"toast\" role=\"status\" aria-live=\"polite\"></div>\n<script>\n");
    out.push_str("function showToast(m){const t=document.getElementById('toast');t.textContent=m;t.classList.add('show');setTimeout(()=>t.classList.remove('show'),1800);}\n");
    out.push_str("async function copyHtml(html,txt,label){await navigator.clipboard.write([new ClipboardItem({'text/html':new Blob([html],{type:'text/html'}),'text/plain':new Blob([txt],{type:'text/plain'})})]);showToast('Copied '+label+' for Google Docs');}\n");
    out.push_str("async function copyHunk(i){const el=document.getElementById('hunk-'+i);await copyHtml(el.innerHTML,el.innerText,'hunk #'+(i+1));}\n");
    out.push_str("async function copyAll(){const parts=[...document.querySelectorAll('.hunk-body')];await copyHtml(parts.map(e=>e.innerHTML).join('\\n'),parts.map(e=>e.innerText).join('\\n\\n'),'full document');}\n");
    out.push_str("</script>\n</body>\n</html>\n");
    out
}

fn write_workbench_styles(out: &mut String, kit: &KitSpec, col_px: f64) {
    out.push_str("<style>\n");
    out.push_str("*{box-sizing:border-box;}\n");
    out.push_str(&format!(
        "body{{font-family:'{}',system-ui,sans-serif;color:{};background:#eef1f6;margin:0;padding:16px;line-height:1.48;font-size:10.5pt;}}\n",
        kit.fonts.body, kit.palette.ink_hex
    ));
    out.push_str(&format!(
        ".toolbar{{max-width:{:.0}px;margin:0 auto 14px auto;padding:10px 16px;background:#fff;border:1px solid {};border-radius:6px;display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between;font-size:13px;}}\n",
        col_px + 144.0,
        kit.palette.rule_hex
    ));
    out.push_str(&format!(
        ".tb-meta{{color:{};font-size:12px;}}\n.tb-btn{{background:{};color:#fff;border:0;border-radius:4px;padding:6px 12px;font-size:12px;font-weight:600;cursor:pointer;}}\n",
        kit.palette.muted_hex, kit.palette.accent_hex
    ));
    out.push_str(&format!(
        ".page{{max-width:{:.0}px;margin:0 auto;background:#fff;padding:48px 64px;border-radius:6px;box-shadow:0 2px 18px rgba(0,0,0,.07);overflow-wrap:anywhere;}}\n",
        col_px + 128.0
    ));
    out.push_str(".hunk{position:relative;border-radius:4px;padding:2px 4px;margin:0 -4px;}\n");
    out.push_str(".hunk-changed{background:#fffbeb;border-left:3px solid #d97706;padding-left:10px;margin-left:-13px;}\n");
    out.push_str(".hunk-bar{display:flex;gap:6px;justify-content:flex-end;margin-bottom:2px;min-height:18px;}\n");
    out.push_str(".hunk-badge{font-size:10px;font-weight:600;color:#92400e;background:#fef3c7;border:1px solid #f59e0b;border-radius:999px;padding:1px 7px;}\n");
    out.push_str(".copy-btn{font-size:11px;padding:2px 7px;border:1px solid #d7dbe4;background:#fff;color:#454d61;border-radius:4px;cursor:pointer;opacity:0.45;}\n");
    out.push_str(".hunk:hover .copy-btn,.hunk-changed .copy-btn{opacity:1;}\n");
    out.push_str(".toast{position:fixed;right:18px;bottom:18px;background:#1d2433;color:#fff;padding:8px 14px;border-radius:6px;font-size:12px;opacity:0;pointer-events:none;transition:opacity .2s;}\n");
    out.push_str(".toast.show{opacity:1;}\n");
    out.push_str("@media (max-width:640px){body{padding:8px;}.page{padding:20px 18px;}.toolbar{padding:10px 12px;}.copy-btn{opacity:0.9;}}\n");
    out.push_str("</style>\n");
}

fn write_workbench_toolbar(
    out: &mut String,
    doc: &PlacedDoc,
    changed_count: usize,
    before_label: Option<&str>,
) {
    let title = doc.title.as_deref().unwrap_or("Frisket Document");
    out.push_str("<header class=\"toolbar\"><div><strong>");
    out.push_str(&escape_html(title));
    out.push_str("</strong><div class=\"tb-meta\">");
    out.push_str(&format!(
        "Kit: {} · {} page(s) · {} hunk(s)",
        escape_html(&doc.kit.name),
        doc.page_count,
        doc.blocks.len()
    ));
    if let Some(before) = before_label {
        out.push_str(&format!(
            " · {changed_count} changed vs {}",
            escape_html(before)
        ));
    }
    out.push_str("</div></div><button class=\"tb-btn\" onclick=\"copyAll()\">Copy All for Google Docs</button></header>\n");
}

fn render_block_html(kind: &PlacedKind, kit: &KitSpec, assets: &AssetMap, out: &mut String) {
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
            render_figure_html(number, src, caption, *frame, kit, assets, out);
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
    let rendered = text
        .lines()
        .map(escape_html)
        .collect::<Vec<_>>()
        .join("<br>");
    out.push_str(&format!(
        "<{tag} style=\"font-family:'{}',sans-serif;font-size:{sz};font-weight:600;margin:{mt} 0 6pt 0;color:{};\"><span style=\"color:{};margin-right:8pt;\">{}</span>{}</{tag}>",
        kit.fonts.heading,
        kit.palette.ink_hex,
        kit.palette.muted_hex,
        escape_html(number),
        rendered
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
