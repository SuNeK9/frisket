---
rfc: "2026-12-29-diagnostics-cli-and-guide"
title: "Diagnostics Catalogue, Reading Report, Fix Loop, and Agent Guide"
status: accepted
implementation: in-progress
authors:
  - tknawara
created: 2026-12-29
updated: 2026-12-29
issue: "https://github.com/tympan-dev/frisket/issues/7"
milestone: "0.3.0"
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Diagnostics Catalogue, Reading Report, Fix Loop, and Agent Guide

## Summary and motivation

Agents produce publication-grade figures in seconds with `tympan` because its CLI gives them a
one-page compiled-in manual (`guide`), deterministic JSON diagnostics with byte-exact tried fixes,
and a `--before` diff summary. `frisket` brings the exact same loop to full documents.

## Observable behaviour

- `frisket guide` prints the concise self-tested authoring manual (< 250 lines).
- `frisket check doc.md [--format json|text] [--before -]` validates syntax, static semantics, kit,
  embedded figures, pagination, and (optionally) live Google Docs comment collisions.
  - Exit status `0` = ok, `1` = findings, `2` = unusable input.
  - Emits versioned `frisket.report/v1` JSON (locked in `tauten-persisted.lock`) including a
    page-by-page `reading` summary and tried `fixes[]`.
- `frisket fmt doc.md [--check]` prints or verifies canonical Frisket Mark.
- `frisket fix doc.md` applies verified byte-span fixes in bounded lexical descent (`DocFixLoop.tla`).
- `frisket render doc.md -o out.pdf|out.html|out.pptx|patch.json` emits verified outputs (failing runs write
  no output file).
- `frisket guide slides` prints the concise slide-deck authoring manual.

## Diagnostic namespaces

- `S0xx`: Syntax / LL(2) grammar (`S002` tab, `S006` bare `[`, `S008` raw HTML, `S014` H4+ heading).
- `R0xx`: Static semantics & `@ns:id` references (`R001` heading jump, `R002` bad containment, `R003` unresolved ref, `R004` duplicate id).
- `K0xx`: Kit & contrast (`K001` non-Docs font, `K002` contrast failure).
- `L0xx`: Layout & pagination (`L001` margin overflow, `L002` overlap, `L003` crushed table col, `L004` stranded heading, `L005` split keep-together, `L006` widow/orphan, `L007` code line overflow, `L010` slide slot overflow, `L011` slide slot collision, `L012` slide type below legibility floor).
- `W0xx`: Editorial reading warnings (`W020` >65-word slide wall of text, `W021` unbalanced peer cards, `W022` lopsided slide visual mass).
- `F0xx`: Figures & assets (`F001` Tympan check failed, `F002` low DPI < 144, `F003` scale mismatch).
- `C0xx`: Live Google Docs reconciliation (`C001` comment annihilation, `C002` human edit drift, `C003` pending suggestion).

## Decision log

- 2026-12-29: Accepted by `@tknawara`.
- 2026-12-29: Amended with slide diagnostics (`L010`–`L012`, `W020`–`W022`), `.pptx` output, and `frisket guide slides`.
