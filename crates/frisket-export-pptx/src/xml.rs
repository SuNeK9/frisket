//! OOXML PresentationML package scaffolding (`[Content_Types].xml`, `_rels`, master/layout/theme).

use frisket_kernel::SUB_PER_EMU;
use frisket_model::deck::PlacedDeck;

/// Convert exact integer sub-units (`1/4 EMU`) to OOXML EMUs (`sub / 4`).
#[must_use]
pub(crate) fn sub_to_emu(sub: i32) -> i64 {
    i64::from(sub) / i64::from(SUB_PER_EMU)
}

/// Strip leading `#` and uppercase a 6-digit hex color for DrawingML `<a:srgbClr val="..."/>`.
#[must_use]
pub(crate) fn hex6(s: &str) -> String {
    let clean = s.strip_prefix('#').unwrap_or(s);
    if clean.len() == 6 {
        clean.to_ascii_uppercase()
    } else {
        "1D2433".to_owned()
    }
}

/// XML-escape text content and attribute values.
#[must_use]
pub(crate) fn xml_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub(crate) fn build_rels_xml(rels: &[(String, String, String)]) -> String {
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n",
    );
    for (id, ty, target) in rels {
        s.push_str(&format!(
            "  <Relationship Id=\"{id}\" Type=\"{ty}\" Target=\"{target}\"/>\n"
        ));
    }
    s.push_str("</Relationships>\n");
    s
}

pub(crate) fn build_notes_xml(slide_index: u32, notes: &str) -> String {
    let escaped = xml_esc(notes);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<p:notes xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\n\
  <p:cSld><p:spTree>\n\
    <p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>\n\
    <p:sp><p:nvSpPr><p:cNvPr id=\"2\" name=\"Notes {slide_index}\"/><p:cNvSpPr/><p:nvPr><p:ph type=\"body\" idx=\"1\"/></p:nvPr></p:nvSpPr>\
<p:spPr/><p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang=\"en-US\" sz=\"1200\"/><a:t>{escaped}</a:t></a:r></a:p></p:txBody></p:sp>\n\
  </p:spTree></p:cSld>\n\
</p:notes>\n"
    )
}

pub(crate) fn content_types_xml(
    slide_count: usize,
    notes_indices: &[usize],
    has_png: bool,
) -> String {
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\n\
  <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\n\
  <Default Extension=\"xml\" ContentType=\"application/xml\"/>\n",
    );
    if has_png {
        s.push_str("  <Default Extension=\"png\" ContentType=\"image/png\"/>\n");
    }
    s.push_str(
        "  <Override PartName=\"/ppt/presentation.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml\"/>\n\
  <Override PartName=\"/ppt/slideMasters/slideMaster1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml\"/>\n\
  <Override PartName=\"/ppt/slideLayouts/slideLayout1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml\"/>\n\
  <Override PartName=\"/ppt/theme/theme1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.theme+xml\"/>\n",
    );
    for i in 1..=slide_count {
        s.push_str(&format!(
            "  <Override PartName=\"/ppt/slides/slide{i}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slide+xml\"/>\n"
        ));
    }
    for &i in notes_indices {
        s.push_str(&format!(
            "  <Override PartName=\"/ppt/notesSlides/notesSlide{i}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.notesSlide+xml\"/>\n"
        ));
    }
    s.push_str("</Types>\n");
    s
}

pub(crate) fn root_rels_xml() -> String {
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n\
  <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"ppt/presentation.xml\"/>\n\
</Relationships>\n"
        .to_owned()
}

pub(crate) fn presentation_xml(deck: &PlacedDeck) -> String {
    let cx = sub_to_emu(deck.kit.page.width_sub);
    let cy = sub_to_emu(deck.kit.page.height_sub);
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<p:presentation xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\n\
  <p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" r:id=\"rId1\"/></p:sldMasterIdLst>\n\
  <p:sldIdLst>\n",
    );
    for idx in 0..deck.slides.len() {
        let sid = 256 + idx;
        let rid = idx + 3;
        s.push_str(&format!("    <p:sldId id=\"{sid}\" r:id=\"rId{rid}\"/>\n"));
    }
    s.push_str(&format!(
        "  </p:sldIdLst>\n  <p:sldSz cx=\"{cx}\" cy=\"{cy}\" type=\"screen16x9\"/>\n\
  <p:notesSz cx=\"6858000\" cy=\"9144000\"/>\n\
</p:presentation>\n"
    ));
    s
}

pub(crate) fn presentation_rels_xml(slide_count: usize) -> String {
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n\
  <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster\" Target=\"slideMasters/slideMaster1.xml\"/>\n\
  <Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme\" Target=\"theme/theme1.xml\"/>\n",
    );
    for idx in 0..slide_count {
        let rid = idx + 3;
        let n = idx + 1;
        s.push_str(&format!(
            "  <Relationship Id=\"rId{rid}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide\" Target=\"slides/slide{n}.xml\"/>\n"
        ));
    }
    s.push_str("</Relationships>\n");
    s
}

pub(crate) fn slide_master_xml(paper_hex: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<p:sldMaster xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\n\
  <p:cSld><p:bg><p:bgPr><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>\
<p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>\n\
  <p:clrMap bg1=\"lt1\" tx1=\"dk1\" bg2=\"lt2\" tx2=\"dk2\" accent1=\"accent1\" accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" accent6=\"accent6\" hlink=\"hlink\" folHlink=\"folHlink\"/>\n\
  <p:sldLayoutIdLst><p:sldLayoutId id=\"2147483649\" r:id=\"rId1\"/></p:sldLayoutIdLst>\n\
</p:sldMaster>\n",
        hex6(paper_hex)
    )
}

pub(crate) fn slide_master_rels_xml() -> String {
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n\
  <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout\" Target=\"../slideLayouts/slideLayout1.xml\"/>\n\
  <Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme\" Target=\"../theme/theme1.xml\"/>\n\
</Relationships>\n"
        .to_owned()
}

pub(crate) fn slide_layout_xml() -> String {
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<p:sldLayout xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\" type=\"blank\">\n\
  <p:cSld name=\"Blank\"><p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>\n\
</p:sldLayout>\n"
        .to_owned()
}

pub(crate) fn slide_layout_rels_xml() -> String {
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\n\
  <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster\" Target=\"../slideMasters/slideMaster1.xml\"/>\n\
</Relationships>\n"
        .to_owned()
}

pub(crate) fn theme_xml(deck: &PlacedDeck) -> String {
    let body_font = xml_esc(&deck.kit.fonts.body);
    let head_font = xml_esc(&deck.kit.fonts.heading);
    let accent = hex6(&deck.kit.palette.accent_hex);
    let ink = hex6(&deck.kit.palette.ink_hex);
    let paper = hex6(&deck.kit.palette.paper_hex);
    let muted = hex6(&deck.kit.palette.muted_hex);
    let surf = hex6(&deck.kit.palette.surface_hex);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
<a:theme xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" name=\"Frisket\">\n\
  <a:themeElements>\n\
    <a:clrScheme name=\"Frisket\">\n\
      <a:dk1><a:srgbClr val=\"{ink}\"/></a:dk1><a:lt1><a:srgbClr val=\"{paper}\"/></a:lt1>\n\
      <a:dk2><a:srgbClr val=\"{muted}\"/></a:dk2><a:lt2><a:srgbClr val=\"{surf}\"/></a:lt2>\n\
      <a:accent1><a:srgbClr val=\"{accent}\"/></a:accent1><a:accent2><a:srgbClr val=\"00866B\"/></a:accent2>\n\
      <a:accent3><a:srgbClr val=\"5A27C8\"/></a:accent3><a:accent4><a:srgbClr val=\"C25700\"/></a:accent4>\n\
      <a:accent5><a:srgbClr val=\"B91C34\"/></a:accent5><a:accent6><a:srgbClr val=\"006A76\"/></a:accent6>\n\
      <a:hlink><a:srgbClr val=\"{accent}\"/></a:hlink><a:folHlink><a:srgbClr val=\"5A27C8\"/></a:folHlink>\n\
    </a:clrScheme>\n\
    <a:fontScheme name=\"Frisket\">\n\
      <a:majorFont><a:latin typeface=\"{head_font}\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:majorFont>\n\
      <a:minorFont><a:latin typeface=\"{body_font}\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:minorFont>\n\
    </a:fontScheme>\n\
    <a:fmtScheme name=\"Frisket\"><a:fillStyleLst><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:fillStyleLst>\
<a:lnStyleLst><a:ln w=\"9525\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:ln></a:lnStyleLst>\
<a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst>\
<a:bgFillStyleLst><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:bgFillStyleLst></a:fmtScheme>\n\
  </a:themeElements>\n\
</a:theme>\n"
    )
}
