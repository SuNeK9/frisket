# Frisket

**A formally verified document typesetter for agents.** Companion to
[Tympan](https://github.com/tympan-dev/tympan).

On a hand printing press, the *frisket* is the thin frame hinged directly to the *tympan*: it folds
over the sheet to hold margins clean, mask stray ink, and keep every impression in exact register.

**Frisket is Turing-incomplete by design, typographically complete over the Boxes-and-Glue and
Integer Grid calculi, and translation-validated by a Lean-4 proved page and patch kernel.**

## What it does

Write clean, git-diffable **Strict Semantic Markdown** (CommonMark inline prose + TOML frontmatter +
typed `::: kind` blocks + embedded Tympan figures and raster assets), and compile to:

1. **Native checked PDF** — vector Tympan figures, deterministic Knuth-Plass line breaking, penalty
   pagination, HarfRust table column solving, and a Lean-4 proof of zero overfull lines, zero margin
   overruns, zero stranded headings, and zero overlapping blocks.
2. **Comment-safe Google Docs** — sub-paragraph and per-cell live-AST diffing, verified by a Lean-4
   UTF-16 `batchUpdate` & comment-survival kernel, driven via `@OnlyCurrentDoc` hybrid Apps Script
   (in-memory PNG blob insertion, zero public URLs) or a local HTML Diff-Hunk Clipboard Workbench.
3. **Calibrated HTML preview** — instant local visual inspection with live comment-overlap badges
   from read-only Google Drive MCP snapshots.

## Exact unit law

Every backend (PDF, Tympan figures, HTML, ISO A4 mm, OOXML `.docx`, `.pptx`, Google Docs, and
Google Slides EMUs) shares one exact integer sub-unit (**`1 in = 3,657,600` sub-units = `4 EMU`**):
- `1 mm` = **`144,000`** sub-units (A4 `210 × 297 mm` exact!)
- `1 pt` (`1/72 in`) = **`50,800`** sub-units
- `1 CSS px` / `1 Tympan scene unit` (`1/96 in`, `0.75 pt`) = **`38,100`** sub-units
- `1 OOXML twip` (`1/1440 in`) = **`2,540`** sub-units
- `1 Google Slides / PPTX EMU` (`1/914,400 in`) = **`4`** sub-units

Tympan's built-in `Inter 14` box text equals **`10.5 pt`** body prose to `0.00 pt`, and `Inter 12`
notes equal **`9.0 pt`** captions and table metadata.

## Crates

```text
frisket (CLI) ─▶ frisket-engine ─▶ frisket-source ───────┐
                                ├▶ frisket-kit ──────────┤
                                ├▶ frisket-layout ───────┤
                                ├▶ frisket-diff ─────────┼─▶ frisket-model ─▶ frisket-kernel
                                ├▶ frisket-export-pdf ───┤                         ▲
                                ├▶ frisket-export-gdocs ─┤    (stage crates) ──────┘
                                └▶ frisket-export-html ──┘
```

All library crates are pure (`effects = []` in `tauten.v2.toml`), offline (`deny.toml`), and never
depend on sibling stage crates (`scripts/check_star.py`). `frisket-kernel` is `no_std`, integer-only,
and dependency-free Rust translated to Lean 4 via Charon + Aeneas.

## Design

See [docs/rfcs/README.md](docs/rfcs/README.md) for the seven accepted foundational RFCs,
[docs/spec/grammar.ebnf](docs/spec/grammar.ebnf) for the formal LL(2) EBNF grammar, and
[docs/spec/kernel.md](docs/spec/kernel.md) for the proved / model-checked / tested / trusted
statement of record.

## Build & Gate

Linux x86_64, Rust 1.98.0:

```console
$ scripts/gate
```

Licence: [MIT](LICENSE).
