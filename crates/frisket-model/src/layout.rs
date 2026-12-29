//! Kit specifications and placed-page layout contracts (in exact `1/1280 pt` sub-units).

use crate::span::BoxRect;
use serde::{Deserialize, Serialize};

/// Resolved dual-target kit metrics (all sizes in exact sub-units, `1 pt = 1,280`).
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct KitSpec {
    pub name: String,
    pub body_font: String,
    pub heading_font: String,
    pub mono_font: String,
    pub math_font: String,
    pub body_size_sub: i32,
    pub body_leading_sub: i32,
    pub h1_size_sub: i32,
    pub h2_size_sub: i32,
    pub h3_size_sub: i32,
    pub page_width_sub: i32,
    pub page_height_sub: i32,
    pub margin_x_sub: i32,
    pub margin_y_sub: i32,
    pub accent_hex: String,
    pub ink_hex: String,
    pub muted_hex: String,
    pub surface_hex: String,
    pub rule_hex: String,
}

impl KitSpec {
    /// Printable content box inside page margins.
    #[must_use]
    pub fn content_rect(&self) -> BoxRect {
        BoxRect {
            x0: self.margin_x_sub,
            y0: self.margin_y_sub,
            x1: self.page_width_sub.saturating_sub(self.margin_x_sub),
            y1: self.page_height_sub.saturating_sub(self.margin_y_sub),
        }
    }
}

/// Kind of placed block on a page.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PlacedKind {
    Heading { level: u8, text: String },
    Paragraph { text: String },
    Code { lang: Option<String>, text: String },
    Math { text: String },
    Callout { label: String, text: String },
    Table { rows: usize, cols: usize },
    Figure { id: Option<String>, caption: String },
    List { ordered: bool, items: usize },
    Divider,
}

/// A single kernel-checked block placed on a specific page.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PlacedBlock {
    pub page: u32,
    pub rect: BoxRect,
    pub keep_with_next: bool,
    pub kind: PlacedKind,
}

/// A finished, kernel-validated placed document ready for export backends.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PlacedDoc {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub kit: KitSpec,
    pub page_count: u32,
    pub blocks: Vec<PlacedBlock>,
}
