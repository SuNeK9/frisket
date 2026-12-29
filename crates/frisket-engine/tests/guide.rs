//! Self-test for `frisket guide`, `--before`, and `frisket fix` (`#15`).

use frisket_engine::{
    GUIDE, GUIDE_SLIDES, check_against_before, check_source_with_assets, fix_source, format_source,
    render_source_html_workbench, render_source_pdf_with_assets,
};
use frisket_model::layout::AssetMap;

#[test]
fn guide_example_parses_formats_checks_and_renders_deterministically() {
    assert!(GUIDE.contains("frisket fix"));
    assert!(GUIDE_SLIDES.contains("16:9"));

    let start = GUIDE.find("+++\n").expect("frontmatter in GUIDE");
    let end = GUIDE.find("\n## Commands").expect("Commands section");
    let example = &GUIDE[start..end];

    let (formatted, fmt_rep) = format_source(example);
    assert!(fmt_rep.ok, "{:#?}", fmt_rep.diagnostics);
    let formatted = formatted.expect("formatted GUIDE example");
    let (formatted2, _) = format_source(&formatted);
    assert_eq!(
        Some(formatted.clone()),
        formatted2,
        "fmt must be idempotent"
    );

    let (pdf1, rep1) = render_source_pdf_with_assets(&formatted, &AssetMap::default());
    let (pdf2, _) = render_source_pdf_with_assets(&formatted, &AssetMap::default());
    assert!(rep1.ok, "{:#?}", rep1.diagnostics);
    assert_eq!(pdf1, pdf2, "PDF must be byte-identical");
}

#[test]
fn frisket_fix_cures_color_word_and_never_regresses() {
    let broken = "\
+++
title = \"Broken Doc\"
kit = \"frisket\"
page = \"letter\"
+++

# Overview

Status is [Active]{ badge = purple }.
";
    let outcome = fix_source(broken, &AssetMap::default(), 8);
    assert!(outcome.changed, "expected fix to modify document");
    assert!(
        outcome.report.ok,
        "expected clean check after fix: {:#?}",
        outcome.report.diagnostics
    );
    assert!(outcome.fixed_source.contains("badge = iris"));
    assert_eq!(outcome.applied.len(), 1);
    assert_eq!(outcome.applied[0].code, "K004");

    // Re-running on clean doc is a no-op with 0 rounds.
    let second = fix_source(&outcome.fixed_source, &AssetMap::default(), 8);
    assert!(!second.changed);
    assert_eq!(second.rounds, 0);
}

#[test]
fn check_before_and_html_workbench_report_changed_blocks() {
    let v1 = "\
+++
title = \"Design v1\"
kit = \"frisket\"
page = \"letter\"
+++

# Context

Initial baseline paragraph.
";
    let v2 = "\
+++
title = \"Design v1\"
kit = \"frisket\"
page = \"letter\"
+++

# Context

Updated paragraph with new latency targets.

# Rollout

Phased canary rollout across regions.
";
    let (_placed, rep) = check_against_before("v1.md", v1, v2, &AssetMap::default());
    assert!(rep.ok);
    let changes = rep.changes.expect("changes populated");
    assert_eq!(changes.before_name, "v1.md");
    assert!(changes.blocks_changed >= 1);
    assert!(changes.blocks_added >= 1);

    let (html, wb_rep) = render_source_html_workbench("v1.md", v1, v2, &AssetMap::default());
    assert!(wb_rep.ok);
    let html = html.expect("workbench HTML");
    assert!(html.contains("hunk-changed"));
    assert!(html.contains("Copy All for Google Docs"));
    assert!(html.contains("v1.md"));

    // Verify editorial kit renders cleanly with Source Serif 4.
    let editorial = v2.replace("kit = \"frisket\"", "kit = \"editorial\"");
    let (_, ed_rep) = check_source_with_assets(&editorial, &AssetMap::default());
    assert!(ed_rep.ok, "{:#?}", ed_rep.diagnostics);
    assert_eq!(ed_rep.kit, "editorial");
}
