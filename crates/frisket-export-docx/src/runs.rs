//! Explicit-font WordprocessingML `<w:r>` run emitters.
//!
//! Every single text run carries an explicit `<w:rFonts w:ascii="..." w:hAnsi="..." w:cs="..."/>`
//! naming a single Google-Docs-native kit family (`Plus Jakarta Sans`, `Inter`, `Source Serif 4`,
//! `DM Sans`, or `JetBrains Mono`) so Google Docs' `.docx` importer never falls back to `Arial`.

use frisket_model::layout::{KitSpec, PlacedLine, PlacedRun, RunStyle};

use crate::pkg_xml::{escape_xml, hex6};

/// Styling descriptor for a single WordprocessingML run.
pub(crate) struct RunProps<'a> {
    pub(crate) font: &'a str,
    pub(crate) size_half_pt: i32,
    pub(crate) color_hex: &'a str,
    pub(crate) bold: bool,
    pub(crate) italic: bool,
    pub(crate) underline: bool,
    pub(crate) fill_hex: Option<&'a str>,
}

/// Emit one `<w:r>` with explicit `<w:rFonts>` and `xml:space="preserve"`.
pub(crate) fn push_run(out: &mut String, props: &RunProps<'_>, text: &str) {
    let font = escape_xml(props.font);
    let color = hex6(props.color_hex);
    out.push_str("<w:r><w:rPr>");
    out.push_str(&format!(
        "<w:rFonts w:ascii=\"{font}\" w:hAnsi=\"{font}\" w:cs=\"{font}\"/>"
    ));
    if props.bold {
        out.push_str("<w:b/><w:bCs/>");
    }
    if props.italic {
        out.push_str("<w:i/><w:iCs/>");
    }
    if props.underline {
        out.push_str("<w:u w:val=\"single\"/>");
    }
    out.push_str(&format!(
        "<w:color w:val=\"{color}\"/><w:sz w:val=\"{}\"/><w:szCs w:val=\"{}\"/>",
        props.size_half_pt, props.size_half_pt
    ));
    if let Some(fill) = props.fill_hex {
        let bg = hex6(fill);
        out.push_str(&format!(
            "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{bg}\"/>"
        ));
    }
    out.push_str("</w:rPr><w:t xml:space=\"preserve\">");
    out.push_str(&escape_xml(text));
    out.push_str("</w:t></w:r>");
}

/// Resolve status pill colors (`(wash_hex, text_hex)`) for metadata bar values.
#[must_use]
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

/// Emit all placed lines in a paragraph as explicit-font `<w:r>` runs.
pub(crate) fn render_lines_docx(
    lines: &[PlacedLine],
    size_half_pt: i32,
    use_heading_font: bool,
    kit: &KitSpec,
    out: &mut String,
) {
    let prose_font = if use_heading_font {
        kit.fonts.heading.as_str()
    } else {
        kit.fonts.body.as_str()
    };
    for (li, line) in lines.iter().enumerate() {
        if li > 0 {
            let space_props = RunProps {
                font: prose_font,
                size_half_pt,
                color_hex: &kit.palette.ink_hex,
                bold: false,
                italic: false,
                underline: false,
                fill_hex: None,
            };
            push_run(out, &space_props, " ");
        }
        for run in &line.runs {
            render_run_docx(run, size_half_pt, prose_font, kit, out);
        }
    }
}

fn render_run_docx(
    run: &PlacedRun,
    size_half_pt: i32,
    prose_font: &str,
    kit: &KitSpec,
    out: &mut String,
) {
    let ink = kit.palette.ink_hex.as_str();
    match run.style {
        RunStyle::Bold => push_run(
            out,
            &RunProps {
                font: prose_font,
                size_half_pt,
                color_hex: ink,
                bold: true,
                italic: false,
                underline: false,
                fill_hex: None,
            },
            &run.text,
        ),
        RunStyle::Italic => push_run(
            out,
            &RunProps {
                font: prose_font,
                size_half_pt,
                color_hex: ink,
                bold: false,
                italic: true,
                underline: false,
                fill_hex: None,
            },
            &run.text,
        ),
        RunStyle::Code => {
            let padded = format!("\u{00A0}{}\u{00A0}", run.text);
            if let Some(role) = run.role.as_deref() {
                let (wash, txt) = kit
                    .role(role)
                    .map(|r| (r.wash_hex.as_str(), r.text_hex.as_str()))
                    .unwrap_or((kit.palette.surface_hex.as_str(), ink));
                push_run(
                    out,
                    &RunProps {
                        font: &kit.fonts.mono,
                        size_half_pt: 18,
                        color_hex: txt,
                        bold: true,
                        italic: false,
                        underline: false,
                        fill_hex: Some(wash),
                    },
                    &padded,
                );
            } else {
                push_run(
                    out,
                    &RunProps {
                        font: &kit.fonts.mono,
                        size_half_pt: 18,
                        color_hex: ink,
                        bold: false,
                        italic: false,
                        underline: false,
                        fill_hex: Some(&kit.palette.surface_hex),
                    },
                    &padded,
                );
            }
        }
        RunStyle::Badge => {
            let role = run.role.as_deref().unwrap_or("slate");
            let (wash, txt) = kit
                .role(role)
                .map(|r| (r.wash_hex.as_str(), r.text_hex.as_str()))
                .unwrap_or((kit.palette.surface_hex.as_str(), ink));
            let padded = format!("\u{00A0}{}\u{00A0}", run.text);
            push_run(
                out,
                &RunProps {
                    font: &kit.fonts.heading,
                    size_half_pt: 17,
                    color_hex: txt,
                    bold: true,
                    italic: false,
                    underline: false,
                    fill_hex: Some(wash),
                },
                &padded,
            );
        }
        RunStyle::Link => push_run(
            out,
            &RunProps {
                font: prose_font,
                size_half_pt,
                color_hex: &kit.palette.accent_hex,
                bold: false,
                italic: false,
                underline: true,
                fill_hex: None,
            },
            &run.text,
        ),
        RunStyle::Math => push_run(
            out,
            &RunProps {
                font: &kit.fonts.mono,
                size_half_pt: 19,
                color_hex: ink,
                bold: false,
                italic: false,
                underline: false,
                fill_hex: None,
            },
            &run.text,
        ),
        RunStyle::Regular => push_run(
            out,
            &RunProps {
                font: prose_font,
                size_half_pt,
                color_hex: ink,
                bold: false,
                italic: false,
                underline: false,
                fill_hex: None,
            },
            &run.text,
        ),
    }
}
