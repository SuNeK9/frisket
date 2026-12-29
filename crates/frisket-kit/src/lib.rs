//! Dual-target editorial kits sharing exact integer sub-units with Tympan.

#![forbid(unsafe_code)]

use frisket_kernel::{SUB_PER_PT, pt_to_sub};
use frisket_model::ast::PageSize;
use frisket_model::diag::{Diagnostic, Severity};
use frisket_model::layout::KitSpec;

/// Fonts verified to exist natively in Google Docs (`WeightedFontFamily`) and as OFL `.ttf`s.
pub const GOOGLE_DOCS_NATIVE_FONTS: &[&str] = &[
    "Inter",
    "JetBrains Mono",
    "Source Serif 4",
    "IBM Plex Sans",
    "IBM Plex Mono",
    "Newsreader",
    "Plus Jakarta Sans",
    "Noto Sans Math",
];

/// Resolve a built-in kit (`frisket` or `editorial`) calibrated to `page`.
#[must_use]
pub fn resolve_kit(name: &str, page: PageSize) -> (KitSpec, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    let (page_w, page_h) = match page {
        PageSize::Letter => (pt_to_sub(612), pt_to_sub(792)), // 8.5 x 11 in
        PageSize::A4 => (762_048, 1_077_632),                 // 210 x 297 mm
        PageSize::Wide => (pt_to_sub(984), pt_to_sub(792)),   // 1120 scene units + margins
    };

    let spec = match name {
        "editorial" => KitSpec {
            name: "editorial".to_owned(),
            body_font: "Source Serif 4".to_owned(),
            heading_font: "Inter".to_owned(),
            mono_font: "JetBrains Mono".to_owned(),
            math_font: "Noto Sans Math".to_owned(),
            body_size_sub: 10 * SUB_PER_PT + SUB_PER_PT / 2, // 10.5 pt
            body_leading_sub: 15 * SUB_PER_PT + SUB_PER_PT / 2, // 15.5 pt
            h1_size_sub: pt_to_sub(15),
            h2_size_sub: 12 * SUB_PER_PT + SUB_PER_PT / 2,
            h3_size_sub: 10 * SUB_PER_PT + SUB_PER_PT / 2,
            page_width_sub: page_w,
            page_height_sub: page_h,
            margin_x_sub: pt_to_sub(85),
            margin_y_sub: pt_to_sub(72),
            accent_hex: "#0B6EF3".to_owned(),
            ink_hex: "#181B22".to_owned(),
            muted_hex: "#586070".to_owned(),
            surface_hex: "#F7F8FA".to_owned(),
            rule_hex: "#E3E6EE".to_owned(),
        },
        "frisket" => KitSpec {
            name: "frisket".to_owned(),
            body_font: "Inter".to_owned(),
            heading_font: "Inter".to_owned(),
            mono_font: "JetBrains Mono".to_owned(),
            math_font: "Noto Sans Math".to_owned(),
            body_size_sub: 10 * SUB_PER_PT + SUB_PER_PT / 2, // 10.5 pt == Tympan Inter 14
            body_leading_sub: 15 * SUB_PER_PT + SUB_PER_PT / 2, // 15.5 pt
            h1_size_sub: pt_to_sub(15),
            h2_size_sub: 12 * SUB_PER_PT + SUB_PER_PT / 2,
            h3_size_sub: 10 * SUB_PER_PT + SUB_PER_PT / 2,
            page_width_sub: page_w,
            page_height_sub: page_h,
            margin_x_sub: pt_to_sub(72), // 1.0 in -> 468 pt == 624 Tympan units on Letter
            margin_y_sub: pt_to_sub(72),
            accent_hex: "#0B6EF3".to_owned(),
            ink_hex: "#181B22".to_owned(),
            muted_hex: "#586070".to_owned(),
            surface_hex: "#F7F8FA".to_owned(),
            rule_hex: "#E3E6EE".to_owned(),
        },
        other => {
            diags.push(Diagnostic {
                code: "K003".to_owned(),
                severity: Severity::Error,
                message: format!(
                    "unknown kit `{other}`; built-in kits are `frisket` and `editorial`"
                ),
                span: None,
                fixes: Vec::new(),
            });
            return (resolve_kit("frisket", page).0, diags);
        }
    };

    for font in [
        &spec.body_font,
        &spec.heading_font,
        &spec.mono_font,
        &spec.math_font,
    ] {
        if !GOOGLE_DOCS_NATIVE_FONTS.contains(&font.as_str()) {
            diags.push(Diagnostic {
                code: "K001".to_owned(),
                severity: Severity::Error,
                message: format!("font `{font}` is not in the Google-Docs-native registry"),
                span: None,
                fixes: Vec::new(),
            });
        }
    }

    (spec, diags)
}
