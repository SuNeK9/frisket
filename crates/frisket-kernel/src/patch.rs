//! Proved UTF-16 Docs & Object-ID Slides patch verification kernel (`no_std`, integer-only, `#17`).
//!
//! Certifies the four safety invariants required before any `@OnlyCurrentDoc` Apps Script executor
//! mutates a live Google Doc or Google Slides deck:
//! - [`utf16_delete_safe`]: never deletes Google Docs' protected trailing paragraph newline.
//! - [`comment_anchor_survives`]: never annihilates an unresolved reviewer comment anchor.
//! - [`patch_length_delta_ok`]: exact UTF-16 replay length conservation (`old - del + ins == new`).
//! - [`slide_object_patch_safe`]: Object-ID slide updates preserve element identity & comments.

/// Maximum admitted UTF-16 document code-unit length (`2^29`, > 536M code units).
pub const MAX_UTF16_LEN: u32 = 536_870_912;

/// True iff deleting UTF-16 half-open range `[start, end)` from a Google Doc of length `doc_len`
/// is non-empty, in-bounds, and preserves the protected terminal newline at `doc_len - 1`.
#[must_use]
pub fn utf16_delete_safe(start: u32, end: u32, doc_len: u32) -> bool {
    if doc_len < 2 {
        return false;
    }
    if doc_len > MAX_UTF16_LEN {
        return false;
    }
    if start >= end {
        return false;
    }
    // Strictly less than `doc_len - 1` protects Google Docs' mandatory terminal `\n`.
    end < doc_len
}

/// True iff deleting `[del_start, del_end)` does NOT completely annihilate an anchored reviewer
/// comment spanning `[anchor_start, anchor_end)`.
#[must_use]
pub fn comment_anchor_survives(
    del_start: u32,
    del_end: u32,
    anchor_start: u32,
    anchor_end: u32,
) -> bool {
    if anchor_start >= anchor_end {
        return false;
    }
    if del_start > del_end {
        return false;
    }
    if del_start <= anchor_start && anchor_end <= del_end {
        return false;
    }
    true
}

/// True iff applying a delete of `del_len` UTF-16 code units and an insert of `ins_len` code units
/// to a document of `old_len` yields exact `new_len` without overflow.
#[must_use]
pub fn patch_length_delta_ok(old_len: u32, del_len: u32, ins_len: u32, new_len: u32) -> bool {
    if old_len > MAX_UTF16_LEN {
        return false;
    }
    if ins_len > MAX_UTF16_LEN {
        return false;
    }
    if del_len > old_len {
        return false;
    }
    let kept = old_len - del_len;
    let total = kept + ins_len;
    total == new_len
}

/// True iff a Google Slides Object-ID patch is safe:
/// - In-place update (`!deletes_obj`) requires the slide and element `objectId` to exist with
///   matching element kind (preserving `objectId` and all anchored comments via `replaceText` or
///   `image.replace(blob)`).
/// - Deleting an element (`deletes_obj`) is refused whenever an unresolved comment is attached.
#[must_use]
pub fn slide_object_patch_safe(
    slide_exists: bool,
    obj_exists: bool,
    same_kind: bool,
    has_unresolved_comment: bool,
    deletes_obj: bool,
) -> bool {
    if !slide_exists {
        return false;
    }
    if !obj_exists {
        return false;
    }
    if deletes_obj {
        return !has_unresolved_comment;
    }
    same_kind
}
