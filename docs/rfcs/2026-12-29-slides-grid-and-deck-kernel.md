---
rfc: "2026-12-29-slides-grid-and-deck-kernel"
title: "16:9 Slide Decks, Swiss Grid Templates, Peer-Card Harmonization, and Lean-4 Slide Kernel"
status: accepted
implementation: complete
authors:
  - tknawara
created: 2026-12-29
updated: 2026-12-29
issue: "https://github.com/tympan-dev/frisket/issues/21"
milestone: "0.4.0"
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: 16:9 Slide Decks, Swiss Grid Templates, Peer-Card Harmonization, and Lean-4 Slide Kernel

## Summary and motivation

AI slide tools (Marp, Slidev, Reveal.js, `python-pptx`, Polylux) silently clip overflowing text off
the bottom of a 16:9 canvas or auto-shrink typography down to illegible `7 pt` print and exit `0`.
Frisket extends its existing **Frisket Mark** grammar, dual-target kits, Skrifa shaper, and
Knuth-Plass breaker to fixed-canvas 16:9 decks (`kind = "deck"`), flipping one kernel law:
instead of flowing onto page `p + 1`, slot overflow is a deterministic compile error (`L010`).

## Exact 16:9 Canvas Geometry (`SUB_PER_INCH = 3,657,600` = `914,400 EMU`)

- **`slide_size = "gslides"` (default, Google Slides native 16:9):**
  `10 × 5.625 in` = **`720 × 405 pt`** = `9,144,000 × 5,143,500 EMU` = `960 × 540` Tympan scene
  units. With `36 pt` (`48 u`) side margins, content width is **`648 pt` (`864` scene units)**,
  fitting standard `830 u` Tympan diagrams at exact `1.000×` natural scale.
- **`slide_size = "widescreen"` (16:9 presentation widescreen):**
  `13.333 × 7.5 in` = **`960 × 540 pt`** = `1280 × 720` scene units. With `60 pt` (`80 u`) side
  margins, content width is **`840 pt` (`1,120` scene units)**, matching Tympan Kit v2.1's
  `target = "wide"` (`1,120 u`) to the exact unit.

## Swiss Grid Templates & Tympan 0.10 Alignment Laws

8 deterministic built-in layouts: `title`, `section`, `statement`, `split`, `three-card`,
`grid-2x2`, `table`, `figure`, each supporting `theme = "light" | "dark"` (using Tympan's
APCA-verified dark palette and `Want::Bare(Bare::Png)` `3×` themed figures).

Cross-pollinated from `tympan` `0.10.0` (`#432`, `#433`, `#436`):
1. **Balanced ragged-right wrapping** on slide titles and card headlines (zero 1-word runts).
2. **Müller-Brockmann peer-card harmonization**: row-sibling cards unify height to row max (else
   `W021: unbalanced-peer-card`), stacked column cards unify width.
3. **`2 : 3` optical vertical slack distribution**: spare vertical slack `S` places `2S/5` above
   and `3S/5` below (never dead-centered or dumped 100% at the bottom).
4. **Slide reading warnings**: `W020` (> 65-word wall of text), `W021` (unbalanced peer cards),
   `W022` (lopsided left/right perceptual visual mass).
5. **Speaker Notes**: `::: notes` checked for syntax and `@ref`s, omitted from canvas, emitted to
   `.pptx` notes, Google Slides speaker notes, and HTML presenter view.

## Proof obligations

- **Lean 4 (`frisket-kernel::slide`)**:
  - `slide_slots_fit_spec`: shaped content fits inside its slot rect (`L010`).
  - `slide_rects_disjoint_spec`: sibling slots/cards clear grid gutter (`L011`) inside safe box.
  - `slide_type_size_ok_spec`: enforces back-of-room floors (`body >= 13.5 pt`, `card/table >= 12 pt`,
    `caption/footer >= 10.5 pt`, `L012`).
  - `optical_slack_2_3_spec`: exact `2/5` top + `3/5` bottom height conservation with zero drift.
- **Alloy 6 (`spec/SlideGridAlgebra.als`)**: verifies monotonicity and idempotence of peer-card
  height/width harmonization with non-vacuity probes and >= 2 failing mutants.

## Decision log

- 2026-12-29: Accepted by `@tknawara` after Carbon first-principles Slides & `tympan 0.10` review.
