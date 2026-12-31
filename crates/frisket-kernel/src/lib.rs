//! Frisket's formally verified kernel (`no_std`, zero dependencies, integer-only).
//!
//! Every length across PDF, Tympan figures, HTML preview, ISO A4 mm, OOXML `.docx`, `.pptx`,
//! Google Docs, and Google Slides is expressed in exact integer sub-units where
//! `1 inch = 3,657,600` sub-units (`= 914,400 EMU`, 4 sub-units to one EMU):
//! - `1 mm` = `144,000` sub-units (exact ISO A4: `210 × 297 mm`)
//! - `1 pt` (`1/72 in`) = `50,800` sub-units
//! - `1 CSS px` / `1 Tympan scene unit` (`1/96 in`, `0.75 pt`) = `38,100` sub-units
//! - `1/8 pt` fine hairline = `6,350` sub-units
//! - `1 OOXML twip` (`1/1440 in`) = `2,540` sub-units
//! - `1 Google Slides / PPTX EMU` (`1/914,400 in`) = `4` sub-units

#![no_std]
#![forbid(unsafe_code)]
#![allow(clippy::manual_range_contains)]

pub mod patch;
pub mod sema;
pub mod slide;
pub mod syntax;
pub mod typeset;

/// Sub-units per inch (`4 * 914,400 EMU = 3,657,600`).
pub const SUB_PER_INCH: i32 = 3_657_600;

/// Sub-units per millimeter (`144,000`, making ISO A4 `210 × 297 mm` exact).
pub const SUB_PER_MM: i32 = 144_000;

/// Sub-units per typographic point (`1/72 in = 50,800`).
pub const SUB_PER_PT: i32 = 50_800;

/// Sub-units per Tympan scene unit or CSS pixel (`1/96 in = 0.75 pt = 38,100`).
pub const SUB_PER_SCENE: i32 = 38_100;

/// Sub-units per OOXML twip (`1/1440 in = 1/20 pt = 2,540`).
pub const SUB_PER_TWIP: i32 = 2_540;

/// Sub-units per Google Slides / PowerPoint DrawingML EMU (`1/914,400 in = 4`).
pub const SUB_PER_EMU: i32 = 4;

/// Maximum admitted per-page/per-slide coordinate magnitude (`2^29 = 536,870,912`, > 146 inches).
pub const COORD_LIMIT: i32 = 536_870_912;

/// Maximum whole points before `pt * SUB_PER_PT` would overflow `i32` (`2_147_483_647 / 50_800`).
pub const MAX_PT: i32 = 42_273;

/// Maximum scene units before `units * SUB_PER_SCENE` would overflow `i32` (`2_147_483_647 / 38_100`).
pub const MAX_SCENE: i32 = 56_364;

/// Maximum twips before `twips * SUB_PER_TWIP` would overflow `i32` (`2_147_483_647 / 2_540`).
pub const MAX_TWIP: i32 = 845_466;

/// Maximum millimeters before `mm * SUB_PER_MM` would overflow `i32` (`2_147_483_647 / 144_000`).
pub const MAX_MM: i32 = 14_913;

/// Maximum EMUs before `emu * SUB_PER_EMU` would overflow `i32` (`2_147_483_647 / 4`).
pub const MAX_EMU: i32 = 536_870_911;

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

/// Convert whole millimeters to sub-units (clamped at `±MAX_MM`).
#[must_use]
pub fn mm_to_sub(mm: i32) -> i32 {
    if mm > MAX_MM {
        i32::MAX
    } else if mm < -MAX_MM {
        i32::MIN
    } else {
        mm * SUB_PER_MM
    }
}

/// Convert Google Slides / DrawingML EMUs to sub-units (clamped at `±MAX_EMU`).
#[must_use]
pub fn emu_to_sub(emu: i32) -> i32 {
    if emu > MAX_EMU {
        i32::MAX
    } else if emu < -MAX_EMU {
        i32::MIN
    } else {
        emu * SUB_PER_EMU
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
        Rect, dpi_ok, figure_aspect_ok, figure_grid_fit_ok, figure_no_upscale_ok, figure_parity_ok,
        figure_slot_fit_ok, line_fits_measure, ooxml_emu_exact_ok, ooxml_twip_ok,
        pagination_keep_next_ok, rect_in_bounds, rect_ordered, table_columns_fit, vertical_gap_ok,
        widow_orphan_ok,
    };

    #[test]
    fn unit_identities() {
        assert_eq!(pt_to_sub(72), SUB_PER_INCH);
        assert_eq!(scene_to_sub(96), SUB_PER_INCH);
        assert_eq!(twip_to_sub(1440), SUB_PER_INCH);
        assert_eq!(emu_to_sub(914_400), SUB_PER_INCH);
        // 254 mm == 10 inches == Google Slides 16:9 width (720 pt == 960 scene units == 9,144,000 EMU).
        assert_eq!(mm_to_sub(254), pt_to_sub(720));
        assert_eq!(pt_to_sub(720), scene_to_sub(960));
        assert_eq!(emu_to_sub(9_144_000), pt_to_sub(720));
        // Tympan Inter 14 == 10.5 pt; Tympan Inter 12 == 9.0 pt.
        assert_eq!(scene_to_sub(14), 10 * SUB_PER_PT + SUB_PER_PT / 2);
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
        assert!(line_fits_measure(pt_to_sub(460), pt_to_sub(468)));
        assert!(dpi_ok(960, i64::from(pt_to_sub(468)), 144));
        assert!(!dpi_ok(600, i64::from(pt_to_sub(450)), 144));
        // 3x Tympan diagram (710x251 scene -> 2130x753 px) placed at exact 1:1 parity (532.5x188.25 pt).
        let dst_w = i64::from(scene_to_sub(710));
        let dst_h = i64::from(scene_to_sub(251));
        assert!(figure_no_upscale_ok(2130, 3, dst_w));
        assert!(!figure_no_upscale_ok(2130, 3, dst_w + 1));
        assert!(figure_aspect_ok(2130, 753, dst_w, dst_h));
        assert!(!figure_aspect_ok(2130, 753, dst_w, dst_h * 2));
        assert!(figure_slot_fit_ok(
            2130,
            753,
            3,
            dst_w,
            dst_h,
            i64::from(pt_to_sub(612)),
            i64::from(pt_to_sub(400)),
        ));
        assert!(ooxml_emu_exact_ok(dst_w, dst_w / 4));
        assert!(!ooxml_emu_exact_ok(dst_w, dst_w / 4 + 1));
        assert!(ooxml_twip_ok(i64::from(pt_to_sub(612)), 612 * 20));
        assert!(!ooxml_twip_ok(i64::from(pt_to_sub(612)), 612 * 20 + 1));
        assert!(figure_grid_fit_ok(
            2,
            i64::from(pt_to_sub(299)),
            i64::from(pt_to_sub(14)),
            i64::from(pt_to_sub(612)),
        ));
        assert!(!figure_grid_fit_ok(
            2,
            i64::from(pt_to_sub(300)),
            i64::from(pt_to_sub(14)),
            i64::from(pt_to_sub(612)),
        ));
    }

    #[test]
    fn slide_rules() {
        use crate::slide::{
            SLIDE_TEXT_BODY, SLIDE_TEXT_CAPTION, SLIDE_TEXT_CARD, optical_slack_2_3_ok,
            optical_slack_top, slide_rects_disjoint, slide_slot_fits, slide_type_size_ok,
        };
        let s1 = Rect {
            x0: pt_to_sub(36),
            y0: pt_to_sub(90),
            x1: pt_to_sub(348),
            y1: pt_to_sub(360),
        };
        let s2 = Rect {
            x0: pt_to_sub(372),
            y0: pt_to_sub(90),
            x1: pt_to_sub(684),
            y1: pt_to_sub(360),
        };
        assert!(slide_slot_fits(pt_to_sub(300), pt_to_sub(240), s1));
        assert!(!slide_slot_fits(pt_to_sub(300), pt_to_sub(280), s1));
        assert!(slide_rects_disjoint(s1, s2, pt_to_sub(24)));
        assert!(!slide_rects_disjoint(s1, s2, pt_to_sub(25)));
        assert!(slide_type_size_ok(SLIDE_TEXT_BODY, pt_to_sub(14)));
        assert!(!slide_type_size_ok(SLIDE_TEXT_BODY, pt_to_sub(12)));
        assert!(slide_type_size_ok(SLIDE_TEXT_CARD, pt_to_sub(12)));
        assert!(slide_type_size_ok(SLIDE_TEXT_CAPTION, pt_to_sub(11)));
        let top = optical_slack_top(pt_to_sub(50));
        assert_eq!(top, pt_to_sub(20));
        assert!(optical_slack_2_3_ok(pt_to_sub(50), top, pt_to_sub(30)));
        assert!(!optical_slack_2_3_ok(
            pt_to_sub(50),
            pt_to_sub(25),
            pt_to_sub(25)
        ));
    }

    #[test]
    fn patch_rules() {
        use crate::patch::{
            MAX_CHUNK_BYTES, chunk_window_ok, comment_anchor_survives, descending_hunks_disjoint,
            image_body_slot_safe, image_table_cell_slot_safe, patch_length_delta_ok,
            protected_boundary_safe, slide_object_patch_safe, styled_span_in_insert_ok,
            utf16_delete_safe,
        };
        assert!(utf16_delete_safe(0, 5, 10));
        assert!(!utf16_delete_safe(0, 10, 10));
        assert!(comment_anchor_survives(0, 4, 3, 8));
        assert!(!comment_anchor_survives(0, 10, 3, 8));
        assert!(patch_length_delta_ok(100, 10, 25, 115));
        assert!(!patch_length_delta_ok(100, 10, 25, 114));
        assert!(slide_object_patch_safe(true, true, true, true, false));
        assert!(!slide_object_patch_safe(true, true, true, true, true));
        assert!(descending_hunks_disjoint(20, 30, 5, 15, 40));
        assert!(!descending_hunks_disjoint(10, 20, 15, 25, 40));
        assert!(protected_boundary_safe(2, 6, 6, 10));
        assert!(!protected_boundary_safe(2, 7, 6, 10));
        assert!(styled_span_in_insert_ok(10, 20, 12, 30));
        assert!(!styled_span_in_insert_ok(10, 20, 12, 31));
        assert!(image_body_slot_safe(2, 5, true, 468, 220));
        assert!(!image_body_slot_safe(5, 5, true, 468, 220));
        assert!(!image_body_slot_safe(2, 5, false, 468, 220));
        assert!(image_table_cell_slot_safe(
            3, 6, true, 0, 1, 1, 2, 0, 1, true, 220, 140
        ));
        assert!(!image_table_cell_slot_safe(
            3, 6, false, 0, 1, 1, 2, 0, 1, true, 220, 140
        ));
        assert!(!image_table_cell_slot_safe(
            3, 6, true, 1, 1, 0, 2, 0, 1, true, 220, 140
        ));
        assert!(chunk_window_ok(0, 786_432, 2_000_000, MAX_CHUNK_BYTES));
        assert!(!chunk_window_ok(
            1_500_000,
            786_432,
            2_000_000,
            MAX_CHUNK_BYTES
        ));
    }
}
