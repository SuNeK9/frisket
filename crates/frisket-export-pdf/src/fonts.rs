//! Font subsetting, glyph width tables, and ToUnicode CMap generation for embedded PDF Type0 fonts.

use std::collections::{BTreeMap, BTreeSet};

use frisket_model::layout::{PlacedDoc, PlacedKind, PlacedLine, RunStyle};
use pdf_writer::types::{CidFontType, FontFlags, SystemInfo};
use pdf_writer::{Filter, Finish, Name, Pdf, Rect as PdfRect, Ref, Str};
use skrifa::MetadataProvider;
use skrifa::instance::{LocationRef, Size};
use skrifa::raw::FontRef;
use subsetter::{GlyphRemapper, subset};

use crate::images::zlib_compress;

/// Font bytes provided by `frisket-engine` from `frisket-kit`.
#[derive(Clone, Copy)]
pub struct PdfFonts<'a> {
    pub regular: &'a [u8],
    pub italic: &'a [u8],
    pub mono: &'a [u8],
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum PdfFontSlot {
    Regular,
    Italic,
    Mono,
}

impl PdfFontSlot {
    pub(crate) fn pdf_name(self) -> &'static [u8] {
        match self {
            Self::Regular => b"F1",
            Self::Italic => b"F2",
            Self::Mono => b"F3",
        }
    }

    pub(crate) fn base_name(self) -> &'static str {
        match self {
            Self::Regular => "FrisketInter",
            Self::Italic => "FrisketInterItalic",
            Self::Mono => "FrisketJetBrainsMono",
        }
    }
}

pub(crate) struct SubsetFont {
    pub(crate) slot: PdfFontSlot,
    pub(crate) subset_bytes: Vec<u8>,
    pub(crate) remapper: GlyphRemapper,
    pub(crate) gid_to_char: BTreeMap<u16, char>,
    pub(crate) widths_1000: BTreeMap<u16, f32>,
    pub(crate) ascent: f32,
    pub(crate) descent: f32,
    pub(crate) bbox: PdfRect,
}

pub(crate) struct FontEncoder<'a> {
    pub(crate) regular: SubsetFont,
    pub(crate) italic: SubsetFont,
    pub(crate) mono: SubsetFont,
    reg_ref: Option<FontRef<'a>>,
    ita_ref: Option<FontRef<'a>>,
    mono_ref: Option<FontRef<'a>>,
}

impl<'a> FontEncoder<'a> {
    pub(crate) fn build(doc: &PlacedDoc, fonts: PdfFonts<'a>) -> Self {
        let mut chars_used: BTreeMap<PdfFontSlot, BTreeSet<char>> = BTreeMap::new();
        for slot in [PdfFontSlot::Regular, PdfFontSlot::Italic, PdfFontSlot::Mono] {
            let set = chars_used.entry(slot).or_default();
            for ch in "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 .,:;-–—()[]/§'\"“”’\u{00A0}".chars() {
                set.insert(ch);
            }
        }
        collect_doc_chars(doc, &mut chars_used);

        Self {
            regular: build_subset_font(
                PdfFontSlot::Regular,
                fonts.regular,
                &chars_used[&PdfFontSlot::Regular],
            ),
            italic: build_subset_font(
                PdfFontSlot::Italic,
                fonts.italic,
                &chars_used[&PdfFontSlot::Italic],
            ),
            mono: build_subset_font(
                PdfFontSlot::Mono,
                fonts.mono,
                &chars_used[&PdfFontSlot::Mono],
            ),
            reg_ref: FontRef::new(fonts.regular).ok(),
            ita_ref: FontRef::new(fonts.italic).ok(),
            mono_ref: FontRef::new(fonts.mono).ok(),
        }
    }

    pub(crate) fn encode(&self, slot: PdfFontSlot, text: &str) -> Vec<u8> {
        let (sf, fref) = match slot {
            PdfFontSlot::Regular => (&self.regular, self.reg_ref.as_ref()),
            PdfFontSlot::Italic => (&self.italic, self.ita_ref.as_ref()),
            PdfFontSlot::Mono => (&self.mono, self.mono_ref.as_ref()),
        };
        let mut bytes = Vec::with_capacity(text.len() * 2);
        if let Some(font) = fref {
            let cm = font.charmap();
            for ch in text.chars() {
                let old_gid = cm.map(ch).map(|g| g.to_u32() as u16).unwrap_or(0);
                let new_gid = sf.remapper.get(old_gid).unwrap_or(0);
                bytes.extend_from_slice(&new_gid.to_be_bytes());
            }
        }
        bytes
    }

    pub(crate) fn subset(&self, slot: PdfFontSlot) -> &SubsetFont {
        match slot {
            PdfFontSlot::Regular => &self.regular,
            PdfFontSlot::Italic => &self.italic,
            PdfFontSlot::Mono => &self.mono,
        }
    }
}

fn collect_doc_chars(doc: &PlacedDoc, out: &mut BTreeMap<PdfFontSlot, BTreeSet<char>>) {
    if let Some(t) = &doc.title {
        add_chars(out, PdfFontSlot::Regular, t);
    }
    if let Some(s) = &doc.subtitle {
        add_chars(out, PdfFontSlot::Regular, s);
    }
    for block in &doc.blocks {
        collect_kind_chars(&block.kind, out);
    }
}

fn collect_kind_chars(kind: &PlacedKind, out: &mut BTreeMap<PdfFontSlot, BTreeSet<char>>) {
    match kind {
        PlacedKind::TitleBanner {
            title,
            subtitle,
            meta,
        } => {
            add_chars(out, PdfFontSlot::Regular, title);
            if let Some(sub) = subtitle {
                add_chars(out, PdfFontSlot::Regular, sub);
            }
            for (k, v) in meta {
                add_chars(out, PdfFontSlot::Regular, &k.to_uppercase());
                add_chars(out, PdfFontSlot::Regular, v);
            }
        }
        PlacedKind::Heading { number, text, .. } => {
            add_chars(out, PdfFontSlot::Regular, number);
            add_chars(out, PdfFontSlot::Regular, text);
        }
        PlacedKind::Paragraph { lines } => collect_lines_chars(lines, out),
        PlacedKind::Code { lines, .. } => {
            for l in lines {
                add_chars(out, PdfFontSlot::Mono, l);
            }
        }
        PlacedKind::Math { number, body, .. } => {
            add_chars(out, PdfFontSlot::Mono, body);
            if let Some(n) = number {
                add_chars(out, PdfFontSlot::Regular, n);
            }
        }
        PlacedKind::Callout {
            title, paragraphs, ..
        } => {
            add_chars(out, PdfFontSlot::Regular, title);
            for p in paragraphs {
                collect_lines_chars(p, out);
            }
        }
        PlacedKind::Table { rows, .. } => {
            for r in rows {
                for c in &r.cells {
                    collect_lines_chars(&c.lines, out);
                }
            }
        }
        PlacedKind::Figure {
            number,
            src,
            caption,
            ..
        } => {
            add_chars(out, PdfFontSlot::Regular, number);
            add_chars(out, PdfFontSlot::Regular, caption);
            add_chars(out, PdfFontSlot::Mono, src);
        }
        PlacedKind::List { items, .. } => {
            add_chars(out, PdfFontSlot::Regular, "•");
            for it in items {
                collect_lines_chars(it, out);
            }
        }
        PlacedKind::Divider => {}
    }
}

fn collect_lines_chars(lines: &[PlacedLine], out: &mut BTreeMap<PdfFontSlot, BTreeSet<char>>) {
    for line in lines {
        for run in &line.runs {
            let slot = match run.style {
                RunStyle::Italic => PdfFontSlot::Italic,
                RunStyle::Code | RunStyle::Math => PdfFontSlot::Mono,
                _ => PdfFontSlot::Regular,
            };
            add_chars(out, slot, &run.text);
        }
    }
}

fn add_chars(out: &mut BTreeMap<PdfFontSlot, BTreeSet<char>>, slot: PdfFontSlot, s: &str) {
    let set = out.entry(slot).or_default();
    for ch in s.chars() {
        set.insert(ch);
    }
}

fn build_subset_font(slot: PdfFontSlot, raw_ttf: &[u8], chars: &BTreeSet<char>) -> SubsetFont {
    let mut remapper = GlyphRemapper::new();
    let mut gid_to_char = BTreeMap::new();
    let mut widths_1000 = BTreeMap::new();
    let mut ascent = 800.0_f32;
    let mut descent = -200.0_f32;
    let mut bbox = PdfRect::new(-200.0, -250.0, 1200.0, 1000.0);

    if let Ok(font) = FontRef::new(raw_ttf) {
        let cm = font.charmap();
        let metrics = font.metrics(Size::new(1000.0), LocationRef::default());
        ascent = metrics.ascent;
        descent = metrics.descent;
        if let Some(b) = metrics.bounds {
            bbox = PdfRect::new(b.x_min, b.y_min, b.x_max, b.y_max);
        }
        let gmetrics = font.glyph_metrics(Size::new(1000.0), LocationRef::default());
        let _ = remapper.remap(0);
        for &ch in chars {
            if let Some(gid) = cm.map(ch) {
                let old_id = gid.to_u32() as u16;
                let new_id = remapper.remap(old_id);
                gid_to_char.entry(new_id).or_insert(ch);
                let w = gmetrics.advance_width(gid).unwrap_or(550.0);
                widths_1000.insert(new_id, w);
            }
        }
    }

    let subset_bytes = subset(raw_ttf, 0, &remapper).unwrap_or_else(|_| raw_ttf.to_vec());
    SubsetFont {
        slot,
        subset_bytes,
        remapper,
        gid_to_char,
        widths_1000,
        ascent,
        descent,
        bbox,
    }
}

pub(crate) fn write_embedded_font(pdf: &mut Pdf, refs: (Ref, Ref, Ref, Ref, Ref), sf: &SubsetFont) {
    let (type0_id, cid_id, desc_id, stream_id, cmap_id) = refs;
    let base_name = Name(sf.slot.base_name().as_bytes());
    let compressed_font = zlib_compress(&sf.subset_bytes);
    pdf.stream(stream_id, &compressed_font)
        .filter(Filter::FlateDecode)
        .pair(Name(b"Length1"), sf.subset_bytes.len() as i32)
        .finish();

    let mut desc = pdf.font_descriptor(desc_id);
    desc.name(base_name)
        .flags(FontFlags::NON_SYMBOLIC)
        .bbox(sf.bbox)
        .italic_angle(if sf.slot == PdfFontSlot::Italic {
            -10.0
        } else {
            0.0
        })
        .ascent(sf.ascent)
        .descent(sf.descent)
        .cap_height(sf.ascent * 0.72)
        .stem_v(80.0)
        .font_file2(stream_id);
    desc.finish();

    let mut cid = pdf.cid_font(cid_id);
    cid.subtype(CidFontType::Type2)
        .base_font(base_name)
        .system_info(SystemInfo {
            registry: Str(b"Adobe"),
            ordering: Str(b"Identity"),
            supplement: 0,
        })
        .font_descriptor(desc_id)
        .default_width(550.0);
    let mut w_arr = cid.widths();
    for (&gid, &w) in &sf.widths_1000 {
        w_arr.consecutive(gid, [w]);
    }
    w_arr.finish();
    cid.cid_to_gid_map_predefined(Name(b"Identity"));
    cid.finish();

    let cmap_bytes = build_tounicode_cmap(&sf.gid_to_char);
    let compressed_cmap = zlib_compress(&cmap_bytes);
    pdf.stream(cmap_id, &compressed_cmap)
        .filter(Filter::FlateDecode)
        .finish();

    pdf.type0_font(type0_id)
        .base_font(base_name)
        .encoding_predefined(Name(b"Identity-H"))
        .descendant_font(cid_id)
        .to_unicode(cmap_id)
        .finish();
}

fn build_tounicode_cmap(map: &BTreeMap<u16, char>) -> Vec<u8> {
    let mut out = String::new();
    out.push_str("/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n");
    out.push_str("/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n");
    out.push_str("/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n");
    out.push_str("1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n");
    let entries: Vec<(u16, char)> = map.iter().map(|(&k, &v)| (k, v)).collect();
    for chunk in entries.chunks(100) {
        out.push_str(&format!("{} beginbfchar\n", chunk.len()));
        for (gid, ch) in chunk {
            let mut u16_buf = [0u16; 2];
            let units = ch.encode_utf16(&mut u16_buf);
            let hex: String = units.iter().map(|u| format!("{u:04X}")).collect();
            out.push_str(&format!("<{gid:04X}> <{hex}>\n"));
        }
        out.push_str("endbfchar\n");
    }
    out.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
    out.into_bytes()
}
