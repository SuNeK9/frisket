---
rfc: "2026-12-29-architecture-and-trust"
title: "Architecture, Calculi, and Trust Boundary"
status: accepted
implementation: in-progress
authors:
  - tknawara
created: 2026-12-29
updated: 2026-12-29
issue: "https://github.com/tympan-dev/frisket/issues/1"
milestone: "0.1.0"
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Architecture, Calculi, and Trust Boundary

## Summary and motivation

`frisket` is the companion document typesetter to `tympan` under `tympan-dev`. Rather than asking
an LLM to prompt a GUI or wrapping a Turing-complete scripting engine (TeX/Typst) whose pagination
and Google Docs lowering are undecidable, Frisket is **Turing-incomplete by design, typographically
complete over four decidable calculi, and translation-validated by a Lean-4 proved page and patch
kernel**:

1. **Regular Tree Types** + Typed ID Graph (document structure & cross-backend lowering).
2. **Boxes-and-Glue-and-Penalties Semiring** (Knuth-Plass 1D line and page breaking).
3. **Quantized Integer Difference Logic (`QF_IDL`) / Track-Tiling Algebra** (2D tables, grids,
   margins, and clearances).
4. **Anchor-Monotone Patch Monoid** (UTF-16 Kix interval transformers preserving live comments).

## Exact unit law

Every backend shares one exact integer sub-unit (`1 in = 92,160` sub-units in `i32`/`i64`):
- `1 pt` (`1/72 in`) = **`1,280`** sub-units
- `1 CSS px` / `1 Tympan scene unit` (`1/96 in`, `0.75 pt`) = **`960`** sub-units
- `1 OOXML twip` (`1/1440 in`) = **`64`** sub-units
- `1/8 pt` border unit = **`160`** sub-units

## Design and boundaries

Star crate topology enforced by `tauten.v2.toml` and `scripts/check_star.py`:
- `frisket-kernel`: `no_std`, zero dependencies, integer-only, Charon+Aeneas Lean 4 verified.
- `frisket-model`: shared AST, kit, layout, report, and patch wire contracts.
- Stage crates (`frisket-source`, `frisket-kit`, `frisket-layout`, `frisket-diff`,
  `frisket-export-pdf`, `frisket-export-gdocs`, `frisket-export-html`): pure (`effects = []`),
  depending only on `frisket-model` and `frisket-kernel`, never on each other.
- `frisket-engine`: pure pipeline orchestrator (`effects = []`).
- `frisket`: CLI edge (`fs.read`, `fs.write`, `env`). Zero network crates in core workspace.
- `tympan-{kernel,model,kit,text,engine}` imported via pinned git tag in M1 (no monorepo coupling).

## Proof obligations

- Lean 4 (`proofs/`): `frisket-kernel` translates with zero axioms (`Audit.lean`, standard three
  axioms only) and passes `Calibrate.lean` perturbation mutants.
- Alloy 6 & TLA+ / TLC (`spec/`, `bounded.toml`): every relational and temporal model carries
  non-vacuity probes and >= 2 failing negative-control mutants.
- Tauten 2.0 (`tauten.v2.toml`, `tauten-persisted.lock`): enforces `effects = []`, star deps, and
  persisted JSON wire schemas (`Report`, `PatchBundle`, `LiveSnapshot`).

## Decision log

- 2026-12-29: Accepted by `@tknawara` after two architectural passes.
