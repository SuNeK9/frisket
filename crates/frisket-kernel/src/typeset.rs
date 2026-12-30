//! Finished-page geometry, table column fit, pagination, and figure parity predicates.
//!
//! All coordinates and dimensions are exact integer sub-units (`1 pt = 1,280`, `1 scene unit = 960`).

use crate::{COORD_LIMIT, MAX_SCENE, SUB_PER_SCENE};

/// An axis-aligned half-open rectangle `[x0, x1) x [y0, y1)` in sub-units.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rect {
    /// Left edge.
    pub x0: i32,
    /// Top edge.
    pub y0: i32,
    /// Right edge (`>= x0`).
    pub x1: i32,
    /// Bottom edge (`>= y0`).
    pub y1: i32,
}

/// Whether a coordinate is within `[-COORD_LIMIT, COORD_LIMIT]`.
#[must_use]
pub fn coord_in_range(v: i32) -> bool {
    let above = v >= -COORD_LIMIT;
    let below = v <= COORD_LIMIT;
    above && below
}

/// Whether a rectangle has ordered sides and coordinates within `COORD_LIMIT`.
#[must_use]
pub fn rect_ordered(r: Rect) -> bool {
    coord_in_range(r.x0)
        && coord_in_range(r.y0)
        && coord_in_range(r.x1)
        && coord_in_range(r.y1)
        && r.x0 <= r.x1
        && r.y0 <= r.y1
}

/// Whether rectangle `inner` is ordered and contained inside printable `bounds`.
#[must_use]
pub fn rect_in_bounds(inner: Rect, bounds: Rect) -> bool {
    rect_ordered(inner)
        && rect_ordered(bounds)
        && inner.x0 >= bounds.x0
        && inner.y0 >= bounds.y0
        && inner.x1 <= bounds.x1
        && inner.y1 <= bounds.y1
}

/// Whether two vertical flow blocks on the same page are disjoint with at least `min_gap`.
#[must_use]
pub fn vertical_gap_ok(prev: Rect, next: Rect, min_gap: i32) -> bool {
    if !rect_ordered(prev) || !rect_ordered(next) || min_gap < 0 {
        return false;
    }
    prev.y1.saturating_add(min_gap) <= next.y0
}

/// Whether solved table column widths tile within `measure` and every column satisfies
/// `widths[i] >= min_widths[i] + 2 * pad`.
#[must_use]
pub fn table_columns_fit(widths: &[i32], min_widths: &[i32], pad: i32, measure: i32) -> bool {
    if widths.len() != min_widths.len() || widths.is_empty() || pad < 0 || measure <= 0 {
        return false;
    }
    let two_pad = pad.saturating_add(pad);
    let mut total: i32 = 0;
    let mut i: usize = 0;
    while i < widths.len() {
        let w = widths[i];
        let min_w = min_widths[i];
        if w <= 0 || min_w < 0 {
            return false;
        }
        let req = min_w.saturating_add(two_pad);
        if w < req {
            return false;
        }
        total = total.saturating_add(w);
        if total > measure {
            return false;
        }
        i += 1;
    }
    total <= measure
}

/// Whether a transition between consecutive placed blocks obeys `keep_with_next`.
#[must_use]
pub fn pagination_keep_next_ok(prev_keep_next: bool, prev_page: u32, next_page: u32) -> bool {
    if next_page < prev_page {
        return false;
    }
    if prev_keep_next {
        return prev_page == next_page;
    }
    true
}

/// Whether a split paragraph across a page break satisfies widow and orphan line minimums.
#[must_use]
pub fn widow_orphan_ok(first_lines: u32, rest_lines: u32, orphan_min: u32, widow_min: u32) -> bool {
    first_lines >= orphan_min && rest_lines >= widow_min
}

/// Whether a Tympan figure of `scene_w` scene units is placed at exact `0.75 pt/unit` parity
/// (`placed_w == scene_w * SUB_PER_SCENE`, neither silently shrunk nor upscaled).
#[must_use]
pub fn figure_parity_ok(scene_w: i32, placed_w: i32) -> bool {
    if scene_w <= 0 || scene_w > MAX_SCENE || placed_w <= 0 {
        return false;
    }
    scene_w * SUB_PER_SCENE == placed_w
}

/// Whether a shaped line of width `line_w` clears the printable `measure` (zero overfull lines).
#[must_use]
pub fn line_fits_measure(line_w: i32, measure: i32) -> bool {
    if line_w < 0 || measure <= 0 {
        return false;
    }
    line_w <= measure
}

/// Maximum admitted raster pixel dimension (`65,536 px`) for overflow-free DPI arithmetic.
pub const MAX_ASSET_PX: i64 = 65_536;
/// Maximum admitted target DPI (`2,400 DPI`).
pub const MAX_DPI: i64 = 2_400;
/// Sub-units per inch in `i64` (`3,657,600` = `4 * 914,400 EMU`).
pub const SUB_PER_INCH_I64: i64 = 3_657_600;
/// Sub-units per Tympan scene unit / CSS px in `i64` (`38,100`).
pub const SUB_PER_SCENE_I64: i64 = 38_100;
/// Maximum admitted raster supersampling factor (`8x`).
pub const MAX_RASTER_SCALE: i64 = 8;
/// Maximum admitted placed width in `i64` (`COORD_LIMIT = 2^29`).
pub const MAX_PLACED_I64: i64 = 536_870_912;

/// Exact integer DPI check: whether a raster asset of `px_w` pixels placed at `placed_w_sub`
/// sub-units achieves at least `min_dpi` (`px_w * 3_657_600 >= min_dpi * placed_w_sub`).
#[must_use]
pub fn dpi_ok(px_w: i64, placed_w_sub: i64, min_dpi: i64) -> bool {
    if px_w <= 0 {
        return false;
    }
    if px_w > MAX_ASSET_PX {
        return false;
    }
    if placed_w_sub <= 0 {
        return false;
    }
    if placed_w_sub > MAX_PLACED_I64 {
        return false;
    }
    if min_dpi <= 0 {
        return false;
    }
    if min_dpi > MAX_DPI {
        return false;
    }
    px_w * SUB_PER_INCH_I64 >= min_dpi * placed_w_sub
}

/// No-upscale / no-blur law: whether a rasterized figure of `px_w` pixels rendered at `scale`
/// (e.g. `3x` for Tympan) placed at `placed_w_sub` sub-units never exceeds its exact `1:1`
/// design width (`placed_w_sub * scale <= px_w * SUB_PER_SCENE_I64`).
#[must_use]
pub fn figure_no_upscale_ok(px_w: i64, scale: i64, placed_w_sub: i64) -> bool {
    if px_w <= 0 || px_w > MAX_ASSET_PX {
        return false;
    }
    if scale <= 0 || scale > MAX_RASTER_SCALE {
        return false;
    }
    if placed_w_sub <= 0 || placed_w_sub > MAX_PLACED_I64 {
        return false;
    }
    placed_w_sub * scale <= px_w * SUB_PER_SCENE_I64
}

/// Zero-stretch aspect-preservation law: whether a placed figure `(dst_w, dst_h)` preserves
/// source `(src_w, src_h)` aspect ratio within `< 1` sub-unit rounding tolerance
/// (`|src_w * dst_h - src_h * dst_w| <= max(src_w, src_h)`).
#[must_use]
pub fn figure_aspect_ok(src_w: i64, src_h: i64, dst_w: i64, dst_h: i64) -> bool {
    if src_w <= 0 || src_w > MAX_ASSET_PX || src_h <= 0 || src_h > MAX_ASSET_PX {
        return false;
    }
    if dst_w <= 0 || dst_w > MAX_PLACED_I64 || dst_h <= 0 || dst_h > MAX_PLACED_I64 {
        return false;
    }
    let lhs = src_w * dst_h;
    let rhs = src_h * dst_w;
    let diff = if lhs >= rhs { lhs - rhs } else { rhs - lhs };
    let tol = if src_w >= src_h { src_w } else { src_h };
    diff <= tol
}

/// Combined figure slot certification: fits within `(max_w, max_h)`, never upscales past `1:1`
/// Tympan parity, preserves exact aspect ratio, and meets the `>= 144 DPI` sharpness floor.
#[must_use]
pub fn figure_slot_fit_ok(
    src_w: i64,
    src_h: i64,
    scale: i64,
    dst_w: i64,
    dst_h: i64,
    max_w: i64,
    max_h: i64,
) -> bool {
    if max_w <= 0 || max_w > MAX_PLACED_I64 || max_h <= 0 || max_h > MAX_PLACED_I64 {
        return false;
    }
    if dst_w > max_w || dst_h > max_h {
        return false;
    }
    figure_no_upscale_ok(src_w, scale, dst_w)
        && figure_aspect_ok(src_w, src_h, dst_w, dst_h)
        && dpi_ok(src_w, dst_w, 144)
}

/// Exact integer OOXML DrawingML EMU law: `emu * 4 == sub` for positive admissible `sub`.
#[must_use]
pub fn ooxml_emu_exact_ok(sub: i64, emu: i64) -> bool {
    if sub <= 0 || sub > MAX_PLACED_I64 {
        return false;
    }
    if emu <= 0 || emu > MAX_PLACED_I64 {
        return false;
    }
    emu * 4 == sub
}

/// Nearest-twip WordprocessingML conversion law: `|sub - twip * 2540| <= 1270` (`<= 0.5 twip`).
#[must_use]
pub fn ooxml_twip_ok(sub: i64, twip: i64) -> bool {
    if sub < 0 {
        return false;
    }
    if sub > MAX_PLACED_I64 {
        return false;
    }
    if twip < 0 {
        return false;
    }
    if twip > 220_000 {
        return false;
    }
    let prod = twip * 2_540;
    let diff = if sub >= prod { sub - prod } else { prod - sub };
    diff <= 1_270
}

/// Side-by-side `::: figure-grid` tiling law: certifies `2..=4` equal-width subfigure cells
/// separated by `gutter` fit inside printable `measure` without overflow or overlap.
#[must_use]
pub fn figure_grid_fit_ok(count: i64, cell_w: i64, gutter: i64, measure: i64) -> bool {
    if count < 2 {
        return false;
    }
    if count > 4 {
        return false;
    }
    if cell_w <= 0 {
        return false;
    }
    if cell_w > MAX_PLACED_I64 {
        return false;
    }
    if gutter < 0 {
        return false;
    }
    if gutter > MAX_PLACED_I64 {
        return false;
    }
    if measure <= 0 {
        return false;
    }
    if measure > MAX_PLACED_I64 {
        return false;
    }
    let total_cells = count * cell_w;
    let total_gutters = (count - 1) * gutter;
    total_cells + total_gutters <= measure
}
