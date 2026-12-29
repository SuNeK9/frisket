//! 16:9 HTML slide deck & speaker-notes presenter preview (`#27`).

use frisket_kernel::SUB_PER_PT;
use frisket_model::deck::{PlacedDeck, SlideElementKind};
use frisket_model::layout::AssetMap;

use crate::base64::encode_base64;

/// Render a kernel-validated 16:9 [`PlacedDeck`] to standalone responsive HTML with speaker notes.
#[must_use]
pub fn render_deck_html(deck: &PlacedDeck, assets: &AssetMap) -> String {
    let kit = &deck.kit;
    let w_pt = kit.page.width_sub / SUB_PER_PT;
    let h_pt = kit.page.height_sub / SUB_PER_PT;
    let mut out = String::new();
    out.push_str("<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n");
    out.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    out.push_str(&format!(
        "<title>{}</title>\n<style>\n",
        esc(deck.title.as_deref().unwrap_or("Frisket Deck"))
    ));
    out.push_str("body{margin:0;padding:24px;background:#0d1117;font-family:'Inter',system-ui,sans-serif;display:flex;flex-direction:column;gap:24px;align-items:center;}\n");
    out.push_str(&format!(
        ".slide{{width:min(100%,960px);aspect-ratio:{w_pt}/{h_pt};background:{};color:{};border-top:4px solid {};border-radius:8px;padding:36px 48px;box-sizing:border-box;display:flex;flex-direction:column;gap:16px;box-shadow:0 8px 32px rgba(0,0,0,.35);}}\n",
        kit.palette.paper_hex, kit.palette.ink_hex, kit.palette.accent_hex
    ));
    out.push_str(".slide-title{font-size:24px;font-weight:700;margin:0;line-height:1.2;}\n");
    out.push_str(".grid{display:grid;gap:16px;flex:1;align-items:stretch;}\n");
    out.push_str(".card{border-radius:6px;padding:16px;border:1px solid rgba(128,140,165,.25);}\n");
    out.push_str(".notes{width:min(100%,960px);background:#161b22;color:#9aa6be;padding:12px 16px;border-radius:6px;font-size:13px;box-sizing:border-box;}\n");
    out.push_str("</style>\n</head>\n<body>\n");

    for slide in &deck.slides {
        out.push_str(&format!(
            "<section class=\"slide\" data-slide=\"{}\">\n",
            slide.index
        ));
        if !slide.title_lines.is_empty() {
            out.push_str(&format!(
                "<h2 class=\"slide-title\">{}</h2>\n",
                slide
                    .title_lines
                    .iter()
                    .map(|s| esc(s))
                    .collect::<Vec<_>>()
                    .join("<br>")
            ));
        }
        let cols = match slide.template {
            frisket_model::deck::SlideTemplate::ThreeCard => 3,
            frisket_model::deck::SlideTemplate::Grid2x2
            | frisket_model::deck::SlideTemplate::Split => 2,
            _ => 1,
        };
        out.push_str(&format!(
            "<div class=\"grid\" style=\"grid-template-columns:repeat({cols},minmax(0,1fr));\">\n"
        ));
        for el in &slide.elements {
            render_el_html(el, kit, assets, &mut out);
        }
        out.push_str("</div>\n</section>\n");
        if !slide.notes.is_empty() {
            out.push_str(&format!(
                "<aside class=\"notes\"><strong>Slide {} notes:</strong> {}</aside>\n",
                slide.index,
                esc(&slide.notes)
            ));
        }
    }

    out.push_str("</body>\n</html>\n");
    out
}

fn render_el_html(
    el: &frisket_model::deck::PlacedSlideElement,
    kit: &frisket_model::layout::KitSpec,
    assets: &AssetMap,
    out: &mut String,
) {
    match &el.kind {
        SlideElementKind::HeroTitle {
            subtitle, kicker, ..
        } => {
            out.push_str("<div>");
            if let Some(k) = kicker {
                out.push_str(&format!(
                    "<p style=\"color:{};font-weight:700;text-transform:uppercase;font-size:12px;\">{}</p>",
                    kit.palette.accent_hex,
                    esc(k)
                ));
            }
            if let Some(sub) = subtitle {
                out.push_str(&format!(
                    "<p style=\"color:{};font-size:18px;\">{}</p>",
                    kit.palette.muted_hex,
                    esc(sub)
                ));
            }
            out.push_str("</div>");
        }
        SlideElementKind::Card {
            role,
            title_lines,
            paragraphs,
            bullets,
            ..
        } => {
            let (wash, solid, txt) = kit
                .role(role)
                .map(|r| {
                    (
                        r.wash_hex.as_str(),
                        r.solid_hex.as_str(),
                        r.text_hex.as_str(),
                    )
                })
                .unwrap_or((
                    kit.palette.surface_hex.as_str(),
                    kit.palette.accent_hex.as_str(),
                    kit.palette.ink_hex.as_str(),
                ));
            out.push_str(&format!(
                "<div class=\"card\" style=\"background:{wash};border-top:3px solid {solid};\"><h3 style=\"margin:0 0 8px 0;color:{txt};font-size:16px;\">{}</h3>",
                esc(&title_lines.join(" "))
            ));
            for p in paragraphs {
                let t: String = p
                    .iter()
                    .map(|l| l.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                out.push_str(&format!(
                    "<p style=\"margin:0 0 6px 0;font-size:14px;\">{}</p>",
                    esc(&t)
                ));
            }
            if !bullets.is_empty() {
                out.push_str("<ul style=\"margin:0;padding-left:18px;font-size:14px;\">");
                for b in bullets {
                    let t: String = b
                        .iter()
                        .map(|l| l.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" ");
                    out.push_str(&format!("<li>{}</li>", esc(&t)));
                }
                out.push_str("</ul>");
            }
            out.push_str("</div>");
        }
        SlideElementKind::TextSlot {
            paragraphs,
            bullets,
            ..
        } => {
            out.push_str("<div>");
            for p in paragraphs {
                let t: String = p
                    .iter()
                    .map(|l| l.text.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
                out.push_str(&format!(
                    "<p style=\"margin:0 0 8px 0;font-size:15px;\">{}</p>",
                    esc(&t)
                ));
            }
            if !bullets.is_empty() {
                out.push_str("<ul style=\"margin:0;padding-left:20px;font-size:15px;\">");
                for b in bullets {
                    let t: String = b
                        .iter()
                        .map(|l| l.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" ");
                    out.push_str(&format!("<li>{}</li>", esc(&t)));
                }
                out.push_str("</ul>");
            }
            out.push_str("</div>");
        }
        SlideElementKind::Table { rows, .. } => {
            out.push_str("<table style=\"width:100%;border-collapse:collapse;font-size:14px;\">");
            for r in rows {
                out.push_str("<tr>");
                let tag = if r.is_header { "th" } else { "td" };
                for c in &r.cells {
                    let t: String = c
                        .lines
                        .iter()
                        .map(|l| l.text.as_str())
                        .collect::<Vec<_>>()
                        .join(" ");
                    out.push_str(&format!(
                        "<{tag} style=\"padding:6px 8px;border-bottom:1px solid {};text-align:left;\">{}</{tag}>",
                        kit.palette.rule_hex,
                        esc(&t)
                    ));
                }
                out.push_str("</tr>");
            }
            out.push_str("</table>");
        }
        SlideElementKind::Figure { src, caption, .. } => {
            out.push_str("<figure style=\"margin:0;text-align:center;\">");
            if let Some(png) = assets.pngs.get(src) {
                let b64 = encode_base64(png);
                out.push_str(&format!(
                    "<img src=\"data:image/png;base64,{b64}\" alt=\"{}\" style=\"max-width:100%;max-height:280px;height:auto;\">",
                    esc(caption)
                ));
            }
            if !caption.is_empty() {
                out.push_str(&format!(
                    "<figcaption style=\"font-size:12px;color:{};margin-top:6px;\">{}</figcaption>",
                    kit.palette.muted_hex,
                    esc(caption)
                ));
            }
            out.push_str("</figure>");
        }
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
