//! Byte-span partition and ordering predicates for the Frisket Mark scanner and fix engine.

/// A half-open byte range `[lo, hi)` into a source document.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ByteSpan {
    /// Inclusive start byte offset.
    pub lo: u32,
    /// Exclusive end byte offset.
    pub hi: u32,
}

/// Whether a single byte span is well-formed within a document of length `len`.
#[must_use]
pub fn span_well_formed(span: ByteSpan, len: u32) -> bool {
    span.lo <= span.hi && span.hi <= len
}

/// Whether a slice of sibling spans is well-formed, non-overlapping, and ordered (`a.hi <= b.lo`).
#[must_use]
pub fn spans_ordered(spans: &[ByteSpan], len: u32) -> bool {
    let mut i: usize = 0;
    let mut prev_hi: u32 = 0;
    while i < spans.len() {
        let s = spans[i];
        if !span_well_formed(s, len) {
            return false;
        }
        if i > 0 && s.lo < prev_hi {
            return false;
        }
        prev_hi = s.hi;
        i += 1;
    }
    true
}
