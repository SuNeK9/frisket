import Extracted.FrisketKernel
import Proofs.Kernel

/-!
# Formal Proofs for `frisket-kernel::slide` (`#26`)

Total-correctness and exact-specification theorems for the 16:9 slide deck kernel:
- `slide_slot_fits_spec` (`L010`: zero slot overflow)
- `slide_rects_disjoint_spec` (`L011`: disjoint sibling slots/cards clearing grid gutter)
- `slide_type_size_ok_spec` (`L012`: back-of-room typography floors)
- `optical_slack_top_spec` & `optical_slack_2_3_ok_spec` (`2:3` optical vertical slack split)
-/

open Aeneas Aeneas.Std Result
open frisket_kernel

namespace Frisket.Kernel

theorem slide_slot_fits_spec (content_w content_h : I32) (slot : typeset.Rect) :
    slide.slide_slot_fits content_w content_h slot ⦃ ok =>
      (ok = true ↔
        OrderedRect slot ∧
        0 ≤ content_w.val ∧ 0 ≤ content_h.val ∧
        content_w.val ≤ slot.x1.val - slot.x0.val ∧
        content_h.val ≤ slot.y1.val - slot.y0.val) ⦄ := by
  unfold slide.slide_slot_fits
  have h := rect_ordered_spec
  step*
  all_goals (unfold OrderedRect Admissible limit at *; scalar_tac)

theorem slide_rects_disjoint_spec (a b : typeset.Rect) (gutter : I32) :
    slide.slide_rects_disjoint a b gutter ⦃ ok =>
      (ok = true ↔
        OrderedRect a ∧ OrderedRect b ∧
        0 ≤ gutter.val ∧ gutter.val ≤ 536870912 ∧
        (a.x1.val + gutter.val ≤ b.x0.val ∨
         b.x1.val + gutter.val ≤ a.x0.val ∨
         a.y1.val + gutter.val ≤ b.y0.val ∨
         b.y1.val + gutter.val ≤ a.y0.val)) ⦄ := by
  unfold slide.slide_rects_disjoint slide.MAX_GUTTER_SUB COORD_LIMIT
  have h := rect_ordered_spec
  step*
  all_goals (unfold OrderedRect Admissible limit at *; scalar_tac)

theorem slide_type_size_ok_spec (kind : U8) (size_sub : I32) :
    slide.slide_type_size_ok kind size_sub ⦃ ok =>
      (ok = true ↔
        (kind.val = 0 ∧ size_sub.val ≥ 685800) ∨
        (kind.val = 1 ∧ size_sub.val ≥ 609600) ∨
        (kind.val = 2 ∧ size_sub.val ≥ 533400)) ⦄ := by
  unfold slide.slide_type_size_ok slide.SLIDE_TEXT_BODY slide.SLIDE_TEXT_CARD
    slide.SLIDE_TEXT_CAPTION slide.SLIDE_MIN_BODY_SUB slide.SLIDE_MIN_CARD_SUB
    slide.SLIDE_MIN_CAPTION_SUB
  step*

theorem optical_slack_top_spec (slack : I32) :
    slide.optical_slack_top slack ⦃ top =>
      (slack.val ≤ 0 → top.val = 0) ∧
      (0 < slack.val → top.val = (2 * slack.val) / 5 ∧ 0 ≤ top.val ∧ top.val ≤ slack.val - top.val) ⦄ := by
  unfold slide.optical_slack_top
  step*
  have hpos : 0 < slack.val := by scalar_tac
  have hq : q.val = slack.val / 5 := by
    rw [q_post, Int.tdiv_eq_ediv_of_nonneg (by omega)]
  have hr : r.val = slack.val % 5 := by
    rw [r_post, Int.tmod_eq_emod_of_nonneg (by omega)]
  by_cases hge : r ≥ 3#i32
  · simp only [hge, ↓reduceIte]
    step*
    have hr3 : 3 ≤ r.val := by scalar_tac
    constructor <;> intro _ <;> omega
  · simp only [hge, ↓reduceIte]
    step*
    have hr3 : r.val < 3 := by scalar_tac
    constructor <;> intro _ <;> omega

theorem optical_slack_2_3_ok_spec (slack top bottom : I32) :
    slide.optical_slack_2_3_ok slack top bottom ⦃ ok =>
      (ok = true ↔
        0 ≤ slack.val ∧
        top.val = (2 * slack.val) / 5 ∧
        bottom.val = slack.val - top.val ∧
        top.val ≤ bottom.val) ⦄ := by
  unfold slide.optical_slack_2_3_ok
  have h := optical_slack_top_spec
  step*

end Frisket.Kernel
