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

/// Maximum admitted Apps Script single-RPC chunk size (`1.5 MiB = 1,572,864` bytes).
pub const MAX_CHUNK_BYTES: u32 = 1_572_864;

/// Maximum admitted total encoded blob payload size (`64 MiB = 67,108,864` bytes).
pub const MAX_BUNDLE_BYTES: u32 = 67_108_864;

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

/// True iff two consecutive hunks in a descending UTF-16 batch are individually in-bounds
/// (preserving the terminal newline at `doc_len - 1`) and non-overlapping in descending order
/// (`next_end <= prev_start`), so executing `prev` never shifts `next`'s coordinates.
#[must_use]
pub fn descending_hunks_disjoint(
    prev_start: u32,
    prev_end: u32,
    next_start: u32,
    next_end: u32,
    doc_len: u32,
) -> bool {
    if doc_len < 2 || doc_len > MAX_UTF16_LEN {
        return false;
    }
    if prev_start > prev_end || prev_end >= doc_len {
        return false;
    }
    if next_start > next_end || next_end >= doc_len {
        return false;
    }
    next_end <= prev_start
}

/// True iff deleting `[del_start, del_end)` does NOT touch a protected Kix structural boundary
/// (`SectionBreak`, `PreTableNewline`, `CellTerminalNewline`, or `BodyTerminalNewline`) at
/// `boundary_idx`.
#[must_use]
pub fn protected_boundary_safe(
    del_start: u32,
    del_end: u32,
    boundary_idx: u32,
    doc_len: u32,
) -> bool {
    if doc_len < 2 || doc_len > MAX_UTF16_LEN {
        return false;
    }
    if del_start > del_end || del_end >= doc_len {
        return false;
    }
    if boundary_idx >= doc_len {
        return false;
    }
    !(del_start <= boundary_idx && boundary_idx < del_end)
}

/// True iff a styling range `[style_start, style_end)` lies strictly within an inserted text run
/// `[ins_index, ins_index + ins_len)` without overflow.
#[must_use]
pub fn styled_span_in_insert_ok(
    ins_index: u32,
    ins_len: u32,
    style_start: u32,
    style_end: u32,
) -> bool {
    if ins_index > MAX_UTF16_LEN || ins_len == 0 || ins_len > MAX_UTF16_LEN {
        return false;
    }
    let ins_end = ins_index + ins_len;
    ins_index <= style_start && style_start < style_end && style_end <= ins_end
}

/// True iff Phase 2 body-level image placement targets an in-bounds `PARAGRAPH` child (zero
/// `Math.min` clamping, zero `.asParagraph()` on non-paragraphs) with positive point dimensions.
#[must_use]
pub fn image_body_slot_safe(
    child_index: u32,
    num_children: u32,
    is_paragraph: bool,
    width_pt: i32,
    height_pt: i32,
) -> bool {
    num_children > 0 && child_index < num_children && is_paragraph && width_pt > 0 && height_pt > 0
}

/// True iff Phase 2 table-cell image placement (`::: figure-grid`) targets an in-bounds `TABLE`
/// child, in-bounds `(row, col)` cell, and in-bounds `PARAGRAPH` cell child with positive point
/// dimensions.
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn image_table_cell_slot_safe(
    table_child_index: u32,
    num_children: u32,
    is_table: bool,
    row: u32,
    rows: u32,
    col: u32,
    cols: u32,
    cell_child_index: u32,
    cell_children: u32,
    is_paragraph: bool,
    width_pt: i32,
    height_pt: i32,
) -> bool {
    if num_children == 0 || table_child_index >= num_children || !is_table {
        return false;
    }
    if row >= rows || col >= cols || cell_child_index >= cell_children || !is_paragraph {
        return false;
    }
    width_pt > 0 && height_pt > 0
}

/// True iff a chunked base64 upload window `[offset, offset + chunk_len)` lies within
/// `[0, total_len)` and obeys the single-RPC ceiling `max_chunk <= MAX_CHUNK_BYTES`.
#[must_use]
pub fn chunk_window_ok(offset: u32, chunk_len: u32, total_len: u32, max_chunk: u32) -> bool {
    if max_chunk == 0 || max_chunk > MAX_CHUNK_BYTES {
        return false;
    }
    if total_len == 0 || total_len > MAX_BUNDLE_BYTES {
        return false;
    }
    if chunk_len == 0 || chunk_len > max_chunk {
        return false;
    }
    if offset > total_len {
        return false;
    }
    chunk_len <= total_len - offset
}
