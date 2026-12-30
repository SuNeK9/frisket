//! Structural Google Docs v2 reconciler (`#32`): multi-tab selection (`C006`), suggesting-mode
//! refusal (`C003`), exact server Kix UTF-16 sub-paragraph/per-cell Myers diff, full-mask styling,
//! SHA-256 image deduplication, and Build-from-Empty fallback when the live tab is blank.

use std::collections::BTreeMap;

use frisket_kernel::patch::{
    comment_anchor_survives, descending_hunks_disjoint, protected_boundary_safe,
    styled_span_in_insert_ok,
};
use frisket_model::diag::{Diagnostic, Severity};
use frisket_model::layout::{AssetMap, KitSpec, PlacedDoc, PlacedKind};
use frisket_model::patch::{
    DocTextOp, DocTextStyle, LiveDocBlock, LiveSnapshot, PATCH_SCHEMA_V2, PatchBundle,
};

use crate::docs_empty::build_empty_doc_bundle;
use crate::docs_styles::{body_text_style, flatten_lines_with_runs};
use crate::docs_v2_images::diff_images;
use crate::myers::{Utf16Hunk, diff_segment_utf16, utf16_len};

/// Reconciles `target` against a `v2` [`LiveSnapshot`] (multi-tab, exact Kix coordinates,
/// SHA-256 image dedup). Returns a kernel-certified `frisket.patch/v2` bundle and diagnostics.
#[must_use]
pub fn diff_doc_v2(
    live: &LiveSnapshot,
    target: &PlacedDoc,
    assets: &AssetMap,
    tab_override: Option<&str>,
) -> (PatchBundle, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let resolved_tab = resolve_tab_id(live, tab_override, &mut diags);

    if live.has_suggestions {
        diags.push(Diagnostic {
            code: "C003".to_owned(),
            severity: Severity::Error,
            message: "live Google Doc contains unaccepted Suggesting-mode edits; accept or reject them before syncing".to_owned(),
            span: None,
            fixes: Vec::new(),
        });
    }

    if is_blank_tab(live) {
        let (bundle, empty_diags) = build_empty_doc_bundle(
            target,
            assets,
            &live.document_id,
            &live.revision_id,
            resolved_tab,
            true,
        );
        diags.extend(empty_diags);
        return (bundle, diags);
    }

    let doc_len = live.body_end_index.max(2);
    let mut hunks: Vec<(Utf16Hunk, DocTextStyle)> = Vec::new();
    let kit = &target.kit;
    let base_style = body_text_style(kit);

    // 1. Collect target prose paragraphs & tables and align against live blocks in order.
    let target_paras = collect_target_paragraphs(target, kit);
    let live_paras: Vec<(u32, u32, &str)> = live
        .blocks
        .iter()
        .filter_map(|b| match b {
            LiveDocBlock::Paragraph {
                start_index,
                end_index,
                text,
                inline_images,
                ..
            } if inline_images.is_empty() && !text.trim().is_empty() => {
                Some((*start_index, *end_index, text.as_str()))
            }
            _ => None,
        })
        .collect();

    for ((start, end, old_raw), (new_txt, style)) in live_paras.iter().zip(target_paras.iter()) {
        let old_trimmed = old_raw.trim_end_matches('\n');
        let cell_boundary = end.saturating_sub(1);
        for hunk in diff_segment_utf16(*start, old_trimmed, new_txt) {
            if hunk.end > hunk.start
                && !protected_boundary_safe(hunk.start, hunk.end, cell_boundary, doc_len)
            {
                diags.push(Diagnostic {
                    code: "C003".to_owned(),
                    severity: Severity::Error,
                    message: format!(
                        "delete [{}, {}) would touch paragraph boundary {cell_boundary}",
                        hunk.start, hunk.end
                    ),
                    span: None,
                    fixes: Vec::new(),
                });
                continue;
            }
            check_comment_safety(live, &hunk, new_txt, &mut diags);
            hunks.push((hunk, style.clone()));
        }
    }

    // 2. Per-cell Myers diff for matched tables (exact server cell start_index / end_index).
    let target_tables = collect_target_tables(target, kit);
    let live_tables: Vec<&[frisket_model::patch::LiveTableCell]> = live
        .blocks
        .iter()
        .filter_map(|b| match b {
            LiveDocBlock::Table { cells, .. } => Some(cells.as_slice()),
            _ => None,
        })
        .collect();

    for (live_cells, tgt_cells) in live_tables.iter().zip(target_tables.iter()) {
        for lc in *live_cells {
            let Some(new_txt) = tgt_cells.get(&(lc.row, lc.col)) else {
                continue;
            };
            let para_start = lc
                .paragraphs
                .first()
                .map_or(lc.start_index, |p| p.start_index);
            let para_end = lc.paragraphs.first().map_or(lc.end_index, |p| p.end_index);
            let old_trimmed = lc.text.trim_end_matches('\n');
            let cell_boundary = para_end.saturating_sub(1);
            for hunk in diff_segment_utf16(para_start, old_trimmed, new_txt) {
                if hunk.end > hunk.start
                    && !protected_boundary_safe(hunk.start, hunk.end, cell_boundary, doc_len)
                {
                    continue;
                }
                check_comment_safety(live, &hunk, new_txt, &mut diags);
                hunks.push((hunk, base_style.clone()));
            }
        }
    }

    // Sort all hunks strictly descending and certify pairwise disjointness via Lean-proved kernel.
    hunks.sort_by(|a, b| {
        b.0.start
            .cmp(&a.0.start)
            .then_with(|| b.0.end.cmp(&a.0.end))
    });
    let mut text_ops = Vec::new();
    let mut prev: Option<(u32, u32)> = None;
    for (hunk, style) in hunks {
        if let Some((ps, pe)) = prev
            && !descending_hunks_disjoint(ps, pe, hunk.start, hunk.end, doc_len)
        {
            diags.push(Diagnostic {
                code: "C007".to_owned(),
                severity: Severity::Error,
                message: format!(
                    "overlapping descending hunks [{ps},{pe}) and [{},{})",
                    hunk.start, hunk.end
                ),
                span: None,
                fixes: Vec::new(),
            });
            continue;
        }
        prev = Some((hunk.start, hunk.end));
        if hunk.end > hunk.start {
            text_ops.push(DocTextOp::DeleteRange {
                start: hunk.start,
                end: hunk.end,
            });
        }
        let ins_len = utf16_len(&hunk.insert);
        if ins_len > 0 {
            let ins_end = hunk.start.saturating_add(ins_len);
            text_ops.push(DocTextOp::InsertText {
                index: hunk.start,
                text: hunk.insert,
            });
            if styled_span_in_insert_ok(hunk.start, ins_len, hunk.start, ins_end) {
                text_ops.push(DocTextOp::StyleText {
                    start: hunk.start,
                    end: ins_end,
                    style,
                });
            }
        }
    }

    // 3. Content-addressed Phase 2 image diff (elide unchanged 3x PNGs by SHA-256).
    let (image_ops, blobs) = diff_images(live, target, assets, &mut diags);

    let bundle = PatchBundle {
        schema: PATCH_SCHEMA_V2.to_owned(),
        document_id: live.document_id.clone(),
        base_revision_id: live.revision_id.clone(),
        tab_id: resolved_tab,
        strict: true,
        ops: Vec::new(),
        text_ops,
        image_ops,
        blobs,
        expected_body_children: u32::try_from(live.blocks.len()).ok(),
    };
    (bundle, diags)
}

fn resolve_tab_id(
    live: &LiveSnapshot,
    tab_override: Option<&str>,
    diags: &mut Vec<Diagnostic>,
) -> Option<String> {
    let Some(req) = tab_override else {
        return live.tab_id.clone();
    };
    if let Some(found) = live
        .available_tabs
        .iter()
        .find(|t| t.tab_id == req || t.title == req)
    {
        return Some(found.tab_id.clone());
    }
    if live.tab_id.as_deref() == Some(req) {
        return Some(req.to_owned());
    }
    diags.push(Diagnostic {
        code: "C006".to_owned(),
        severity: Severity::Error,
        message: format!("requested tab `{req}` not found in live snapshot available_tabs"),
        span: None,
        fixes: Vec::new(),
    });
    None
}

fn is_blank_tab(live: &LiveSnapshot) -> bool {
    if live.blocks.is_empty() {
        return live.plain_text.trim().is_empty();
    }
    live.blocks.iter().all(|b| match b {
        LiveDocBlock::Paragraph {
            text,
            inline_images,
            ..
        } => text.trim().is_empty() && inline_images.is_empty(),
        LiveDocBlock::Other { .. } => true,
        LiveDocBlock::Table { .. } => false,
    })
}

fn check_comment_safety(
    live: &LiveSnapshot,
    hunk: &Utf16Hunk,
    new_text: &str,
    diags: &mut Vec<Diagnostic>,
) {
    if hunk.end <= hunk.start {
        return;
    }
    for c in &live.comments {
        if c.resolved || c.quoted_text.is_empty() {
            continue;
        }
        if let Some(byte_idx) = live.plain_text.find(&c.quoted_text) {
            let a_start = live.plain_text.get(..byte_idx).map_or(0, utf16_len);
            let a_end = a_start.saturating_add(utf16_len(&c.quoted_text));
            if !comment_anchor_survives(hunk.start, hunk.end, a_start, a_end)
                && !new_text.contains(&c.quoted_text)
            {
                diags.push(Diagnostic {
                    code: "C001".to_owned(),
                    severity: Severity::Error,
                    message: format!(
                        "edit removes text anchored by unresolved comment {} ({}): {:?}",
                        c.id, c.author, c.quoted_text
                    ),
                    span: None,
                    fixes: Vec::new(),
                });
            }
        }
    }
}

fn collect_target_paragraphs(doc: &PlacedDoc, kit: &KitSpec) -> Vec<(String, DocTextStyle)> {
    let mut out = Vec::new();
    let body_st = body_text_style(kit);
    for b in &doc.blocks {
        match &b.kind {
            PlacedKind::TitleBanner {
                title, subtitle, ..
            } => {
                let mut h = body_st.clone();
                h.font_family = kit.fonts.heading.clone();
                h.bold = true;
                out.push((title.clone(), h));
                if let Some(sub) = subtitle {
                    out.push((sub.clone(), body_st.clone()));
                }
            }
            PlacedKind::Heading { number, text, .. } => {
                let mut h = body_st.clone();
                h.font_family = kit.fonts.heading.clone();
                h.bold = true;
                let full = if number.is_empty() {
                    text.replace('\n', " ")
                } else {
                    format!("{number} {}", text.replace('\n', " "))
                };
                out.push((full, h));
            }
            PlacedKind::Paragraph { lines } => {
                let (txt, _) = flatten_lines_with_runs(lines, kit);
                out.push((txt, body_st.clone()));
            }
            PlacedKind::List { items, .. } => {
                for item in items {
                    let (txt, _) = flatten_lines_with_runs(item, kit);
                    out.push((txt, body_st.clone()));
                }
            }
            _ => {}
        }
    }
    out
}

fn collect_target_tables(doc: &PlacedDoc, kit: &KitSpec) -> Vec<BTreeMap<(u32, u32), String>> {
    let mut tables = Vec::new();
    for b in &doc.blocks {
        if let PlacedKind::Table { rows, .. } = &b.kind {
            let mut map = BTreeMap::new();
            for (r, row) in rows.iter().enumerate() {
                for (c, cell) in row.cells.iter().enumerate() {
                    let (txt, _) = flatten_lines_with_runs(&cell.lines, kit);
                    map.insert(
                        (u32::try_from(r).unwrap_or(0), u32::try_from(c).unwrap_or(0)),
                        txt,
                    );
                }
            }
            tables.push(map);
        }
    }
    tables
}
