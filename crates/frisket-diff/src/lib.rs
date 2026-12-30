//! Sub-paragraph live-AST reconciliation and comment-collision pre-flight checks (`#17`, `#18`, `#29`, `#32`, `#33`).

#![forbid(unsafe_code)]

mod b64;
pub mod docs_empty;
pub mod docs_styles;
pub mod docs_v2;
mod docs_v2_align;
mod docs_v2_images;
pub mod myers;
pub mod slides;
mod slides_ops;

use std::collections::BTreeMap;

use frisket_kernel::patch::{comment_anchor_survives, patch_length_delta_ok, utf16_delete_safe};
use frisket_model::diag::{Diagnostic, Severity};
use frisket_model::patch::{LiveSnapshot, PATCH_SCHEMA, PatchBundle, PatchOp};

pub use docs_empty::build_empty_doc_bundle;
pub use docs_v2::diff_doc_v2;
pub use slides::diff_slide_deck;

/// Compute a minimal UTF-16 sub-paragraph prefix/suffix diff against a live snapshot, verified
/// by Lean-proved `frisket-kernel::patch` predicates (`C001` comment guard, protected trailing `\n`).
#[must_use]
pub fn diff_plain_text(live: &LiveSnapshot, target_text: &str) -> (PatchBundle, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let old_u16: Vec<u16> = live.plain_text.encode_utf16().collect();
    let new_u16: Vec<u16> = target_text.encode_utf16().collect();
    let doc_len = u32::try_from(old_u16.len()).unwrap_or(u32::MAX);

    let mut prefix = 0usize;
    while prefix < old_u16.len() && prefix < new_u16.len() && old_u16[prefix] == new_u16[prefix] {
        prefix += 1;
    }

    let mut old_end = old_u16.len();
    let mut new_end = new_u16.len();
    while old_end > prefix && new_end > prefix && old_u16[old_end - 1] == new_u16[new_end - 1] {
        old_end -= 1;
        new_end -= 1;
    }

    // Never allow deletion of Google Docs' protected terminal newline at `doc_len - 1`.
    if old_end == old_u16.len() && old_u16.last() == Some(&(b'\n' as u16)) && old_end > prefix {
        old_end -= 1;
        if new_end > prefix && new_u16.get(new_end - 1) == Some(&(b'\n' as u16)) {
            new_end -= 1;
        }
    }

    let del_start = u32::try_from(prefix).unwrap_or(u32::MAX);
    let del_end = u32::try_from(old_end).unwrap_or(u32::MAX);

    // Pre-flight comment survival check backed by Lean-proved `comment_anchor_survives`.
    for comment in &live.comments {
        if comment.resolved || comment.quoted_text.is_empty() {
            continue;
        }
        if let Some(byte_idx) = live.plain_text.find(&comment.quoted_text) {
            let a_start = live.plain_text[..byte_idx].encode_utf16().count() as u32;
            let a_len = comment.quoted_text.encode_utf16().count() as u32;
            let a_end = a_start.saturating_add(a_len);
            if !comment_anchor_survives(del_start, del_end, a_start, a_end)
                && !target_text.contains(&comment.quoted_text)
            {
                diags.push(Diagnostic {
                    code: "C001".to_owned(),
                    severity: Severity::Error,
                    message: format!(
                        "edit removes text anchored by unresolved comment {} ({}): {:?}",
                        comment.id, comment.author, comment.quoted_text
                    ),
                    span: None,
                    fixes: Vec::new(),
                });
            }
        }
    }

    let mut ops = Vec::new();
    let del_len = del_end.saturating_sub(del_start);
    let ins_len = u32::try_from(new_end.saturating_sub(prefix)).unwrap_or(u32::MAX);
    let new_len = u32::try_from(new_u16.len()).unwrap_or(u32::MAX);

    if del_len > 0 {
        if doc_len >= 2 && !utf16_delete_safe(del_start, del_end, doc_len) {
            diags.push(Diagnostic {
                code: "C003".to_owned(),
                severity: Severity::Error,
                message: "patch delete range would touch protected terminal paragraph newline"
                    .to_owned(),
                span: None,
                fixes: Vec::new(),
            });
        }
        ops.push(PatchOp::DeleteUtf16Range {
            start: del_start,
            end: del_end,
        });
    }
    if ins_len > 0 {
        let inserted = String::from_utf16_lossy(&new_u16[prefix..new_end]);
        ops.push(PatchOp::InsertUtf16Text {
            index: del_start,
            text: inserted,
        });
    }

    if !patch_length_delta_ok(doc_len, del_len, ins_len, new_len) {
        diags.push(Diagnostic {
            code: "C004".to_owned(),
            severity: Severity::Error,
            message: "internal UTF-16 replay length invariant violation".to_owned(),
            span: None,
            fixes: Vec::new(),
        });
    }

    let bundle = PatchBundle {
        schema: PATCH_SCHEMA.to_owned(),
        document_id: live.document_id.clone(),
        base_revision_id: live.revision_id.clone(),
        tab_id: live.tab_id.clone(),
        strict: true,
        ops,
        text_ops: Vec::new(),
        image_ops: Vec::new(),
        blobs: BTreeMap::new(),
        expected_body_children: None,
    };
    (bundle, diags)
}
