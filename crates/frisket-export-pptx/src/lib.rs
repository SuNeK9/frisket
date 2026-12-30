//! Pure-Rust deterministic DrawingML `.pptx` exporter (`effects = []`, `#28`).
//!
//! Emits byte-identical OOXML `.pptx` archives in exact `sub / 4` EMUs with native editable
//! rounded cards, Inter/JetBrains Mono text runs, native tables, 3x embedded PNG figures, and
//! Speaker Notes compatible with Google Slides `File > Import slides`.

#![forbid(unsafe_code)]

mod shapes;
mod slide_xml;
mod xml;
mod zip;

use std::collections::BTreeMap;

use frisket_model::deck::{PlacedDeck, SlideElementKind};
use frisket_model::layout::AssetMap;
use frisket_model::sha256::sha256_hex;

use crate::slide_xml::build_slide_xml;
use crate::xml::{
    build_notes_xml, build_rels_xml, content_types_xml, presentation_rels_xml, presentation_xml,
    root_rels_xml, slide_layout_rels_xml, slide_layout_xml, slide_master_rels_xml,
    slide_master_xml, theme_xml,
};
use crate::zip::ZipBuilder;

/// Render a kernel-validated 16:9 [`PlacedDeck`] into deterministic `.pptx` archive bytes.
#[must_use]
pub fn render_pptx(deck: &PlacedDeck, assets: &AssetMap) -> Vec<u8> {
    let mut media_map: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut media_bytes: Vec<(String, Vec<u8>)> = Vec::new();
    for slide in &deck.slides {
        for el in &slide.elements {
            if let SlideElementKind::Figure { src, .. } = &el.kind
                && !media_map.contains_key(src)
                && let Some(raw) = assets.pngs.get(src)
            {
                let file = format!("image{}.png", media_map.len() + 1);
                let digest = sha256_hex(raw);
                media_map.insert(src.clone(), (file.clone(), digest));
                media_bytes.push((file, raw.clone()));
            }
        }
    }

    let mut notes_indices = Vec::new();
    let mut zip = ZipBuilder::default();

    for (idx, slide) in deck.slides.iter().enumerate() {
        let n = idx + 1;
        let (sxml, rels) = build_slide_xml(deck, slide, &media_map);
        zip.add_deflated(format!("ppt/slides/slide{n}.xml"), sxml.into_bytes());
        zip.add_deflated(
            format!("ppt/slides/_rels/slide{n}.xml.rels"),
            build_rels_xml(&rels).into_bytes(),
        );
        if !slide.notes.is_empty() {
            notes_indices.push(n);
            zip.add_deflated(
                format!("ppt/notesSlides/notesSlide{n}.xml"),
                build_notes_xml(slide.index, &slide.notes).into_bytes(),
            );
            let nrels = vec![(
                "rId1".to_owned(),
                "http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide"
                    .to_owned(),
                format!("../slides/slide{n}.xml"),
            )];
            zip.add_deflated(
                format!("ppt/notesSlides/_rels/notesSlide{n}.xml.rels"),
                build_rels_xml(&nrels).into_bytes(),
            );
        }
    }

    for (file, bytes) in media_bytes {
        zip.add_stored(format!("ppt/media/{file}"), bytes);
    }

    zip.add_deflated(
        "[Content_Types].xml",
        content_types_xml(deck.slides.len(), &notes_indices, !media_map.is_empty()).into_bytes(),
    );
    zip.add_deflated("_rels/.rels", root_rels_xml().into_bytes());
    zip.add_deflated("ppt/presentation.xml", presentation_xml(deck).into_bytes());
    zip.add_deflated(
        "ppt/_rels/presentation.xml.rels",
        presentation_rels_xml(deck.slides.len()).into_bytes(),
    );
    zip.add_deflated(
        "ppt/slideMasters/slideMaster1.xml",
        slide_master_xml(&deck.kit.palette.paper_hex).into_bytes(),
    );
    zip.add_deflated(
        "ppt/slideMasters/_rels/slideMaster1.xml.rels",
        slide_master_rels_xml().into_bytes(),
    );
    zip.add_deflated(
        "ppt/slideLayouts/slideLayout1.xml",
        slide_layout_xml().into_bytes(),
    );
    zip.add_deflated(
        "ppt/slideLayouts/_rels/slideLayout1.xml.rels",
        slide_layout_rels_xml().into_bytes(),
    );
    zip.add_deflated("ppt/theme/theme1.xml", theme_xml(deck).into_bytes());
    zip.finish()
}
