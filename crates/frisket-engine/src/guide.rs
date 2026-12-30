//! Compiled-in authoring manuals (`frisket guide` and `frisket guide slides`), both self-tested
//! in `crates/frisket-engine/tests/guide.rs` so documented syntax and keys can never drift (`#38`).

/// Compiled-in one-page document authoring manual (`frisket guide`).
pub const GUIDE: &str = "\
# Frisket Guide (`frisket-mark/1`)

Write clean Strict Semantic Markdown. Zero styling in prose; the kit owns fonts, colours,
and spacing. Unknown keys, raw HTML (`<div>`, `<!--`), tabs, and `####` headings are errors.

## Minimal Document

+++
title = \"Order Pipeline v2\"
subtitle = \"Cut p99 settlement latency below 400 ms\"
kit = \"frisket\"          # \"frisket\" (Inter) | \"executive\" (Plus Jakarta Sans + Inter) | \"editorial\" (Source Serif 4 + Inter)
page = \"letter\"          # \"letter\" (468pt) | \"a4\" | \"pageless\" (612pt fluid Google Docs) | \"wide\"
kind = \"rfc\"
numbering = false

[meta]
author = \"Tarek\"
status = \"In Review\"
+++

# Architecture {#arch}

See @fig:pipeline and @sec:arch for the 50~ms budget with **bold**, *italic*, `code`,
[ledger-queue]{ service = iris }, and [Accepted]{ badge = jade }.

::: callout { role = decision, title = \"TL;DR\" }
We replace polling with an event-driven ledger queue.
:::

::: figure pipeline { src = \"figures/pipeline.toml\", caption = \"End-to-end order pipeline\" }

| Stage | Current | Target |
| --- | ---: | ---: |
| Ingest | 180~ms | 40~ms |
| Settlement | 3900~ms | 280~ms |

## Google Docs Live Sync (Zero-Network `@OnlyCurrentDoc`)
Frisket is 100% offline — it never calls Google APIs from your CLI. Live snapshot export and
comment-safe patching run inside Google Docs via a least-privilege `@OnlyCurrentDoc` sidebar:
1. Generate the sidebar: `frisket apps-script docs --mode standalone -o ./gas` (or `--mode stub --library-id <ID>`)
2. Populate a blank Doc in-place: `frisket reconcile doc.md --empty [--tab <id>] -o patch.json` (or `frisket render doc.md -o out.gdoc.json`)
3. Update an existing Doc safely: open the Frisket sidebar in Google Docs -> click **Download baseline.json**, then run `frisket reconcile doc.md --snapshot baseline.json [--tab <id-or-title>] -o patch.json`

## Commands
- `frisket check doc.md [--before old.md] [--format json|text]`  validate syntax, refs, kit, and page layout
- `frisket fix doc.md [--in-place]`                             apply tried fixes with strict monotonicity
- `frisket fmt doc.md [--check]`                                canonical round-trip formatter
- `frisket render doc.md -o out.pdf|out.docx|out.pptx|out.html|out.typ|out.gdoc.json` render verified outputs
- `frisket reconcile doc.md (--snapshot baseline.json | --empty) [--tab <id>] -o patch.json` comment-safe Docs/Slides sync
- `frisket apps-script <docs|slides> [--mode standalone|library|stub] [-o dir]` emit `@OnlyCurrentDoc` sidebar + manifest
- `frisket mcp`                                                 stateless stdio JSON-RPC 2.0 MCP server
- `frisket guide [slides]`                                      print this manual
";

/// Compiled-in slides authoring manual (`frisket guide slides`).
pub const GUIDE_SLIDES: &str = "\
# Frisket Slides Guide (`kind = \"deck\"`, 16:9)

Author executive & architecture decks in Strict Semantic Markdown. Zero pixel nudging:
Frisket snaps every card and figure to an integer 12-column Swiss grid (`1 sub = 1/4 EMU`)
and exports both native 16:9 vector PDFs and editable `.pptx` decks for Google Slides.

## Canvas & Templates
- `slide_size = \"16:9\"` (alias `\"gslides\"`, `720x405 pt` native Google Slides) or `\"widescreen\"` (`960x540 pt`)
- `theme = \"light\"` (default) | `\"dark\"` (APCA-verified OKLab charcoal)
- 9 Templates: `title`, `section`, `statement`, `split`, `three-card`, `grid-2x2`, `metrics`, `table`, `figure`

## Minimal Deck

+++
title = \"Q4 Reliability Review\"
subtitle = \"Cut p99 settlement latency below 300 ms\"
kit = \"executive\"
kind = \"deck\"
slide_size = \"16:9\"
theme = \"light\"
+++

::: slide cover { template = title }
::: notes
Open with the p99 win and zero-downtime migration.
:::
:::

::: slide kpis { template = metrics, title = \"Production Outcomes\" }
::: card { role = blue, metric = \"280~ms\", title = \"p99 Settlement\" }
Down from 3900~ms after switching to the ledger queue.
:::
::: card { role = jade, metric = \"99.98%\", title = \"Availability\" }
Zero SEV-1 incidents across three regional failovers.
:::
::: card { role = iris, metric = \"0\", title = \"Dropped Events\" }
Verified end-to-end with deterministic replay checks.
:::
:::

## Google Slides Live Sync (Zero-Network `@OnlyCurrentDoc`)
1. Initial deck upload: `frisket render deck.md -o deck.pptx` -> Google Slides `File > Import slides`
2. Generate the sidebar: `frisket apps-script slides --mode standalone -o ./gas` (or `--mode stub --library-id <ID>`)
3. Comment-safe updates: open the Frisket sidebar in Google Slides -> click **Download baseline.json**, then run `frisket reconcile deck.md --snapshot slide-baseline.json -o patch.json`
";
