//! Native vector PDF backend (implemented in M1 #14 over `pdf-writer` + `subsetter`).

#![forbid(unsafe_code)]

use frisket_model::layout::PlacedDoc;

/// Summary of PDF pages prepared for vector emission.
#[must_use]
pub fn plan_pdf_pages(doc: &PlacedDoc) -> u32 {
    doc.page_count
}
