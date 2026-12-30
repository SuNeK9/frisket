//! WordprocessingML block dispatcher & prose/banner/heading/list/divider emitters.

use std::collections::BTreeMap;

use frisket_model::layout::{KitSpec, PlacedKind, PlacedLine};

use crate::pkg_xml::{hex6, sub_to_half_pt};
use crate::runs::{RunProps, push_run, render_lines_docx};
use crate::tables::{
    render_callout, render_code, render_figure, render_math, render_meta_table, render_table,
};

/// Returns whether a block ends with a top-level `<w:tbl>` (used for Kix non-adjacent-table guard).
#[must_use]
pub(crate) fn ends_with_table(kind: &PlacedKind) -> bool {
    match kind {
        PlacedKind::TitleBanner { meta, .. } => !meta.is_empty(),
        PlacedKind::Code { .. }
        | PlacedKind::Math { .. }
        | PlacedKind::Callout { .. }
        | PlacedKind::Table { .. } => true,
        _ => false,
    }
}

/// Returns whether a block starts with a top-level `<w:tbl>`.
#[must_use]
pub(crate) fn starts_with_table(kind: &PlacedKind) -> bool {
    matches!(
        kind,
        PlacedKind::Code { .. }
            | PlacedKind::Math { .. }
            | PlacedKind::Callout { .. }
            | PlacedKind::Table { .. }
    )
}

/// Compact `2pt` separator paragraph between consecutive tables so Word/Kix never merges them.
pub(crate) fn push_table_separator(out: &mut String) {
    out.push_str(
        "<w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"0\" w:line=\"40\" w:lineRule=\"exact\"/></w:pPr></w:p>\n",
    );
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_block_docx(
    kind: &PlacedKind,
    kit: &KitSpec,
    image_rids: &BTreeMap<String, String>,
    next_docpr_id: &mut u32,
    out: &mut String,
) {
    match kind {
        PlacedKind::TitleBanner {
            eyebrow,
            title,
            subtitle,
            meta,
        } => render_banner(
            eyebrow.as_deref(),
            title,
            subtitle.as_deref(),
            meta,
            kit,
            out,
        ),
        PlacedKind::Heading {
            level,
            number,
            text,
            ..
        } => render_heading(*level, number, text, kit, out),
        PlacedKind::Paragraph { lines } => render_paragraph(lines, kit, out),
        PlacedKind::Code { lang, lines } => render_code(lang.as_deref(), lines, kit, out),
        PlacedKind::Math { number, body, .. } => render_math(number.as_deref(), body, kit, out),
        PlacedKind::Callout {
            role,
            title,
            paragraphs,
        } => render_callout(role, title, paragraphs, kit, out),
        PlacedKind::Table {
            col_widths_sub,
            rows,
            ..
        } => render_table(col_widths_sub, rows, kit, out),
        PlacedKind::Figure {
            number,
            src,
            caption,
            img_rect,
            ..
        } => render_figure(
            number,
            src,
            caption,
            *img_rect,
            kit,
            image_rids,
            next_docpr_id,
            out,
        ),
        PlacedKind::List { ordered, items } => render_list(*ordered, items, kit, out),
        PlacedKind::Divider => render_divider(kit, out),
    }
}

fn push_multiline_runs(out: &mut String, props: &RunProps<'_>, text: &str) {
    for (idx, line) in text.lines().enumerate() {
        if idx > 0 {
            out.push_str("<w:r><w:br/></w:r>");
        }
        push_run(out, props, line);
    }
}

fn render_banner(
    eyebrow: Option<&str>,
    title: &str,
    subtitle: Option<&str>,
    meta: &BTreeMap<String, String>,
    kit: &KitSpec,
    out: &mut String,
) {
    if let Some(eb) = eyebrow {
        out.push_str("<w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"80\"/></w:pPr>");
        push_run(
            out,
            &RunProps {
                font: &kit.fonts.heading,
                size_half_pt: 17,
                color_hex: &kit.palette.accent_hex,
                bold: true,
                italic: false,
                underline: false,
                fill_hex: None,
            },
            eb,
        );
        out.push_str("</w:p>\n");
    }
    out.push_str(
        "<w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"120\" w:line=\"284\" w:lineRule=\"auto\"/></w:pPr>",
    );
    push_multiline_runs(
        out,
        &RunProps {
            font: &kit.fonts.heading,
            size_half_pt: 46,
            color_hex: &kit.palette.ink_hex,
            bold: true,
            italic: false,
            underline: false,
            fill_hex: None,
        },
        title,
    );
    out.push_str("</w:p>\n");

    if let Some(sub) = subtitle {
        out.push_str(
            "<w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"220\" w:line=\"336\" w:lineRule=\"auto\"/></w:pPr>",
        );
        push_multiline_runs(
            out,
            &RunProps {
                font: &kit.fonts.body,
                size_half_pt: 24,
                color_hex: &kit.palette.muted_hex,
                bold: false,
                italic: false,
                underline: false,
                fill_hex: None,
            },
            sub,
        );
        out.push_str("</w:p>\n");
    }

    if !meta.is_empty() {
        render_meta_table(meta, kit, out);
    }
}

fn render_heading(level: u8, number: &str, text: &str, kit: &KitSpec, out: &mut String) {
    let (style_id, sz_half_pt, before_twips, after_twips) = match level {
        1 => ("Heading1", 32, 360, 120),
        2 => ("Heading2", 26, 280, 100),
        _ => ("Heading3", 22, 220, 80),
    };
    out.push_str(&format!(
        "<w:p><w:pPr><w:pStyle w:val=\"{style_id}\"/><w:keepNext/><w:spacing w:before=\"{before_twips}\" w:after=\"{after_twips}\" w:line=\"300\" w:lineRule=\"auto\"/></w:pPr>"
    ));
    if !number.is_empty() {
        push_run(
            out,
            &RunProps {
                font: &kit.fonts.heading,
                size_half_pt: sz_half_pt,
                color_hex: &kit.palette.muted_hex,
                bold: true,
                italic: false,
                underline: false,
                fill_hex: None,
            },
            &format!("{number}\u{00A0}\u{00A0}"),
        );
    }
    push_multiline_runs(
        out,
        &RunProps {
            font: &kit.fonts.heading,
            size_half_pt: sz_half_pt,
            color_hex: &kit.palette.ink_hex,
            bold: true,
            italic: false,
            underline: false,
            fill_hex: None,
        },
        text,
    );
    out.push_str("</w:p>\n");
}

fn render_paragraph(lines: &[PlacedLine], kit: &KitSpec, out: &mut String) {
    let sz = sub_to_half_pt(kit.scale.body_size_sub);
    out.push_str(
        "<w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"160\" w:line=\"348\" w:lineRule=\"auto\"/></w:pPr>",
    );
    render_lines_docx(lines, sz, false, kit, out);
    out.push_str("</w:p>\n");
}

fn render_list(ordered: bool, items: &[Vec<PlacedLine>], kit: &KitSpec, out: &mut String) {
    let sz = sub_to_half_pt(kit.scale.body_size_sub);
    let num_id = if ordered { 2 } else { 1 };
    for (idx, item) in items.iter().enumerate() {
        let after = if idx + 1 == items.len() { 160 } else { 60 };
        out.push_str(&format!(
            "<w:p><w:pPr><w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"{num_id}\"/></w:numPr>\
             <w:spacing w:before=\"0\" w:after=\"{after}\" w:line=\"348\" w:lineRule=\"auto\"/></w:pPr>"
        ));
        render_lines_docx(item, sz, false, kit, out);
        out.push_str("</w:p>\n");
    }
}

fn render_divider(kit: &KitSpec, out: &mut String) {
    let rule = hex6(&kit.palette.rule_hex);
    out.push_str(&format!(
        "<w:p><w:pPr><w:pBdr><w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"1\" w:color=\"{rule}\"/></w:pBdr>\
         <w:spacing w:before=\"120\" w:after=\"180\"/></w:pPr></w:p>\n"
    ));
}
