//! Native 16:9 vector PDF deck renderer (`#27`).

use std::collections::BTreeMap;

use frisket_model::deck::{PlacedDeck, PlacedSlide, SlideElementKind, SlideTemplate};
use frisket_model::layout::{AssetMap, PlacedDoc};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect as PdfRect, Ref, TextStr};

use crate::draw::{draw_placed_line, draw_text, hex_rgb, sub_to_pt};
use crate::draw_blocks::draw_table;
use crate::draw_tympan::{TympanVector, draw_tympan_vector};
use crate::fonts::{FontEncoder, PdfFontSlot, PdfFonts, write_embedded_font};
use crate::images::{DecodedImage, decode_png_rgb, zlib_compress};

/// Render a kernel-validated 16:9 [`PlacedDeck`] into deterministic native vector PDF 1.7 bytes.
#[must_use]
pub fn render_deck_pdf(
    deck: &PlacedDeck,
    fonts: PdfFonts<'_>,
    assets: &AssetMap,
    drawings: &BTreeMap<String, TympanVector>,
) -> Vec<u8> {
    let kit = &deck.kit;
    let page_w = sub_to_pt(kit.page.width_sub);
    let page_h = sub_to_pt(kit.page.height_sub);
    let dummy_doc = PlacedDoc {
        title: deck.title.clone(),
        subtitle: deck.subtitle.clone(),
        kit: kit.clone(),
        page_count: deck.slides.len().max(1) as u32,
        blocks: Vec::new(),
    };
    let encoder = FontEncoder::build(&dummy_doc, fonts);
    let decoded_images = decode_deck_images(deck, assets, drawings);

    let mut pdf = Pdf::new();
    let mut next_id = 1i32;
    let mut alloc = || {
        let r = Ref::new(next_id);
        next_id += 1;
        r
    };

    let catalog_id = alloc();
    let page_tree_id = alloc();
    let outline_id = alloc();
    let font_ids = [
        (
            PdfFontSlot::Regular,
            (alloc(), alloc(), alloc(), alloc(), alloc()),
        ),
        (
            PdfFontSlot::Italic,
            (alloc(), alloc(), alloc(), alloc(), alloc()),
        ),
        (
            PdfFontSlot::Mono,
            (alloc(), alloc(), alloc(), alloc(), alloc()),
        ),
    ];

    let mut image_refs: BTreeMap<String, (String, Ref)> = BTreeMap::new();
    for (idx, src) in decoded_images.keys().enumerate() {
        image_refs.insert(src.clone(), (format!("Im{}", idx + 1), alloc()));
    }

    let slide_count = deck.slides.len().max(1);
    let page_ids: Vec<Ref> = (0..slide_count).map(|_| alloc()).collect();
    let content_ids: Vec<Ref> = (0..slide_count).map(|_| alloc()).collect();
    let outline_item_ids: Vec<Ref> = (0..deck.slides.len()).map(|_| alloc()).collect();

    let mut catalog = pdf.catalog(catalog_id);
    catalog.pages(page_tree_id);
    if !outline_item_ids.is_empty() {
        catalog.outlines(outline_id);
    }
    catalog.finish();

    pdf.pages(page_tree_id)
        .kids(page_ids.iter().copied())
        .count(slide_count as i32)
        .finish();

    write_slide_outlines(
        &mut pdf,
        outline_id,
        &outline_item_ids,
        &deck.slides,
        &page_ids,
        page_h,
    );
    for (slot, refs) in &font_ids {
        write_embedded_font(&mut pdf, *refs, encoder.subset(*slot));
    }
    for (src, img) in &decoded_images {
        if let Some((_, img_ref)) = image_refs.get(src) {
            let mut xobj = pdf.image_xobject(*img_ref, &img.rgb_compressed);
            xobj.filter(Filter::FlateDecode);
            xobj.width(img.width as i32)
                .height(img.height as i32)
                .color_space()
                .device_rgb();
            xobj.bits_per_component(8);
            xobj.finish();
        }
    }

    for (idx, slide) in deck.slides.iter().enumerate() {
        let stream =
            build_slide_stream(deck, slide, page_w, page_h, &encoder, &image_refs, drawings);
        let compressed = zlib_compress(&stream);
        pdf.stream(content_ids[idx], &compressed)
            .filter(Filter::FlateDecode)
            .finish();

        let mut page = pdf.page(page_ids[idx]);
        page.parent(page_tree_id);
        page.media_box(PdfRect::new(0.0, 0.0, page_w, page_h));
        page.contents(content_ids[idx]);
        let mut res = page.resources();
        let mut fonts_dict = res.fonts();
        for (slot, (type0_id, _, _, _, _)) in &font_ids {
            fonts_dict.pair(Name(slot.pdf_name()), *type0_id);
        }
        fonts_dict.finish();
        if !image_refs.is_empty() {
            let mut xobjs = res.x_objects();
            for (im_name, im_ref) in image_refs.values() {
                xobjs.pair(Name(im_name.as_bytes()), *im_ref);
            }
            xobjs.finish();
        }
        res.finish();
        page.finish();
    }

    pdf.finish()
}

fn decode_deck_images(
    deck: &PlacedDeck,
    assets: &AssetMap,
    drawings: &BTreeMap<String, TympanVector>,
) -> BTreeMap<String, DecodedImage> {
    let mut out = BTreeMap::new();
    for slide in &deck.slides {
        for el in &slide.elements {
            if let SlideElementKind::Figure { src, .. } = &el.kind
                && !src.is_empty()
                && !drawings.contains_key(src)
                && !out.contains_key(src)
                && let Some(raw) = assets.pngs.get(src)
                && let Some(img) = decode_png_rgb(raw)
            {
                out.insert(src.clone(), img);
            }
        }
    }
    out
}

fn write_slide_outlines(
    pdf: &mut Pdf,
    outline_id: Ref,
    item_ids: &[Ref],
    slides: &[PlacedSlide],
    page_ids: &[Ref],
    page_h: f32,
) {
    let (Some(&first), Some(&last)) = (item_ids.first(), item_ids.last()) else {
        return;
    };
    pdf.outline(outline_id)
        .first(first)
        .last(last)
        .count(item_ids.len() as i32)
        .finish();
    for (idx, slide) in slides.iter().enumerate() {
        let mut item = pdf.outline_item(item_ids[idx]);
        item.parent(outline_id);
        let label = format!("{}. {}", slide.index, slide.title_lines.join(" "));
        item.title(TextStr(&label));
        if idx > 0 {
            item.prev(item_ids[idx - 1]);
        }
        if idx + 1 < item_ids.len() {
            item.next(item_ids[idx + 1]);
        }
        if let Some(&target_page) = page_ids.get(idx) {
            item.dest().page(target_page).xyz(0.0, page_h, None);
        }
        item.finish();
    }
}

#[allow(clippy::too_many_arguments)]
fn build_slide_stream(
    deck: &PlacedDeck,
    slide: &PlacedSlide,
    page_w: f32,
    page_h: f32,
    enc: &FontEncoder<'_>,
    image_refs: &BTreeMap<String, (String, Ref)>,
    drawings: &BTreeMap<String, TympanVector>,
) -> Vec<u8> {
    let kit = &deck.kit;
    let mut content = Content::new();
    let paper = hex_rgb(&kit.palette.paper_hex);
    let accent = hex_rgb(&kit.palette.accent_hex);
    let ink = hex_rgb(&kit.palette.ink_hex);
    let muted = hex_rgb(&kit.palette.muted_hex);

    content.set_fill_rgb(paper.0, paper.1, paper.2);
    content.rect(0.0, 0.0, page_w, page_h).fill_nonzero();
    content.set_fill_rgb(accent.0, accent.1, accent.2);
    content.rect(0.0, page_h - 3.0, page_w, 3.0).fill_nonzero();

    let mx = sub_to_pt(kit.page.margin_x_sub);
    let my = sub_to_pt(kit.page.margin_y_sub);
    if !matches!(
        slide.template,
        SlideTemplate::Title | SlideTemplate::Section | SlideTemplate::Statement
    ) {
        let sz = sub_to_pt(kit.scale.h1_size_sub);
        for (li, line) in slide.title_lines.iter().enumerate() {
            draw_text(
                &mut content,
                PdfFontSlot::Regular,
                sz,
                mx,
                page_h - my - sz - (li as f32) * 28.0,
                ink,
                &enc.encode(PdfFontSlot::Regular, line),
            );
        }
    }

    for el in &slide.elements {
        draw_slide_element(&mut content, el, page_h, kit, enc, image_refs, drawings);
    }

    let footer = format!("{} / {}", slide.index, deck.slides.len());
    draw_text(
        &mut content,
        PdfFontSlot::Regular,
        10.5,
        page_w - mx - 36.0,
        14.0,
        muted,
        &enc.encode(PdfFontSlot::Regular, &footer),
    );
    content.finish().to_vec()
}

#[allow(clippy::too_many_arguments)]
fn draw_slide_element(
    content: &mut Content,
    el: &frisket_model::deck::PlacedSlideElement,
    page_h: f32,
    kit: &frisket_model::layout::KitSpec,
    enc: &FontEncoder<'_>,
    image_refs: &BTreeMap<String, (String, Ref)>,
    drawings: &BTreeMap<String, TympanVector>,
) {
    let x0 = sub_to_pt(el.rect.x0);
    let x1 = sub_to_pt(el.rect.x1);
    let top_y = page_h - sub_to_pt(el.rect.y0);
    let bot_y = page_h - sub_to_pt(el.rect.y1);
    let w = (x1 - x0).max(0.0);
    let h = (top_y - bot_y).max(0.0);
    let ink = hex_rgb(&kit.palette.ink_hex);
    let muted = hex_rgb(&kit.palette.muted_hex);
    let accent = hex_rgb(&kit.palette.accent_hex);

    match &el.kind {
        SlideElementKind::HeroTitle {
            title_lines,
            subtitle,
            kicker,
        } => {
            let mut y = top_y - 16.0;
            if let Some(k) = kicker {
                draw_text(
                    content,
                    PdfFontSlot::Regular,
                    11.0,
                    x0,
                    y,
                    accent,
                    &enc.encode(PdfFontSlot::Regular, &k.to_uppercase()),
                );
                y -= 24.0;
            }
            for line in title_lines {
                draw_text(
                    content,
                    PdfFontSlot::Regular,
                    28.0,
                    x0,
                    y - 12.0,
                    ink,
                    &enc.encode(PdfFontSlot::Regular, line),
                );
                y -= 34.0;
            }
            if let Some(sub) = subtitle {
                draw_text(
                    content,
                    PdfFontSlot::Regular,
                    14.5,
                    x0,
                    y - 12.0,
                    muted,
                    &enc.encode(PdfFontSlot::Regular, sub),
                );
            }
        }
        SlideElementKind::TextSlot {
            body_size_sub,
            paragraphs,
            bullets,
            ..
        } => {
            let sz = sub_to_pt(*body_size_sub);
            let lead = sz * 1.4;
            let mut y = top_y - sz;
            for p in paragraphs {
                for line in p {
                    draw_placed_line(content, x0, y, sz, kit, line, enc);
                    y -= lead;
                }
                y -= 6.0;
            }
            for b in bullets {
                draw_text(
                    content,
                    PdfFontSlot::Regular,
                    sz,
                    x0,
                    y,
                    accent,
                    &enc.encode(PdfFontSlot::Regular, "•"),
                );
                for line in b {
                    draw_placed_line(content, x0 + 14.0, y, sz, kit, line, enc);
                    y -= lead;
                }
                y -= 4.0;
            }
        }
        SlideElementKind::Card {
            role,
            title_lines,
            body_size_sub,
            paragraphs,
            bullets,
        } => {
            let (wash, solid, txt) = kit
                .role(role)
                .map(|r| {
                    (
                        hex_rgb(&r.wash_hex),
                        hex_rgb(&r.solid_hex),
                        hex_rgb(&r.text_hex),
                    )
                })
                .unwrap_or((hex_rgb(&kit.palette.surface_hex), accent, ink));
            let rule = hex_rgb(&kit.palette.rule_hex);
            content.set_fill_rgb(wash.0, wash.1, wash.2);
            content.rect(x0, bot_y, w, h).fill_nonzero();
            content.set_fill_rgb(solid.0, solid.1, solid.2);
            content.rect(x0, top_y - 3.5, w, 3.5).fill_nonzero();
            content.set_stroke_rgb(rule.0, rule.1, rule.2);
            content.set_line_width(0.6);
            content.rect(x0, bot_y, w, h).stroke();

            let mut y = top_y - 20.0;
            for tl in title_lines {
                draw_text(
                    content,
                    PdfFontSlot::Regular,
                    14.0,
                    x0 + 12.0,
                    y,
                    txt,
                    &enc.encode(PdfFontSlot::Regular, tl),
                );
                y -= 18.0;
            }
            let sz = sub_to_pt(*body_size_sub);
            let lead = sz * 1.38;
            y -= 4.0;
            for p in paragraphs {
                for line in p {
                    draw_placed_line(content, x0 + 12.0, y, sz, kit, line, enc);
                    y -= lead;
                }
                y -= 4.0;
            }
            for b in bullets {
                draw_text(
                    content,
                    PdfFontSlot::Regular,
                    sz,
                    x0 + 12.0,
                    y,
                    solid,
                    &enc.encode(PdfFontSlot::Regular, "•"),
                );
                for line in b {
                    draw_placed_line(content, x0 + 24.0, y, sz, kit, line, enc);
                    y -= lead;
                }
                y -= 3.0;
            }
        }
        SlideElementKind::Table {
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
        SlideElementKind::Figure { src, caption, .. } => {
            if let Some(vec_fig) = drawings.get(src) {
                draw_tympan_vector(content, vec_fig, x0, bot_y + 14.0, w, (h - 14.0).max(1.0));
            } else if let Some((im_name, _)) = image_refs.get(src) {
                content.save_state();
                content.transform([w, 0.0, 0.0, (h - 14.0).max(1.0), x0, bot_y + 14.0]);
                content.x_object(Name(im_name.as_bytes()));
                content.restore_state();
            }
            if !caption.is_empty() {
                draw_text(
                    content,
                    PdfFontSlot::Regular,
                    10.5,
                    x0,
                    bot_y + 2.0,
                    muted,
                    &enc.encode(PdfFontSlot::Regular, caption),
                );
            }
        }
    }
}
