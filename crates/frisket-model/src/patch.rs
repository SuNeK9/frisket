//! Persisted wire contracts for live Google Docs reconciliation and comment-safe patching.

use serde::{Deserialize, Serialize};

/// Schema identifier for Google Docs patch bundles consumed by `@OnlyCurrentDoc` Apps Script.
pub const PATCH_SCHEMA: &str = "frisket.patch/v1";

/// Schema identifier for live snapshots exported from read-only Drive MCP or Apps Script.
pub const SNAPSHOT_SCHEMA: &str = "frisket.snapshot/v1";

/// An anchored reviewer comment on a live Google Doc.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LiveComment {
    pub id: String,
    pub author: String,
    pub quoted_text: String,
    pub content: String,
    pub resolved: bool,
}

/// Live Google Doc snapshot used as the diff base for comment-safe updates.
#[tauten::persisted]
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LiveSnapshot {
    pub schema: String,
    pub document_id: String,
    pub revision_id: String,
    pub tab_id: Option<String>,
    pub plain_text: String,
    pub comments: Vec<LiveComment>,
}

/// Atomic UTF-16 or blob patch operation inside a `PatchBundle`.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
pub enum PatchOp {
    DeleteUtf16Range {
        start: u32,
        end: u32,
    },
    InsertUtf16Text {
        index: u32,
        text: String,
    },
    InsertImageBlob {
        paragraph_index: u32,
        mime: String,
        width_pt: i32,
        base64: String,
    },
}

/// Verified patch bundle emitted by `frisket-export-gdocs`.
#[tauten::persisted]
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct PatchBundle {
    pub schema: String,
    pub document_id: String,
    pub base_revision_id: String,
    pub tab_id: Option<String>,
    pub ops: Vec<PatchOp>,
}

/// Schema identifier for Google Slides Object-ID patch bundles (`#29`).
pub const SLIDE_PATCH_SCHEMA: &str = "frisket.slide-patch/v1";

/// Schema identifier for live Google Slides snapshots.
pub const SLIDE_SNAPSHOT_SCHEMA: &str = "frisket.slide-snapshot/v1";

/// One live page element inside a Google Slides snapshot.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LiveSlideElement {
    pub object_id: String,
    pub slide_id: String,
    pub kind: String,
    pub text: Option<String>,
    pub has_unresolved_comment: bool,
}

/// Live Google Slides presentation snapshot used as diff base for Object-ID reconciliation.
#[tauten::persisted]
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct LiveSlideSnapshot {
    pub schema: String,
    pub presentation_id: String,
    pub revision_id: String,
    pub slide_ids: Vec<String>,
    pub elements: Vec<LiveSlideElement>,
}

/// Atomic Object-ID patch operation for `@OnlyCurrentDoc` `SlidesApp` execution.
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

/// Verified Google Slides patch bundle emitted by `frisket-export-gslides`.
#[tauten::persisted]
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SlidePatchBundle {
    pub schema: String,
    pub presentation_id: String,
    pub base_revision_id: String,
    pub ops: Vec<SlidePatchOp>,
}
