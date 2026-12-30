---
rfc: "2026-12-30-apps-script-v2-and-rich-live-sync"
title: "Apps Script v2: Baseline Export, Multi-Tab Rich Docs & Slides Sync, Strict Preflight, and Chunked Asset Transfer"
status: accepted
implementation: not-started
authors:
  - tknawara
created: 2026-12-30
updated: 2026-12-30
issue: "https://github.com/tympan-dev/frisket/issues/30"
milestone: "1.1.0"
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Apps Script v2 — Baseline Export, Multi-Tab Rich Docs & Slides Sync, Strict Preflight, and Chunked Asset Transfer

## Summary and motivation

Enterprise Google Workspace adoption of Frisket `v1.0.0`'s container-bound `@OnlyCurrentDoc`
sidebars (`scripts/apps-script/docs-sidebar.gs` and `scripts/apps-script/slides-sidebar.gs`)
confirmed a major architectural win: **`Docs.Documents.get`, `Docs.Documents.batchUpdate`, and
`Slides.Presentations.get` work out of the box from a least-privilege container-bound script**
without external OAuth apps, GCP service accounts, or public image URLs.

At the same time, production review of `v1.0.0` exposed seven concrete architectural and correctness
gaps between the foundational sync RFCs (`#6`, `#22`) and the shipped `v1.0.0` executors:

1. **No in-sidebar baseline exporter (plus Kix `+ 1` table-offset drift)**: `frisket reconcile`
   consumes a `LiveSnapshot` / `LiveSlideSnapshot`, yet neither sidebar could export one. Worse,
   `v1.0.0` flattened prose to `plain_text` and shifted UTF-16 ranges by `op.start + 1`, which
   drifts as soon as a live Google Doc contains a `Table` or `InlineObjectElement` with Kix
   structural code units, and `diff_plain_text` computed a single global prefix/suffix span rather
   than sub-paragraph/per-cell hunks.
2. **First-tab lock-in**: `LiveSnapshot` and `PatchBundle` carried `tab_id`, but
   `docs-sidebar.gs` omitted `tabId` on `batchUpdate` `Range`/`Location` objects and called
   `doc.getBody()`, reaching only the first tab.
3. **Clamping & table-crash defects in Phase 2 image placement**: `docs-sidebar.gs` clamped
   `paragraph_index` with `Math.min(..., body.getNumChildren() - 1)` (silently dropping figures into
   the last paragraph on index mismatch), called `.asParagraph()` unconditionally (crashing whenever
   the child was a `TABLE` or `LIST_ITEM` *after* Phase 1 had already bumped `revisionId`), ignored
   `width_pt`/`height_pt` (rendering `3×` PNGs at `3×` physical size), lacked a Rust emitter for
   `InsertImageBlob`, and lacked the `altTitle` idempotency guard assumed by `LiveDocSync.tla`.
4. **Unstyled text-only Docs patches & no build-from-empty**: `docs-sidebar.gs` only executed
   `deleteContentRange`, unstyled `insertText` (allowing neighbor style bleed and `11pt Arial`
   fallback), and `insertInlineImage`. Authors could not populate an existing blank Google Doc URL
   in-place or incrementally update headings, lists, hyperlinks, colored service chips, callouts,
   or tables via Docs API.
5. **Silent skips & missing Advanced Service / Slides revision checks**: `slides-sidebar.gs`
   silently skipped missing `slide_id`s and `object_id`s and did not check `base_revision_id`
   against `Slides.Presentations.get(id).revisionId` (leaving a soundness gap with
   `LiveSlideSync.tla`). In `docs-sidebar.gs`, `if (requests.length > 0 && typeof Docs !== 'undefined')`
   silently skipped all text edits when the `Docs` Advanced Service was not enabled and still
   reported `"Applied N UTF-16 op(s)"`.
6. **Base64 `3×` PNG payload limits**: Sending all `3×` PNG figures (including unchanged ones) as a
   single base64 JSON string through a `<textarea>` and one `google.script.run` call hits DOM paste
   freezes (`> 2 MB`) and Apps Script `HtmlService` RPC payload ceilings (`~4–5 MB`).
7. **Per-file installation friction**: Container-bound scripts require clear enterprise packaging
   for both zero-admin single-file paste / Drive Template copies and shared internal corporate Apps
   Script libraries without widening `@OnlyCurrentDoc` OAuth scopes.

This RFC specifies **Apps Script v2 (`frisket v1.1.0`)**, closing all seven gaps while preserving
Frisket's zero-network core (`effects = []`), star crate topology, and Tauten `v2.1.0` proof and
structure discipline.

## Observable behaviour

### Sidebar UX (Google Docs & Google Slides)

- **Export Baseline**:
  - Docs sidebar queries `Docs.Documents.get(docId, { includeTabsContent: true })`, populates a
    **Target Tab** selector (defaulting to `doc.getActiveTab()`), and provides one-click
    **Download `baseline.json`** and **Copy Baseline JSON** buttons emitting `frisket.snapshot/v2`.
  - Slides sidebar queries `Slides.Presentations.get(presId)` and exports
    `frisket.slide-snapshot/v2` containing `revisionId`, slide/element `objectId`s, semantic
    `frisket_key`s and `blob_sha256` digests recovered from `PageElement.title`, text, table cells,
    and speaker notes.
- **Load & Preflight (`Dry Run`)**:
  - Primary **`<input type="file" accept=".json">` / drag-and-drop loader** (read via `File.text()`
    with zero DOM `<textarea>` layout overhead), plus a collapsible paste box for small text-only
    bundles.
  - **Preflight (Dry Run)** button validates `target_id`, `base_revision_id`, `tab_id`, all
    UTF-16/element/table bounds, and Advanced Service availability (`Docs` / `Slides`) with zero
    mutations.
- **Strict Chunked Apply & Structured Receipt**:
  - Orchestrates bounded `google.script.run` calls (`<= 1.5 MB` each) with live step progress
    (`Phase 1: text & tables…`, `Phase 2: figure 2 / 5…`) and renders a structured
    `frisket.receipt/v2` JSON result (`ok`, `dry_run`, `old_revision_id`, `new_revision_id`,
    `applied_ops`, `applied_images`, `skipped`, `errors`). Under `strict: true` (the default), any
    missing target or preflight violation aborts before mutation.

### CLI & MCP (`frisket` / `frisket mcp`)

- `frisket reconcile <file.md> --snapshot <baseline.json> [--tab <tab-id-or-title>] -o <patch.json>`
  auto-detects `v1`/`v2` Docs and Slides snapshots, aligns blocks/slots, skips unchanged figures by
  SHA-256, verifies all patch kernel predicates, and emits `frisket.patch/v2` or
  `frisket.slide-patch/v2`.
- `frisket reconcile <file.md> --empty [--tab <tab-id>] -o <patch.json>` (and
  `frisket render <file.md> -o <out.gdoc.json>`) emits a complete **Build-from-Empty** Docs API v2
  bundle that populates a blank Google Doc in-place (`PAGELESS` or `PAGES`, kit margins,
  `TitleBanner`, `HEADING_1..3` Document Outline, full-mask kit fonts, lists, links, colored
  service/badge chips, callouts, code/math blocks, proportional tables, and `3×` PNG `figure` /
  `figure-grid` blobs).
- `frisket apps-script <docs|slides> [--mode standalone|library|stub] [--library-id <SCRIPT_ID>] [-o <dir>]`
  emits the exact `.gs` module(s) and `appsscript.json` manifest (`currentonly` scopes + pre-bound
  `Docs`/`Slides` Advanced Services).
- Diagnostics additions:
  - `C006`: requested `--tab` does not exist in `LiveSnapshot.available_tabs`.
  - `C007`: target structure/slot invariant mismatch refused before bundle emission.

## Design and boundaries

### 1. Exact Server-Coordinate Baseline Snapshots (`v2`)

Rather than flattening prose and guessing `+ 1` offsets past Kix structural elements:

- `frisket.snapshot/v2` (`LiveSnapshotV2` / versioned `LiveSnapshot`) records exact server-reported
  Kix UTF-16 `[start_index, end_index)` intervals directly from
  `Docs.Documents.get(docId, { includeTabsContent: true })`:
  - `available_tabs: Vec<LiveTabMeta>` (`tab_id`, `title`, `index`, `parent_tab_id`, flattened
    depth-first over `tabs` and `childTabs`).
  - `tab_id: String`, `revision_id: String`, `body_end_index: u32`, `has_suggestions: bool`.
  - `blocks: Vec<LiveDocBlock>`:
    - `Paragraph` (`child_index`, `start_index`, `end_index`, `named_style`, `bullet`, `text`,
      `inline_images: Vec<LiveInlineImage>`),
    - `Table` (`child_index`, `start_index`, `end_index`, `rows`, `cols`,
      `cells: Vec<LiveTableCell>` where each cell carries its own `start_index`, `end_index`, and
      cell paragraphs),
    - `Other` (`SectionBreak`, `HorizontalRule`, `PageBreak`, `TableOfContents` with exact
      `[start_index, end_index)`).
  - Every `LiveInlineImage` parses `inlineObjects[id].inlineObjectProperties.embeddedObject.title`
    (`frisket:fig:<key>:sha256:<hex>`) to recover `frisket_key` and `blob_sha256`.
  - Unaccepted *Suggesting*-mode runs (`suggestedInsertionIds` / `suggestedDeletionIds`) set
    `has_suggestions = true`, failing `frisket reconcile` pre-flight with `C003`.
  - Optional comment enrichment: if `Drive.Comments` is available in the project, `comments` are
    populated (`comments_source = "drive-api"`) for `C001` anchor checks; under strict
    `documents.currentonly`, `comments_source = "currentonly"` and sub-paragraph token diffing
    preserves untouched words and their live Kix anchors in-place.
- **Bridging `.pptx` Import to Object-ID Slides Sync**:
  - `frisket-export-pptx` stamps `<p:cNvPr title="frisket:el:{object_id}:sha256:{hex}"/>` on every
    addressable text box, picture, and table frame (and `frisket:bg:{object_id}` on decorative card
    background rectangles/pills), while `frisket-export-docx` stamps
    `name="frisket:fig:{id}:sha256:{hex}"` on `<wp:docPr>`.
  - Google Slides preserves `<p:cNvPr title="..."/>` as `PageElement.title` across
    `File > Import slides`, allowing `exportFrisketSlideBaseline()` to map each Frisket slot key to
    its live Google Slides `objectId` (`g...`) and current `blob_sha256`.

### 2. Multi-Tab Execution (`tab_id` End-to-End)

- Every Docs API request emitted in `docs-sidebar.gs` attaches `tabId: targetTabId` on every
  `Location` (`{ index, tabId }`) and `Range` (`{ startIndex, endIndex, tabId }`).
- Every `DocumentApp` Phase 2 lookup resolves
  `var tab = doc.getTab(targetTabId);` (aborting preflight if `!tab`) and mutates
  `tab.asDocumentTab().getBody()`, never `doc.getBody()`.

### 3. Rich Docs API Lowering, Descending Disjoint Hunks, & Two-Sub-Batch New Tables

- **Descending Disjoint Coordinate Law**:
  All Sub-batch 1A edits on existing Kix coordinates are ordered in **strictly descending** baseline
  UTF-16 order (`hunk[k].start >= hunk[k+1].end`, certified by
  `frisket_kernel::patch::descending_hunks_disjoint`). When `hunk[k]` deletes `[s_k, e_k)` and
  inserts `L_k` UTF-16 code units at `s_k`, its accompanying `StyleParagraph`, `SetBullets`, and
  full-mask `StyleText` requests immediately style `[s_k, s_k + L_k)` (certified by
  `styled_span_in_insert_ok`) before `hunk[k+1]` executes at unmodified coordinates `<= s_k`.
  Every run specifies explicit `KitFont` `weightedFontFamily`, `fontSize`, `bold`, `italic`,
  `underline`, `foregroundColor`, `backgroundColor` (for role/code chips), and `link`, preventing
  `DefaultArial` fallback (`DocLowering.als`) and neighbor style bleed.
- **Sub-Paragraph & Per-Cell Myers Diff**:
  `frisket-diff` aligns `LiveDocBlock`s against target `PlacedBlock`s by structural kind and text
  similarity, then runs token-level Myers diff *within* each matched paragraph or table cell while
  protecting `SectionBreak` (`0`), `PreTableNewline`, `CellTerminalNewline`, and
  `BodyTerminalNewline` (`protected_boundary_safe`).
- **Zero-Guess Two-Sub-Batch New-Table Protocol (`1A -> get -> 1B`)**:
  For newly inserted tables (including `Callout`, `Code`, `Math`, `Meta`, `Table`, and `FigureGrid`
  in both incremental sync and Build-from-Empty):
  1. **Sub-batch 1A** (`Docs.Documents.batchUpdate` with `requiredRevisionId: base_revision_id`)
     executes all descending deletions, prose/heading/list edits, and `insertTable` skeleton
     creations (maintaining `DocLowering.als` non-adjacent-table `2pt` separator paragraphs). If
     `base_revision_id` is stale, 1A aborts atomically with zero mutations.
  2. If `InsertNewTable` ops were present, the executor calls
     `Docs.Documents.get(docId, { includeTabsContent: true })`, reads the exact server-assigned
     `TableCell` `startIndex` values and `revAfter1A`, and executes **Sub-batch 1B** (guarded by
     `requiredRevisionId: revAfter1A`) to populate cell text, paragraph styles, run styles, column
     widths, borders, and cell background fills without relying on undocumented Kix table-stride
     arithmetic.

### 4. Non-Clamping, Typed, Idempotent Phase 2 Image Placement

- Phase 2 targets an explicit `ImageTargetSlot`:
  - `BodyParagraph { child_index, replace_existing }` (for standalone `::: figure`), or
  - `TableCellParagraph { table_child_index, row, col, cell_child_index, replace_existing }` (for
    side-by-side `::: figure-grid`).
- Certified in Rust by `image_body_slot_safe` and `image_table_cell_slot_safe` (over the simulated
  post-Phase-1 block tree) and re-verified at runtime in `docs-sidebar.gs`:
  - **Never clamps** with `Math.min`: `child_index >= body.getNumChildren()` throws an explicit
    preflight/execution error.
  - **Never calls `.asParagraph()` on non-paragraphs**: checks
    `child.getType() === DocumentApp.ElementType.PARAGRAPH` (or `TABLE` -> bounds-checked
    `(row, col)` -> `PARAGRAPH`).
  - **Exact physical sizing**: applies `.setWidth(op.width_pt).setHeight(op.height_pt)` derived from
    the kernel-validated `img_rect` so `3×` HiDPI PNGs render sharp at `1×` typographic dimensions.
  - **SHA-256 `altTitle` idempotency**: stamps
    `inlineImg.setAltTitle("frisket:fig:" + op.frisket_key + ":sha256:" + op.blob_sha256)` and
    `setAltDescription(op.alt_desc)`. On retry after a transient failure, if the slot already holds
    an `INLINE_IMAGE` with matching `sha256`, the executor skips duplicate insertion (realizing
    `LiveDocSync.tla`'s `CrashRetryIdempotent` invariant).

### 5. Content-Addressed Blobs & Chunked Sequential Asset Transfer

- Binary PNG payloads are stored once per digest in `bundle.blobs: BTreeMap<String, EncodedBlob>`
  and omitted completely whenever `live.blob_sha256 == Some(target_sha256)`.
- The sidebar browser client separates the lightweight JSON manifest (`ops` + `image_ops` without
  `blobs`, typically `< 50 KB`) from sequential per-blob RPCs:
  1. `preflightFrisketPatch(manifestJson)`
  2. `applyFrisketStructureAndText(manifestJson)` -> returns `{ new_revision_id, session_id }`
  3. For each unique/placed `image_op`: if `base64.length <= 1_048_576`, sends one
     `applyFrisketImageOp(opJson, base64)` RPC; if larger, slices `base64` into `786_432`-byte
     windows (certified by `chunk_window_ok`), stages chunks in
     `CacheService.getDocumentCache()` (`uploadFrisketBlobChunk`), and commits via
     `applyFrisketStagedImageOp`. Every `google.script.run` call stays well below `1.5 MB`.

### 6. Dual-Mode Enterprise Workspace Packaging (`standalone` vs `library` + `stub`)

- **Enterprise Workspace Scope Law**: Apps Script computes a project's OAuth consent scopes as the
  **union** of the container-bound script and all attached Libraries. If a Library omits an explicit
  `currentonly` manifest, attaching it silently widens scopes to full Drive/Docs access and triggers
  enterprise OAuth blocks. Furthermore, external cross-domain Library `scriptId`s fail whenever
  corporate Drive policy blocks external file sharing.
- Frisket therefore ships a single V8 executor core supporting three sanctioned rollout patterns via
  `frisket apps-script`:
  1. **`standalone`**: Single self-contained pasteable `.gs` + `appsscript.json` (`documents.currentonly`
     or `presentations.currentonly` + `script.container.ui` + pre-declared `Docs`/`Slides` Advanced
     Service).
  2. **Corporate Drive Template (`File > Make a copy`)**: Embedding `standalone` (or `stub`) once in
     a team Template Doc / Template Slide Deck causes Google Drive to clone both the bound script
     and its enabled Advanced Services automatically on every `File > Make a copy` — zero Apps
     Script editor setup per file.
  3. **Internal Shared Library (`library` + 12-line `stub`)**: An internal Apps Script project
     owned inside the enterprise Workspace domain, pinned to explicit `currentonly` `oauthScopes` in
     its `appsscript.json`, shared `Viewer` with the org, and consumed at an immutable numbered
     version by a 12-line `@OnlyCurrentDoc` bound stub passing `{ Docs, DocumentApp, CacheService, Utilities, HtmlService }`.

### 7. Tauten `v2.1.0` Structure & Persisted Wire Compliance

To satisfy `tauten.v2.toml` (`effects = []` across all library crates, `max_enum_variants = 12`,
`max_struct_fields = 15`, `max_file_prod_sloc = 450`, `max_nesting_depth = 4`,
`max_cognitive_complexity = 40`, `deny_panics = true`):
- `DocTextOp` is capped at `<= 8` variants (`UpdateDocStyle`, `DeleteRange`, `InsertText`,
  `StyleParagraph`, `SetBullets`, `StyleText`, `MutateTableStructure`, `InsertNewTable`), with
  table sub-actions factored into `TableStructAction` (`<= 5` variants) and image placements stored
  in `image_ops: Vec<DocImageOp>` using 2-variant `ImageTargetSlot`.
- `SlidePatchOpV2` is capped at `<= 6` variants (`UpdateShapeRichText`, `UpdateTableCellRichText`,
  `UpdateNotes`, `CreateSlide`, `DeleteSlide`, `ReorderSlides`) with `image_ops: Vec<SlideImageOp>`.
- All `#[tauten::persisted]` types (`LiveSnapshot`, `PatchBundle`, `LiveSlideSnapshot`,
  `SlidePatchBundle`) accept legacy `v1` payloads via `#[serde(default)]` / version dispatch and
  update `tauten-persisted.lock` cleanly.

## Proof obligations

- **Lean 4 (`crates/frisket-kernel/src/patch.rs`, `proofs/Proofs/Patch.lean`, `proofs/Calibrate.lean`)**:
  Add 6 total, zero-axiom (`propext`, `Classical.choice`, `Quot.sound` only) kernel claims with
  `>= 2` killed calibration mutants each (ratcheting Frisket from **32 to 38 Lean 4 claims**):
  1. `descending_hunks_disjoint` (`descending_hunks_disjoint_spec`)
  2. `protected_boundary_safe` (`protected_boundary_safe_spec`)
  3. `styled_span_in_insert_ok` (`styled_span_in_insert_ok_spec`)
  4. `image_body_slot_safe` (`image_body_slot_safe_spec`)
  5. `image_table_cell_slot_safe` (`image_table_cell_slot_safe_spec`)
  6. `chunk_window_ok` (`chunk_window_ok_spec`)
- **Alloy 6 (`spec/AnchorAlignment.als`, `bounded.toml`)**:
  Extend with multi-tab isolation (`TabScopedPatchNeverMutatesSiblingTab`, violated by
  `MutantOmittedTabId`) and typed non-clamping Phase 2 image slots
  (`ImageTargetNeverHitsTableOrClamps`, violated by `MutantClampedImageIndex` and
  `MutantImageOnTableChild`).
- **TLA+ / TLC (`spec/LiveDocSync.tla`, `spec/LiveSlideSync.tla`, `bounded.toml`)**:
  Extend `LiveDocSync.tla` with two-sub-batch new-table revision chaining (`1A -> 1B`), `sha256`
  `altTitle` image retry idempotency, and `StrictPreflightZeroPartialMutation` (violated by
  `MutantSkipPreflight`); extend `LiveSlideSync.tla` with `AllOrNothingStrictApply` (violated by
  `MutantSilentSkipAllowsPartialApply`).

## Compatibility and reversibility

- `reconcile_snapshot_json` continues to parse `frisket.snapshot/v1` and `frisket.slide-snapshot/v1`
  alongside `v2`.
- `.docx` (`frisket-export-docx`), `.pptx` (`frisket-export-pptx`), and the offline HTML Diff-Hunk
  Clipboard Workbench (`frisket-export-html`) remain 100% supported as zero-Apps-Script paths and
  interoperate with Apps Script v2 via `<wp:docPr>` and `<p:cNvPr>` semantic/SHA-256 metadata tags.

## Alternatives

- **Single blind `batchUpdate` guessing internal Kix `insertTable` cell offsets**: Rejected.
  Undocumented internal Kix structural strides for nested tables/rows/cells are brittle across Docs
  server changes; the `1A (insertTable at baseRev) -> Docs.Documents.get -> 1B (populate cells at revAfter1A)`
  protocol uses exact server-reported coordinates while keeping `base_revision_id` atomicity.
- **Public external Apps Script Library hosted by Frisket**: Rejected as a primary deployment mode
  because enterprise Google Workspace domains routinely block external Drive file sharing; shipping
  `frisket apps-script` for both `standalone` / Drive Templates and customer-hosted internal
  `library` + `stub` works under strict enterprise domain boundaries.
- **Google Drive temporary image upload + public `InsertInlineImageRequest.uri`**: Rejected.
  Violates `@OnlyCurrentDoc` least privilege and fails under org-only link-sharing policies.

## Evidence and rollout

- Tracked under Milestone `1.1.0` (`#30`):
  1. Kernel predicates, Lean 4 proofs (`38/38`), v2 model contracts, and Alloy/TLA+ calibration.
  2. Rich Docs API build-from-empty + sub-paragraph/per-cell Myers diff + multi-tab + `.docx` tags.
  3. `.pptx` `<p:cNvPr title>` slot/SHA-256 tags + rich-run Object-ID Slides reconciler.
  4. Apps Script v2 Docs & Slides sidebars, chunked file-picker RPC, V8 harness tests, and
     `frisket apps-script` CLI packaging.
  5. `tympan-dev.github.io` landing-page version/claim reconciliation and `website/build.py` drift
     check.

## Decision log

- 2026-12-30: Accepted by `@tknawara` for Milestone `1.1.0`.
