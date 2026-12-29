import Proofs
import TautenMachine.Calibrate

/-!
# In-Lean proof calibration (tauten 2.0)

Single-session kernel-replayed calibration of `frisket-kernel` functions and their theorems
via `TautenMachine.Calibrate` (`v2.0.3`).
-/

open Tauten.Calibrate

def calSpecs : List ClaimSpec := [
  { fn := `frisket_kernel.pt_to_sub,
    theorems := [`Frisket.Kernel.pt_to_sub_spec],
    total := some `Frisket.Kernel.pt_to_sub_spec,
    mutants := ["pt-to-sub-wrong-factor", "pt-to-sub-drops-clamp"] },
  { fn := `frisket_kernel.scene_to_sub,
    theorems := [`Frisket.Kernel.scene_to_sub_spec],
    total := some `Frisket.Kernel.scene_to_sub_spec,
    mutants := ["scene-to-sub-wrong-factor", "scene-to-sub-drops-clamp"] },
  { fn := `frisket_kernel.twip_to_sub,
    theorems := [`Frisket.Kernel.twip_to_sub_spec],
    total := some `Frisket.Kernel.twip_to_sub_spec,
    mutants := ["twip-to-sub-wrong-factor", "twip-to-sub-drops-clamp"] },
  { fn := `frisket_kernel.mm_to_sub,
    theorems := [`Frisket.Kernel.mm_to_sub_spec],
    total := some `Frisket.Kernel.mm_to_sub_spec,
    mutants := ["mm-to-sub-wrong-factor", "mm-to-sub-drops-clamp"] },
  { fn := `frisket_kernel.emu_to_sub,
    theorems := [`Frisket.Kernel.emu_to_sub_spec],
    total := some `Frisket.Kernel.emu_to_sub_spec,
    mutants := ["emu-to-sub-wrong-factor", "emu-to-sub-drops-clamp"] },
  { fn := `frisket_kernel.syntax.span_well_formed,
    theorems := [`Frisket.Kernel.span_well_formed_spec],
    total := some `Frisket.Kernel.span_well_formed_spec,
    mutants := ["span-ignores-len", "span-allows-inverted"] },
  { fn := `frisket_kernel.sema.heading_step_ok,
    theorems := [`Frisket.Kernel.heading_step_ok_spec],
    total := some `Frisket.Kernel.heading_step_ok_spec,
    mutants := ["heading-allows-h4", "heading-allows-skip"] },
  { fn := `frisket_kernel.sema.containment_ok,
    theorems := [`Frisket.Kernel.containment_ok_total],
    total := some `Frisket.Kernel.containment_ok_total,
    mutants := ["grid-allows-para", "cell-allows-heading"] },
  { fn := `frisket_kernel.typeset.coord_in_range,
    theorems := [`Frisket.Kernel.coord_in_range_spec],
    total := some `Frisket.Kernel.coord_in_range_spec,
    mutants := ["coord-drops-lower", "coord-strict-limit"] },
  { fn := `frisket_kernel.typeset.rect_ordered,
    theorems := [`Frisket.Kernel.rect_ordered_spec],
    total := some `Frisket.Kernel.rect_ordered_spec,
    mutants := ["rect-ignores-y-order", "rect-skips-range"] },
  { fn := `frisket_kernel.typeset.rect_in_bounds,
    theorems := [`Frisket.Kernel.rect_in_bounds_spec],
    total := some `Frisket.Kernel.rect_in_bounds_spec,
    mutants := ["bounds-ignores-bottom", "bounds-strict-left"] },
  { fn := `frisket_kernel.typeset.vertical_gap_ok,
    theorems := [`Frisket.Kernel.vertical_gap_ok_spec],
    total := some `Frisket.Kernel.vertical_gap_ok_spec,
    mutants := ["gap-allows-negative", "gap-ignores-min-gap"] },
  { fn := `frisket_kernel.typeset.pagination_keep_next_ok,
    theorems := [`Frisket.Kernel.pagination_keep_next_ok_spec],
    total := some `Frisket.Kernel.pagination_keep_next_ok_spec,
    mutants := ["keep-next-ignored", "allows-backward-page"] },
  { fn := `frisket_kernel.typeset.widow_orphan_ok,
    theorems := [`Frisket.Kernel.widow_orphan_ok_spec],
    total := some `Frisket.Kernel.widow_orphan_ok_spec,
    mutants := ["ignores-widow", "ignores-orphan"] },
  { fn := `frisket_kernel.typeset.figure_parity_ok,
    theorems := [`Frisket.Kernel.figure_parity_ok_spec],
    total := some `Frisket.Kernel.figure_parity_ok_spec,
    mutants := ["figure-wrong-scale", "figure-allows-zero"] },
  { fn := `frisket_kernel.typeset.line_fits_measure,
    theorems := [`Frisket.Kernel.line_fits_measure_spec],
    total := some `Frisket.Kernel.line_fits_measure_spec,
    mutants := ["line-allows-overfull", "line-allows-negative"] },
  { fn := `frisket_kernel.typeset.dpi_ok,
    theorems := [`Frisket.Kernel.dpi_ok_spec],
    total := some `Frisket.Kernel.dpi_ok_spec,
    mutants := ["dpi-wrong-sub-per-inch", "dpi-allows-zero-px"] },
]

run_cmd runCalibration `Extracted `Proofs calSpecs
