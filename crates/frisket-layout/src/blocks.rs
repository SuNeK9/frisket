//! Per-block layout calculators backed by `frisket-kernel::typeset`.

use std::collections::BTreeMap;

use frisket_kernel::typeset::{Rect, figure_parity_ok, line_fits_measure};
use frisket_kernel::{SUB_PER_PT, SUB_PER_SCENE, pt_to_sub};
use frisket_model::ast::{AttrValue, Block, BlockKind, ContainerKind, Inline, LeafKind};
use frisket_model::diag::{Diagnostic, Severity};
use frisket_model::layout::{AssetMap, FigureFrame, KitSpec, PlacedKind};
use frisket_model::span::{BoxRect, Span};

use crate::assets::{inspect_png, place_png_asset};
use crate::balanced::break_balanced;
use crate::knuth_plass::break_paragraph;
use crate::measure::{FaceKind, Measurer};
use crate::microtype::typeset_prose;
use crate::refs::{
    RefLabels, bump_heading, flatten_runs, format_section_num_opt, heading_metrics, inlines_to_runs,
};
use crate::table::solve_and_place_table;

#[derive(Default)]
pub(crate) struct Counters {
    pub(crate) numbered: bool,
    pub(crate) h1: u32,
    pub(crate) h2: u32,
    pub(crate) h3: u32,
    pub(crate) fig: u32,
    pub(crate) eq: u32,
}

pub(crate) struct MeasuredBlock {
    pub(crate) space_before: i32,
    pub(crate) space_after: i32,
    pub(crate) keep_with_next: bool,
    pub(crate) height: i32,
    pub(crate) kind: PlacedKind,
    pub(crate) para_lines: u32,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn measure_block(
    block: &Block,
    bounds: Rect,
    kit: &KitSpec,
    refs: &RefLabels,
    counters: &mut Counters,
    measurer: &Measurer<'_>,
    assets: &AssetMap,
    diags: &mut Vec<Diagnostic>,
) -> MeasuredBlock {
    let measure = bounds.x1.saturating_sub(bounds.x0);
    match &block.kind {
        BlockKind::Heading { level, id, inlines } => {
            bump_heading(*level, &mut counters.h1, &mut counters.h2, &mut counters.h3);
            let number = format_section_num_opt(
                counters.numbered,
                *level,
                counters.h1,
                counters.h2,
                counters.h3,
            );
            let raw = flatten_runs(&inlines_to_runs(inlines, refs));
            let (sb, sa, sz, line_h) = heading_metrics(*level, kit);
            let num_w = if number.is_empty() {
                0
            } else {
                measurer.width_sub(&number, FaceKind::HeadingRegular, sz) + pt_to_sub(10)
            };
            let avail = measure.saturating_sub(num_w).max(pt_to_sub(120));
            let wrapped = break_balanced(&raw, avail, sz, FaceKind::HeadingBold, measurer);
            let rule_extra = if *level == 1 { pt_to_sub(6) } else { 0 };
            let h = line_h
                .saturating_mul(wrapped.len().max(1) as i32)
                .saturating_add(rule_extra);
            MeasuredBlock {
                space_before: sb,
                space_after: sa,
                keep_with_next: true,
                height: h,
                kind: PlacedKind::Heading {
                    level: *level,
                    number,
                    text: wrapped.join("\n"),
                    id: id.clone(),
                },
                para_lines: 0,
            }
        }
        BlockKind::Paragraph { inlines } => {
            measure_paragraph(inlines, measure, kit, refs, measurer, block.span, diags)
        }
        BlockKind::CodeFence { lang, code, .. } => measure_code(
            lang.as_deref(),
            code,
            measure,
            kit,
            measurer,
            block.span,
            diags,
        ),
        BlockKind::MathBlock { id, body } => {
            let number = id.as_ref().map(|_| {
                counters.eq += 1;
                format!("({})", counters.eq)
            });
            MeasuredBlock {
                space_before: pt_to_sub(6),
                space_after: pt_to_sub(10),
                keep_with_next: false,
                height: pt_to_sub(28),
                kind: PlacedKind::Math {
                    id: id.clone(),
                    number,
                    body: body.clone(),
                },
                para_lines: 0,
            }
        }
        BlockKind::Container {
            kind,
            attrs,
            children,
            ..
        } => measure_callout(*kind, attrs, children, measure, kit, refs, measurer),
        BlockKind::Leaf {
            kind: LeafKind::Divider,
            ..
        } => MeasuredBlock {
            space_before: pt_to_sub(8),
            space_after: pt_to_sub(8),
            keep_with_next: false,
            height: pt_to_sub(4),
            kind: PlacedKind::Divider,
            para_lines: 0,
        },
        BlockKind::Leaf { id, attrs, .. } => {
            counters.fig += 1;
            measure_figure(
                id.as_deref(),
                counters.fig,
                attrs,
                bounds,
                assets,
                block.span,
                diags,
            )
        }
        BlockKind::PipeTable {
            headers,
            aligns,
            rows,
        } => {
            let (col_widths, placed_rows, table_h) = solve_and_place_table(
                headers, aligns, rows, measure, kit, refs, measurer, block.span, diags,
            );
            MeasuredBlock {
                space_before: pt_to_sub(6),
                space_after: pt_to_sub(12),
                keep_with_next: false,
                height: table_h,
                kind: PlacedKind::Table {
                    col_widths_sub: col_widths,
                    pad_x_sub: pt_to_sub(6),
                    pad_y_sub: pt_to_sub(5),
                    rows: placed_rows,
                },
                para_lines: 0,
            }
        }
        BlockKind::List { ordered, items } => {
            measure_list(*ordered, items, measure, kit, refs, measurer)
        }
    }
}

fn measure_paragraph(
    inlines: &[Inline],
    measure: i32,
    kit: &KitSpec,
    refs: &RefLabels,
    measurer: &Measurer<'_>,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> MeasuredBlock {
    let runs = inlines_to_runs(inlines, refs);
    let (mut lines, all_fit) =
        break_paragraph(&runs, measure, kit.scale.body_size_sub, kit, measurer);
    if !all_fit {
        diags.push(Diagnostic {
            code: "L001".to_owned(),
            severity: Severity::Error,
            message: "overfull paragraph line exceeds printable measure".to_owned(),
            span: Some(span),
            fixes: Vec::new(),
        });
    }
    let total_lines = lines.len() as u32;
    for (li, line) in lines.iter_mut().enumerate() {
        line.y_baseline_sub = (li as i32)
            .saturating_mul(kit.scale.body_leading_sub)
            .saturating_add(kit.scale.body_size_sub);
    }
    let height = (total_lines.max(1) as i32).saturating_mul(kit.scale.body_leading_sub);
    MeasuredBlock {
        space_before: 0,
        space_after: kit.scale.para_gap_sub,
        keep_with_next: false,
        height,
        kind: PlacedKind::Paragraph { lines },
        para_lines: total_lines,
    }
}

fn measure_code(
    lang: Option<&str>,
    code: &str,
    measure: i32,
    kit: &KitSpec,
    measurer: &Measurer<'_>,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> MeasuredBlock {
    let pad_x = pt_to_sub(12);
    let pad_y = pt_to_sub(10);
    let code_measure = measure.saturating_sub(pad_x * 2);
    let code_lines: Vec<String> = code.lines().map(ToOwned::to_owned).collect();
    for (lno, cl) in code_lines.iter().enumerate() {
        let w = measurer.width_sub(cl, FaceKind::Mono, kit.scale.mono_size_sub);
        if !line_fits_measure(w, code_measure) {
            diags.push(Diagnostic {
                code: "L007".to_owned(),
                severity: Severity::Error,
                message: format!(
                    "code line {} exceeds code block width ({} pt > {} pt)",
                    lno + 1,
                    w / SUB_PER_PT,
                    code_measure / SUB_PER_PT
                ),
                span: Some(span),
                fixes: Vec::new(),
            });
        }
    }
    let lang_head = if lang.is_some() { pt_to_sub(4) } else { 0 };
    let height = (code_lines.len().max(1) as i32)
        .saturating_mul(pt_to_sub(13))
        .saturating_add(pad_y * 2)
        .saturating_add(lang_head);
    MeasuredBlock {
        space_before: pt_to_sub(4),
        space_after: pt_to_sub(10),
        keep_with_next: false,
        height,
        kind: PlacedKind::Code {
            lang: lang.map(ToOwned::to_owned),
            lines: code_lines,
        },
        para_lines: 0,
    }
}

fn measure_callout(
    kind: ContainerKind,
    attrs: &BTreeMap<String, AttrValue>,
    children: &[Block],
    measure: i32,
    kit: &KitSpec,
    refs: &RefLabels,
    measurer: &Measurer<'_>,
) -> MeasuredBlock {
    let role = match attrs.get("role") {
        Some(AttrValue::Ident(r) | AttrValue::Str(r)) => r.clone(),
        _ => match kind {
            ContainerKind::Theorem | ContainerKind::Lemma => "iris".to_owned(),
            ContainerKind::Proof => "slate".to_owned(),
            _ => "blue".to_owned(),
        },
    };
    let title = match attrs.get("title") {
        Some(AttrValue::Str(t)) => typeset_prose(t),
        _ => format!("{kind:?}"),
    };
    let inner_measure = measure.saturating_sub(pt_to_sub(28));
    let mut paragraphs = Vec::new();
    let mut body_h = 0i32;
    for (p_idx, child) in children.iter().enumerate() {
        if let BlockKind::Paragraph { inlines } = &child.kind {
            let runs = inlines_to_runs(inlines, refs);
            let (lines, _) = break_paragraph(
                &runs,
                inner_measure,
                pt_to_sub(9) + SUB_PER_PT / 2,
                kit,
                measurer,
            );
            if p_idx > 0 {
                body_h = body_h.saturating_add(pt_to_sub(4));
            }
            body_h = body_h
                .saturating_add((lines.len().max(1) as i32) * (pt_to_sub(13) + SUB_PER_PT / 2));
            paragraphs.push(lines);
        }
    }
    // Symmetric 10pt top + 14pt title + 3pt gap + body_h + 10pt bottom (accounting for last baseline).
    let total_h = pt_to_sub(30).saturating_add(body_h);
    MeasuredBlock {
        space_before: pt_to_sub(6),
        space_after: pt_to_sub(12),
        keep_with_next: false,
        height: total_h,
        kind: PlacedKind::Callout {
            role,
            title,
            paragraphs,
        },
        para_lines: 0,
    }
}

fn measure_figure(
    id: Option<&str>,
    fig_n: u32,
    attrs: &BTreeMap<String, AttrValue>,
    bounds: Rect,
    assets: &AssetMap,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> MeasuredBlock {
    let measure = bounds.x1.saturating_sub(bounds.x0);
    let src = match attrs.get("src") {
        Some(AttrValue::Str(s)) => s.clone(),
        _ => String::new(),
    };
    let caption = match attrs.get("caption") {
        Some(AttrValue::Str(s)) => typeset_prose(s),
        _ => String::new(),
    };
    let scale = match attrs.get("scale") {
        Some(AttrValue::Int(n)) => (*n).clamp(1, 4) as i32,
        _ if assets.tympan_sources.contains_key(&src) => 3,
        _ => 2,
    };
    let req_frame = match attrs.get("frame") {
        Some(AttrValue::Str(s) | AttrValue::Ident(s)) => Some(s.as_str()),
        _ => None,
    };

    let (img_w, img_h, frame, px_w, px_h) =
        resolve_figure_box(&src, attrs, scale, req_frame, measure, assets, span, diags);
    let img_x0 = bounds
        .x0
        .saturating_add((measure.saturating_sub(img_w)) / 2);
    let caption_h = if caption.is_empty() { 0 } else { pt_to_sub(20) };
    let img_rect = BoxRect {
        x0: img_x0,
        y0: 0,
        x1: img_x0.saturating_add(img_w),
        y1: img_h,
    };
    MeasuredBlock {
        space_before: pt_to_sub(8),
        space_after: pt_to_sub(12),
        keep_with_next: false,
        height: img_h.saturating_add(caption_h),
        kind: PlacedKind::Figure {
            id: id.map(ToOwned::to_owned),
            number: format!("Figure\u{00A0}{fig_n}"),
            src,
            caption,
            img_rect,
            frame,
            png_width_px: px_w,
            png_height_px: px_h,
        },
        para_lines: 0,
    }
}

#[allow(clippy::too_many_arguments)]
fn resolve_figure_box(
    src: &str,
    attrs: &BTreeMap<String, AttrValue>,
    scale: i32,
    req_frame: Option<&str>,
    measure: i32,
    assets: &AssetMap,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> (i32, i32, FigureFrame, Option<u32>, Option<u32>) {
    if let Some(png_bytes) = assets.pngs.get(src)
        && let Some(m) = inspect_png(png_bytes)
    {
        let (w, h, fr) = place_png_asset(m, scale, req_frame, measure, Some(span), diags);
        return (w, h, fr, Some(m.width_px), Some(m.height_px));
    }
    if let Some(AttrValue::Int(scene_w)) = attrs.get("scene_width") {
        let sw = (*scene_w).clamp(1, 2000) as i32;
        let placed_w = sw.saturating_mul(SUB_PER_SCENE);
        if !figure_parity_ok(sw, placed_w) || placed_w > measure {
            diags.push(Diagnostic {
                code: "F003".to_owned(),
                severity: Severity::Error,
                message: format!(
                    "figure scene_width {sw} exceeds printable column ({} units)",
                    measure / SUB_PER_SCENE
                ),
                span: Some(span),
                fixes: Vec::new(),
            });
        }
        let sh = match attrs.get("scene_height") {
            Some(AttrValue::Int(n)) => (*n).clamp(40, 1200) as i32,
            _ => 200,
        };
        return (
            placed_w.min(measure),
            sh.saturating_mul(SUB_PER_SCENE),
            FigureFrame::None,
            None,
            None,
        );
    }
    (
        measure.min(pt_to_sub(420)),
        pt_to_sub(128),
        FigureFrame::Hairline,
        None,
        None,
    )
}

fn measure_list(
    ordered: bool,
    items: &[Vec<Inline>],
    measure: i32,
    kit: &KitSpec,
    refs: &RefLabels,
    measurer: &Measurer<'_>,
) -> MeasuredBlock {
    let item_measure = measure.saturating_sub(pt_to_sub(16));
    let mut placed_items = Vec::new();
    let mut total_h = 0i32;
    for item in items {
        let runs = inlines_to_runs(item, refs);
        let (lines, _) =
            break_paragraph(&runs, item_measure, kit.scale.body_size_sub, kit, measurer);
        total_h = total_h
            .saturating_add((lines.len().max(1) as i32) * kit.scale.body_leading_sub)
            .saturating_add(pt_to_sub(3));
        placed_items.push(lines);
    }
    MeasuredBlock {
        space_before: pt_to_sub(2),
        space_after: kit.scale.para_gap_sub,
        keep_with_next: false,
        height: total_h,
        kind: PlacedKind::List {
            ordered,
            items: placed_items,
        },
        para_lines: 0,
    }
}
