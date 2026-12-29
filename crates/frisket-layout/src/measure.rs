//! Exact OpenType glyph measurement via `skrifa` in `1/1280 pt` integer sub-units.

use frisket_kernel::SUB_PER_PT;
use skrifa::MetadataProvider;
use skrifa::instance::{LocationRef, Size};
use skrifa::raw::FontRef;

/// Raw TTF bytes passed by `frisket-engine` from `frisket-kit` (preserving star topology).
#[derive(Clone, Copy)]
pub struct FontBundle<'a> {
    pub regular: &'a [u8],
    pub italic: &'a [u8],
    pub mono: &'a [u8],
}

/// Which font face to measure.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FaceKind {
    Regular,
    Bold,
    Italic,
    Mono,
}

/// Pre-parsed OpenType font metrics wrapper (pure, zero I/O).
pub struct Measurer<'a> {
    regular: FontRef<'a>,
    italic: FontRef<'a>,
    mono: FontRef<'a>,
}

impl<'a> Measurer<'a> {
    /// Parse font bytes once per layout run.
    pub fn new(bundle: FontBundle<'a>) -> Option<Self> {
        Some(Self {
            regular: FontRef::new(bundle.regular).ok()?,
            italic: FontRef::new(bundle.italic).ok()?,
            mono: FontRef::new(bundle.mono).ok()?,
        })
    }

    /// Measure the exact horizontal advance of `text` in `1/1280 pt` sub-units (rounded upward
    /// so kernel-checked bounds never underestimate ink width).
    #[must_use]
    pub fn width_sub(&self, text: &str, face: FaceKind, size_sub: i32) -> i32 {
        let font = match face {
            FaceKind::Regular | FaceKind::Bold => &self.regular,
            FaceKind::Italic => &self.italic,
            FaceKind::Mono => &self.mono,
        };
        let size_pt = (f64::from(size_sub) / f64::from(SUB_PER_PT)) as f32;
        let metrics = font.glyph_metrics(Size::new(size_pt), LocationRef::default());
        let charmap = font.charmap();
        let bold_factor = if face == FaceKind::Bold {
            1.045_f64
        } else {
            1.0_f64
        };
        let mut total_pt: f64 = 0.0;
        for ch in text.chars() {
            let gid = charmap.map(ch).unwrap_or_default();
            let adv = f64::from(metrics.advance_width(gid).unwrap_or(size_pt * 0.55));
            total_pt += adv * bold_factor;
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
