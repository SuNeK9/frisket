//! Google-Docs-safe inline font stacks, status pill palette helpers, and styled `<span>` run emitters.

use frisket_model::layout::{KitSpec, PlacedLine, PlacedRun, RunStyle};

/// CSS `font-family` stack for body prose.
///
/// NOTE: Empirical testing against Google Docs' live HTML importer shows that listing a built-in
/// secondary font (e.g. `'Inter','Roboto',sans-serif`) causes Kix to pick `Roboto` over `Inter`.
/// Always emit the single Google-Docs-native family plus generic CSS fallback.
pub(crate) fn body_font(kit: &KitSpec) -> String {
    let generic = if kit.fonts.body.contains("Serif") || kit.fonts.body == "Newsreader" {
        "serif"
    } else {
        "sans-serif"
    };
    format!("'{}',{generic}", kit.fonts.body)
}

/// CSS `font-family` stack for headings and UI tables (single primary family for Google Docs).
pub(crate) fn heading_font(kit: &KitSpec) -> String {
    let generic = if kit.fonts.heading.contains("Serif") || kit.fonts.heading == "Newsreader" {
        "serif"
    } else {
        "sans-serif"
    };
    format!("'{}',{generic}", kit.fonts.heading)
}

/// CSS `font-family` stack for monospace code & math (single primary family for Google Docs).
pub(crate) fn mono_font(kit: &KitSpec) -> String {
    format!("'{}',monospace", kit.fonts.mono)
}

pub(crate) fn status_pill_colors<'a>(value: &str, kit: &'a KitSpec) -> (&'a str, &'a str) {
    let lower = value.to_ascii_lowercase();
    let key = if lower.contains("accept") || lower.contains("approv") || lower.contains("live") {
        "jade"
    } else if lower.contains("draft") || lower.contains("wip") {
        "orange"
    } else if lower.contains("reject") || lower.contains("deprecat") {
        "red"
    } else {
        "blue"
    };
    kit.role(key)
        .map(|r| (r.wash_hex.as_str(), r.text_hex.as_str()))
        .unwrap_or((
            kit.palette.surface_hex.as_str(),
            kit.palette.ink_hex.as_str(),
        ))
}

pub(crate) fn render_lines_html(
    lines: &[PlacedLine],
    size_pt: &str,
    use_heading_font: bool,
    kit: &KitSpec,
    out: &mut String,
) {
    for (li, line) in lines.iter().enumerate() {
        if li > 0 {
            out.push(' ');
        }
        for run in &line.runs {
            render_run_html(run, size_pt, use_heading_font, kit, out);
        }
    }
}

fn render_run_html(
    run: &PlacedRun,
    size_pt: &str,
    use_heading_font: bool,
    kit: &KitSpec,
    out: &mut String,
) {
    let prose_font = if use_heading_font {
        heading_font(kit)
    } else {
        body_font(kit)
    };
    let hf = heading_font(kit);
    let mf = mono_font(kit);
    let ink = &kit.palette.ink_hex;
    match run.style {
        RunStyle::Bold => out.push_str(&format!(
            "<span style=\"font-family:{prose_font};font-size:{size_pt};font-weight:700;font-style:normal;color:{ink};background-color:transparent;\">{}</span>",
            escape_html(&run.text)
        )),
        RunStyle::Italic => out.push_str(&format!(
            "<span style=\"font-family:{prose_font};font-size:{size_pt};font-weight:400;font-style:italic;color:{ink};background-color:transparent;\">{}</span>",
            escape_html(&run.text)
        )),
        RunStyle::Code => {
            if let Some(role) = run.role.as_deref() {
                let (wash, txt) = kit
                    .role(role)
                    .map(|r| (r.wash_hex.as_str(), r.text_hex.as_str()))
                    .unwrap_or((kit.palette.surface_hex.as_str(), ink.as_str()));
                out.push_str(&format!(
                    "<span style=\"font-family:{mf};font-size:9pt;font-weight:700;color:{txt};background-color:{wash};\">&#160;{}&#160;</span>",
                    escape_html(&run.text)
                ));
            } else {
                out.push_str(&format!(
                    "<span style=\"font-family:{mf};font-size:9pt;font-weight:400;color:{ink};background-color:{};\">&#160;{}&#160;</span>",
                    kit.palette.surface_hex,
                    escape_html(&run.text)
                ));
            }
        }
        RunStyle::Badge => {
            let role = run.role.as_deref().unwrap_or("slate");
            let (wash, txt) = kit
                .role(role)
                .map(|r| (r.wash_hex.as_str(), r.text_hex.as_str()))
                .unwrap_or((kit.palette.surface_hex.as_str(), ink.as_str()));
            out.push_str(&format!(
                "<span style=\"font-family:{hf};font-size:8.5pt;font-weight:700;color:{txt};background-color:{wash};\">&#160;{}&#160;</span>",
                escape_html(&run.text)
            ));
        }
        RunStyle::Link => out.push_str(&format!(
            "<span style=\"font-family:{prose_font};font-size:{size_pt};font-weight:400;color:{};text-decoration:underline;background-color:transparent;\">{}</span>",
            kit.palette.accent_hex,
            escape_html(&run.text)
        )),
        RunStyle::Math => out.push_str(&format!(
            "<span style=\"font-family:{mf};font-size:9.5pt;font-weight:400;color:{ink};background-color:transparent;\">{}</span>",
            escape_html(&run.text)
        )),
        RunStyle::Regular => out.push_str(&format!(
            "<span style=\"font-family:{prose_font};font-size:{size_pt};font-weight:400;font-style:normal;color:{ink};background-color:transparent;\">{}</span>",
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
