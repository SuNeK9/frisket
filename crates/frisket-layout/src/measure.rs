//! Exact OpenType glyph measurement via `skrifa` in `1/1280 pt` integer sub-units.

use frisket_kernel::SUB_PER_PT;
use skrifa::MetadataProvider;
use skrifa::instance::{LocationRef, Size};
use skrifa::raw::FontRef;

/// Raw TTF bytes passed by `frisket-engine` from `frisket-kit` (preserving star topology).
///
/// Six distinct slots allow true static bold cuts and dual-family kits (e.g. `editorial` with
/// Source Serif 4 prose + Inter headings/tables, or `executive` with DM Sans headings + Inter prose).
#[derive(Clone, Copy)]
pub struct FontBundle<'a> {
    pub body_regular: &'a [u8],
    pub body_bold: &'a [u8],
    pub body_italic: &'a [u8],
    pub heading_regular: &'a [u8],
    pub heading_bold: &'a [u8],
    pub mono: &'a [u8],
}

/// Which font face to measure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FaceKind {
    Regular,
    Bold,
    Italic,
    HeadingRegular,
    HeadingBold,
    Mono,
}

/// Pre-parsed OpenType font metrics wrapper (pure, zero I/O).
pub struct Measurer<'a> {
    body_regular: FontRef<'a>,
    body_bold: FontRef<'a>,
    body_italic: FontRef<'a>,
    heading_regular: FontRef<'a>,
    heading_bold: FontRef<'a>,
    mono: FontRef<'a>,
}

impl<'a> Measurer<'a> {
    /// Parse font bytes once per layout run.
    pub fn new(bundle: FontBundle<'a>) -> Option<Self> {
        Some(Self {
            body_regular: FontRef::new(bundle.body_regular).ok()?,
            body_bold: FontRef::new(bundle.body_bold).ok()?,
            body_italic: FontRef::new(bundle.body_italic).ok()?,
            heading_regular: FontRef::new(bundle.heading_regular).ok()?,
            heading_bold: FontRef::new(bundle.heading_bold).ok()?,
            mono: FontRef::new(bundle.mono).ok()?,
        })
    }

    /// Measure the exact horizontal advance of `text` in `1/1280 pt` sub-units (rounded upward
    /// so kernel-checked bounds never underestimate ink width).
    #[must_use]
    pub fn width_sub(&self, text: &str, face: FaceKind, size_sub: i32) -> i32 {
        let font = match face {
            FaceKind::Regular => &self.body_regular,
            FaceKind::Bold => &self.body_bold,
            FaceKind::Italic => &self.body_italic,
            FaceKind::HeadingRegular => &self.heading_regular,
            FaceKind::HeadingBold => &self.heading_bold,
            FaceKind::Mono => &self.mono,
        };
        let size_pt = (f64::from(size_sub) / f64::from(SUB_PER_PT)) as f32;
        let metrics = font.glyph_metrics(Size::new(size_pt), LocationRef::default());
        let charmap = font.charmap();
        let mut total_pt: f64 = 0.0;
        for ch in text.chars() {
            let gid = charmap.map(ch).unwrap_or_default();
            let adv = f64::from(metrics.advance_width(gid).unwrap_or(size_pt * 0.55));
            total_pt += adv;
        }
        let sub = libm::ceil(total_pt * f64::from(SUB_PER_PT));
        (sub as i64).clamp(0, i64::from(i32::MAX)) as i32
    }

    /// Width of a single ASCII space at `(face, size_sub)`.
    #[must_use]
    pub fn space_sub(&self, face: FaceKind, size_sub: i32) -> i32 {
        self.width_sub(" ", face, size_sub).max(size_sub / 4)
    }
}
