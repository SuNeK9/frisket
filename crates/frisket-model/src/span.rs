//! Serializable mirrors of kernel span and rectangle types (keeping `frisket-kernel` dep-free).

use frisket_kernel::syntax::ByteSpan;
use frisket_kernel::typeset::Rect;
use serde::{Deserialize, Serialize};

/// Byte range `[lo, hi)` mirroring [`frisket_kernel::syntax::ByteSpan`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Span {
    pub lo: u32,
    pub hi: u32,
}

impl From<ByteSpan> for Span {
    fn from(s: ByteSpan) -> Self {
        Self { lo: s.lo, hi: s.hi }
    }
}

impl From<Span> for ByteSpan {
    fn from(s: Span) -> Self {
        Self { lo: s.lo, hi: s.hi }
    }
}

/// Half-open rectangle `[x0, x1) x [y0, y1)` mirroring [`frisket_kernel::typeset::Rect`].
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct BoxRect {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl From<Rect> for BoxRect {
    fn from(r: Rect) -> Self {
        Self {
            x0: r.x0,
            y0: r.y0,
            x1: r.x1,
            y1: r.y1,
        }
    }
}

impl From<BoxRect> for Rect {
    fn from(r: BoxRect) -> Self {
        Self {
            x0: r.x0,
            y0: r.y0,
            x1: r.x1,
            y1: r.y1,
        }
    }
}
