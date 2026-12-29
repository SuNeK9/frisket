//! Pure pipeline orchestrator (`effects = []`): parse → sema → kit → layout → export.

#![forbid(unsafe_code)]

use frisket_export_gdocs::encode_patch_bundle;
use frisket_export_html::render_html;
use frisket_export_pdf::plan_pdf_pages;
use frisket_kit::resolve_kit;
use frisket_layout::layout_document;
use frisket_model::diag::Report;
use frisket_model::layout::PlacedDoc;
use frisket_model::patch::{LiveSnapshot, PatchBundle};
use frisket_source::{check_semantics, fmt_document, parse_document};

/// Compiled-in one-page authoring manual (`frisket guide`), self-tested in unit tests.
pub const GUIDE: &str = "\
# Frisket Guide (`frisket-mark/1`)

Write clean Strict Semantic Markdown. Zero styling in prose; the kit owns fonts, colours,
and spacing. Unknown keys, raw HTML (`<div>`, `<!--`), tabs, and `####` headings are errors.

## Minimal Document

+++
title = \"Order Pipeline v2\"
subtitle = \"Cut p99 settlement latency below 400 ms\"
kit = \"frisket\"          # built-in: \"frisket\" (Inter) | \"editorial\" (Source Serif 4)
page = \"letter\"          # \"letter\" (468pt = 624 Tympan units) | \"a4\" | \"wide\"
kind = \"rfc\"

[meta]
author = \"Tarek\"
status = \"In Review\"
+++

# Architecture {#arch}

See @fig:pipeline and @sec:arch for the 50~ms budget with **bold**, *italic*, `code`,
and [Accepted]{ badge = jade }.

::: callout { role = decision, title = \"TL;DR\" }
We replace polling with an event-driven ledger queue.
:::

::: figure pipeline { src = \"figures/pipeline.toml\", caption = \"End-to-end order pipeline\" }

| Stage | Current | Target |
| --- | ---: | ---: |
| Ingest | 180~ms | 40~ms |
| Settlement | 3900~ms | 280~ms |

## Commands
- `frisket check doc.md [--format json|text]`  validate syntax, refs, kit, and page layout
- `frisket fmt doc.md [--check]`               canonical round-trip formatter
- `frisket render doc.md -o out.html`          render calibrated preview (failing check writes nothing)
- `frisket guide`                              print this manual
";

/// Check a Frisket Mark document end-to-end, returning the placed document (when valid) and report.
#[must_use]
pub fn check_source(src: &str) -> (Option<PlacedDoc>, Report) {
    let (doc_opt, mut diags) = parse_document(src);
    let Some(doc) = doc_opt else {
        return (
            None,
            Report::new("frisket".to_owned(), 0, Vec::new(), diags),
        );
    };

    diags.extend(check_semantics(&doc));
    let (kit, kit_diags) = resolve_kit(&doc.frontmatter.kit, doc.frontmatter.page);
    diags.extend(kit_diags);

    let (placed, reading, layout_diags) = layout_document(&doc, &kit);
    diags.extend(layout_diags);

    let pages = plan_pdf_pages(&placed);
    let report = Report::new(kit.name.clone(), pages, reading, diags);
    if report.ok {
        (Some(placed), report)
    } else {
        (None, report)
    }
}

/// Format a Frisket Mark document canonically.
#[must_use]
pub fn format_source(src: &str) -> (Option<String>, Report) {
    let (doc_opt, diags) = parse_document(src);
    match doc_opt {
        Some(doc) => {
            let formatted = fmt_document(&doc);
            (
                Some(formatted),
                Report::new(doc.frontmatter.kit, 0, Vec::new(), diags),
            )
        }
        None => (
            None,
            Report::new("frisket".to_owned(), 0, Vec::new(), diags),
        ),
    }
}

/// Check and render a Frisket Mark document to calibrated HTML.
#[must_use]
pub fn render_source_html(src: &str) -> (Option<String>, Report) {
    let (placed, report) = check_source(src);
    let html = placed.as_ref().map(render_html);
    (html, report)
}

/// Compute a comment-safe patch bundle against a live Google Docs snapshot.
#[must_use]
pub fn diff_against_live(live: &LiveSnapshot, target_text: &str) -> (PatchBundle, Report) {
    let (bundle, diags) = frisket_diff::diff_plain_text(live, target_text);
    let _encoded_ok = encode_patch_bundle(&bundle).is_ok();
    let report = Report::new("frisket".to_owned(), 0, Vec::new(), diags);
    (bundle, report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guide_example_is_valid_frisket_mark() {
        let start = GUIDE.find("+++\n").expect("frontmatter start in GUIDE");
        let end = GUIDE
            .find("\n## Commands")
            .expect("commands heading in GUIDE");
        let example = &GUIDE[start..end];
        let (placed, report) = check_source(example);
        assert!(
            report.ok,
            "GUIDE example failed check: {:#?}",
            report.diagnostics
        );
        assert!(placed.is_some());
        assert_eq!(report.pages, 1);
    }
}
