//! Phase 2 content-addressed image diffing for Google Docs v2 (`#32`).

use std::collections::BTreeMap;

use frisket_kernel::patch::{
    MAX_CHUNK_BYTES, chunk_window_ok, image_body_slot_safe, image_table_cell_slot_safe,
};
use frisket_model::diag::{Diagnostic, Severity};
use frisket_model::layout::{AssetMap, PlacedDoc, PlacedKind};
use frisket_model::patch::{
    DocImageOp, EncodedBlob, ImageTargetSlot, LiveDocBlock, LiveSnapshot, LiveTableCell,
};
use frisket_model::sha256::{format_fig_tag, sha256_hex};

use crate::b64::encode_b64;
use crate::docs_styles::sub_to_pt;

type LiveImageIndex<'a> = BTreeMap<&'a str, (ImageTargetSlot, Option<&'a str>)>;

pub(crate) fn diff_images(
    live: &LiveSnapshot,
    target: &PlacedDoc,
    assets: &AssetMap,
    diags: &mut Vec<Diagnostic>,
) -> (Vec<DocImageOp>, BTreeMap<String, EncodedBlob>) {
    let live_imgs = index_live_images(live);
    let num_children = u32::try_from(live.blocks.len()).unwrap_or(0);
    let mut image_ops = Vec::new();
    let mut blobs = BTreeMap::new();
    for block in &target.blocks {
        match &block.kind {
            PlacedKind::Figure {
                src,
                caption,
                img_rect,
                ..
            } => {
                emit_if_changed(
                    src,
                    caption,
                    sub_to_pt(img_rect.x1 - img_rect.x0) as i32,
                    sub_to_pt(img_rect.y1 - img_rect.y0) as i32,
                    &live_imgs,
                    num_children,
                    assets,
                    &mut image_ops,
                    &mut blobs,
                    diags,
                );
            }
            PlacedKind::FigureGrid { items, .. } => {
                for item in items {
                    emit_if_changed(
                        &item.src,
                        &item.caption,
                        sub_to_pt(item.img_rect.x1 - item.img_rect.x0) as i32,
                        sub_to_pt(item.img_rect.y1 - item.img_rect.y0) as i32,
                        &live_imgs,
                        num_children,
                        assets,
                        &mut image_ops,
                        &mut blobs,
                        diags,
                    );
                }
            }
            _ => {}
        }
    }
    (image_ops, blobs)
}

fn index_live_images(live: &LiveSnapshot) -> LiveImageIndex<'_> {
    let mut live_imgs = LiveImageIndex::new();
    for block in &live.blocks {
        match block {
            LiveDocBlock::Paragraph {
                child_index,
                inline_images,
                ..
            } => {
                for img in inline_images {
                    let Some(key) = img.frisket_key.as_deref() else {
                        continue;
                    };
                    let slot = ImageTargetSlot::BodyParagraph {
                        child_index: *child_index,
                        replace_existing: true,
                    };
                    live_imgs.insert(key, (slot, img.blob_sha256.as_deref()));
                }
            }
            LiveDocBlock::Table {
                child_index, cells, ..
            } => index_table_cell_images(*child_index, cells, &mut live_imgs),
            LiveDocBlock::Other { .. } => {}
        }
    }
    live_imgs
}

fn index_table_cell_images<'a>(
    table_child_index: u32,
    cells: &'a [LiveTableCell],
    out: &mut LiveImageIndex<'a>,
) {
    for cell in cells {
        for (p_idx, para) in cell.paragraphs.iter().enumerate() {
            let cell_child_index = u32::try_from(p_idx).unwrap_or(0);
            for img in &para.inline_images {
                let Some(key) = img.frisket_key.as_deref() else {
                    continue;
                };
                let slot = ImageTargetSlot::TableCellParagraph {
                    table_child_index,
                    row: cell.row,
                    col: cell.col,
                    cell_child_index,
                    replace_existing: true,
                };
                out.insert(key, (slot, img.blob_sha256.as_deref()));
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_if_changed(
    src: &str,
    caption: &str,
    width_pt: i32,
    height_pt: i32,
    live_imgs: &LiveImageIndex<'_>,
    num_children: u32,
    assets: &AssetMap,
    image_ops: &mut Vec<DocImageOp>,
    blobs: &mut BTreeMap<String, EncodedBlob>,
    diags: &mut Vec<Diagnostic>,
) {
    let Some(png) = assets.pngs.get(src) else {
        return;
    };
    let Some((slot, live_sha)) = live_imgs.get(src) else {
        return;
    };
    let target_sha = sha256_hex(png);
    if *live_sha == Some(target_sha.as_str()) {
        return;
    }
    let valid = match slot {
        ImageTargetSlot::BodyParagraph { child_index, .. } => {
            image_body_slot_safe(*child_index, num_children, true, width_pt, height_pt)
        }
        ImageTargetSlot::TableCellParagraph {
            table_child_index,
            row,
            col,
            cell_child_index,
            ..
        } => image_table_cell_slot_safe(
            *table_child_index,
            num_children,
            true,
            *row,
            row.saturating_add(1),
            *col,
            col.saturating_add(1),
            *cell_child_index,
            cell_child_index.saturating_add(1),
            true,
            width_pt,
            height_pt,
        ),
    };
    if !valid {
        diags.push(Diagnostic {
            code: "C007".to_owned(),
            severity: Severity::Error,
            message: format!("Phase 2 image target slot out of bounds for `{src}`"),
            span: None,
            fixes: Vec::new(),
        });
        return;
    }
    let b64 = encode_b64(png);
    let total = u32::try_from(b64.len()).unwrap_or(u32::MAX);
    if total > 0 && !chunk_window_ok(0, total.min(MAX_CHUNK_BYTES), total, MAX_CHUNK_BYTES) {
        return;
    }
    blobs
        .entry(target_sha.clone())
        .or_insert_with(|| EncodedBlob {
            mime: "image/png".to_owned(),
            base64: b64,
            byte_len: u32::try_from(png.len()).unwrap_or(u32::MAX),
        });
    image_ops.push(DocImageOp {
        alt_title: format_fig_tag(src, &target_sha),
        frisket_key: src.to_owned(),
        blob_sha256: target_sha,
        slot: slot.clone(),
        width_pt,
        height_pt,
        alt_desc: if caption.is_empty() {
            src.to_owned()
        } else {
            caption.to_owned()
        },
    });
}
