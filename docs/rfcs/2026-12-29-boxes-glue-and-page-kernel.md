---
rfc: "2026-12-29-boxes-glue-and-page-kernel"
title: "Boxes-and-Glue Layout, Table Solver, and Lean-4 Page Kernel"
status: accepted
implementation: in-progress
authors:
  - tknawara
created: 2026-12-29
updated: 2026-12-29
issue: "https://github.com/tympan-dev/frisket/issues/4"
milestone: "0.2.0"
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Boxes-and-Glue Layout, Table Solver, and Lean-4 Page Kernel

## Summary and motivation

Neither LaTeX nor Typst proves that a compiled document is free of overfull lines, crushed table
columns, stranded headings, or overlapping blocks. Frisket separates untrusted heuristic layout
(`frisket-layout`: Knuth-Plass line breaking, penalty pagination, HarfRust table column sizing)
from a **Lean-4 proved translation validator** (`frisket-kernel::typeset`).

## Proof obligations

All functions operate on integer `1/1280 pt` sub-units (`i32`/`i64`) inside `frisket-kernel`:
- `check_rect_in_bounds`: every placed line, table cell, callout, header/footer, footnote, and
  figure ink rect lies inside the page printable margin rect.
- `check_vertical_disjoint`: placed flow blocks on the same page satisfy `prev.bottom + gap <= next.top`.
- `check_table_columns`: column tracks tile within measure (`sum(cols) <= measure`), every `nowrap`
  column clears `ink_w + 2 * pad`, and every prose column clears `min_prose_w`.
- `check_pagination`: no `keep_with_next` block ends a page while its successor starts the next;
  no `keep_together` block splits across pages; split paragraphs satisfy `first_lines >= orphan_min`
  and `rest_lines >= widow_min`.
- `check_figure_parity`: every placed figure matches exact `960` sub-units per scene unit (no
  silent shrinking or upscaling).

Every theorem is audited for standard axioms only (`Audit.lean`) and calibrated against deliberate
kernel mutations (`Calibrate.lean`).

## Decision log

- 2026-12-29: Accepted by `@tknawara`.
