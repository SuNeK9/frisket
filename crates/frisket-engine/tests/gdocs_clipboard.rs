//! Regression tests for Google Docs rich clipboard HTML fidelity:
//! - Inline `font-family` + `font-size` + `color` on every inner `<span>` run so Google Docs
//!   preserves Inter / Source Serif 4 / JetBrains Mono instead of falling back to Arial.
//! - Clean unnumbered headings by default for RFCs/docs, with opt-in `numbering = true` /
//!   `kind = "paper"` using explicit non-breaking spaces (`&#160;&#160;`).
//! - `docs-internal-guid-frisket` clipboard envelope, borderless callouts, shaded code tables,
//!   and `user-select:none` on workbench chrome.

use frisket_engine::render_source_html_with_assets;
use frisket_model::layout::AssetMap;

#[test]
fn rfc_html_workbench_emits_gdocs_inline_fonts_and_clean_unnumbered_headings() {
    let src = r#"+++
title = "Order Pipeline v2"
subtitle = "Event-driven settlement"
kit = "editorial"
kind = "rfc"
+++

# Executive Summary {#summary}

Replaces polling with a `ledger-queue` and [Accepted]{ badge = jade } sign-off.

::: callout { role = decision, title = "TL;DR" }
Zero schema-breaking changes.
:::

```rust
let q = Queue::new();
```
"#;
    let (html, report) = render_source_html_with_assets(src, &AssetMap::default());
    assert!(report.ok, "report failed: {:?}", report.diagnostics);
    let html = html.expect("html string");

    // 1. Google Docs clipboard wrapper + inline fonts on spans (no Arial fallback).
    assert!(html.contains("docs-internal-guid-frisket"));
    assert!(html.contains("font-family:'Source Serif 4',serif;font-size:10.5pt;"));
    assert!(html.contains("font-family:'Inter',sans-serif;font-size:15pt;font-weight:700;"));
    assert!(html.contains("font-family:'JetBrains Mono',monospace;font-size:9.25pt;"));

    // 2. Unnumbered headings by default for kind = "rfc" (no stray "1" beside heading).
    assert!(
        !html.contains(">1&#160;&#160;</span>"),
        "RFC headings must not emit section numbers by default"
    );
    assert!(html.contains(">Executive Summary</span></h2>"));

    // 3. Borderless callouts, shaded code tables, padded badges, and non-selectable chrome.
    assert!(
        html.contains(
            "border-top:none;border-right:none;border-bottom:none;border-left:3.5pt solid"
        )
    );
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
