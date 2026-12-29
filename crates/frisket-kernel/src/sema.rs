//! Static semantic predicates: heading step discipline and regular-tree block containment.

/// Top-level document root.
pub const BLOCK_DOCUMENT: u8 = 0;
/// Section heading (`#`, `##`, `###`).
pub const BLOCK_HEADING: u8 = 1;
/// Prose paragraph.
pub const BLOCK_PARAGRAPH: u8 = 2;
/// Callout / theorem / decision / proof container.
pub const BLOCK_CALLOUT: u8 = 3;
/// Figure or raster asset leaf.
pub const BLOCK_FIGURE: u8 = 4;
/// Side-by-side figure grid container.
pub const BLOCK_FIGURE_GRID: u8 = 5;
/// Table cell container.
pub const BLOCK_TABLE_CELL: u8 = 6;
/// Code or math block.
pub const BLOCK_CODE_OR_MATH: u8 = 7;
/// List block.
pub const BLOCK_LIST: u8 = 8;

/// Maximum permitted heading depth (`###`).
pub const MAX_HEADING_LEVEL: u8 = 3;

/// Whether a transition from `prev` heading level (`0` = none yet) to `next` obeys
/// Frisket's heading discipline (`1 <= next <= 3` and `next <= prev + 1`).
#[must_use]
pub fn heading_step_ok(prev: u8, next: u8) -> bool {
    let below_min = next < 1;
    let above_max = next > MAX_HEADING_LEVEL;
    if below_min || above_max {
        return false;
    }
    if prev == 0 {
        return next == 1;
    }
    next <= prev.saturating_add(1)
}

/// Whether an entire sequence of document heading levels obeys heading-step discipline.
#[must_use]
pub fn heading_levels_valid(levels: &[u8]) -> bool {
    let mut i: usize = 0;
    let mut prev: u8 = 0;
    while i < levels.len() {
        let lvl = levels[i];
        if !heading_step_ok(prev, lvl) {
            return false;
        }
        prev = lvl;
        i += 1;
    }
    true
}

/// Regular-tree containment law: whether a child block role may appear inside `parent`.
#[must_use]
pub fn containment_ok(parent: u8, child: u8) -> bool {
    if parent == BLOCK_DOCUMENT {
        return child != BLOCK_DOCUMENT && child != BLOCK_TABLE_CELL;
    }
    if parent == BLOCK_FIGURE_GRID {
        return child == BLOCK_FIGURE;
    }
    if parent == BLOCK_CALLOUT {
        return child == BLOCK_PARAGRAPH
            || child == BLOCK_LIST
            || child == BLOCK_CODE_OR_MATH
            || child == BLOCK_FIGURE;
    }
    if parent == BLOCK_TABLE_CELL {
        return child == BLOCK_PARAGRAPH || child == BLOCK_LIST || child == BLOCK_CODE_OR_MATH;
    }
    false
}
