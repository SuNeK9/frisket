//! Object-ID Google Slides reconciler (`#29`), gated by Lean-proved `frisket-kernel::patch`.

use std::collections::BTreeMap;

use frisket_kernel::patch::slide_object_patch_safe;
use frisket_model::deck::{PlacedDeck, SlideElementKind};
use frisket_model::diag::{Diagnostic, Severity};
use frisket_model::layout::AssetMap;
use frisket_model::patch::{
    LiveSlideElement, LiveSlideSnapshot, SLIDE_PATCH_SCHEMA, SlidePatchBundle, SlidePatchOp,
};

/// Reconcile a target [`PlacedDeck`] against a [`LiveSlideSnapshot`], emitting in-place Object-ID
/// updates (`UpdateShapeText`, `ReplaceImageBlob`, `UpdateNotes`) that preserve reviewer comments.
#[must_use]
pub fn diff_slide_deck(
    live: &LiveSlideSnapshot,
    target: &PlacedDeck,
    assets: &AssetMap,
) -> (SlidePatchBundle, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let mut ops = Vec::new();
    let live_by_id: BTreeMap<&str, &LiveSlideElement> = live
        .elements
        .iter()
        .map(|e| (e.object_id.as_str(), e))
        .collect();
    let mut touched_ids = std::collections::BTreeSet::new();

    for slide in &target.slides {
        let slide_exists = live.slide_ids.iter().any(|id| id == &slide.id);
        if !slide_exists {
            continue;
        }
        if !slide.notes.is_empty() {
            ops.push(SlidePatchOp::UpdateNotes {
                slide_id: slide.id.clone(),
                notes: slide.notes.clone(),
            });
        }
        for el in &slide.elements {
            touched_ids.insert(el.object_id.as_str());
            let Some(live_el) = live_by_id.get(el.object_id.as_str()) else {
                continue;
            };
            let want_kind = match &el.kind {
                SlideElementKind::Figure { .. } => "image",
                SlideElementKind::Table { .. } => "table",
                _ => "shape",
            };
            let same_kind = live_el.kind == want_kind;
            if !slide_object_patch_safe(
                slide_exists,
                true,
                same_kind,
                live_el.has_unresolved_comment,
                false,
            ) {
                diags.push(Diagnostic {
                    code: "C002".to_owned(),
                    severity: Severity::Error,
                    message: format!(
                        "live slide element `{}` has kind `{}` but target requires `{want_kind}`",
                        el.object_id, live_el.kind
                    ),
                    span: None,
                    fixes: Vec::new(),
                });
                continue;
            }
            emit_element_patch(slide.id.as_str(), el, live_el, assets, &mut ops);
        }
    }

    // Refuse removing any live slide element that carries an unresolved reviewer comment.
    for live_el in &live.elements {
        if !touched_ids.contains(live_el.object_id.as_str())
            && !slide_object_patch_safe(true, true, true, live_el.has_unresolved_comment, true)
        {
            diags.push(Diagnostic {
                code: "C002".to_owned(),
                severity: Severity::Error,
                message: format!(
                    "reconciliation would delete slide element `{}` which has an unresolved reviewer comment",
                    live_el.object_id
                ),
                span: None,
                fixes: Vec::new(),
            });
        }
    }

    let bundle = SlidePatchBundle {
        schema: SLIDE_PATCH_SCHEMA.to_owned(),
        presentation_id: live.presentation_id.clone(),
        base_revision_id: live.revision_id.clone(),
        ops,
    };
    (bundle, diags)
}

fn emit_element_patch(
    slide_id: &str,
    el: &frisket_model::deck::PlacedSlideElement,
    live_el: &LiveSlideElement,
    assets: &AssetMap,
    ops: &mut Vec<SlidePatchOp>,
) {
    match &el.kind {
        SlideElementKind::Figure { src, .. } => {
            if let Some(png) = assets.pngs.get(src) {
                ops.push(SlidePatchOp::ReplaceImageBlob {
                    slide_id: slide_id.to_owned(),
                    object_id: el.object_id.clone(),
                    mime: "image/png".to_owned(),
                    base64: encode_b64(png),
                });
            }
        }
        SlideElementKind::Table { rows, .. } => {
            for (r_idx, row) in rows.iter().enumerate() {
                for (c_idx, cell) in row.cells.iter().enumerate() {
                    let text: String = cell
                        .lines
                        .iter()
                        .map(|l| l.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" ");
                    ops.push(SlidePatchOp::UpdateTableCell {
                        slide_id: slide_id.to_owned(),
                        object_id: el.object_id.clone(),
                        row: r_idx,
                        col: c_idx,
                        text,
                    });
                }
            }
        }
        SlideElementKind::Card {
            metric,
            title_lines,
            paragraphs,
            bullets,
            ..
        } => {
            let mut parts = Vec::new();
            if let Some(m) = metric {
                parts.push(m.clone());
            }
            parts.extend(title_lines.iter().cloned());
            for p in paragraphs {
                parts.push(
                    p.iter()
                        .map(|l| l.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
            for b in bullets {
                parts.push(format!(
                    "• {}",
                    b.iter()
                        .map(|l| l.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                ));
            }
            let text = parts.join("\n");
            if live_el.text.as_deref() != Some(text.as_str()) {
                ops.push(SlidePatchOp::UpdateShapeText {
                    slide_id: slide_id.to_owned(),
                    object_id: el.object_id.clone(),
                    text,
                });
            }
        }
        SlideElementKind::TextSlot {
            paragraphs,
            bullets,
            ..
        } => {
            let mut parts = Vec::new();
            for p in paragraphs {
                parts.push(
                    p.iter()
                        .map(|l| l.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" "),
                );
            }
            for b in bullets {
                parts.push(format!(
                    "• {}",
                    b.iter()
                        .map(|l| l.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" ")
                ));
            }
            let text = parts.join("\n");
            if live_el.text.as_deref() != Some(text.as_str()) {
                ops.push(SlidePatchOp::UpdateShapeText {
                    slide_id: slide_id.to_owned(),
                    object_id: el.object_id.clone(),
                    text,
                });
            }
        }
        SlideElementKind::HeroTitle {
            title_lines,
            subtitle,
            ..
        } => {
            let mut parts = title_lines.clone();
            if let Some(sub) = subtitle {
                parts.push(sub.clone());
            }
            let text = parts.join("\n");
            if live_el.text.as_deref() != Some(text.as_str()) {
                ops.push(SlidePatchOp::UpdateShapeText {
                    slide_id: slide_id.to_owned(),
                    object_id: el.object_id.clone(),
                    text,
                });
            }
        }
    }
}

fn encode_b64(input: &[u8]) -> String {
    const ALPHA: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let (chunks, rem) = input.as_chunks::<3>();
    for c in chunks {
        let n = (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2]);
        out.push(ALPHA[((n >> 18) & 63) as usize] as char);
        out.push(ALPHA[((n >> 12) & 63) as usize] as char);
        out.push(ALPHA[((n >> 6) & 63) as usize] as char);
        out.push(ALPHA[(n & 63) as usize] as char);
    }
    if rem.len() == 1 {
        let n = u32::from(rem[0]) << 16;
        out.push(ALPHA[((n >> 18) & 63) as usize] as char);
        out.push(ALPHA[((n >> 12) & 63) as usize] as char);
        out.push_str("==");
    } else if rem.len() == 2 {
        let n = (u32::from(rem[0]) << 16) | (u32::from(rem[1]) << 8);
        out.push(ALPHA[((n >> 18) & 63) as usize] as char);
        out.push(ALPHA[((n >> 12) & 63) as usize] as char);
        out.push(ALPHA[((n >> 6) & 63) as usize] as char);
        out.push('=');
    }
    out
}
