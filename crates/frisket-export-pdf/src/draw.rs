//! PDF page chrome, core block dispatch, and inline text-line rendering.

use std::collections::BTreeMap;

use frisket_kernel::SUB_PER_PT;
use frisket_model::layout::{KitSpec, PlacedBlock, PlacedKind, PlacedLine, RunStyle};
use pdf_writer::{Content, Name, Ref, Str};

use crate::draw_blocks::{
    draw_banner, draw_callout, draw_figure, draw_heading, draw_list, draw_table,
};
use crate::draw_tympan::TympanVector;
use crate::fonts::{FontEncoder, PdfFontSlot};

pub(crate) fn sub_to_pt(sub: i32) -> f32 {
    (f64::from(sub) / f64::from(SUB_PER_PT)) as f32
}

pub(crate) fn hex_rgb(hex: &str) -> (f32, f32, f32) {
    let h = hex.strip_prefix('#').unwrap_or(hex);
    if h.len() != 6 {
        return (0.0, 0.0, 0.0);
    }
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(0);
    (
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
    )
}

pub(crate) fn draw_running_chrome(
    content: &mut Content,
    page_num: u32,
    page_count: u32,
    title: &str,
    kit: &KitSpec,
    enc: &FontEncoder<'_>,
) {
    let page_w = sub_to_pt(kit.page.width_sub);
    let page_h = sub_to_pt(kit.page.height_sub);
    let margin_x = sub_to_pt(kit.page.margin_x_sub);
    let right_x = page_w - margin_x;
    let header_y = page_h - 42.0;
    let footer_y = 38.0;
    let muted = hex_rgb(&kit.palette.muted_hex);
    let rule = hex_rgb(&kit.palette.rule_hex);

    content.set_stroke_rgb(rule.0, rule.1, rule.2);
    content.set_line_width(0.5);
    content
        .move_to(margin_x, header_y - 6.0)
        .line_to(right_x, header_y - 6.0)
        .stroke();
    content
        .move_to(margin_x, footer_y + 12.0)
        .line_to(right_x, footer_y + 12.0)
        .stroke();

    draw_text(
        content,
        PdfFontSlot::Regular,
        8.5,
        margin_x,
        header_y,
        muted,
        &enc.encode(PdfFontSlot::Regular, title),
    );
    let page_str = format!("Page {page_num} of {page_count}");
    draw_text(
        content,
        PdfFontSlot::Regular,
        8.5,
        right_x - 52.0,
        footer_y,
        muted,
        &enc.encode(PdfFontSlot::Regular, &page_str),
    );
}

pub(crate) fn draw_block(
    content: &mut Content,
    block: &PlacedBlock,
    page_h: f32,
    kit: &KitSpec,
    enc: &FontEncoder<'_>,
    image_refs: &BTreeMap<String, (String, Ref)>,
    drawings: &BTreeMap<String, TympanVector>,
) {
    let x0 = sub_to_pt(block.rect.x0);
    let x1 = sub_to_pt(block.rect.x1);
    let top_y = page_h - sub_to_pt(block.rect.y0);
    let bot_y = page_h - sub_to_pt(block.rect.y1);

    match &block.kind {
        PlacedKind::TitleBanner {
            title,
            subtitle,
            meta,
        } => {
            draw_banner(
                content,
                x0,
                x1,
                top_y,
                title,
                subtitle.as_deref(),
                meta,
                kit,
                enc,
            );
        }
        PlacedKind::Heading {
            level,
            number,
            text,
            ..
        } => {
            draw_heading(content, x0, top_y, *level, number, text, kit, enc);
        }
        PlacedKind::Paragraph { lines } => {
            let sz = sub_to_pt(kit.scale.body_size_sub);
            let lead = sub_to_pt(kit.scale.body_leading_sub);
            for (li, line) in lines.iter().enumerate() {
                draw_placed_line(
                    content,
                    x0,
                    top_y - sz - (li as f32) * lead,
                    sz,
                    kit,
                    line,
                    enc,
                );
            }
        }
        PlacedKind::Code { lines, .. } => draw_code(content, x0, x1, top_y, bot_y, lines, kit, enc),
        PlacedKind::Math { number, body, .. } => {
            draw_math(
                content,
                x0,
                x1,
                top_y,
                bot_y,
                number.as_deref(),
                body,
                kit,
                enc,
            );
        }
        PlacedKind::Callout {
            role,
            title,
            paragraphs,
        } => {
            draw_callout(
                content, x0, x1, top_y, bot_y, role, title, paragraphs, kit, enc,
            );
        }
        PlacedKind::Table {
            col_widths_sub,
            pad_x_sub,
            pad_y_sub,
            rows,
        } => {
            draw_table(
                content,
                x0,
                x1,
                top_y,
                col_widths_sub,
                *pad_x_sub,
                *pad_y_sub,
                rows,
                kit,
                enc,
            );
        }
        PlacedKind::Figure {
            number,
            src,
            caption,
            img_rect,
            frame,
            ..
        } => {
            draw_figure(
                content, page_h, number, src, caption, *img_rect, *frame, kit, enc, image_refs,
                drawings,
            );
        }
        PlacedKind::List { ordered, items } => {
            draw_list(content, x0, top_y, *ordered, items, kit, enc)
        }
        PlacedKind::Divider => {
            let r = hex_rgb(&kit.palette.rule_hex);
            content.set_stroke_rgb(r.0, r.1, r.2);
            content.set_line_width(0.6);
            let y = (top_y + bot_y) * 0.5;
            content.move_to(x0, y).line_to(x1, y).stroke();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_code(
    content: &mut Content,
    x0: f32,
    x1: f32,
    top_y: f32,
    bot_y: f32,
    lines: &[String],
    kit: &KitSpec,
    enc: &FontEncoder<'_>,
) {
    let surf = hex_rgb(&kit.palette.surface_hex);
    let rule = hex_rgb(&kit.palette.rule_hex);
    let ink = hex_rgb(&kit.palette.ink_hex);
    content.set_fill_rgb(surf.0, surf.1, surf.2);
    content
        .rect(x0, bot_y, x1 - x0, top_y - bot_y)
        .fill_nonzero();
    content.set_stroke_rgb(rule.0, rule.1, rule.2);
    content.set_line_width(0.6);
    content.rect(x0, bot_y, x1 - x0, top_y - bot_y).stroke();
    let sz = sub_to_pt(kit.scale.mono_size_sub);
    for (li, line) in lines.iter().enumerate() {
        let y = top_y - 10.0 - sz - (li as f32) * 13.0;
        draw_text(
            content,
            PdfFontSlot::Mono,
            sz,
            x0 + 12.0,
            y,
            ink,
            &enc.encode(PdfFontSlot::Mono, line),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_math(
    content: &mut Content,
    x0: f32,
    x1: f32,
    top_y: f32,
    bot_y: f32,
    number: Option<&str>,
    body: &str,
    kit: &KitSpec,
    enc: &FontEncoder<'_>,
) {
    let surf = hex_rgb(&kit.palette.surface_hex);
    content.set_fill_rgb(surf.0, surf.1, surf.2);
    content
        .rect(x0, bot_y, x1 - x0, top_y - bot_y)
        .fill_nonzero();
    let y = bot_y + (top_y - bot_y) * 0.35;
    draw_text(
        content,
        PdfFontSlot::Mono,
        10.0,
        x0 + 16.0,
        y,
        hex_rgb(&kit.palette.ink_hex),
        &enc.encode(PdfFontSlot::Mono, body),
    );
    if let Some(num) = number {
        draw_text(
            content,
            PdfFontSlot::Regular,
            9.0,
            x1 - 28.0,
            y,
            hex_rgb(&kit.palette.muted_hex),
            &enc.encode(PdfFontSlot::Regular, num),
        );
    }
}

pub(crate) fn draw_placed_line(
    content: &mut Content,
    start_x: f32,
    y: f32,
    base_size: f32,
    kit: &KitSpec,
    line: &PlacedLine,
    enc: &FontEncoder<'_>,
) {
    let mut x = start_x;
    let ink = hex_rgb(&kit.palette.ink_hex);
    let surf = hex_rgb(&kit.palette.surface_hex);
    let accent = hex_rgb(&kit.palette.accent_hex);

    for run in &line.runs {
        let w = sub_to_pt(run.width_sub);
        match run.style {
            RunStyle::Code => {
                let sz = sub_to_pt(kit.scale.mono_size_sub);
                content.set_fill_rgb(surf.0, surf.1, surf.2);
                content.rect(x, y - 2.5, w, sz + 4.5).fill_nonzero();
                draw_text(
                    content,
                    PdfFontSlot::Mono,
                    sz,
                    x + 2.5,
                    y,
                    ink,
                    &enc.encode(PdfFontSlot::Mono, &run.text),
                );
            }
            RunStyle::Badge => {
                let sz = sub_to_pt(kit.scale.caption_size_sub);
                let role = run.role.as_deref().unwrap_or("slate");
                let (wash, txt) = kit
                    .role(role)
                    .map(|r| (hex_rgb(&r.wash_hex), hex_rgb(&r.text_hex)))
                    .unwrap_or((surf, ink));
                content.set_fill_rgb(wash.0, wash.1, wash.2);
                content.rect(x, y - 2.5, w, sz + 4.5).fill_nonzero();
                draw_text(
                    content,
                    PdfFontSlot::Regular,
                    sz,
                    x + 5.0,
                    y,
                    txt,
                    &enc.encode(PdfFontSlot::Regular, &run.text),
                );
            }
            RunStyle::Italic => {
                draw_text(
                    content,
                    PdfFontSlot::Italic,
                    base_size,
                    x,
                    y,
                    ink,
                    &enc.encode(PdfFontSlot::Italic, &run.text),
                );
            }
            RunStyle::Link => {
                draw_text(
                    content,
                    PdfFontSlot::Regular,
                    base_size,
                    x,
                    y,
                    accent,
                    &enc.encode(PdfFontSlot::Regular, &run.text),
                );
            }
            RunStyle::Math => {
                draw_text(
                    content,
                    PdfFontSlot::Mono,
                    base_size,
                    x,
                    y,
                    ink,
                    &enc.encode(PdfFontSlot::Mono, &run.text),
                );
            }
            RunStyle::Bold | RunStyle::Regular => {
                draw_text(
                    content,
                    PdfFontSlot::Regular,
                    base_size,
                    x,
                    y,
                    ink,
                    &enc.encode(PdfFontSlot::Regular, &run.text),
                );
            }
        }
        x += w;
    }
}

pub(crate) fn draw_text(
    content: &mut Content,
    slot: PdfFontSlot,
    size_pt: f32,
    x: f32,
    y: f32,
    rgb: (f32, f32, f32),
    glyph_bytes: &[u8],
) {
    if glyph_bytes.is_empty() {
        return;
    }
    content.set_fill_rgb(rgb.0, rgb.1, rgb.2);
    content.begin_text();
    content.set_font(Name(slot.pdf_name()), size_pt);
    content.next_line(x, y);
    content.show(Str(glyph_bytes));
    content.end_text();
}
