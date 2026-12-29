---
rfc: "2026-12-29-pdf-and-html-workbench"
title: "Native Vector PDF Backend and HTML Diff-Hunk Clipboard Workbench"
status: accepted
implementation: not-started
authors:
  - tknawara
created: 2026-12-29
updated: 2026-12-29
issue: "https://github.com/tympan-dev/frisket/issues/5"
milestone: "0.2.0"
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Native Vector PDF Backend and HTML Diff-Hunk Clipboard Workbench

## Summary and motivation

Frisket compiles one checked `PlacedDoc` to multiple high-craft targets without bloating the
dependency tree or losing layout control.

## Design and boundaries

1. **Native Vector PDF (`frisket-export-pdf`)**:
   - Uses lightweight `pdf-writer` + `subsetter` (zero Typst runtime dependency).
   - Emits `tympan_model::Drawing` directly as native PDF vector Béziers and subsetted glyphs.
   - Supports outlines (bookmarks), internal `@ref` link annotations, running headers/footers from
     page 2 onward, and an offline `4×` rasterized pixel audit confirming ink stays inside kernel
     rectangles.
   - Optional `.typ` text emitter (`--format typst`) in M4.
2. **HTML Preview & Diff-Hunk Clipboard Workbench (`frisket-export-html`)**:
   - Renders a local calibrated browser preview with inline styles engineered for Google Docs'
     paste sanitizer (2-column borderless accent-bar tables for callouts, `margin:0` cell
     paragraphs, `3×` base64 PNGs).
   - Per-hunk **Copy Rich Hunk** buttons use `navigator.clipboard.write` (`text/html` + `text/plain`)
     so WSL2 → Windows Chrome paste works cleanly without `clip.exe` plain-text stripping.
   - When given a read-only MCP snapshot (`--against live`), displays changed hunks only plus live
     comment-overlap badges.

## Decision log

- 2026-12-29: Accepted by `@tknawara`.
