//! Object-ID Google Slides reconciler (`#29`, `#33`), gated by Lean-proved `frisket-kernel::patch`.
//!
//! Supports both `v1` (`frisket.slide-snapshot/v1`) and `v2` (`frisket.slide-snapshot/v2`):
//! - Resolves target elements by `live_el.frisket_key` (recovered from `.pptx` `<p:cNvPr title>`)
//!   with fallback to exact `live_el.object_id`.
//! - Emits rich per-run `SlidePatchOpV2` updates preserving kit typography & colors.
//! - Checks table `(row, col)` bounds (`C007`) and elides unchanged `3×` PNG blobs by SHA-256.

use std::collections::{BTreeMap, BTreeSet};

use frisket_kernel::patch::slide_object_patch_safe;
use frisket_model::deck::{PlacedDeck, SlideElementKind};
use frisket_model::diag::{Diagnostic, Severity};
use frisket_model::layout::AssetMap;
use frisket_model::patch::{
    LiveSlideElement, LiveSlideSnapshot, SLIDE_PATCH_SCHEMA, SLIDE_PATCH_SCHEMA_V2,
    SLIDE_SNAPSHOT_SCHEMA_V2, SlidePatchBundle, SlidePatchOp, SlidePatchOpV2,
};

use crate::slides_ops::{SlidePatchSink, emit_element_patch};

/// Reconcile a target [`PlacedDeck`] against a [`LiveSlideSnapshot`], emitting in-place Object-ID
/// updates (`v1` or `v2`) that preserve reviewer comments and elide unchanged `3×` PNG blobs.
#[must_use]
pub fn diff_slide_deck(
    live: &LiveSlideSnapshot,
    target: &PlacedDeck,
    assets: &AssetMap,
) -> (SlidePatchBundle, Vec<Diagnostic>) {
    let is_v2 = live.schema == SLIDE_SNAPSHOT_SCHEMA_V2;
    let mut diags = Vec::new();
    let mut ops = Vec::new();
    let mut v2_ops = Vec::new();
    let mut image_ops = Vec::new();
    let mut blobs = BTreeMap::new();

    let mut live_by_key: BTreeMap<&str, &LiveSlideElement> = BTreeMap::new();
    for e in &live.elements {
        live_by_key.insert(e.object_id.as_str(), e);
        if let Some(key) = e.frisket_key.as_deref() {
            live_by_key.insert(key, e);
        }
    }
    let mut touched_live_ids = BTreeSet::new();

    for (s_idx, slide) in target.slides.iter().enumerate() {
        let live_slide_id = live
            .slide_ids
            .iter()
            .find(|id| *id == &slide.id)
            .or_else(|| is_v2.then(|| live.slide_ids.get(s_idx)).flatten());
        let Some(live_slide_id) = live_slide_id else {
            continue;
        };
        if !slide.notes.is_empty() {
            if is_v2 {
                v2_ops.push(SlidePatchOpV2::UpdateNotes {
                    slide_id: live_slide_id.clone(),
                    notes: slide.notes.clone(),
                });
            } else {
                ops.push(SlidePatchOp::UpdateNotes {
                    slide_id: live_slide_id.clone(),
                    notes: slide.notes.clone(),
                });
            }
        }
        let mut sink = SlidePatchSink {
            is_v2,
            ops: &mut ops,
            v2_ops: &mut v2_ops,
            image_ops: &mut image_ops,
            blobs: &mut blobs,
            diags: &mut diags,
        };
        for el in &slide.elements {
            let Some(&live_el) = live_by_key.get(el.object_id.as_str()) else {
                continue;
            };
            touched_live_ids.insert(live_el.object_id.as_str());
            let want_kind = match &el.kind {
                SlideElementKind::Figure { .. } => "image",
                SlideElementKind::Table { .. } => "table",
                _ => "shape",
            };
            if !slide_object_patch_safe(
                true,
                true,
                live_el.kind == want_kind,
                live_el.has_unresolved_comment,
                false,
            ) {
                sink.diags.push(Diagnostic {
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
            emit_element_patch(
                &live_el.slide_id,
                el,
                live_el,
                &target.kit,
                assets,
                &mut sink,
            );
        }
    }

    // Refuse removing any live slide element that carries an unresolved reviewer comment.
    for live_el in &live.elements {
        if !touched_live_ids.contains(live_el.object_id.as_str())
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
        schema: if is_v2 {
            SLIDE_PATCH_SCHEMA_V2
        } else {
            SLIDE_PATCH_SCHEMA
        }
        .to_owned(),
        presentation_id: live.presentation_id.clone(),
        base_revision_id: live.revision_id.clone(),
        strict: true,
        ops,
        v2_ops,
        image_ops,
        blobs,
    };
    (bundle, diags)
}
