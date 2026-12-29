//! Raster PNG asset inspection: dimensions, perimeter-luminance hairline detection, and DPI check.

use frisket_kernel::SUB_PER_SCENE;
use frisket_kernel::typeset::{dpi_ok, figure_aspect_ok, figure_no_upscale_ok, figure_slot_fit_ok};
use frisket_model::diag::{Diagnostic, Severity};
use frisket_model::layout::FigureFrame;
use frisket_model::span::Span;

/// Decoded PNG asset metrics.
#[derive(Clone, Copy, Debug)]
pub struct PngMetrics {
    pub width_px: u32,
    pub height_px: u32,
    pub border_luminance: f64,
    pub needs_hairline: bool,
}

/// Inspect PNG bytes purely in memory (zero I/O): decode dimensions and average relative
/// luminance of the outer 2-pixel border ring. Light screenshots (`|1.0 - L| < 0.08`) trigger
/// automatic `FigureFrame::Hairline` so white screenshots never float naked on white paper.
#[must_use]
pub fn inspect_png(bytes: &[u8]) -> Option<PngMetrics> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let w = info.width as usize;
    let h = info.height as usize;
    if w == 0 || h == 0 {
        return None;
    }
    let stride = info.line_size;
    let bpp = match info.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => 1,
    };

    let mut lum_sum = 0.0_f64;
    let mut count = 0u64;
    for y in 0..h {
        let on_y_edge = y < 2 || y + 2 >= h;
        for x in 0..w {
            if !on_y_edge && x >= 2 && x + 2 < w {
                continue;
            }
            let off = y * stride + x * bpp;
            if off + bpp > buf.len() {
                continue;
            }
            let (r, g, b) = match info.color_type {
                png::ColorType::Grayscale | png::ColorType::GrayscaleAlpha => {
                    let v = buf[off];
                    (v, v, v)
                }
                png::ColorType::Rgb | png::ColorType::Rgba => {
                    (buf[off], buf[off + 1], buf[off + 2])
                }
                png::ColorType::Indexed => (buf[off], buf[off], buf[off]),
            };
            lum_sum += pixel_luminance(r, g, b);
            count += 1;
        }
    }
    let border_luminance = if count > 0 {
        lum_sum / (count as f64)
    } else {
        0.0
    };
    let needs_hairline = (1.0 - border_luminance).abs() < 0.08;
    Some(PngMetrics {
        width_px: info.width,
        height_px: info.height,
        border_luminance,
        needs_hairline,
    })
}

/// Compute placed dimensions `(width_sub, height_sub, frame)` for a PNG asset and verify the
/// Lean-4 proved `figure_no_upscale_ok`, `figure_aspect_ok`, and `>= 144 DPI` (`F002`) laws.
#[must_use]
pub fn place_png_asset(
    metrics: PngMetrics,
    scale: i32,
    requested_frame: Option<&str>,
    measure_sub: i32,
    span: Option<Span>,
    diags: &mut Vec<Diagnostic>,
) -> (i32, i32, FigureFrame) {
    place_png_in_slot(
        metrics,
        scale,
        requested_frame,
        measure_sub,
        i32::MAX / 4,
        span,
        diags,
    )
}

/// Compute aspect-preserving, no-upscale contain-fit dimensions `(width_sub, height_sub, frame)`
/// inside a `(max_w_sub, max_h_sub)` container, certified by `frisket-kernel::typeset::figure_slot_fit_ok`.
#[must_use]
pub fn place_png_in_slot(
    metrics: PngMetrics,
    scale: i32,
    requested_frame: Option<&str>,
    max_w_sub: i32,
    max_h_sub: i32,
    span: Option<Span>,
    diags: &mut Vec<Diagnostic>,
) -> (i32, i32, FigureFrame) {
    let eff_scale = scale.clamp(1, 8);
    let src_w = i64::from(metrics.width_px.max(1));
    let src_h = i64::from(metrics.height_px.max(1));
    let nat_w = (src_w * i64::from(SUB_PER_SCENE)) / i64::from(eff_scale);
    let mut placed_w = nat_w.min(i64::from(max_w_sub.max(1))).max(1);
    let mut placed_h = ((placed_w * src_h) / src_w).max(1);
    let max_h = i64::from(max_h_sub.max(1));
    if placed_h > max_h {
        placed_h = max_h;
        placed_w = ((placed_h * src_w) / src_h).max(1);
    }

    if !dpi_ok(src_w, placed_w, 144) {
        let max_pt = (metrics.width_px * 72) / 144;
        diags.push(Diagnostic {
            code: "F002".to_owned(),
            severity: Severity::Error,
            message: format!(
                "raster asset ({}px wide) drops below 144 DPI at placed width; cap width <= {max_pt} pt",
                metrics.width_px
            ),
            span,
            fixes: Vec::new(),
        });
    } else if !dpi_ok(src_w, placed_w, 192) {
        diags.push(Diagnostic {
            code: "F002".to_owned(),
            severity: Severity::Warning,
            message: format!(
                "raster asset ({}px wide) is below 192 DPI print-quality threshold",
                metrics.width_px
            ),
            span,
            fixes: Vec::new(),
        });
    } else if !figure_no_upscale_ok(src_w, i64::from(eff_scale), placed_w)
        || !figure_aspect_ok(src_w, src_h, placed_w, placed_h)
        || !figure_slot_fit_ok(
            src_w,
            src_h,
            i64::from(eff_scale),
            placed_w,
            placed_h,
            i64::from(max_w_sub.max(1)),
            max_h,
        )
    {
        diags.push(Diagnostic {
            code: "F003".to_owned(),
            severity: Severity::Error,
            message: "figure scaling failed kernel no-upscale or aspect-ratio certification"
                .to_owned(),
            span,
            fixes: Vec::new(),
        });
    }

    let frame = match requested_frame {
        Some("none") => FigureFrame::None,
        Some("hairline") => FigureFrame::Hairline,
        Some("mat") => FigureFrame::Mat,
        _ if metrics.needs_hairline => FigureFrame::Hairline,
        _ => FigureFrame::None,
    };

    (placed_w as i32, placed_h as i32, frame)
}

fn srgb_lin(v: u8) -> f64 {
    let c = f64::from(v) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        libm::pow((c + 0.055) / 1.055, 2.4)
    }
}

fn pixel_luminance(r: u8, g: u8, b: u8) -> f64 {
    0.2126 * srgb_lin(r) + 0.7152 * srgb_lin(g) + 0.0722 * srgb_lin(b)
}
