# Changelog

User-visible changes only; each entry links its issue. Format: Keep a Changelog.

## [0.6.0]

### Added

- **Foundational kernel, LL(2) EBNF parser, and pure star workspace (`0.1.0`–`0.2.0`):**
  - `frisket-kernel` (`no_std`, dependency-free, exact `1 in = 3,657,600 sub = 4 EMU` integer law) with **26/26 Lean 4 claims proved** (`26` perturbations killed, `0` failures, `0` custom axioms) and **3 Alloy + 3 TLA+** calibrated bounded formal models (`spec/{DocumentIR,SlideGridAlgebra,AnchorAlignment}.als`, `spec/{DocFixLoop,LiveSlideSync,DocBridge}.tla`).
  - Zero-panic, zero-ratchet-debt Tauten `v2.1.0` governance (`deny_panics = true`, `effects = []` across all 12 library crates, `STAR ok: 11 crates`).
  - Strict Semantic Markdown parser (`frisket-source`) with TOML frontmatter, typed `::: kind` containers, Knuth–Plass line breaking, penalty pagination, HarfRust table solver, and native checked PDF & HTML export (`#1`–`#14`, `#20`).
- **In-process Tympan vector embedding, editorial typography, and HTML Diff-Hunk Workbench (`0.3.0`):**
  - Direct in-process `tympan_engine::run_drawing` vector PDF rendering (`draw_tympan.rs`) + 3× `Bare::Png` inline base64 HTML embedding + `F003` diagnostic propagation, sharing fonts via `tympan_kit::builtin_file` (`#15`, `#16`, `#24`, `#25`).
  - Balanced ragged-right headings, OFL `SourceSerif4` editorial kit, `frisket check --before`, bounded tried-fix loop (`frisket fix`), self-tested `frisket guide [slides]`, and responsive HTML Diff-Hunk Clipboard Workbench.
- **Swiss 16:9 Slide Decks & Pure-Rust `.pptx` (`0.4.0`):**
  - Deck grammar (`::: slide`, `::: slot`, `::: card`, `::: card-grid`, `::: notes`, `theme`, `slide_size`), 8 Swiss 16:9 templates (`title`, `section`, `statement`, `split`, `three-card`, `grid-2x2`, `table`, `figure`), Müller-Brockmann peer-card harmonization, `2:3` optical slack (`Proofs/Slide.lean`), APCA dark theme, and 3 showcase decks (`gallery/decks/`) (`#26`, `#27`, `#28`).
  - Pure-Rust `frisket-export-pptx` emitting deterministic ZIP + DrawingML in exact `sub / 4` EMUs with native editable cards, tables, 3× PNGs, and Speaker Notes.
- **Comment-safe Google Docs & Slides live sync (`0.5.0`):**
  - Kernel-checked UTF-16 sub-paragraph diffing (`C001`/`C003`) and Object-ID Slides reconciler (`ReplaceImageBlob`, `C002`) proved in `Proofs/Patch.lean`, `frisket-export-gslides`, `frisket reconcile` CLI, and ready-to-paste `@OnlyCurrentDoc` Apps Script sidebars (`scripts/apps-script/{docs-sidebar.gs,slides-sidebar.gs}`) (`#17`, `#18`, `#19`, `#21`, `#22`, `#29`).
- **2-column academic PDF & deterministic `.typ` emitter (`0.6.0`):**
  - Two-column academic PDF flow (linearizing cleanly to 1-col HTML/Docs), numbered math (`$$ {#eq:id}`), `[cite]` bibliography (`@cite:key`), optical hanging punctuation, and `frisket render -o out.typ` Typst export.
