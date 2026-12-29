//! DrawingML primitive shape, text-box, table, and picture XML builders (`#28`).

use frisket_model::layout::{KitSpec, PlacedRow};

use crate::xml::{hex6, sub_to_emu, xml_esc};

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
    rounded: bool,
) -> String {
    let prst = if rounded { "roundRect" } else { "rect" };
    let ln = match stroke_hex {
        Some(sc) => {
            format!("<a:ln w=\"9525\"><a:solidFill><a:srgbClr val=\"{sc}\"/></a:solidFill></a:ln>")
        }
        None => "<a:ln><a:noFill/></a:ln>".to_owned(),
    };
    format!(
        "      <p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>\
<p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm>\
<a:prstGeom prst=\"{prst}\"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val=\"{fill_hex}\"/></a:solidFill>{ln}</p:spPr></p:sp>\n",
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
    lines: &[String],
) -> String {
    let b_attr = if bold { " b=\"1\"" } else { "" };
    let f_esc = xml_esc(font);
    let mut paras = String::new();
    for line in lines {
        paras.push_str(&format!(
            "<a:p><a:r><a:rPr lang=\"en-US\" sz=\"{size_hundredths}\"{b_attr}>\
<a:solidFill><a:srgbClr val=\"{color_hex}\"/></a:solidFill>\
<a:latin typeface=\"{f_esc}\"/></a:rPr><a:t>{}</a:t></a:r></a:p>",
            xml_esc(line)
        ));
    }
    if paras.is_empty() {
        paras.push_str("<a:p/>");
    }
    format!(
        "      <p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"{}\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr>\
<p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm>\
<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/></p:spPr>\
<p:txBody><a:bodyPr wrap=\"square\"/><a:lstStyle/>{paras}</p:txBody></p:sp>\n",
        xml_esc(name)
    )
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
    let font = xml_esc(&kit.fonts.body);
    let mut grid = String::new();
    for &w in col_widths_sub {
        grid.push_str(&format!("<a:gridCol w=\"{}\"/>", sub_to_emu(w).max(1)));
    }
    let mut trs = String::new();
    for r in rows {
        let rh = sub_to_emu(r.height_sub).max(1);
        let bg = if r.is_header { &surf } else { &paper };
        let b_attr = if r.is_header { " b=\"1\"" } else { "" };
        trs.push_str(&format!("<a:tr h=\"{rh}\">"));
        for c in &r.cells {
            let txt: String = c
                .lines
                .iter()
                .map(|l| l.text.as_str())
                .collect::<Vec<_>>()
                .join(" ");
            trs.push_str(&format!(
                "<a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang=\"en-US\" sz=\"1200\"{b_attr}>\
<a:solidFill><a:srgbClr val=\"{ink}\"/></a:solidFill><a:latin typeface=\"{font}\"/></a:rPr>\
<a:t>{}</a:t></a:r></a:p></a:txBody><a:tcPr><a:solidFill><a:srgbClr val=\"{bg}\"/></a:solidFill></a:tcPr></a:tc>",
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
