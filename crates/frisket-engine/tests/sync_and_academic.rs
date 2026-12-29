//! Integration tests for M4 live Docs/Slides reconciliation (#17, #18, #29) and M5 academic/Typst (#19).

use frisket_engine::{
    reconcile_doc_snapshot, reconcile_slide_snapshot, render_source_html_with_assets,
    render_source_pdf_with_assets, render_source_typst,
};
use frisket_model::layout::AssetMap;
use frisket_model::patch::{
    LiveComment, LiveSlideElement, LiveSlideSnapshot, LiveSnapshot, SLIDE_SNAPSHOT_SCHEMA,
    SNAPSHOT_SCHEMA, SlidePatchOp,
};

#[test]
fn live_doc_reconcile_preserves_comments_and_blocks_c001_deletion() {
    let doc = "\
+++
title = \"Order RFC\"
kit = \"frisket\"
+++

# Context

Keep reviewer clause intact while adding updated p99 target.
";
    let safe_snap = LiveSnapshot {
        schema: SNAPSHOT_SCHEMA.to_owned(),
        document_id: "doc-123".to_owned(),
        revision_id: "rev-42".to_owned(),
        tab_id: None,
        plain_text: "Order RFC\n1 Context\nKeep reviewer clause intact.\n".to_owned(),
        comments: vec![LiveComment {
            id: "cmt-1".to_owned(),
            author: "Alice".to_owned(),
            quoted_text: "reviewer clause".to_owned(),
            content: "Please keep this SLA".to_owned(),
            resolved: false,
        }],
    };
    let (bundle, json, rep) = reconcile_doc_snapshot(&safe_snap, doc, &AssetMap::default());
    assert!(rep.ok, "safe edit should succeed: {:#?}", rep.diagnostics);
    assert!(bundle.is_some());
    assert!(json.expect("JSON").contains("frisket.patch/v1"));

    let unsafe_doc = "\
+++
title = \"Order RFC\"
kit = \"frisket\"
+++

# Context

Completely rewritten sentence.
";
    let (_, bad_json, bad_rep) =
        reconcile_doc_snapshot(&safe_snap, unsafe_doc, &AssetMap::default());
    assert!(!bad_rep.ok);
    assert!(bad_json.is_none());
    assert!(bad_rep.diagnostics.iter().any(|d| d.code == "C001"));
}

#[test]
fn live_slide_reconcile_replaces_image_blob_in_place_and_blocks_commented_delete() {
    let deck = "\
+++
title = \"Arch Deck\"
kit = \"frisket\"
kind = \"deck\"
+++

::: slide arch { template = figure, title = \"System Pipeline\" }
::: figure pipeline { src = \"fig/pipe.toml\", caption = \"Pipeline\" }
::: notes
Updated talking points.
:::
:::
";
    let mut assets = AssetMap::default();
    assets.tympan_sources.insert(
        "fig/pipe.toml".to_owned(),
        b"[figure]\nareas = \"a b\"\n[box.a]\nlabel = \"A\"\n[box.b]\nlabel = \"B\"\n[[edge]]\nfrom = \"a\"\nto = \"b\"\n".to_vec(),
    );

    let live = LiveSlideSnapshot {
        schema: SLIDE_SNAPSHOT_SCHEMA.to_owned(),
        presentation_id: "pres-9".to_owned(),
        revision_id: "srev-7".to_owned(),
        slide_ids: vec!["arch".to_owned()],
        elements: vec![LiveSlideElement {
            object_id: "arch-fig".to_owned(),
            slide_id: "arch".to_owned(),
            kind: "image".to_owned(),
            text: None,
            has_unresolved_comment: true,
        }],
    };
    let (bundle, json, rep) = reconcile_slide_snapshot(&live, deck, &assets);
    assert!(
        rep.ok,
        "in-place image replace should pass: {:#?}",
        rep.diagnostics
    );
    let bundle = bundle.expect("SlidePatchBundle");
    assert!(
        bundle
            .ops
            .iter()
            .any(|op| matches!(op, SlidePatchOp::ReplaceImageBlob { object_id, .. } if object_id == "arch-fig")),
        "expected ReplaceImageBlob preserving objectId"
    );
    assert!(json.expect("JSON").contains("frisket.slide-patch/v1"));

    // Attempting to delete an element with an unresolved comment must fail with C002.
    let mut live_extra = live;
    live_extra.elements.push(LiveSlideElement {
        object_id: "stale-card".to_owned(),
        slide_id: "arch".to_owned(),
        kind: "shape".to_owned(),
        text: Some("Old".to_owned()),
        has_unresolved_comment: true,
    });
    let (_, bad_json, bad_rep) = reconcile_slide_snapshot(&live_extra, deck, &assets);
    assert!(!bad_rep.ok);
    assert!(bad_json.is_none());
    assert!(bad_rep.diagnostics.iter().any(|d| d.code == "C002"));
}

#[test]
fn academic_two_col_pdf_numbered_math_citations_and_typst_emitter() {
    let paper = "\
+++
title = \"Verified Document Layout\"
subtitle = \"Exact integer typography across PDF, Docs, and Slides\"
kit = \"editorial\"
page = \"letter\"
columns = 2

[cite]
knuth1981 = \"Knuth & Plass, Breaking Paragraphs into Lines, 1981.\"
+++

# Introduction {#intro}

Optimal line breaking @cite:knuth1981 minimizes squared badness as shown in @eq:badness.

$$ {#eq:badness}
B = \\sum_i (w_i - M)^2
$$

# Conclusion

Two-column PDF linearizes cleanly to single-column Google Docs HTML.
";
    let (pdf, pdf_rep) = render_source_pdf_with_assets(paper, &AssetMap::default());
    assert!(pdf_rep.ok, "2-col paper failed: {:#?}", pdf_rep.diagnostics);
    assert!(pdf.expect("PDF").starts_with(b"%PDF-1.7"));

    let (html, html_rep) = render_source_html_with_assets(paper, &AssetMap::default());
    assert!(html_rep.ok);
    assert!(html.expect("HTML").contains("[1]"));

    let (typ, typ_rep) = render_source_typst(paper);
    assert!(typ_rep.ok);
    let typ = typ.expect("Typst source");
    assert!(typ.contains("columns: 2"));
    assert!(typ.contains("<eq-badness>"));
    assert!(typ.contains("@cite-knuth1981"));
    assert!(typ.contains("= References"));
}
