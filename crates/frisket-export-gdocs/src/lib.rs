//! Google Docs `PatchBundle` emitter for `@OnlyCurrentDoc` hybrid Apps Script execution.

#![forbid(unsafe_code)]

use frisket_model::patch::PatchBundle;

/// Serialize a verified [`PatchBundle`] into canonical pretty JSON for the Apps Script sidebar.
pub fn encode_patch_bundle(bundle: &PatchBundle) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(bundle)
}

/// Canonical Google Docs API `batchUpdate` request switching a document to native `PAGELESS` mode.
#[must_use]
pub fn pageless_document_style_json() -> &'static str {
    "{\"requests\":[{\"updateDocumentStyle\":{\"documentStyle\":{\"documentFormat\":{\"documentMode\":\"PAGELESS\"}},\"fields\":\"documentFormat\"}}]}"
}
