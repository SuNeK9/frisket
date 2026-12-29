//! DrawingML primitive shape, rich text-box, table, and picture XML builders (`#28`).

use frisket_model::ast::TableAlign;
use frisket_model::layout::{KitSpec, PlacedRow};

use crate::xml::{hex6, sub_to_emu, xml_esc};

/// Styled paragraph spec for multi-style DrawingML text boxes (hero slides, cards, footers).
pub(crate) struct RichPara<'a> {
    pub(crate) text: &'a str,
    pub(crate) font: &'a str,
    pub(crate) size_hundredths: i64,
    pub(crate) bold: bool,
    pub(crate) color_hex: &'a str,
    pub(crate) align: &'a str,
    pub(crate) space_after_pt: i64,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn rect_shape(
    id: u32,
    name: &str,
    x: i64,
    y: i64,
    cx: i64,
    cy: i64,
    fill_hex: &str,
    stroke_hex: Option<&str>,
    rounded_adj: Option<u32>,
) -> String {
    let geom = match rounded_adj {
        Some(adj) => {
            format!(
                "<a:prstGeom prst=\"roundRect\"><a:avLst><a:gd name=\"adj\" fmla=\"val {adj}\"/></a:avLst></a:prstGeom>"
            )
        }
        None => "<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>".to_owned(),
    };
    let ln = match stroke_hex {
        Some(sc) => {
            format!("<a:ln w=\"9525\"><a:solidFill><a:srgbClr val=\"{sc}\"/></a:solidFill></a:ln>")
        }
        None => "<a:ln><a:noFill/></a:ln>".to_owned(),
    };
    format!(
        "      <p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>\
<p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm>\
{geom}<a:solidFill><a:srgbClr val=\"{fill_hex}\"/></a:solidFill>{ln}</p:spPr></p:sp>\n",
        xml_esc(name)
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn rich_text_box(
    id: u32,
    name: &str,
    x: i64,
    y: i64,
    cx: i64,
    cy: i64,
    paras_in: &[RichPara<'_>],
) -> String {
    let mut paras = String::new();
    for p in paras_in {
        let b_attr = if p.bold { " b=\"1\"" } else { "" };
        let spc_aft = if p.space_after_pt > 0 {
            format!(
                "<a:spcAft><a:spcPts val=\"{}\"/></a:spcAft>",
                p.space_after_pt * 100
            )
        } else {
            String::new()
        };
        paras.push_str(&format!(
            "<a:p><a:pPr algn=\"{}\">{spc_aft}</a:pPr><a:r><a:rPr lang=\"en-US\" sz=\"{}\"{b_attr}>\
<a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill>\
<a:latin typeface=\"{}\"/></a:rPr><a:t>{}</a:t></a:r></a:p>",
            p.align,
            p.size_hundredths,
            p.color_hex,
            xml_esc(p.font),
            xml_esc(p.text)
        ));
    }
    if paras.is_empty() {
        paras.push_str("<a:p/>");
    }
    format!(
        "      <p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr>\
<p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm>\
<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/></p:spPr>\
<p:txBody><a:bodyPr wrap=\"square\" lIns=\"0\" tIns=\"0\" rIns=\"0\" bIns=\"0\"/><a:lstStyle/>{paras}</p:txBody></p:sp>\n",
        xml_esc(name)
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn text_box(
    id: u32,
    name: &str,
    x: i64,
    y: i64,
    cx: i64,
    cy: i64,
    font: &str,
    size_hundredths: i64,
    bold: bool,
    color_hex: &str,
    align: &str,
    lines: &[String],
) -> String {
    let paras: Vec<RichPara<'_>> = lines
        .iter()
        .map(|l| RichPara {
            text: l.as_str(),
            font,
            size_hundredths,
            bold,
            color_hex,
            align,
            space_after_pt: 4,
        })
        .collect();
    rich_text_box(id, name, x, y, cx, cy, &paras)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn table_frame(
    id: u32,
    name: &str,
    x: i64,
    y: i64,
    cx: i64,
    cy: i64,
    col_widths_sub: &[i32],
    rows: &[PlacedRow],
    kit: &KitSpec,
) -> String {
    let ink = hex6(&kit.palette.ink_hex);
    let surf = hex6(&kit.palette.surface_hex);
    let paper = hex6(&kit.palette.paper_hex);
    let rule = hex6(&kit.palette.rule_hex);
    let muted = hex6(&kit.palette.muted_hex);
    let font = xml_esc(&kit.fonts.heading);
    let mut grid = String::new();
    for &w in col_widths_sub {
        grid.push_str(&format!("<a:gridCol w=\"{}\"/>", sub_to_emu(w).max(1)));
    }
    let mut trs = String::new();
    for r in rows {
        let rh = sub_to_emu(r.height_sub).max(1);
        let bg = if r.is_header { &surf } else { &paper };
        let b_attr = if r.is_header { " b=\"1\"" } else { "" };
        let (bot_w, bot_col) = if r.is_header {
            (12700, &muted)
        } else {
            (6350, &rule)
        };
        trs.push_str(&format!("<a:tr h=\"{rh}\">"));
        for c in &r.cells {
            let algn = match c.align {
                TableAlign::Right => "r",
                TableAlign::Center => "ctr",
                TableAlign::Left => "l",
            };
            let txt: String = c
                .lines
                .iter()
                .map(|l| l.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            trs.push_str(&format!(
                "<a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:pPr algn=\"{algn}\"/><a:r><a:rPr lang=\"en-US\" sz=\"1200\"{b_attr}>\
<a:solidFill><a:srgbClr val=\"{ink}\"/></a:solidFill><a:latin typeface=\"{font}\"/></a:rPr>\
<a:t>{}</a:t></a:r></a:p></a:txBody><a:tcPr marL=\"91440\" marR=\"91440\" marT=\"68580\" marB=\"68580\" anchor=\"ctr\">\
<a:lnL><a:noFill/></a:lnL><a:lnR><a:noFill/></a:lnR><a:lnT><a:noFill/></a:lnT>\
<a:lnB w=\"{bot_w}\"><a:solidFill><a:srgbClr val=\"{bot_col}\"/></a:solidFill></a:lnB>\
<a:solidFill><a:srgbClr val=\"{bg}\"/></a:solidFill></a:tcPr></a:tc>",
                xml_esc(&txt)
            ));
        }
        trs.push_str("</a:tr>");
    }
    format!(
        "      <p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr>\
<p:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></p:xfrm>\
<a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/table\">\
<a:tbl><a:tblPr firstRow=\"1\"/><a:tblGrid>{grid}</a:tblGrid>{trs}</a:tbl>\
</a:graphicData></a:graphic></p:graphicFrame>\n",
        xml_esc(name)
    )
}

pub(crate) fn pic_shape(
    id: u32,
    name: &str,
    rid: &str,
    x: i64,
    y: i64,
    cx: i64,
    cy: i64,
) -> String {
    format!(
        "      <p:pic><p:nvPicPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvPicPr/><p:nvPr/></p:nvPicPr>\
<p:blipFill><a:blip r:embed=\"{rid}\"/><a:stretch><a:fillRect/></a:stretch></p:blipFill>\
<p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm>\
<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:pic>\n",
        xml_esc(name)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use frisket_model::layout::{KitFonts, KitPageMetrics, KitPalette, KitTypeScale};
    use std::collections::BTreeMap;

    #[test]
    fn table_frame_closes_p_xfrm_cleanly_for_google_slides() {
        let kit = KitSpec {
            name: "frisket".to_owned(),
            fonts: KitFonts {
                body: "Inter".to_owned(),
                heading: "Inter".to_owned(),
                mono: "JetBrains Mono".to_owned(),
                math: "Noto Sans Math".to_owned(),
            },
            scale: KitTypeScale {
                body_size_sub: 14 * 1280,
                body_leading_sub: 20 * 1280,
                mono_size_sub: 12 * 1280,
                caption_size_sub: 10 * 1280,
                h1_size_sub: 24 * 1280,
                h2_size_sub: 18 * 1280,
                h3_size_sub: 14 * 1280,
                h1_before_sub: 0,
                h1_after_sub: 0,
                h2_before_sub: 0,
                h2_after_sub: 0,
                h3_before_sub: 0,
                h3_after_sub: 0,
                para_gap_sub: 0,
            },
            page: KitPageMetrics {
                width_sub: 720 * 1280,
                height_sub: 405 * 1280,
                margin_x_sub: 36 * 1280,
                margin_y_sub: 28 * 1280,
            },
            palette: KitPalette {
                paper_hex: "#FFFFFF".to_owned(),
                accent_hex: "#0B6EF3".to_owned(),
                ink_hex: "#1F2430".to_owned(),
                muted_hex: "#5A657D".to_owned(),
                surface_hex: "#F6F8FB".to_owned(),
                rule_hex: "#E2E7F0".to_owned(),
            },
            roles: BTreeMap::new(),
        };
        let xml = table_frame(4, "metrics-table", 0, 0, 1000, 1000, &[1000], &[], &kit);
        assert!(xml.contains("<p:xfrm>"));
        assert!(xml.contains("</p:xfrm>"));
        assert!(!xml.contains("</a:xfrm>"));
    }
}
