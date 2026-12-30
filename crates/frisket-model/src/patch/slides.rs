//! Persisted Google Slides snapshot and Object-ID patch wire contracts (`v1` and `v2`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{EncodedBlob, default_true};

/// Schema identifier for `v1` Google Slides Object-ID patch bundles (`#29`).
pub const SLIDE_PATCH_SCHEMA: &str = "frisket.slide-patch/v1";

/// Schema identifier for `v2` Google Slides Object-ID patch bundles (rich runs, strict, chunked blobs).
pub const SLIDE_PATCH_SCHEMA_V2: &str = "frisket.slide-patch/v2";

/// Schema identifier for `v1` live Google Slides snapshots.
pub const SLIDE_SNAPSHOT_SCHEMA: &str = "frisket.slide-snapshot/v1";

/// Schema identifier for `v2` live Google Slides snapshots exported by `slides-sidebar.gs`.
pub const SLIDE_SNAPSHOT_SCHEMA_V2: &str = "frisket.slide-snapshot/v2";

/// One live table cell captured in a Google Slides snapshot.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LiveSlideCell {
    pub row: u32,
    pub col: u32,
    pub text: String,
}

/// One live page element inside a Google Slides snapshot.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LiveSlideElement {
    pub object_id: String,
    pub slide_id: String,
    pub kind: String,
    pub text: Option<String>,
    pub has_unresolved_comment: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frisket_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blob_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cols: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub table_cells: Vec<LiveSlideCell>,
}

/// Live Google Slides presentation snapshot (`v1` or `v2`) used as diff base for Object-ID sync.
#[tauten::persisted]
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LiveSlideSnapshot {
    pub schema: String,
    pub presentation_id: String,
    pub revision_id: String,
    pub slide_ids: Vec<String>,
    pub elements: Vec<LiveSlideElement>,
}

/// Legacy `v1` atomic Object-ID patch operation kept for backward compatibility.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
pub enum SlidePatchOp {
    UpdateShapeText {
        slide_id: String,
        object_id: String,
        text: String,
    },
    ReplaceImageBlob {
        slide_id: String,
        object_id: String,
        mime: String,
        base64: String,
    },
    UpdateNotes {
        slide_id: String,
        notes: String,
    },
    UpdateTableCell {
        slide_id: String,
        object_id: String,
        row: usize,
        col: usize,
        text: String,
    },
}

/// Explicit per-run text style for rich Google Slides updates.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SlideRunStyle {
    pub start: u32,
    pub end: u32,
    pub font_family: String,
    pub font_size_pt_x10: u32,
    pub bold: bool,
    pub italic: bool,
    pub fg_hex: String,
}

/// Content-addressed in-place Google Slides image replacement (`image.replace(blob)`).
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SlideImageOp {
    pub slide_id: String,
    pub object_id: String,
    pub frisket_key: String,
    pub blob_sha256: String,
    pub alt_title: String,
    pub alt_desc: String,
    pub unchanged: bool,
}

/// `v2` Google Slides patch op (`<= 6` variants, respecting Tauten `max_enum_variants = 12`).
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
pub enum SlidePatchOpV2 {
    UpdateShapeRichText {
        slide_id: String,
        object_id: String,
        text: String,
        #[serde(default)]
        runs: Vec<SlideRunStyle>,
    },
    UpdateTableCellRichText {
        slide_id: String,
        object_id: String,
        row: u32,
        col: u32,
        text: String,
        #[serde(default)]
        runs: Vec<SlideRunStyle>,
    },
    UpdateNotes {
        slide_id: String,
        notes: String,
    },
    CreateSlide {
        slide_id: String,
        insertion_index: u32,
    },
    DeleteSlide {
        slide_id: String,
    },
    ReorderSlides {
        slide_ids: Vec<String>,
    },
}

/// Verified Google Slides patch bundle (`v1` or `v2`) emitted by `frisket-export-gslides`.
#[tauten::persisted]
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SlidePatchBundle {
    pub schema: String,
    pub presentation_id: String,
    pub base_revision_id: String,
    #[serde(default = "default_true")]
    pub strict: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ops: Vec<SlidePatchOp>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub v2_ops: Vec<SlidePatchOpV2>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub image_ops: Vec<SlideImageOp>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub blobs: BTreeMap<String, EncodedBlob>,
}
