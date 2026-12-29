//! Integration tests for in-process Tympan vector PDF + 3x PNG HTML embedding (`#24`).

use frisket_engine::{render_source_html_with_assets, render_source_pdf_with_assets};
use frisket_model::layout::AssetMap;

const VALID_TYMPAN_FIG: &str = "\
[figure]
areas = \"ingest queue ledger\"

[box.ingest]
label = \"Ingest API\"
color = \"blue\"

[box.queue]
label = \"Event Queue\"
color = \"iris\"

[box.ledger]
label = \"Settlement Ledger\"
color = \"jade\"

[[edge]]
from = \"ingest\"
to = \"queue\"
label = \"validate\"

[[edge]]
from = \"queue\"
to = \"ledger\"
label = \"commit\"
";

const DOC_WITH_TYMPAN: &str = "\
+++
title = \"Order Settlement RFC\"
subtitle = \"End-to-end architecture with in-process Tympan vector diagram\"
kit = \"frisket\"
page = \"letter\"
+++

# Architecture {#arch}

See @fig:pipeline for the verified event-driven pipeline.

::: figure pipeline { src = \"figures/pipeline.toml\", caption = \"Verified Tympan pipeline diagram\" }
";

#[test]
fn embeds_tympan_figure_as_native_vector_pdf_and_3x_png_html() {
    let mut assets = AssetMap::default();
    assets.tympan_sources.insert(
        "figures/pipeline.toml".to_owned(),
        VALID_TYMPAN_FIG.as_bytes().to_vec(),
    );

    let (pdf1, rep1) = render_source_pdf_with_assets(DOC_WITH_TYMPAN, &assets);
    let (pdf2, _) = render_source_pdf_with_assets(DOC_WITH_TYMPAN, &assets);
    assert!(rep1.ok, "unexpected errors: {:#?}", rep1.diagnostics);
    let pdf1 = pdf1.expect("PDF bytes");
    let pdf2 = pdf2.expect("PDF bytes 2");
    assert_eq!(pdf1, pdf2, "native vector PDF must be byte-identical");
    assert!(pdf1.starts_with(b"%PDF-1.7"));
    // Native vector embedding should NOT create an Image XObject for the Tympan diagram.
    let pdf_lossy = String::from_utf8_lossy(&pdf1);
    assert!(
        !pdf_lossy.contains("/Subtype /Image"),
        "Tympan figure must embed as native vector paths, not a raster Image XObject"
    );

    let (html, html_rep) = render_source_html_with_assets(DOC_WITH_TYMPAN, &assets);
    assert!(html_rep.ok);
    let html = html.expect("HTML bytes");
    assert!(
        html.contains("data:image/png;base64,"),
        "HTML workbench must embed 3x Tympan PNG inline"
    );
}

#[test]
fn broken_tympan_figure_blocks_export_with_f003() {
    let mut assets = AssetMap::default();
    assets.tympan_sources.insert(
        "figures/pipeline.toml".to_owned(),
        b"invalid [[[ toml".to_vec(),
    );

    let (pdf, rep) = render_source_pdf_with_assets(DOC_WITH_TYMPAN, &assets);
    assert!(!rep.ok);
    assert!(pdf.is_none());
    assert!(
        rep.diagnostics.iter().any(|d| d.code == "F003"),
        "expected F003 diagnostic, got {:#?}",
        rep.diagnostics
    );
}
