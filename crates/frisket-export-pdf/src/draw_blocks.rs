//! PDF drawing helpers for rich compound blocks (callouts, tables, figures, lists).

use std::collections::BTreeMap;

use frisket_model::ast::TableAlign;
use frisket_model::layout::{FigureFrame, KitSpec, PlacedLine, PlacedRow};
use frisket_model::span::BoxRect;
use pdf_writer::{Content, Name, Ref};

use crate::draw::{draw_placed_line, draw_text, hex_rgb, sub_to_pt};
use crate::draw_tympan::{TympanVector, draw_tympan_vector};
use crate::fonts::{FontEncoder, PdfFontSlot};

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_banner(
    content: &mut Content,
    x0: f32,
    x1: f32,
    top_y: f32,
    title: &str,
    subtitle: Option<&str>,
    meta: &BTreeMap<String, String>,
    kit: &KitSpec,
    enc: &FontEncoder<'_>,
) {
    let ink = hex_rgb(&kit.palette.ink_hex);
    let muted = hex_rgb(&kit.palette.muted_hex);
    let rule = hex_rgb(&kit.palette.rule_hex);
    let mut y = top_y - 22.0;
    draw_text(
        content,
        PdfFontSlot::Regular,
        21.0,
        x0,
        y,
        ink,
        &enc.encode(PdfFontSlot::Regular, title),
    );
    if let Some(sub) = subtitle {
        y -= 18.0;
        draw_text(
            content,
            PdfFontSlot::Regular,
            11.5,
            x0,
            y,
            muted,
            &enc.encode(PdfFontSlot::Regular, sub),
        );
    }
    if meta.is_empty() {
        return;
    }
    y -= 12.0;
    content.set_stroke_rgb(rule.0, rule.1, rule.2);
    content.set_line_width(0.75);
    content.move_to(x0, y).line_to(x1, y).stroke();
    y -= 14.0;
    let col_w = (x1 - x0) / 2.0;
    for (idx, (k, v)) in meta.iter().enumerate() {
        let cx = x0 + (idx % 2) as f32 * col_w;
        let row_y = y - (idx / 2) as f32 * 15.0;
        let label = format!("{}: ", k.to_uppercase());
        draw_text(
            content,
            PdfFontSlot::Regular,
            8.0,
            cx,
            row_y,
            muted,
            &enc.encode(PdfFontSlot::Regular, &label),
        );
        draw_text(
            content,
            PdfFontSlot::Regular,
            9.0,
            cx + 62.0,
            row_y,
            ink,
            &enc.encode(PdfFontSlot::Regular, v),
        );
    }
    let bot_rule = y - (meta.len().div_ceil(2) as f32) * 15.0 + 6.0;
    content.set_stroke_rgb(rule.0, rule.1, rule.2);
    content.set_line_width(0.75);
    content.move_to(x0, bot_rule).line_to(x1, bot_rule).stroke();
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_heading(
    content: &mut Content,
    x0: f32,
    top_y: f32,
    level: u8,
    number: &str,
    text: &str,
    kit: &KitSpec,
    enc: &FontEncoder<'_>,
) {
    let (sz, line_h) = match level {
        1 => (sub_to_pt(kit.scale.h1_size_sub), 21.0),
        2 => (sub_to_pt(kit.scale.h2_size_sub), 18.0),
        _ => (sub_to_pt(kit.scale.h3_size_sub), 15.0),
    };
    let y = top_y - sz;
    let num_w = if number.is_empty() {
        0.0
    } else {
        draw_text(
            content,
            PdfFontSlot::Regular,
            sz,
            x0,
            y,
            hex_rgb(&kit.palette.muted_hex),
            &enc.encode(PdfFontSlot::Regular, number),
        );
        (number.len() as f32) * sz * 0.62 + 8.0
    };
    let ink = hex_rgb(&kit.palette.ink_hex);
    for (idx, line) in text.lines().enumerate() {
        draw_text(
            content,
            PdfFontSlot::Regular,
            sz,
            x0 + num_w,
            y - (idx as f32) * line_h,
            ink,
            &enc.encode(PdfFontSlot::Regular, line),
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_callout(
    content: &mut Content,
    x0: f32,
    x1: f32,
    top_y: f32,
    bot_y: f32,
    role: &str,
    title: &str,
    paragraphs: &[Vec<PlacedLine>],
    kit: &KitSpec,
    enc: &FontEncoder<'_>,
) {
    let role_key = match role {
        "decision" | "note" => "blue",
        "warning" => "orange",
        "risk" => "red",
        "tip" => "jade",
        other => other,
    };
    let (wash, accent, title_col) = kit
        .role(role_key)
        .map(|r| {
            (
                hex_rgb(&r.wash_hex),
                hex_rgb(&r.solid_hex),
                hex_rgb(&r.text_hex),
            )
        })
        .unwrap_or((
            hex_rgb(&kit.palette.surface_hex),
            hex_rgb(&kit.palette.accent_hex),
            hex_rgb(&kit.palette.ink_hex),
        ));

    content.set_fill_rgb(wash.0, wash.1, wash.2);
    content
        .rect(x0, bot_y, x1 - x0, top_y - bot_y)
        .fill_nonzero();
    content.set_fill_rgb(accent.0, accent.1, accent.2);
    content.rect(x0, bot_y, 3.0, top_y - bot_y).fill_nonzero();

    let mut y = top_y - 16.0;
    draw_text(
        content,
        PdfFontSlot::Regular,
        9.5,
        x0 + 14.0,
        y,
        title_col,
        &enc.encode(PdfFontSlot::Regular, title),
    );
    y -= 15.0;
    for para in paragraphs {
        for line in para {
            draw_placed_line(content, x0 + 14.0, y, 9.5, kit, line, enc);
            y -= 13.5;
        }
        y -= 3.0;
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_table(
    content: &mut Content,
    x0: f32,
    x1: f32,
    top_y: f32,
    col_widths_sub: &[i32],
    pad_x_sub: i32,
    pad_y_sub: i32,
    rows: &[PlacedRow],
    kit: &KitSpec,
    enc: &FontEncoder<'_>,
) {
    let pad_x = sub_to_pt(pad_x_sub);
    let pad_y = sub_to_pt(pad_y_sub);
    let surf = hex_rgb(&kit.palette.surface_hex);
    let muted = hex_rgb(&kit.palette.muted_hex);
    let rule = hex_rgb(&kit.palette.rule_hex);
    let mut row_top = top_y;

    for row in rows {
        let rh = sub_to_pt(row.height_sub);
        let row_bot = row_top - rh;
        if row.is_header {
            content.set_fill_rgb(surf.0, surf.1, surf.2);
            content.rect(x0, row_bot, x1 - x0, rh).fill_nonzero();
            content.set_stroke_rgb(muted.0, muted.1, muted.2);
            content.set_line_width(0.9);
        } else {
            content.set_stroke_rgb(rule.0, rule.1, rule.2);
            content.set_line_width(0.5);
        }
        content.move_to(x0, row_bot).line_to(x1, row_bot).stroke();

        let mut cx = x0;
        for (c_idx, cell) in row.cells.iter().enumerate() {
            let cw = col_widths_sub.get(c_idx).map_or(72.0, |w| sub_to_pt(*w));
            for (li, line) in cell.lines.iter().enumerate() {
                let ly = row_top - pad_y - 9.0 - (li as f32) * 13.5;
                let lw = sub_to_pt(line.width_sub);
                let lx = match cell.align {
                    TableAlign::Right => (cx + cw - pad_x - lw).max(cx + pad_x),
                    TableAlign::Center => cx + ((cw - lw) / 2.0).max(pad_x),
                    TableAlign::Left => cx + pad_x,
                };
                draw_placed_line(content, lx, ly, 9.5, kit, line, enc);
            }
            cx += cw;
        }
        row_top = row_bot;
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_figure(
    content: &mut Content,
    page_h: f32,
    number: &str,
    src: &str,
    caption: &str,
    img_rect: BoxRect,
    frame: FigureFrame,
    kit: &KitSpec,
    enc: &FontEncoder<'_>,
    image_refs: &BTreeMap<String, (String, Ref)>,
    drawings: &BTreeMap<String, TympanVector>,
) {
    let fx0 = sub_to_pt(img_rect.x0);
    let fx1 = sub_to_pt(img_rect.x1);
    let ftop = page_h - sub_to_pt(img_rect.y0);
    let fbot = page_h - sub_to_pt(img_rect.y1);
    let fw = fx1 - fx0;
    let fh = ftop - fbot;
    let surf = hex_rgb(&kit.palette.surface_hex);
    let muted = hex_rgb(&kit.palette.muted_hex);
    let rule = hex_rgb(&kit.palette.rule_hex);

    if let Some(vec_fig) = drawings.get(src) {
        draw_tympan_vector(content, vec_fig, fx0, fbot, fw, fh);
    } else if let Some((im_name, _)) = image_refs.get(src) {
        content.save_state();
        content.transform([fw, 0.0, 0.0, fh, fx0, fbot]);
        content.x_object(Name(im_name.as_bytes()));
        content.restore_state();
    } else {
        content.set_fill_rgb(surf.0, surf.1, surf.2);
        content.rect(fx0, fbot, fw, fh).fill_nonzero();
        let label = format!("[Figure: {src}]");
        draw_text(
            content,
            PdfFontSlot::Mono,
            9.0,
            fx0 + 16.0,
            fbot + fh * 0.5,
            muted,
            &enc.encode(PdfFontSlot::Mono, &label),
        );
    }

    if matches!(frame, FigureFrame::Hairline | FigureFrame::Mat) {
        content.set_stroke_rgb(rule.0, rule.1, rule.2);
        content.set_line_width(0.75);
        content.rect(fx0, fbot, fw, fh).stroke();
    }
    if !caption.is_empty() {
        let cap = format!("{number}: {caption}");
        draw_text(
            content,
            PdfFontSlot::Regular,
            9.0,
            fx0,
            fbot - 13.0,
            muted,
            &enc.encode(PdfFontSlot::Regular, &cap),
        );
    }
}

pub(crate) fn draw_list(
    content: &mut Content,
    x0: f32,
    top_y: f32,
    ordered: bool,
    items: &[Vec<PlacedLine>],
    kit: &KitSpec,
    enc: &FontEncoder<'_>,
) {
    let sz = sub_to_pt(kit.scale.body_size_sub);
    let lead = sub_to_pt(kit.scale.body_leading_sub);
    let muted = hex_rgb(&kit.palette.muted_hex);
    let mut y = top_y - sz;
    for (idx, lines) in items.iter().enumerate() {
        let marker = if ordered {
            format!("{}.", idx + 1)
        } else {
            "•".to_owned()
        };
        draw_text(
            content,
            PdfFontSlot::Regular,
            sz,
            x0 + 2.0,
            y,
            muted,
            &enc.encode(PdfFontSlot::Regular, &marker),
        );
        for line in lines {
            draw_placed_line(content, x0 + 16.0, y, sz, kit, line, enc);
            y -= lead;
        }
        y -= 3.0;
    }
}
