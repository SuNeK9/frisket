//! Regression tests for Google Docs rich clipboard HTML fidelity:
//! - Inline `font-family` (with Google-Docs-native fallbacks) + `font-size` + `color` on every
//!   inner `<span>` run so Google Docs preserves Inter / Source Serif 4 / DM Sans / JetBrains Mono.
//! - Document Outline 1:1 mapping (`data-frisket-role="title"` `<p>`, `#` -> `<h1>`, `##` -> `<h2>`).
//! - Clean unnumbered headings by default for RFCs/docs, with opt-in `numbering = true` /
//!   `kind = "paper"` using explicit non-breaking spaces (`&#160;&#160;`).
//! - Explicit `0pt solid` table borders (never `border-*:none` which Kix turns black), `600 -> 700`
//!   weight normalization, non-adjacent table separator, crisp sans tables in `editorial`, and
//!   `user-select:none` on workbench chrome.

use frisket_engine::render_source_html_with_assets;
use frisket_model::layout::AssetMap;

#[test]
fn rfc_html_workbench_emits_gdocs_inline_fonts_and_clean_unnumbered_headings() {
    let src = r#"+++
title = "Order Pipeline v2"
subtitle = "Event-driven settlement"
kit = "editorial"
kind = "rfc"

[meta]
author = "Tarek"
status = "Accepted"
+++

# Executive Summary {#summary}

Replaces polling with a `ledger-queue` and [Accepted]{ badge = jade } sign-off.

::: callout { role = decision, title = "TL;DR" }
Zero schema-breaking changes.
:::

| Stage | Target |
| --- | ---: |
| Ingest | 40~ms |

```rust
let q = Queue::new();
```
"#;
    let (html, report) = render_source_html_with_assets(src, &AssetMap::default());
    assert!(report.ok, "report failed: {:?}", report.diagnostics);
    let html = html.expect("html string");

    // 1. Google Docs clipboard wrapper, Kix weight normalizer, non-adjacent table joiner, and single primary fonts.
    assert!(html.contains("docs-internal-guid-frisket"));
    assert!(html.contains("font-weight:700"));
    assert!(html.contains("joinHunks"));
    assert!(html.contains("font-family:'Source Serif 4',serif;font-size:11pt;"));
    assert!(html.contains("font-family:'Inter',sans-serif;font-size:16pt;font-weight:700;"));
    assert!(html.contains("font-family:'JetBrains Mono',monospace;font-size:9pt;"));
    assert!(
        !html.contains("'Inter','Roboto'"),
        "secondary built-in fonts cause Google Docs to silently downgrade Inter to Roboto"
    );

    // 2. Document Outline 1:1 mapping + eyebrow kicker + unnumbered RFC heading.
    assert!(html.contains("REQUEST FOR COMMENTS"));
    assert!(html.contains("data-frisket-role=\"title\""));
    assert!(
        !html.contains(">1&#160;&#160;</span>"),
        "RFC headings must not emit section numbers by default"
    );
    assert!(html.contains(">Executive Summary</span></h1>"));

    // 3. Explicit 0pt solid borders (no Kix black-border bug), sans table cells in editorial, padded badges, non-selectable chrome.
    assert!(
        html.contains("border-top:0pt solid #EAF2FF;border-right:0pt solid #EAF2FF;border-bottom:0pt solid #EAF2FF;border-left:3.5pt solid")
    );
    assert!(html.contains("font-family:'Inter',sans-serif;font-size:9.5pt;font-weight:400;font-style:normal;color:#1F2430;background-color:transparent;\">Ingest</span>"));
    assert!(html.contains("&#160;Accepted&#160;"));
    assert!(html.contains("user-select:none;"));
}

#[test]
fn academic_paper_keeps_spaced_section_numbers() {
    let src = r#"+++
title = "Integer Calculi"
kit = "editorial"
kind = "paper"
+++

# Introduction {#intro}

Body text.
"#;
    let (html, report) = render_source_html_with_assets(src, &AssetMap::default());
    assert!(report.ok, "report failed: {:?}", report.diagnostics);
    let html = html.expect("html string");
    assert!(
        html.contains(">1&#160;&#160;</span><span"),
        "academic papers must separate section numbers with non-breaking spaces"
    );
}

#[test]
fn pageless_mode_emits_fluid_percentage_tables() {
    let src = r#"+++
title = "Pageless Architecture RFC"
kit = "frisket"
page = "pageless"
kind = "rfc"
+++

# Benchmarks

| Stage | Baseline | Target |
| --- | ---: | ---: |
| Ingest | 180~ms | 40~ms |
"#;
    let (html, report) = render_source_html_with_assets(src, &AssetMap::default());
    assert!(
        report.ok,
        "pageless report failed: {:?}",
        report.diagnostics
    );
    let html = html.expect("html");
    assert!(
        html.contains("<th style=\"width:") && html.contains("%;text-align:"),
        "tables must emit proportional % widths for Google Docs Pageless mode"
    );
    assert!(
        !html.contains("<th style=\"width:112pt"),
        "tables must not hardcode narrow fixed pt widths"
    );
}

#[test]
fn executive_kit_uses_plus_jakarta_sans_inter_and_colored_service_chips() {
    let src = r#"+++
title = "Order Pipeline v2"
kit = "executive"
page = "pageless"
kind = "rfc"
+++

# Service Topology

Requests enter [edge-gateway]{ service = blue }, enqueue in [ledger-queue]{ chip = iris },
and commit via [append-ledger]{ code = jade }.
"#;
    let (html, report) = render_source_html_with_assets(src, &AssetMap::default());
    assert!(
        report.ok,
        "executive report failed: {:?}",
        report.diagnostics
    );
    let html = html.expect("html");
    assert!(
        html.contains("font-family:'Plus Jakarta Sans',sans-serif;font-size:16pt;font-weight:700;")
    );
    assert!(html.contains("font-family:'Inter',sans-serif;font-size:10.5pt;"));
    assert!(html.contains("font-family:'JetBrains Mono',monospace;font-size:9pt;font-weight:700;color:#163B7A;background-color:#EAF2FF;\">&#160;edge-gateway&#160;</span>"));
    assert!(html.contains("font-family:'JetBrains Mono',monospace;font-size:9pt;font-weight:700;color:#3B1E78;background-color:#F1ECFC;\">&#160;ledger-queue&#160;</span>"));
    assert!(html.contains("font-family:'JetBrains Mono',monospace;font-size:9pt;font-weight:700;color:#0E4B3E;background-color:#E6F6F2;\">&#160;append-ledger&#160;</span>"));
}
