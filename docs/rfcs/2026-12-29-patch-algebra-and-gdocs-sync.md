---
rfc: "2026-12-29-patch-algebra-and-gdocs-sync"
title: "Anchor-Monotone Patch Algebra and Comment-Safe Google Docs Sync"
status: accepted
implementation: not-started
authors:
  - tknawara
created: 2026-12-29
updated: 2026-12-29
issue: "https://github.com/tympan-dev/frisket/issues/6"
milestone: "0.4.0"
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Anchor-Monotone Patch Algebra and Comment-Safe Google Docs Sync

## Summary and motivation

Whole-file `.docx` import or whole-block `NamedRange` replacement destroys anchored Google Docs
review comments. Furthermore, REST `InsertInlineImageRequest` requires unauthenticated public URLs
which enterprise Google Workspace blocks via org-only sharing caps.

## Design and boundaries

1. **Sub-paragraph & per-cell live-AST diffing (`frisket-diff`)**:
   - Diffs live Google Doc state against the target AST at token/span and 2D table-cell granularity.
   - Detects unmerged direct human edits (`C002`) and active *Suggesting* mode runs (`C003`).
2. **Proved UTF-16 patch kernel (`frisket-kernel::patch`, Lean 4)**:
   - Models UTF-16 indices, protected structural newlines (`PreTableNewline`, `CellTerminalNewline`,
     `DocTerminalNewline`), and active comment anchors `[start, end)`.
   - Proves: no `DeleteRange` hits a protected newline (`patch_structural_valid`), replaying ops on
     `live` equals `target` (`patch_replay_exact`), every unresolved comment anchor not listed in
     `allow_comment_rewrite` retains positive length (`s' < e'`, `patch_preserves_comments`), and
     every `InsertText` has an explicit full-mask style (`patch_no_style_bleed`).
3. **Hybrid `@OnlyCurrentDoc` Apps Script executor (`frisket-export-gdocs`)**:
   - Bound script using `/** @OnlyCurrentDoc */` (`documents.currentonly` scope only, zero external
     network): runs `Docs.Documents.batchUpdate` for reverse-order UTF-16 text/table/style patches
     and `DocumentApp.insertImage(Utilities.newBlob(base64...))` for raw PNG injection.
   - Read-only MCP reconciler (`frisket reconcile`) maps live comments onto `doc.md` byte spans.

## Proof obligations

- Lean 4: `frisket-kernel::patch` theorems in M3.
- Alloy 6: `spec/AnchorAlignment.als`.
- TLA+ / TLC: `spec/LiveDocSync.tla` (`NoSilentHumanEditClobber`, `NoUnexcusedCommentLoss`,
  `StaleRevisionAbortsAtomically`, `CrashRetryIdempotent`).

## Decision log

- 2026-12-29: Accepted by `@tknawara`.
