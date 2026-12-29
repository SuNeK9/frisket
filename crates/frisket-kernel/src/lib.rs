//! Frisket's formally verified kernel (`no_std`, zero dependencies, integer-only).
//!
//! Every length across PDF, Tympan figures, HTML preview, OOXML, and Google Docs is expressed in
//! exact integer sub-units where `1 inch = 92,160` sub-units:
//! - `1 pt` (`1/72 in`) = `1,280` sub-units
//! - `1 CSS px` / `1 Tympan scene unit` (`1/96 in`, `0.75 pt`) = `960` sub-units
//! - `1 OOXML twip` (`1/1440 in`) = `64` sub-units
//! - `1/8 pt` border unit = `160` sub-units

#![no_std]
#![forbid(unsafe_code)]

pub mod sema;
pub mod syntax;
pub mod typeset;

/// Sub-units per inch (`lcm(72, 96, 1440) * 64 = 92,160`).
pub const SUB_PER_INCH: i32 = 92_160;

/// Sub-units per typographic point (`1/72 in`).
pub const SUB_PER_PT: i32 = 1_280;

/// Sub-units per Tympan scene unit or CSS pixel (`1/96 in = 0.75 pt`).
pub const SUB_PER_SCENE: i32 = 960;

/// Sub-units per OOXML twip (`1/1440 in = 1/20 pt`).
pub const SUB_PER_TWIP: i32 = 64;

/// Maximum admitted coordinate magnitude (`2^29`, holding > 5,800 inches without overflow).
pub const COORD_LIMIT: i32 = 536_870_912;

/// Maximum whole points before `pt * SUB_PER_PT` would overflow `i32` (`2_147_483_647 / 1280`).
pub const MAX_PT: i32 = 1_677_721;

/// Maximum scene units before `units * SUB_PER_SCENE` would overflow `i32` (`2_147_483_647 / 960`).
pub const MAX_SCENE: i32 = 2_236_962;

/// Maximum twips before `twips * SUB_PER_TWIP` would overflow `i32` (`2_147_483_647 / 64`).
pub const MAX_TWIP: i32 = 33_554_431;

/// Convert whole typographic points to sub-units (clamped at `±MAX_PT`).
#[must_use]
pub fn pt_to_sub(pt: i32) -> i32 {
    if pt > MAX_PT {
        i32::MAX
    } else if pt < -MAX_PT {
        i32::MIN
    } else {
        pt * SUB_PER_PT
    }
}

/// Convert Tympan scene units (at 1x design scale = 0.75 pt/unit) to sub-units (clamped at `±MAX_SCENE`).
#[must_use]
pub fn scene_to_sub(units: i32) -> i32 {
    if units > MAX_SCENE {
        i32::MAX
    } else if units < -MAX_SCENE {
        i32::MIN
    } else {
        units * SUB_PER_SCENE
    }
}

/// Convert OOXML twips to sub-units (clamped at `±MAX_TWIP`).
#[must_use]
pub fn twip_to_sub(twips: i32) -> i32 {
    if twips > MAX_TWIP {
        i32::MAX
    } else if twips < -MAX_TWIP {
        i32::MIN
    } else {
        twips * SUB_PER_TWIP
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sema::{
        BLOCK_FIGURE, BLOCK_FIGURE_GRID, BLOCK_HEADING, BLOCK_PARAGRAPH, BLOCK_TABLE_CELL,
        containment_ok, heading_levels_valid, heading_step_ok,
    };
    use crate::syntax::{ByteSpan, span_well_formed, spans_ordered};
    use crate::typeset::{
        Rect, figure_parity_ok, pagination_keep_next_ok, rect_in_bounds, rect_ordered,
        table_columns_fit, vertical_gap_ok, widow_orphan_ok,
    };

    #[test]
    fn unit_identities() {
        assert_eq!(pt_to_sub(72), SUB_PER_INCH);
        assert_eq!(scene_to_sub(96), SUB_PER_INCH);
        assert_eq!(twip_to_sub(1440), SUB_PER_INCH);
        // Tympan Inter 14 == 10.5 pt == 13,440 sub-units.
        assert_eq!(scene_to_sub(14), 13_440);
        // Tympan Inter 12 == 9.0 pt == 11,520 sub-units.
        assert_eq!(scene_to_sub(12), pt_to_sub(9));
        // US Letter 6.5" printable column == 468 pt == 624 scene units.
        assert_eq!(pt_to_sub(468), scene_to_sub(624));
    }

    #[test]
    fn syntax_spans() {
        let ok = [
            ByteSpan { lo: 0, hi: 5 },
            ByteSpan { lo: 5, hi: 10 },
            ByteSpan { lo: 12, hi: 20 },
        ];
        assert!(span_well_formed(ok[0], 20));
        assert!(spans_ordered(&ok, 20));
        let overlap = [ByteSpan { lo: 0, hi: 6 }, ByteSpan { lo: 5, hi: 10 }];
        assert!(!spans_ordered(&overlap, 20));
    }

    #[test]
    fn sema_rules() {
        assert!(heading_step_ok(1, 2));
        assert!(!heading_step_ok(1, 3));
        assert!(heading_levels_valid(&[1, 2, 3, 2, 1]));
        assert!(!heading_levels_valid(&[1, 3]));
        assert!(!heading_levels_valid(&[1, 2, 4]));
        assert!(containment_ok(BLOCK_FIGURE_GRID, BLOCK_FIGURE));
        assert!(!containment_ok(BLOCK_FIGURE_GRID, BLOCK_PARAGRAPH));
        assert!(!containment_ok(BLOCK_TABLE_CELL, BLOCK_HEADING));
    }

    #[test]
    fn typeset_rules() {
        let page = Rect {
            x0: pt_to_sub(72),
            y0: pt_to_sub(72),
            x1: pt_to_sub(540),
            y1: pt_to_sub(720),
        };
        let b1 = Rect {
            x0: pt_to_sub(72),
            y0: pt_to_sub(72),
            x1: pt_to_sub(540),
            y1: pt_to_sub(120),
        };
        let b2 = Rect {
            x0: pt_to_sub(72),
            y0: pt_to_sub(132),
            x1: pt_to_sub(540),
            y1: pt_to_sub(200),
        };
        assert!(rect_ordered(page));
        assert!(rect_in_bounds(b1, page));
        assert!(vertical_gap_ok(b1, b2, pt_to_sub(12)));
        assert!(!vertical_gap_ok(b1, b2, pt_to_sub(13)));
        assert!(table_columns_fit(
            &[pt_to_sub(80), pt_to_sub(120), pt_to_sub(268)],
            &[pt_to_sub(60), pt_to_sub(80), pt_to_sub(130)],
            pt_to_sub(6),
            pt_to_sub(468),
        ));
        assert!(pagination_keep_next_ok(true, 1, 1));
        assert!(!pagination_keep_next_ok(true, 1, 2));
        assert!(widow_orphan_ok(2, 2, 2, 2));
        assert!(!widow_orphan_ok(1, 3, 2, 2));
        assert!(figure_parity_ok(624, pt_to_sub(468)));
        assert!(!figure_parity_ok(624, pt_to_sub(467)));
    }
}
