+++
title = "PRD: Frisket Document Workbench"
subtitle = "One-command verified PDFs and comment-safe Google Docs for engineering teams"
kit = "frisket"
page = "a4"
kind = "prd"

[meta]
owner = "Tarek Nawara"
milestone = "0.2.0"
status = "Active"
+++

# Goals {#goals}

Give coding agents the same 10-second closed-loop craft for multi-page documents that Tympan
delivers for technical diagrams.

- **Single source of truth**: Strict Semantic Markdown checked against a formal LL(2) EBNF grammar.
- **Zero visual surprises**: Knuth-Plass line breaking, shaped table columns, and Lean-4 proved page geometry.
- **Safe collaboration**: Sub-paragraph diffs and live comment collision guards before touching Google Docs.

# Milestones {#milestones}

| Version | Deliverable | Proof Pillar | State |
| --- | --- | --- | --- |
| 0.1.0 | Kernel spine, LL(2) parser, CLI | Lean 4 + Alloy + TLA+ | [Shipped]{ badge = jade } |
| 0.2.0 | Kits, Knuth-Plass, native PDF | Lean 4 page + DPI | [In Progress]{ badge = blue } |
| 0.3.0 | Agent fix loop & HTML workbench | `DocFixLoop.tla` | [Planned]{ badge = slate } |
| 0.4.0 | Live MCP reconciler & Apps Script | `kernel::patch` | [Planned]{ badge = slate } |
