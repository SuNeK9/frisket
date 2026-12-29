//! Sub-paragraph live-AST reconciliation and comment-collision pre-flight checks (M3 foundation).

#![forbid(unsafe_code)]

use frisket_model::diag::{Diagnostic, Severity};
use frisket_model::patch::{LiveSnapshot, PATCH_SCHEMA, PatchBundle, PatchOp};

/// Compute a minimal single-span UTF-16 prefix/suffix diff against a live snapshot and flag
/// any unresolved comment whose quoted text would be completely deleted (`C001`).
#[must_use]
pub fn diff_plain_text(live: &LiveSnapshot, target_text: &str) -> (PatchBundle, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let old_u16: Vec<u16> = live.plain_text.encode_utf16().collect();
    let new_u16: Vec<u16> = target_text.encode_utf16().collect();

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

    // Pre-flight comment survival check: flag unresolved comments completely removed from target.
    for comment in &live.comments {
        if !comment.resolved
            && !comment.quoted_text.is_empty()
            && live.plain_text.contains(&comment.quoted_text)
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

    let mut ops = Vec::new();
    if old_end > prefix {
        ops.push(PatchOp::DeleteUtf16Range {
            start: u32::try_from(prefix).unwrap_or(u32::MAX),
            end: u32::try_from(old_end).unwrap_or(u32::MAX),
        });
    }
    if new_end > prefix {
        let inserted = String::from_utf16_lossy(&new_u16[prefix..new_end]);
        ops.push(PatchOp::InsertUtf16Text {
            index: u32::try_from(prefix).unwrap_or(u32::MAX),
            text: inserted,
        });
    }

    let bundle = PatchBundle {
        schema: PATCH_SCHEMA.to_owned(),
        document_id: live.document_id.clone(),
        base_revision_id: live.revision_id.clone(),
        tab_id: live.tab_id.clone(),
        ops,
    };
    (bundle, diags)
}
