//! Pure pipeline orchestrator (`effects = []`): parse → sema → kit → layout → PDF / HTML / GDocs.

#![forbid(unsafe_code)]

use frisket_export_gdocs::encode_patch_bundle;
use frisket_export_html::render_html;
use frisket_export_pdf::{PdfFonts, plan_pdf_pages, render_pdf};
use frisket_kit::{
    INTER_ITALIC_TTF, INTER_REGULAR_TTF, JETBRAINS_MONO_TTF, check_role_name, resolve_kit,
};
use frisket_layout::layout_document;
use frisket_layout::measure::FontBundle;
use frisket_model::ast::{AttrValue, Block, BlockKind, Document, Inline};
use frisket_model::diag::{Diagnostic, Report};
use frisket_model::layout::{AssetMap, KitSpec, PlacedDoc};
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
- `frisket render doc.md -o out.pdf|out.html`  render native vector PDF or calibrated HTML workbench
- `frisket guide`                              print this manual
";

fn bundled_layout_fonts() -> FontBundle<'static> {
    FontBundle {
        regular: INTER_REGULAR_TTF,
        italic: INTER_ITALIC_TTF,
        mono: JETBRAINS_MONO_TTF,
    }
}

fn bundled_pdf_fonts() -> PdfFonts<'static> {
    PdfFonts {
        regular: INTER_REGULAR_TTF,
        italic: INTER_ITALIC_TTF,
        mono: JETBRAINS_MONO_TTF,
    }
}

/// Collect all figure/asset `src` paths referenced in a document (used by CLI edge to preload bytes).
#[must_use]
pub fn collect_asset_paths(src: &str) -> Vec<String> {
    let (Some(doc), _) = parse_document(src) else {
        return Vec::new();
    };
    let mut paths = Vec::new();
    collect_paths_in_blocks(&doc.blocks, &mut paths);
    paths
}

fn collect_paths_in_blocks(blocks: &[Block], out: &mut Vec<String>) {
    for b in blocks {
        match &b.kind {
            BlockKind::Leaf { attrs, .. } => {
                if let Some(AttrValue::Str(p)) = attrs.get("src") {
                    out.push(p.clone());
                }
            }
            BlockKind::Container { children, .. } => collect_paths_in_blocks(children, out),
            _ => {}
        }
    }
}

/// Check a Frisket Mark document end-to-end with empty asset map.
#[must_use]
pub fn check_source(src: &str) -> (Option<PlacedDoc>, Report) {
    check_source_with_assets(src, &AssetMap::default())
}

/// Check a Frisket Mark document end-to-end with pre-loaded PNG assets.
#[tauten::pure]
#[must_use]
pub fn check_source_with_assets(src: &str, assets: &AssetMap) -> (Option<PlacedDoc>, Report) {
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
    check_doc_roles(&doc, &kit, &mut diags);

    let (placed, reading, layout_diags) =
        layout_document(&doc, &kit, bundled_layout_fonts(), assets);
    diags.extend(layout_diags);

    let pages = plan_pdf_pages(&placed);
    let report = Report::new(kit.name.clone(), pages, reading, diags);
    if report.ok {
        (Some(placed), report)
    } else {
        (None, report)
    }
}

fn check_doc_roles(doc: &Document, kit: &KitSpec, diags: &mut Vec<Diagnostic>) {
    for b in &doc.blocks {
        check_block_roles(b, kit, diags);
    }
}

fn check_block_roles(block: &Block, kit: &KitSpec, diags: &mut Vec<Diagnostic>) {
    match &block.kind {
        BlockKind::Container {
            attrs, children, ..
        } => {
            if let Some(AttrValue::Ident(r) | AttrValue::Str(r)) = attrs.get("role")
                && let Some(d) = check_role_name(r, kit, Some(block.span))
            {
                diags.push(d);
            }
            for c in children {
                check_block_roles(c, kit, diags);
            }
        }
        BlockKind::Paragraph { inlines } | BlockKind::Heading { inlines, .. } => {
            check_inline_roles(inlines, kit, block.span, diags);
        }
        BlockKind::PipeTable { headers, rows, .. } => {
            for cell in headers {
                check_inline_roles(cell, kit, block.span, diags);
            }
            for row in rows {
                for cell in row {
                    check_inline_roles(cell, kit, block.span, diags);
                }
            }
        }
        BlockKind::List { items, .. } => {
            for item in items {
                check_inline_roles(item, kit, block.span, diags);
            }
        }
        _ => {}
    }
}

fn check_inline_roles(
    inlines: &[Inline],
    kit: &KitSpec,
    span: frisket_model::span::Span,
    diags: &mut Vec<Diagnostic>,
) {
    for inline in inlines {
        match inline {
            Inline::RoleSpan { attrs, text } => {
                if let Some(AttrValue::Ident(r) | AttrValue::Str(r)) = attrs.get("badge")
                    && let Some(d) = check_role_name(r, kit, Some(span))
                {
                    diags.push(d);
                }
                check_inline_roles(text, kit, span, diags);
            }
            Inline::Strong(inner) | Inline::Emph(inner) | Inline::Link { text: inner, .. } => {
                check_inline_roles(inner, kit, span, diags);
            }
            _ => {}
        }
    }
}

/// Format a Frisket Mark document canonically.
#[tauten::pure]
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
    render_source_html_with_assets(src, &AssetMap::default())
}

/// Check and render a Frisket Mark document with assets to calibrated HTML.
#[must_use]
pub fn render_source_html_with_assets(src: &str, assets: &AssetMap) -> (Option<String>, Report) {
    let (placed, report) = check_source_with_assets(src, assets);
    let html = placed.as_ref().map(render_html);
    (html, report)
}

/// Check and render a Frisket Mark document with assets to deterministic native vector PDF bytes.
#[tauten::pure]
#[must_use]
pub fn render_source_pdf_with_assets(src: &str, assets: &AssetMap) -> (Option<Vec<u8>>, Report) {
    let (placed, report) = check_source_with_assets(src, assets);
    let pdf = placed
        .as_ref()
        .map(|doc| render_pdf(doc, bundled_pdf_fonts(), assets));
    (pdf, report)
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
    fn guide_example_compiles_to_deterministic_pdf_and_html() {
        let start = GUIDE.find("+++\n").expect("frontmatter start in GUIDE");
        let end = GUIDE
            .find("\n## Commands")
            .expect("commands heading in GUIDE");
        let example = &GUIDE[start..end];

        let (pdf1, rep1) = render_source_pdf_with_assets(example, &AssetMap::default());
        let (pdf2, _) = render_source_pdf_with_assets(example, &AssetMap::default());
        assert!(rep1.ok, "GUIDE failed check: {:#?}", rep1.diagnostics);
        let pdf1 = pdf1.expect("PDF bytes");
        let pdf2 = pdf2.expect("PDF bytes 2");
        assert!(pdf1.starts_with(b"%PDF-1.7"), "expected PDF 1.7 header");
        assert_eq!(pdf1, pdf2, "PDF output must be byte-for-byte deterministic");

        let (html, rep_h) = render_source_html(example);
        assert!(rep_h.ok);
        assert!(html.expect("HTML").contains("copyHunk"));
    }

    #[test]
    fn rejects_non_canonical_color_word_with_fix() {
        let src = "+++\ntitle = \"Bad Role\"\nkit = \"frisket\"\n+++\n\n# A\n\n[Oops]{ badge = purple }\n";
        let (_, rep) = check_source(src);
        assert!(!rep.ok);
        assert_eq!(rep.diagnostics[0].code, "K004");
        assert_eq!(rep.diagnostics[0].fixes[0].replacement, "iris");
    }
}
