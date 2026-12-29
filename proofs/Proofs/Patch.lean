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

end Frisket.Kernel
