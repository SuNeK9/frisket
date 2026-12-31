import Aeneas
import Extracted.FrisketKernel

/-!
# Formal Proofs of `frisket-kernel`

Total, sound, and exact Lean 4 specifications proved directly over the Charon + Aeneas
translation of `crates/frisket-kernel` (standard three axioms only; calibrated via
`proofs/Calibrate.lean`). Exact lattice: `1 in = 3,657,600` sub-units (`= 914,400 EMU`).
-/

open Aeneas Aeneas.Std Result
open frisket_kernel

namespace Frisket.Kernel

/-- Coordinate bound `COORD_LIMIT = 2^29 = 536,870,912`. -/
def limit : Int := 536870912

def Admissible (v : Int) : Prop := -limit ≤ v ∧ v ≤ limit

def OrderedRect (r : typeset.Rect) : Prop :=
  Admissible r.x0.val ∧ Admissible r.y0.val ∧ Admissible r.x1.val ∧ Admissible r.y1.val ∧
  r.x0.val ≤ r.x1.val ∧ r.y0.val ≤ r.y1.val

def InBounds (inner bounds : typeset.Rect) : Prop :=
  OrderedRect inner ∧ OrderedRect bounds ∧
  bounds.x0.val ≤ inner.x0.val ∧ bounds.y0.val ≤ inner.y0.val ∧
  inner.x1.val ≤ bounds.x1.val ∧ inner.y1.val ≤ bounds.y1.val

def SpanOk (s : syntax.ByteSpan) (len : U32) : Prop :=
  s.lo.val ≤ s.hi.val ∧ s.hi.val ≤ len.val

def HeadingStep (prev next : U8) : Prop :=
  1 ≤ next.val ∧ next.val ≤ 3 ∧
  (if prev.val = 0 then next.val = 1 else next.val ≤ min 255 (prev.val + 1))

private theorem i32_max_val : (core.num.I32.MAX).val = 2147483647 := by
  decide

private theorem i32_min_val : (core.num.I32.MIN).val = -2147483648 := by
  decide

private theorem u8_saturating_add_val (x y : U8) :
    (core.num.U8.saturating_add x y).val = min 255 (x.val + y.val) := by
  unfold core.num.U8.saturating_add UScalar.saturating_add
  show (BitVec.ofNat 8 (min (UScalar.max .U8) (x.val + y.val))).toNat = _
  have hmax : UScalar.max .U8 = 255 := by scalar_tac
  rw [hmax, BitVec.toNat_ofNat]
  omega

private theorem i32_saturating_add_val (x y : I32) :
    (core.num.I32.saturating_add x y).val = max (-2147483648) (min 2147483647 (x.val + y.val)) := by
  unfold core.num.I32.saturating_add IScalar.saturating_add
  show (BitVec.ofInt 32
    (max (IScalar.min .I32) (min (IScalar.max .I32) (x.val + y.val)))).toInt = _
  have hmin : IScalar.min .I32 = -2147483648 := by scalar_tac
  have hmax : IScalar.max .I32 = 2147483647 := by scalar_tac
  rw [hmin, hmax, BitVec.toInt_ofInt]
  apply Int.bmod_eq_of_le <;> omega

/-! ## Exact 7-system Unit Lattice (`1 in = 3,657,600 = 914,400 EMU`) -/

theorem pt_to_sub_spec (pt : I32) :
    pt_to_sub pt ⦃ r =>
      if 42273 < pt.val then r.val = 2147483647
      else if pt.val < -42273 then r.val = -2147483648
      else r.val = pt.val * 50800 ⦄ := by
  unfold pt_to_sub MAX_PT SUB_PER_PT
  step*
  all_goals (have := i32_max_val; have := i32_min_val; split_ifs <;> scalar_tac)

theorem scene_to_sub_spec (u : I32) :
    scene_to_sub u ⦃ r =>
      if 56364 < u.val then r.val = 2147483647
      else if u.val < -56364 then r.val = -2147483648
      else r.val = u.val * 38100 ⦄ := by
  unfold scene_to_sub MAX_SCENE SUB_PER_SCENE
  step*
  all_goals (have := i32_max_val; have := i32_min_val; split_ifs <;> scalar_tac)

theorem twip_to_sub_spec (t : I32) :
    twip_to_sub t ⦃ r =>
      if 845466 < t.val then r.val = 2147483647
      else if t.val < -845466 then r.val = -2147483648
      else r.val = t.val * 2540 ⦄ := by
  unfold twip_to_sub MAX_TWIP SUB_PER_TWIP
  step*
  all_goals (have := i32_max_val; have := i32_min_val; split_ifs <;> scalar_tac)

theorem mm_to_sub_spec (mm : I32) :
    mm_to_sub mm ⦃ r =>
      if 14913 < mm.val then r.val = 2147483647
      else if mm.val < -14913 then r.val = -2147483648
      else r.val = mm.val * 144000 ⦄ := by
  unfold mm_to_sub MAX_MM SUB_PER_MM
  step*
  all_goals (have := i32_max_val; have := i32_min_val; split_ifs <;> scalar_tac)

theorem emu_to_sub_spec (emu : I32) :
    emu_to_sub emu ⦃ r =>
      if 536870911 < emu.val then r.val = 2147483647
      else if emu.val < -536870911 then r.val = -2147483648
      else r.val = emu.val * 4 ⦄ := by
  unfold emu_to_sub MAX_EMU SUB_PER_EMU
  step*
  all_goals (have := i32_max_val; have := i32_min_val; split_ifs <;> scalar_tac)

/-! ## Syntax byte-span invariants -/

theorem span_well_formed_spec (s : syntax.ByteSpan) (len : U32) :
    syntax.span_well_formed s len ⦃ b => (b = true ↔ SpanOk s len) ⦄ := by
  unfold syntax.span_well_formed SpanOk
  step*

/-! ## Static semantics -/

theorem heading_step_ok_spec (prev next : U8) :
    sema.heading_step_ok prev next ⦃ b => (b = true ↔ HeadingStep prev next) ⦄ := by
  unfold sema.heading_step_ok sema.MAX_HEADING_LEVEL HeadingStep
  step*
  simp only [lift]
  have hs := u8_saturating_add_val prev 1#u8
  step*
  split_ifs <;> scalar_tac

theorem containment_ok_total (parent child : U8) :
    sema.containment_ok parent child ⦃ b =>
      (parent.val = 5 → (b = true ↔ child.val = 4)) ∧
      (parent.val = 6 → b = true → child.val ≠ 1) ⦄ := by
  unfold sema.containment_ok sema.BLOCK_DOCUMENT sema.BLOCK_PARAGRAPH
    sema.BLOCK_CALLOUT sema.BLOCK_FIGURE sema.BLOCK_FIGURE_GRID sema.BLOCK_TABLE_CELL
    sema.BLOCK_CODE_OR_MATH sema.BLOCK_LIST
  step*

/-! ## Finished-page geometry, pagination & figure parity -/

theorem coord_in_range_spec (v : I32) :
    typeset.coord_in_range v ⦃ b => (b = true ↔ Admissible v.val) ⦄ := by
  unfold typeset.coord_in_range COORD_LIMIT Admissible limit
  step*

theorem rect_ordered_spec (r : typeset.Rect) :
    typeset.rect_ordered r ⦃ b => (b = true ↔ OrderedRect r) ⦄ := by
  unfold typeset.rect_ordered OrderedRect
  have h := coord_in_range_spec
  step*

theorem rect_in_bounds_spec (inner bounds : typeset.Rect) :
    typeset.rect_in_bounds inner bounds ⦃ b => (b = true ↔ InBounds inner bounds) ⦄ := by
  unfold typeset.rect_in_bounds InBounds
  have h := rect_ordered_spec
  step*

theorem vertical_gap_ok_spec (prev next : typeset.Rect) (min_gap : I32) :
    typeset.vertical_gap_ok prev next min_gap ⦃ b =>
      (b = true ↔ OrderedRect prev ∧ OrderedRect next ∧ 0 ≤ min_gap.val ∧
        min 2147483647 (prev.y1.val + min_gap.val) ≤ next.y0.val) ⦄ := by
  unfold typeset.vertical_gap_ok
  have h := rect_ordered_spec
  step*
  simp only [lift]
  have hs := i32_saturating_add_val prev.y1 min_gap
  unfold OrderedRect Admissible limit at *
  step*
  scalar_tac

theorem pagination_keep_next_ok_spec (keep : Bool) (p1 p2 : U32) :
    typeset.pagination_keep_next_ok keep p1 p2 ⦃ b =>
      (b = true ↔ p1.val ≤ p2.val ∧ (keep = true → p1.val = p2.val)) ⦄ := by
  unfold typeset.pagination_keep_next_ok
  step*

theorem widow_orphan_ok_spec (first rest oMin wMin : U32) :
    typeset.widow_orphan_ok first rest oMin wMin ⦃ b =>
      (b = true ↔ oMin.val ≤ first.val ∧ wMin.val ≤ rest.val) ⦄ := by
  unfold typeset.widow_orphan_ok
  step*

theorem figure_parity_ok_spec (scene_w placed_w : I32) :
    typeset.figure_parity_ok scene_w placed_w ⦃ b =>
      (b = true ↔ 0 < scene_w.val ∧ scene_w.val ≤ 56364 ∧ 0 < placed_w.val ∧
        scene_w.val * 38100 = placed_w.val) ⦄ := by
  unfold typeset.figure_parity_ok MAX_SCENE SUB_PER_SCENE
  step*

theorem line_fits_measure_spec (line_w measure : I32) :
    typeset.line_fits_measure line_w measure ⦃ b =>
      (b = true ↔ 0 ≤ line_w.val ∧ 0 < measure.val ∧ line_w.val ≤ measure.val) ⦄ := by
  unfold typeset.line_fits_measure
  step*

theorem dpi_ok_spec (px_w placed_w min_dpi : I64) :
    typeset.dpi_ok px_w placed_w min_dpi ⦃ b =>
      (b = true ↔ 0 < px_w.val ∧ px_w.val ≤ 65536 ∧
        0 < placed_w.val ∧ placed_w.val ≤ 536870912 ∧
        0 < min_dpi.val ∧ min_dpi.val ≤ 2400 ∧
        min_dpi.val * placed_w.val ≤ px_w.val * 3657600) ⦄ := by
  unfold typeset.dpi_ok typeset.MAX_ASSET_PX typeset.MAX_PLACED_I64
    typeset.MAX_DPI typeset.SUB_PER_INCH_I64
  step*
  · have : (0 : Int) ≤ min_dpi.val * placed_w.val := by
      have : (0 : Int) ≤ min_dpi.val := by scalar_tac
      have : (0 : Int) ≤ placed_w.val := by scalar_tac
      nlinarith
    scalar_tac
  · have : min_dpi.val * placed_w.val ≤ 2400 * 536870912 := by
      have : (0 : Int) ≤ min_dpi.val := by scalar_tac
      have : min_dpi.val ≤ 2400 := by scalar_tac
      have : (0 : Int) ≤ placed_w.val := by scalar_tac
      have : placed_w.val ≤ 536870912 := by scalar_tac
      nlinarith
    scalar_tac

theorem figure_no_upscale_ok_spec (px_w scale placed_w : I64) :
    typeset.figure_no_upscale_ok px_w scale placed_w ⦃ b =>
      (b = true ↔ 0 < px_w.val ∧ px_w.val ≤ 65536 ∧
        0 < scale.val ∧ scale.val ≤ 8 ∧
        0 < placed_w.val ∧ placed_w.val ≤ 536870912 ∧
        placed_w.val * scale.val ≤ px_w.val * 38100) ⦄ := by
  unfold typeset.figure_no_upscale_ok typeset.MAX_ASSET_PX typeset.MAX_RASTER_SCALE
    typeset.MAX_PLACED_I64 typeset.SUB_PER_SCENE_I64
  step*
  · have : (0 : Int) ≤ placed_w.val * scale.val := by
      have : (0 : Int) ≤ placed_w.val := by scalar_tac
      have : (0 : Int) ≤ scale.val := by scalar_tac
      nlinarith
    scalar_tac
  · have : placed_w.val * scale.val ≤ 536870912 * 8 := by
      have : (0 : Int) ≤ placed_w.val := by scalar_tac
      have : placed_w.val ≤ 536870912 := by scalar_tac
      have : (0 : Int) ≤ scale.val := by scalar_tac
      have : scale.val ≤ 8 := by scalar_tac
      nlinarith
    scalar_tac

theorem figure_aspect_ok_spec (src_w src_h dst_w dst_h : I64) :
    typeset.figure_aspect_ok src_w src_h dst_w dst_h ⦃ b =>
      (b = true ↔ 0 < src_w.val ∧ src_w.val ≤ 65536 ∧
        0 < src_h.val ∧ src_h.val ≤ 65536 ∧
        0 < dst_w.val ∧ dst_w.val ≤ 536870912 ∧
        0 < dst_h.val ∧ dst_h.val ≤ 536870912 ∧
        |src_w.val * dst_h.val - src_h.val * dst_w.val| ≤ max src_w.val src_h.val) ⦄ := by
  unfold typeset.figure_aspect_ok typeset.MAX_ASSET_PX typeset.MAX_PLACED_I64
  step*
  · have : (0 : Int) ≤ src_w.val * dst_h.val := by
      have : (0 : Int) ≤ src_w.val := by scalar_tac
      have : (0 : Int) ≤ dst_h.val := by scalar_tac
      nlinarith
    scalar_tac
  · have : src_w.val * dst_h.val ≤ 65536 * 536870912 := by
      have : (0 : Int) ≤ src_w.val := by scalar_tac
      have : src_w.val ≤ 65536 := by scalar_tac
      have : (0 : Int) ≤ dst_h.val := by scalar_tac
      have : dst_h.val ≤ 536870912 := by scalar_tac
      nlinarith
    scalar_tac
  · have : (0 : Int) ≤ src_h.val * dst_w.val := by
      have : (0 : Int) ≤ src_h.val := by scalar_tac
      have : (0 : Int) ≤ dst_w.val := by scalar_tac
      nlinarith
    scalar_tac
  · have : src_h.val * dst_w.val ≤ 65536 * 536870912 := by
      have : (0 : Int) ≤ src_h.val := by scalar_tac
      have : src_h.val ≤ 65536 := by scalar_tac
      have : (0 : Int) ≤ dst_w.val := by scalar_tac
      have : dst_w.val ≤ 536870912 := by scalar_tac
      nlinarith
    scalar_tac
  · have hlhs : (0 : Int) ≤ lhs.val := by
      rw [lhs_post]
      have : (0 : Int) ≤ src_w.val := by scalar_tac
      have : (0 : Int) ≤ dst_h.val := by scalar_tac
      nlinarith
    have hrhs : (0 : Int) ≤ rhs.val := by
      rw [rhs_post]
      have : (0 : Int) ≤ src_h.val := by scalar_tac
      have : (0 : Int) ≤ dst_w.val := by scalar_tac
      nlinarith
    by_cases hcmp : lhs ≥ rhs
    · simp only [hcmp, ↓reduceIte]
      step
      by_cases htol : src_w ≥ src_h
      · simp only [htol, ↓reduceIte]
        step*
        have h1 : |src_w.val * dst_h.val - src_h.val * dst_w.val| = lhs.val - rhs.val := by
          rw [← lhs_post, ← rhs_post, abs_of_nonneg]; scalar_tac
        have h2 : max src_w.val src_h.val = src_w.val := max_eq_left (by scalar_tac)
        rw [h1, h2]; scalar_tac
      · simp only [htol, ↓reduceIte]
        step*
        have h1 : |src_w.val * dst_h.val - src_h.val * dst_w.val| = lhs.val - rhs.val := by
          rw [← lhs_post, ← rhs_post, abs_of_nonneg]; scalar_tac
        have h2 : max src_w.val src_h.val = src_h.val := max_eq_right (by scalar_tac)
        rw [h1, h2]; scalar_tac
    · simp only [hcmp, ↓reduceIte]
      step
      by_cases htol : src_w ≥ src_h
      · simp only [htol, ↓reduceIte]
        step*
        have h1 : |src_w.val * dst_h.val - src_h.val * dst_w.val| = rhs.val - lhs.val := by
          rw [← lhs_post, ← rhs_post, abs_of_neg (by scalar_tac)]; ring
        have h2 : max src_w.val src_h.val = src_w.val := max_eq_left (by scalar_tac)
        rw [h1, h2]; scalar_tac
      · simp only [htol, ↓reduceIte]
        step*
        have h1 : |src_w.val * dst_h.val - src_h.val * dst_w.val| = rhs.val - lhs.val := by
          rw [← lhs_post, ← rhs_post, abs_of_neg (by scalar_tac)]; ring
        have h2 : max src_w.val src_h.val = src_h.val := max_eq_right (by scalar_tac)
        rw [h1, h2]; scalar_tac

theorem figure_slot_fit_ok_spec (src_w src_h scale dst_w dst_h max_w max_h : I64) :
    typeset.figure_slot_fit_ok src_w src_h scale dst_w dst_h max_w max_h ⦃ b =>
      (b = true ↔ 0 < max_w.val ∧ max_w.val ≤ 536870912 ∧
        0 < max_h.val ∧ max_h.val ≤ 536870912 ∧
        dst_w.val ≤ max_w.val ∧ dst_h.val ≤ max_h.val ∧
        0 < src_w.val ∧ src_w.val ≤ 65536 ∧
        0 < src_h.val ∧ src_h.val ≤ 65536 ∧
        0 < scale.val ∧ scale.val ≤ 8 ∧
        0 < dst_w.val ∧ dst_w.val ≤ 536870912 ∧
        0 < dst_h.val ∧ dst_h.val ≤ 536870912 ∧
        dst_w.val * scale.val ≤ src_w.val * 38100 ∧
        |src_w.val * dst_h.val - src_h.val * dst_w.val| ≤ max src_w.val src_h.val ∧
        144 * dst_w.val ≤ src_w.val * 3657600) ⦄ := by
  unfold typeset.figure_slot_fit_ok typeset.MAX_PLACED_I64
  have h1 := figure_no_upscale_ok_spec
  have h2 := figure_aspect_ok_spec
  have h3 := dpi_ok_spec
  step*

theorem ooxml_emu_exact_ok_spec (sub emu : I64) :
    typeset.ooxml_emu_exact_ok sub emu ⦃ b =>
      (b = true ↔ 0 < sub.val ∧ sub.val ≤ 536870912 ∧
        0 < emu.val ∧ emu.val ≤ 536870912 ∧
        emu.val * 4 = sub.val) ⦄ := by
  unfold typeset.ooxml_emu_exact_ok typeset.MAX_PLACED_I64
  step*

theorem ooxml_twip_ok_spec (sub twip : I64) :
    typeset.ooxml_twip_ok sub twip ⦃ b =>
      (b = true ↔ 0 ≤ sub.val ∧ sub.val ≤ 536870912 ∧
        0 ≤ twip.val ∧ twip.val ≤ 220000 ∧
        |sub.val - twip.val * 2540| ≤ 1270) ⦄ := by
  unfold typeset.ooxml_twip_ok typeset.MAX_PLACED_I64
  step*
  by_cases hcmp : sub ≥ prod
  · simp only [hcmp, ↓reduceIte]
    step*
    have h1 : |sub.val - twip.val * 2540| = sub.val - prod.val := by
      rw [← prod_post, abs_of_nonneg]; scalar_tac
    rw [h1]; scalar_tac
  · simp only [hcmp, ↓reduceIte]
    step*
    have h1 : |sub.val - twip.val * 2540| = prod.val - sub.val := by
      rw [← prod_post, abs_of_neg (by scalar_tac)]; ring
    rw [h1]; scalar_tac

theorem figure_grid_fit_ok_spec (count cell_w gutter measure : I64) :
    typeset.figure_grid_fit_ok count cell_w gutter measure ⦃ b =>
      (b = true ↔ 2 ≤ count.val ∧ count.val ≤ 4 ∧
        0 < cell_w.val ∧ cell_w.val ≤ 536870912 ∧
        0 ≤ gutter.val ∧ gutter.val ≤ 536870912 ∧
        0 < measure.val ∧ measure.val ≤ 536870912 ∧
        count.val * cell_w.val + (count.val - 1) * gutter.val ≤ measure.val) ⦄ := by
  unfold typeset.figure_grid_fit_ok typeset.MAX_PLACED_I64
  step*
  · have : (0 : Int) ≤ count.val * cell_w.val := by
      have : (0 : Int) ≤ count.val := by scalar_tac
      have : (0 : Int) ≤ cell_w.val := by scalar_tac
      nlinarith
    scalar_tac
  · have : count.val * cell_w.val ≤ 4 * 536870912 := by
      have : (0 : Int) ≤ count.val := by scalar_tac
      have : count.val ≤ 4 := by scalar_tac
      have : (0 : Int) ≤ cell_w.val := by scalar_tac
      have : cell_w.val ≤ 536870912 := by scalar_tac
      nlinarith
    scalar_tac
  · have : (0 : Int) ≤ (count.val - 1) * gutter.val := by
      have : (0 : Int) ≤ count.val - 1 := by scalar_tac
      have : (0 : Int) ≤ gutter.val := by scalar_tac
      nlinarith
    scalar_tac
  · have : (count.val - 1) * gutter.val ≤ 3 * 536870912 := by
      have : (0 : Int) ≤ count.val - 1 := by scalar_tac
      have : count.val - 1 ≤ 3 := by scalar_tac
      have : (0 : Int) ≤ gutter.val := by scalar_tac
      have : gutter.val ≤ 536870912 := by scalar_tac
      nlinarith
    scalar_tac
  · have h1 : (0 : Int) ≤ total_cells.val := by
      rw [total_cells_post]
      have : (0 : Int) ≤ count.val := by scalar_tac
      have : (0 : Int) ≤ cell_w.val := by scalar_tac
      nlinarith
    have h2 : (0 : Int) ≤ total_gutters.val := by
      rw [total_gutters_post, i_post]
      have : (0 : Int) ≤ count.val - 1 := by scalar_tac
      have : (0 : Int) ≤ gutter.val := by scalar_tac
      nlinarith
    scalar_tac
  · have h1 : total_cells.val ≤ 4 * 536870912 := by
      rw [total_cells_post]
      have : (0 : Int) ≤ count.val := by scalar_tac
      have : count.val ≤ 4 := by scalar_tac
      have : (0 : Int) ≤ cell_w.val := by scalar_tac
      have : cell_w.val ≤ 536870912 := by scalar_tac
      nlinarith
    have h2 : total_gutters.val ≤ 3 * 536870912 := by
      rw [total_gutters_post, i_post]
      have : (0 : Int) ≤ count.val - 1 := by scalar_tac
      have : count.val - 1 ≤ 3 := by scalar_tac
      have : (0 : Int) ≤ gutter.val := by scalar_tac
      have : gutter.val ≤ 536870912 := by scalar_tac
      nlinarith
    scalar_tac

end Frisket.Kernel
