//! Deterministic block placement and kernel validation (`frisket-kernel::typeset`).

#![forbid(unsafe_code)]

use frisket_kernel::typeset::{
    Rect, pagination_keep_next_ok, rect_in_bounds, table_columns_fit, vertical_gap_ok,
};
use frisket_kernel::{SUB_PER_PT, pt_to_sub};
use frisket_model::ast::{Block, BlockKind, Document, Inline};
use frisket_model::diag::{Diagnostic, ReadingPage, Severity};
use frisket_model::layout::{KitSpec, PlacedBlock, PlacedDoc, PlacedKind};
use frisket_model::span::BoxRect;

/// Lay out a parsed document onto pages, verify every block against `frisket-kernel::typeset`,
/// and produce the page-by-page `reading` readout.
#[must_use]
pub fn layout_document(
    doc: &Document,
    kit: &KitSpec,
) -> (PlacedDoc, Vec<ReadingPage>, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let bounds: Rect = kit.content_rect().into();
    let measure = bounds.x1.saturating_sub(bounds.x0);
    let page_height = bounds.y1.saturating_sub(bounds.y0);

    let mut page: u32 = 1;
    let mut cursor_y: i32 = bounds.y0;
    let mut placed: Vec<PlacedBlock> = Vec::new();

    if doc.frontmatter.title.is_some() {
        let banner_h = pt_to_sub(42);
        let rect = Rect {
            x0: bounds.x0,
            y0: cursor_y,
            x1: bounds.x1,
            y1: cursor_y.saturating_add(banner_h),
        };
        placed.push(PlacedBlock {
            page,
            rect: BoxRect::from(rect),
            keep_with_next: false,
            kind: PlacedKind::Heading {
                level: 0,
                text: doc.frontmatter.title.clone().unwrap_or_default(),
            },
        });
        cursor_y = rect.y1.saturating_add(pt_to_sub(14));
    }

    let gap = pt_to_sub(8);
    for (idx, block) in doc.blocks.iter().enumerate() {
        let (h, keep_with_next, kind) = estimate_block(block, kit, measure, &mut diags);

        // Honour `keep_with_next` lookahead for headings so headings never strand at page bottom.
        let lookahead = if keep_with_next && idx + 1 < doc.blocks.len() {
            pt_to_sub(40)
        } else {
            0
        };
        if cursor_y.saturating_add(h).saturating_add(lookahead) > bounds.y1 && cursor_y > bounds.y0
        {
            page = page.saturating_add(1);
            cursor_y = bounds.y0;
        }

        let rect = Rect {
            x0: bounds.x0,
            y0: cursor_y,
            x1: bounds.x1,
            y1: cursor_y.saturating_add(h),
        };

        if !rect_in_bounds(rect, bounds) {
            diags.push(Diagnostic {
                code: "L001".to_owned(),
                severity: Severity::Error,
                message: format!("block exceeds printable page bounds on page {page}"),
                span: Some(block.span),
                fixes: Vec::new(),
            });
        }

        if let Some(prev) = placed.last() {
            if prev.page == page {
                let prev_rect: Rect = prev.rect.into();
                if !vertical_gap_ok(prev_rect, rect, 0) {
                    diags.push(Diagnostic {
                        code: "L002".to_owned(),
                        severity: Severity::Error,
                        message: format!("vertical block overlap detected on page {page}"),
                        span: Some(block.span),
                        fixes: Vec::new(),
                    });
                }
            }
            if !pagination_keep_next_ok(prev.keep_with_next, prev.page, page) {
                diags.push(Diagnostic {
                    code: "L004".to_owned(),
                    severity: Severity::Error,
                    message: format!("heading stranded at bottom of page {}", prev.page),
                    span: Some(block.span),
                    fixes: Vec::new(),
                });
            }
        }

        placed.push(PlacedBlock {
            page,
            rect: BoxRect::from(rect),
            keep_with_next,
            kind,
        });
        cursor_y = rect.y1.saturating_add(gap);
    }

    // Build page-by-page reading readout ("The Document in Words").
    let mut reading = Vec::new();
    for p in 1..=page {
        let mut max_y = bounds.y0;
        let mut parts = Vec::new();
        for b in placed.iter().filter(|b| b.page == p) {
            if b.rect.y1 > max_y {
                max_y = b.rect.y1;
            }
            match &b.kind {
                PlacedKind::Heading { level: 0, text } => parts.push(format!("Title '{text}'")),
                PlacedKind::Heading { level, text } => parts.push(format!("H{level} '{text}'")),
                PlacedKind::Table { rows, cols } => parts.push(format!("Table ({rows}x{cols})")),
                PlacedKind::Figure { id, .. } => {
                    parts.push(format!("Fig '{}'", id.as_deref().unwrap_or("unnamed")));
                }
                PlacedKind::Callout { label, .. } => parts.push(format!("Callout({label})")),
                _ => {}
            }
        }
        let used = max_y.saturating_sub(bounds.y0).max(0);
        let fill_pct = if page_height > 0 {
            let pct = (i64::from(used) * 100) / i64::from(page_height);
            u8::try_from(pct.clamp(0, 100)).unwrap_or(100)
        } else {
            0
        };
        let summary = if parts.is_empty() {
            "prose".to_owned()
        } else {
            parts.join(", ")
        };
        reading.push(ReadingPage {
            page: p,
            fill_percent: fill_pct,
            summary,
        });
    }

    let placed_doc = PlacedDoc {
        title: doc.frontmatter.title.clone(),
        subtitle: doc.frontmatter.subtitle.clone(),
        kit: kit.clone(),
        page_count: page,
        blocks: placed,
    };
    (placed_doc, reading, diags)
}

fn estimate_block(
    block: &Block,
    kit: &KitSpec,
    measure: i32,
    diags: &mut Vec<Diagnostic>,
) -> (i32, bool, PlacedKind) {
    match &block.kind {
        BlockKind::Heading { level, inlines, .. } => {
            let text = flatten_inlines(inlines);
            let h = match level {
                1 => pt_to_sub(24),
                2 => pt_to_sub(19),
                _ => pt_to_sub(16),
            };
            (
                h,
                true,
                PlacedKind::Heading {
                    level: *level,
                    text,
                },
            )
        }
        BlockKind::Paragraph { inlines } => {
            let text = flatten_inlines(inlines);
            let lines = ((text.chars().count() / 74) + 1).max(1);
            let h = i32::try_from(lines)
                .unwrap_or(1)
                .saturating_mul(kit.body_leading_sub);
            (h, false, PlacedKind::Paragraph { text })
        }
        BlockKind::CodeFence { lang, code, .. } => {
            let lines = code.lines().count().max(1);
            let h = i32::try_from(lines)
                .unwrap_or(1)
                .saturating_mul(pt_to_sub(13))
                .saturating_add(pt_to_sub(14));
            (
                h,
                false,
                PlacedKind::Code {
                    lang: lang.clone(),
                    text: code.clone(),
                },
            )
        }
        BlockKind::MathBlock { body, .. } => (
            pt_to_sub(28),
            false,
            PlacedKind::Math { text: body.clone() },
        ),
        BlockKind::Container { kind, children, .. } => {
            let label = format!("{kind:?}");
            let lines = children.len().max(1);
            let h = i32::try_from(lines)
                .unwrap_or(1)
                .saturating_mul(pt_to_sub(22))
                .saturating_add(pt_to_sub(16));
            (
                h,
                false,
                PlacedKind::Callout {
                    label,
                    text: format!("{} child block(s)", children.len()),
                },
            )
        }
        BlockKind::Leaf { id, attrs, .. } => {
            let caption = attrs
                .get("caption")
                .map(|v| format!("{v:?}"))
                .unwrap_or_default();
            (
                pt_to_sub(120),
                false,
                PlacedKind::Figure {
                    id: id.clone(),
                    caption,
                },
            )
        }
        BlockKind::PipeTable { headers, rows, .. } => {
            let ncols = headers.len().max(1);
            let pad = pt_to_sub(5);
            let col_w = measure / i32::try_from(ncols).unwrap_or(1);
            let widths = vec![col_w; ncols];
            let min_w = vec![pt_to_sub(36); ncols];
            if !table_columns_fit(&widths, &min_w, pad, measure) {
                diags.push(Diagnostic {
                    code: "L003".to_owned(),
                    severity: Severity::Error,
                    message: format!(
                        "table with {ncols} columns cannot fit printable measure cleanly"
                    ),
                    span: Some(block.span),
                    fixes: Vec::new(),
                });
            }
            let total_rows = rows.len() + 1;
            let h = i32::try_from(total_rows)
                .unwrap_or(1)
                .saturating_mul(20 * SUB_PER_PT);
            (
                h,
                false,
                PlacedKind::Table {
                    rows: rows.len(),
                    cols: ncols,
                },
            )
        }
        BlockKind::List { ordered, items } => {
            let h = i32::try_from(items.len().max(1))
                .unwrap_or(1)
                .saturating_mul(kit.body_leading_sub);
            (
                h,
                false,
                PlacedKind::List {
                    ordered: *ordered,
                    items: items.len(),
                },
            )
        }
    }
}

fn flatten_inlines(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(t) | Inline::Code(t) | Inline::Math(t) => out.push_str(t),
            Inline::Nbsp => out.push('\u{00A0}'),
            Inline::Strong(v)
            | Inline::Emph(v)
            | Inline::Link { text: v, .. }
            | Inline::RoleSpan { text: v, .. } => out.push_str(&flatten_inlines(v)),
            Inline::CrossRef { id, .. } => out.push_str(id),
            Inline::FootnoteRef { id, .. } => out.push_str(id),
        }
    }
    out
}
