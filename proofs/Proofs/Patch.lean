import Extracted.FrisketKernel

/-!
# Formal Proofs for `frisket-kernel::patch` (`#17`)

Total-correctness and exact-specification theorems for UTF-16 Docs & Object-ID Slides patching:
- `utf16_delete_safe_spec` (protects terminal newline & in-bounds non-empty delete)
- `comment_anchor_survives_spec` (never annihilates an anchored reviewer comment)
- `patch_length_delta_ok_spec` (exact UTF-16 replay length conservation without overflow)
- `slide_object_patch_safe_spec` (in-place Object-ID update safety & comment protection)
-/

open Aeneas Aeneas.Std Result
open frisket_kernel

namespace Frisket.Kernel

theorem utf16_delete_safe_spec (start end_pos doc_len : U32) :
    patch.utf16_delete_safe start end_pos doc_len ⦃ ok =>
      (ok = true ↔
        2 ≤ doc_len.val ∧ doc_len.val ≤ 536870912 ∧
        start.val < end_pos.val ∧ end_pos.val < doc_len.val) ⦄ := by
  unfold patch.utf16_delete_safe patch.MAX_UTF16_LEN
  step*

theorem comment_anchor_survives_spec (del_start del_end anchor_start anchor_end : U32) :
    patch.comment_anchor_survives del_start del_end anchor_start anchor_end ⦃ ok =>
      (ok = true ↔
        anchor_start.val < anchor_end.val ∧
        del_start.val ≤ del_end.val ∧
        ¬(del_start.val ≤ anchor_start.val ∧ anchor_end.val ≤ del_end.val)) ⦄ := by
  unfold patch.comment_anchor_survives
  step*

theorem patch_length_delta_ok_spec (old_len del_len ins_len new_len : U32) :
    patch.patch_length_delta_ok old_len del_len ins_len new_len ⦃ ok =>
      (ok = true ↔
        old_len.val ≤ 536870912 ∧ ins_len.val ≤ 536870912 ∧
        del_len.val ≤ old_len.val ∧
        old_len.val - del_len.val + ins_len.val = new_len.val) ⦄ := by
  unfold patch.patch_length_delta_ok patch.MAX_UTF16_LEN
  step*

theorem slide_object_patch_safe_spec
    (slide_exists obj_exists same_kind has_unresolved_comment deletes_obj : Bool) :
    patch.slide_object_patch_safe slide_exists obj_exists same_kind has_unresolved_comment deletes_obj ⦃ ok =>
      (ok = true ↔
        slide_exists = true ∧ obj_exists = true ∧
        ((deletes_obj = true ∧ has_unresolved_comment = false) ∨
         (deletes_obj = false ∧ same_kind = true))) ⦄ := by
  unfold patch.slide_object_patch_safe
  cases slide_exists <;> cases obj_exists <;> cases same_kind <;> cases has_unresolved_comment <;> cases deletes_obj <;> simp

theorem descending_hunks_disjoint_spec
    (prev_start prev_end next_start next_end doc_len : U32) :
    patch.descending_hunks_disjoint prev_start prev_end next_start next_end doc_len ⦃ ok =>
      (ok = true ↔
        2 ≤ doc_len.val ∧ doc_len.val ≤ 536870912 ∧
        prev_start.val ≤ prev_end.val ∧ prev_end.val < doc_len.val ∧
        next_start.val ≤ next_end.val ∧ next_end.val < doc_len.val ∧
        next_end.val ≤ prev_start.val) ⦄ := by
  unfold patch.descending_hunks_disjoint patch.MAX_UTF16_LEN
  step*

theorem protected_boundary_safe_spec
    (del_start del_end boundary_idx doc_len : U32) :
    patch.protected_boundary_safe del_start del_end boundary_idx doc_len ⦃ ok =>
      (ok = true ↔
        2 ≤ doc_len.val ∧ doc_len.val ≤ 536870912 ∧
        del_start.val ≤ del_end.val ∧ del_end.val < doc_len.val ∧
        boundary_idx.val < doc_len.val ∧
        ¬(del_start.val ≤ boundary_idx.val ∧ boundary_idx.val < del_end.val)) ⦄ := by
  unfold patch.protected_boundary_safe patch.MAX_UTF16_LEN
  step*
  split <;> step*

theorem styled_span_in_insert_ok_spec
    (ins_index ins_len style_start style_end : U32) :
    patch.styled_span_in_insert_ok ins_index ins_len style_start style_end ⦃ ok =>
      (ok = true ↔
        ins_index.val ≤ 536870912 ∧ 0 < ins_len.val ∧ ins_len.val ≤ 536870912 ∧
        ins_index.val ≤ style_start.val ∧ style_start.val < style_end.val ∧
        style_end.val ≤ ins_index.val + ins_len.val) ⦄ := by
  unfold patch.styled_span_in_insert_ok patch.MAX_UTF16_LEN
  step*

theorem image_body_slot_safe_spec
    (child_index num_children : U32) (is_paragraph : Bool) (width_pt height_pt : I32) :
    patch.image_body_slot_safe child_index num_children is_paragraph width_pt height_pt ⦃ ok =>
      (ok = true ↔
        0 < num_children.val ∧ child_index.val < num_children.val ∧
        is_paragraph = true ∧ 0 < width_pt.val ∧ 0 < height_pt.val) ⦄ := by
  unfold patch.image_body_slot_safe
  cases is_paragraph <;> step*

theorem image_table_cell_slot_safe_spec
    (table_child_index num_children : U32) (is_table : Bool)
    (row rows col cols cell_child_index cell_children : U32)
    (is_paragraph : Bool) (width_pt height_pt : I32) :
    patch.image_table_cell_slot_safe
      table_child_index num_children is_table row rows col cols
      cell_child_index cell_children is_paragraph width_pt height_pt ⦃ ok =>
      (ok = true ↔
        0 < num_children.val ∧ table_child_index.val < num_children.val ∧
        is_table = true ∧ row.val < rows.val ∧ col.val < cols.val ∧
        cell_child_index.val < cell_children.val ∧ is_paragraph = true ∧
        0 < width_pt.val ∧ 0 < height_pt.val) ⦄ := by
  unfold patch.image_table_cell_slot_safe
  cases is_table <;> cases is_paragraph <;> step*

theorem chunk_window_ok_spec (offset chunk_len total_len max_chunk : U32) :
    patch.chunk_window_ok offset chunk_len total_len max_chunk ⦃ ok =>
      (ok = true ↔
        0 < max_chunk.val ∧ max_chunk.val ≤ 1572864 ∧
        0 < total_len.val ∧ total_len.val ≤ 67108864 ∧
        0 < chunk_len.val ∧ chunk_len.val ≤ max_chunk.val ∧
        offset.val ≤ total_len.val ∧ chunk_len.val ≤ total_len.val - offset.val) ⦄ := by
  unfold patch.chunk_window_ok patch.MAX_CHUNK_BYTES patch.MAX_BUNDLE_BYTES
  step*
  constructor <;> intro h <;> scalar_tac

end Frisket.Kernel
