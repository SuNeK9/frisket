//! Fixed-canvas 16:9 slide deck kernel (`no_std`, integer-only, Lean-4 verified, `#26`).
//!
//! Enforces the four non-negotiable slide layout invariants over exact `1/3,657,600 in` (`1/4 EMU`)
//! sub-units:
//! - `L010` ([`slide_slot_fits`]): shaped content fits inside its slot rectangle with zero clipping.
//! - `L011` ([`slide_rects_disjoint`]): sibling slots/cards clear the declared grid gutter.
//! - `L012` ([`slide_type_size_ok`]): back-of-room typography floors (13.5 pt body, 12 pt card/table,
//!   10.5 pt caption/footer).
//! - Optical `2:3` vertical slack conservation ([`optical_slack_top`], [`optical_slack_2_3_ok`]).

use crate::typeset::{Rect, rect_ordered};

/// Minimum body font size on a slide: `13.5 pt` (`13 * 50,800 + 25,400 = 685,800` sub-units).
pub const SLIDE_MIN_BODY_SUB: i32 = 685_800;

/// Minimum card/table font size on a slide: `12.0 pt` (`12 * 50,800 = 609,600` sub-units).
pub const SLIDE_MIN_CARD_SUB: i32 = 609_600;

/// Minimum caption/footer font size on a slide: `10.5 pt` (`10 * 50,800 + 25,400 = 533,400` sub-units).
pub const SLIDE_MIN_CAPTION_SUB: i32 = 533_400;

/// Slide typography role tag: body prose (`>= 13.5 pt`).
pub const SLIDE_TEXT_BODY: u8 = 0;

/// Slide typography role tag: card or table text (`>= 12.0 pt`).
pub const SLIDE_TEXT_CARD: u8 = 1;

/// Slide typography role tag: caption or slide footer (`>= 10.5 pt`).
pub const SLIDE_TEXT_CAPTION: u8 = 2;

/// Maximum admitted gutter magnitude (`<= COORD_LIMIT`).
pub const MAX_GUTTER_SUB: i32 = crate::COORD_LIMIT;

/// True iff shaped content of size `(content_w, content_h)` fits strictly inside an ordered `slot` (`L010`).
#[must_use]
pub fn slide_slot_fits(content_w: i32, content_h: i32, slot: Rect) -> bool {
    if !rect_ordered(slot) {
        return false;
    }
    if content_w < 0 {
        return false;
    }
    if content_h < 0 {
        return false;
    }
    let slot_w = slot.x1 - slot.x0;
    let slot_h = slot.y1 - slot.y0;
    if content_w > slot_w {
        return false;
    }
    content_h <= slot_h
}

/// True iff two ordered slide rectangles `a` and `b` are disjoint by at least `gutter` on X or Y (`L011`).
#[must_use]
pub fn slide_rects_disjoint(a: Rect, b: Rect, gutter: i32) -> bool {
    if !rect_ordered(a) {
        return false;
    }
    if !rect_ordered(b) {
        return false;
    }
    if gutter < 0 {
        return false;
    }
    if gutter > MAX_GUTTER_SUB {
        return false;
    }
    if a.x1 + gutter <= b.x0 {
        return true;
    }
    if b.x1 + gutter <= a.x0 {
        return true;
    }
    if a.y1 + gutter <= b.y0 {
        return true;
    }
    b.y1 + gutter <= a.y0
}

/// True iff a slide text size meets the back-of-room legibility floor for `kind` (`L012`).
#[must_use]
pub fn slide_type_size_ok(kind: u8, size_sub: i32) -> bool {
    if kind == SLIDE_TEXT_BODY {
        size_sub >= SLIDE_MIN_BODY_SUB
    } else if kind == SLIDE_TEXT_CARD {
        size_sub >= SLIDE_MIN_CARD_SUB
    } else if kind == SLIDE_TEXT_CAPTION {
        size_sub >= SLIDE_MIN_CAPTION_SUB
    } else {
        false
    }
}

/// Exact integer `2/5` optical top margin for spare vertical `slack >= 0` (`floor(2 * slack / 5)`).
///
/// Computed via quotient-remainder decomposition `2 * (slack / 5) + (2 * (slack % 5)) / 5` so it
/// never overflows `i32` for any `0 <= slack <= i32::MAX`.
#[must_use]
pub fn optical_slack_top(slack: i32) -> i32 {
    if slack <= 0 {
        return 0;
    }
    let q = slack / 5;
    let r = slack % 5;
    let extra = if r >= 3 { 1 } else { 0 };
    q + q + extra
}

/// True iff `(top, bottom)` is the exact `2:3` optical vertical slack split of `slack >= 0`.
#[must_use]
pub fn optical_slack_2_3_ok(slack: i32, top: i32, bottom: i32) -> bool {
    if slack < 0 {
        return false;
    }
    let want_top = optical_slack_top(slack);
    if top != want_top {
        return false;
    }
    let want_bottom = slack - want_top;
    if bottom != want_bottom {
        return false;
    }
    top <= bottom
}
