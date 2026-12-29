//! DrawingML slide XML & Speaker Notes XML emitter in exact `sub / 4` EMUs (`#28`).

use std::collections::BTreeMap;

use frisket_kernel::{SUB_PER_PT, pt_to_sub};
use frisket_model::deck::{
    PlacedDeck, PlacedSlide, PlacedSlideElement, SlideElementKind, SlideTemplate,
};
use frisket_model::layout::{KitSpec, PlacedLine};

use crate::shapes::{pic_shape, rect_shape, table_frame, text_box};
use crate::xml::{hex6, sub_to_emu, xml_esc};

/// Build `ppt/slides/slide{N}.xml` and its relationship entries.
pub(crate) fn build_slide_xml(
    deck: &PlacedDeck,
    slide: &PlacedSlide,
    media_map: &BTreeMap<String, String>,
) -> (String, Vec<(String, String, String)>) {
    let kit = &deck.kit;
    let paper = hex6(&kit.palette.paper_hex);
    let accent = hex6(&kit.palette.accent_hex);
    let ink = hex6(&kit.palette.ink_hex);
    let muted = hex6(&kit.palette.muted_hex);
    let page_w = sub_to_emu(kit.page.width_sub);
    let mx = sub_to_emu(kit.page.margin_x_sub);
    let my = sub_to_emu(kit.page.margin_y_sub);
    let mut rels = vec![(
        "rId1".to_owned(),
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout"
            .to_owned(),
        "../slideLayouts/slideLayout1.xml".to_owned(),
    )];
    let mut next_rid = 2usize;
    let mut next_shape_id = 2u32;

    let mut body = String::new();
    // Top 3pt accent bar across slide canvas.
    body.push_str(&rect_shape(
        next_shape_id,
        "accent-bar",
        0,
        0,
        page_w,
        sub_to_emu(pt_to_sub(3)),
        &accent,
        None,
        false,
    ));
    next_shape_id += 1;

    // Slide header title for content templates.
    if !slide.title_lines.is_empty()
        && !matches!(
            slide.template,
            SlideTemplate::Title | SlideTemplate::Section | SlideTemplate::Statement
        )
    {
        let title_w = page_w - 2 * mx;
        let title_h = sub_to_emu(pt_to_sub(34) * (slide.title_lines.len() as i32));
        body.push_str(&text_box(
            next_shape_id,
            &format!("{}-title", slide.id),
            mx,
            my,
            title_w,
            title_h,
            &kit.fonts.heading,
            2400,
            true,
            &ink,
            &slide.title_lines,
        ));
        next_shape_id += 1;
    }

    for el in &slide.elements {
        emit_element(
            el,
            kit,
            media_map,
            &mut next_shape_id,
            &mut next_rid,
            &mut rels,
            &mut body,
        );
    }

    // Subtle slide number footer.
    let footer = format!("{} / {}", slide.index, deck.slides.len());
    let fy = sub_to_emu(kit.page.height_sub - pt_to_sub(24));
    body.push_str(&text_box(
        next_shape_id,
        "slide-footer",
        page_w - mx - sub_to_emu(pt_to_sub(64)),
        fy,
        sub_to_emu(pt_to_sub(64)),
        sub_to_emu(pt_to_sub(18)),
        &kit.fonts.body,
        1050,
        false,
        &muted,
        &[footer],
    ));

    if !slide.notes.is_empty() {
        let rid = format!("rId{next_rid}");
        rels.push((
            rid,
            "http://schemas.openxmlformats.org/officeDocument/2006/relationships/notesSlide"
                .to_owned(),
            format!("../notesSlides/notesSlide{}.xml", slide.index),
        ));
    }

    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<p:sld xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\n\
  <p:cSld>\n\
    <p:bg><p:bgPr><a:solidFill><a:srgbClr val=\"{paper}\"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>\n\
    <p:spTree>\n\
      <p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>\n\
      <p:grpSpPr/>\n\
{body}\
    </p:spTree>\n\
  </p:cSld>\n\
</p:sld>\n"
    );
    (xml, rels)
}

pub(crate) fn build_rels_xml(rels: &[(String, String, String)]) -> String {
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n",
    );
    for (id, ty, target) in rels {
        s.push_str(&format!(
            "  <Relationship Id=\"{id}\" Type=\"{ty}\" Target=\"{target}\"/>\n"
        ));
    }
    s.push_str("</Relationships>\n");
    s
}

pub(crate) fn build_notes_xml(slide_index: u32, notes: &str) -> String {
    let escaped = xml_esc(notes);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<p:notes xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\n\
  <p:cSld><p:spTree>\n\
    <p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>\n\
    <p:sp><p:nvSpPr><p:cNvPr id=\"2\" name=\"Notes {slide_index}\"/><p:cNvSpPr/><p:nvPr><p:ph type=\"body\" idx=\"1\"/></p:nvPr></p:nvSpPr>\
<p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang=\"en-US\" sz=\"1200\"/><a:t>{escaped}</a:t></a:r></a:p></p:txBody></p:sp>\n\
  </p:spTree></p:cSld>\n\
</p:notes>\n"
    )
}

fn emit_element(
    el: &PlacedSlideElement,
    kit: &KitSpec,
    media_map: &BTreeMap<String, String>,
    next_id: &mut u32,
    next_rid: &mut usize,
    rels: &mut Vec<(String, String, String)>,
    body: &mut String,
) {
    let x = sub_to_emu(el.rect.x0);
    let y = sub_to_emu(el.rect.y0);
    let cx = sub_to_emu(el.rect.x1 - el.rect.x0).max(1);
    let cy = sub_to_emu(el.rect.y1 - el.rect.y0).max(1);
    let ink = hex6(&kit.palette.ink_hex);
    let muted = hex6(&kit.palette.muted_hex);
    let rule = hex6(&kit.palette.rule_hex);

    match &el.kind {
        SlideElementKind::HeroTitle {
            title_lines,
            subtitle,
            kicker,
        } => {
            let mut lines = Vec::new();
            if let Some(k) = kicker {
                lines.push(k.to_uppercase());
            }
            lines.extend(title_lines.iter().cloned());
            if let Some(sub) = subtitle {
                lines.push(sub.clone());
            }
            body.push_str(&text_box(
                *next_id,
                &el.object_id,
                x,
                y,
                cx,
                cy,
                &kit.fonts.heading,
                2800,
                true,
                &ink,
                &lines,
            ));
            *next_id += 1;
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
                .map(|r| (hex6(&r.wash_hex), hex6(&r.solid_hex), hex6(&r.text_hex)))
                .unwrap_or_else(|| {
                    (
                        hex6(&kit.palette.surface_hex),
                        hex6(&kit.palette.accent_hex),
                        ink.clone(),
                    )
                });
            body.push_str(&rect_shape(
                *next_id,
                &el.object_id,
                x,
                y,
                cx,
                cy,
                &wash,
                Some(&rule),
                true,
            ));
            *next_id += 1;
            body.push_str(&rect_shape(
                *next_id,
                &format!("{}-bar", el.object_id),
                x,
                y,
                cx,
                sub_to_emu(pt_to_sub(4)),
                &solid,
                None,
                false,
            ));
            *next_id += 1;
            let mut lines = title_lines.clone();
            append_lines(&mut lines, paragraphs, false);
            append_lines(&mut lines, bullets, true);
            let sz_c = ((*body_size_sub as i64) * 100 / i64::from(SUB_PER_PT)).max(1200);
            body.push_str(&text_box(
                *next_id,
                &format!("{}-txt", el.object_id),
                x + sub_to_emu(pt_to_sub(10)),
                y + sub_to_emu(pt_to_sub(10)),
                (cx - sub_to_emu(pt_to_sub(20))).max(1),
                (cy - sub_to_emu(pt_to_sub(16))).max(1),
                &kit.fonts.body,
                sz_c,
                false,
                &txt,
                &lines,
            ));
            *next_id += 1;
        }
        SlideElementKind::TextSlot {
            body_size_sub,
            paragraphs,
            bullets,
            ..
        } => {
            let mut lines = Vec::new();
            append_lines(&mut lines, paragraphs, false);
            append_lines(&mut lines, bullets, true);
            let sz_c = ((*body_size_sub as i64) * 100 / i64::from(SUB_PER_PT)).max(1350);
            body.push_str(&text_box(
                *next_id,
                &el.object_id,
                x,
                y,
                cx,
                cy,
                &kit.fonts.body,
                sz_c,
                false,
                &ink,
                &lines,
            ));
            *next_id += 1;
        }
        SlideElementKind::Table {
            col_widths_sub,
            rows,
            ..
        } => {
            body.push_str(&table_frame(
                *next_id,
                &el.object_id,
                x,
                y,
                cx,
                cy,
                col_widths_sub,
                rows,
                kit,
            ));
            *next_id += 1;
        }
        SlideElementKind::Figure { src, caption, .. } => {
            if let Some(media_file) = media_map.get(src) {
                let rid = format!("rId{}", *next_rid);
                *next_rid += 1;
                rels.push((
                    rid.clone(),
                    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image"
                        .to_owned(),
                    format!("../media/{media_file}"),
                ));
                body.push_str(&pic_shape(*next_id, &el.object_id, &rid, x, y, cx, cy));
                *next_id += 1;
            } else {
                body.push_str(&text_box(
                    *next_id,
                    &el.object_id,
                    x,
                    y,
                    cx,
                    cy,
                    &kit.fonts.mono,
                    1200,
                    false,
                    &muted,
                    &[format!("[Figure: {src}] {caption}")],
                ));
                *next_id += 1;
            }
        }
    }
}

fn append_lines(out: &mut Vec<String>, groups: &[Vec<PlacedLine>], bullet: bool) {
    for g in groups {
        let joined: String = g
            .iter()
            .map(|l| l.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        if !joined.is_empty() {
            if bullet {
                out.push(format!("• {joined}"));
            } else {
                out.push(joined);
            }
        }
    }
}
