//! Google Slides Object-ID `SlidePatchBundle` encoder (`effects = []`, `#29`).

#![forbid(unsafe_code)]

use frisket_model::patch::SlidePatchBundle;

/// Serialize a verified [`SlidePatchBundle`] into canonical pretty JSON for the `@OnlyCurrentDoc`
/// `SlidesApp` sidebar (`scripts/apps-script/slides-sidebar.gs`).
pub fn encode_slide_patch_bundle(bundle: &SlidePatchBundle) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(bundle)
}
