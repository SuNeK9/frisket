---
rfc: "2026-12-29-pptx-and-gslides-sync"
title: "Deterministic DrawingML .pptx Exporter and Object-ID Comment-Safe Google Slides Sync"
status: accepted
implementation: not-started
authors:
  - tknawara
created: 2026-12-29
updated: 2026-12-29
issue: "https://github.com/tympan-dev/frisket/issues/22"
milestone: "0.4.0"
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Deterministic DrawingML .pptx Exporter and Object-ID Comment-Safe Google Slides Sync

## Summary and motivation

Unlike Google Docs, Google Slides ignores rich `text/html` clipboard paste. Conversely:
1. **`File > Import slides` from `.pptx`** works with **zero enterprise IT/OAuth permissions**
   (even importing 1–2 updated slides into an existing deck) and converts DrawingML into 100%
   native editable rounded cards, `Inter`/`JetBrains Mono` text boxes, native tables, Speaker Notes,
   and `3×` embedded PNGs.
2. **Container-bound `/** @OnlyCurrentDoc */` Apps Script in Google Slides** (`presentations.currentonly`)
   provides `SlidesApp.Image.replace(blobSource)`—replacing base64 PNG figures **in-place without
   changing `objectId`** (bypassing REST `CreateImageRequest.url`'s public-internet URL restriction)
   and preserving every slide- and element-anchored review comment.

## Design and boundaries

1. **`frisket-export-pptx` (pure star crate, `effects = []`):**
   - Pure-Rust deterministic ZIP + OOXML DrawingML emitter (fixed ZIP epoch, CRC32 + `flate2`
     deflate, `<= 450` SLOC/file).
   - Converts kernel sub-units directly to exact EMUs (`emu = sub / 4`, zero rounding error).
   - Emits native editable rounded-rect cards, styled text runs, native DrawingML tables, Speaker
     Notes slides, and embedded `3×` Tympan/raster PNG media.
2. **`frisket-kernel::slide_patch` (Lean 4 proved) + `frisket-export-gslides`:**
   - Models a live presentation as `(Slides: Vec<SlideId>, Elements: Map<ObjectId, ElemState>,
     AnchoredComments: Set<SlideId | ObjectId>)`.
   - Proves `slide_patch_preserves_comments` (no `DeleteSlide`/`DeleteElement` touches an unexcused
     unresolved comment; text edits update runs in-place on `objectId`; figure edits emit
     `ReplaceImageBlob(objectId)`) and `slide_patch_replay_exact` (even after human slide reordering
     in the browser).
   - `spec/LiveSlideSync.tla` verifies concurrent human slide edits/reorders + crash-retry
     idempotency under TLC.

## Decision log

- 2026-12-29: Accepted by `@tknawara`.
