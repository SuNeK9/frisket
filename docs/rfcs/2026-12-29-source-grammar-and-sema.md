---
rfc: "2026-12-29-source-grammar-and-sema"
title: "Formal LL(2) Source Grammar, Parser, and Static Semantics"
status: accepted
implementation: in-progress
authors:
  - tknawara
created: 2026-12-29
updated: 2026-12-29
issue: "https://github.com/tympan-dev/frisket/issues/2"
milestone: "0.1.0"
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Formal LL(2) Source Grammar, Parser, and Static Semantics

## Summary and motivation

CommonMark's "never fail on any text" rule yields 650+ contextual backtracking rules that cannot be
formally verified; Djot fights LLM Markdown pretraining (`*bold*` vs `**bold**`); raw Typst is
Turing-complete and cannot preserve static Google Docs block identity.

Frisket defines **Frisket Mark (`frisket-mark/1`)**, a Strict Semantic Markdown specified in
`docs/spec/grammar.ebnf`:
- Phase 1 (block scanner) is **LL(1)** after `2n` list indentation spaces.
- Phase 2 (inline scanner) is **LL(2)** bounded to a single paragraph or table cell.
- Raw tabs (`\t`) and raw HTML (`<tag`, `<!--`) are hard syntax errors (`S002`, `S008`).
- Every directive (`::: callout`, `::: figure`, `::: figure-grid`, `::: table`, `::: theorem`,
  `::: decision`, `::: proof`, `::: asset`, `::: divider`, plus deck directives `::: slide`,
  `::: slot`, `::: card`, `::: card-grid`, `::: notes`) and inline role (`[text]{badge=jade}`,
  `@sec:id`, `@fig:id`, `@tbl:id`, `@eq:id`, `[^fn]`, `~`) has an unambiguous grammar and exact
  byte span.
- `kind = "deck"` enforces top-level `::: slide` children; flow documents reject `::: slide`.

## Observable behaviour

- `frisket fmt doc.md` prints canonical Frisket Mark with round-trip invariant
  `parse(fmt(ast)) == Ok(ast)`.
- Syntax errors (`S0xx`) and static semantic errors (`R0xx`) report exact byte spans and tried fixes.

## Proof obligations

- `frisket-kernel::syntax` (Lean 4):
  - `check_span_well_formed`: every span `[lo, hi)` satisfies `0 <= lo <= hi <= len`.
  - `check_sibling_spans_ordered`: sibling spans are non-overlapping (`a.hi <= b.lo`), proving
    `frisket fix` byte replacements never overlap or panic.
- `frisket-kernel::sema` (Lean 4):
  - `check_heading_steps`: heading levels lie in `1..=3` and never jump by more than `+1`.
  - `check_container_containment`: regular-tree containment (`figure-grid` holds only figures,
    table cells hold no headings).
  - `check_ref_resolved`: every typed reference `@ns:id` resolves to a unique declaration of matching
    namespace.
- `spec/DocLowering.als` (Alloy 6): every `sema`-valid AST lowers to valid Google Docs Kix
  structure (no adjacent tables without a separating paragraph; every cell non-empty) and valid
  paged PDF blocks.

## Decision log

- 2026-12-29: Accepted by `@tknawara`.
- 2026-12-29: Amended to add `kind = "deck"` mode and `slide`/`slot`/`card`/`card-grid`/`notes` directives.
