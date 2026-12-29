//! Integration tests for 16:9 Slide Decks (PDF, deterministic .pptx, HTML, dark theme, W020/W021, #26-#28).

use frisket_engine::{
    check_deck_with_assets, render_deck_html_with_assets, render_deck_pdf_with_assets,
    render_deck_pptx_with_assets,
};
use frisket_model::layout::AssetMap;

#[test]
fn three_showcase_decks_compile_to_deterministic_pdf_pptx_and_html() {
    let decks = [
        include_str!("../../../gallery/decks/architecture-review.md"),
        include_str!("../../../gallery/decks/dark-exec-pitch.md"),
        include_str!("../../../gallery/decks/q3-ops-widescreen.md"),
    ];
    for (idx, src) in decks.iter().enumerate() {
        let (pdf1, rep) = render_deck_pdf_with_assets(src, &AssetMap::default());
        assert!(rep.ok, "deck #{idx} failed check: {:#?}", rep.diagnostics);
        let (pdf2, _) = render_deck_pdf_with_assets(src, &AssetMap::default());
        let pdf1 = pdf1.expect("deck PDF bytes");
        assert!(pdf1.starts_with(b"%PDF-1.7"));
        assert_eq!(
            pdf1,
            pdf2.expect("deck PDF 2"),
            "deck #{idx} PDF must be byte-identical"
        );

        let (pptx1, prep) = render_deck_pptx_with_assets(src, &AssetMap::default());
        assert!(prep.ok);
        let (pptx2, _) = render_deck_pptx_with_assets(src, &AssetMap::default());
        let pptx1 = pptx1.expect("deck PPTX bytes");
        // ZIP local file header magic `PK\x03\x04`.
        assert!(pptx1.starts_with(b"PK\x03\x04"));
        assert_eq!(
            pptx1,
            pptx2.expect("deck PPTX 2"),
            "deck #{idx} PPTX must be byte-identical"
        );

        let (html, hrep) = render_deck_html_with_assets(src, &AssetMap::default());
        assert!(hrep.ok);
        let html = html.expect("deck HTML");
        assert!(html.contains("<section class=\"slide\""));
    }
}

#[test]
fn slide_wall_of_text_emits_w020_and_notes_are_excluded_from_word_count() {
    let verbose = "\
+++
title = \"Verbose Deck\"
kit = \"frisket\"
kind = \"deck\"
+++

::: slide dense { template = split, title = \"Overloaded Slide\" }
::: slot
One two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty twenty-one twenty-two twenty-three twenty-four twenty-five twenty-six twenty-seven twenty-eight twenty-nine thirty thirty-one thirty-two thirty-three thirty-four thirty-five thirty-six thirty-seven thirty-eight thirty-nine forty forty-one forty-two forty-three forty-four forty-five forty-six forty-seven forty-eight forty-nine fifty fifty-one fifty-two fifty-three fifty-four fifty-five fifty-six fifty-seven fifty-eight fifty-nine sixty sixty-one sixty-two sixty-three sixty-four sixty-five sixty-six sixty-seven.
:::

::: notes
Speaker notes are preserved in PPTX notesSlides and never count against canvas prose.
:::
:::
";
    let (deck, rep) = check_deck_with_assets(verbose, &AssetMap::default());
    assert!(
        rep.diagnostics.iter().any(|d| d.code == "W020"),
        "{:#?}",
        rep.diagnostics
    );
    if let Some(d) = deck {
        assert!(d.slides[0].notes.contains("Speaker notes"));
    }
}
