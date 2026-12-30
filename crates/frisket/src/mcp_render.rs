//! Pure in-memory asset parsing, base64 codec, and `render` tool handler for `frisket mcp`.

use serde_json::{Map, Value, json};

use frisket_engine::{
    is_deck_source, render_deck_html_with_assets, render_deck_pdf_with_assets,
    render_deck_pptx_with_assets, render_source_docx_with_assets, render_source_html_with_assets,
    render_source_html_workbench, render_source_pdf_with_assets, render_source_typst,
};
use frisket_model::layout::AssetMap;

const B64_ALPHA: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Build an in-memory [`AssetMap`] from an optional MCP `files` object (`rel/path -> utf8 or base64`).
pub(crate) fn assets_from_args(args: Option<&Map<String, Value>>) -> AssetMap {
    let mut assets = AssetMap::default();
    let Some(obj) = args.and_then(|a| a.get("files")).and_then(Value::as_object) else {
        return assets;
    };
    for (key, val) in obj {
        let Some(text) = val.as_str() else {
            continue;
        };
        let norm = key.trim_start_matches("./").to_owned();
        if norm.ends_with(".toml") {
            assets.tympan_sources.insert(norm, text.as_bytes().to_vec());
        } else if norm.ends_with(".png")
            && let Some(bytes) = decode_base64(text)
        {
            assets.pngs.insert(norm, bytes);
        }
    }
    assets
}

/// Handle `tools/call` for `"render"` (pure in-memory `.html`, `.typ`, `.pdf`, `.docx`, `.pptx`).
pub(crate) fn call_render(id: Value, args: Option<&Map<String, Value>>) -> Value {
    let Some(source) = args.and_then(|a| a.get("source")).and_then(Value::as_str) else {
        return rpc_err(id, -32602, "render requires string `source`");
    };
    let format = args
        .and_then(|a| a.get("format"))
        .and_then(Value::as_str)
        .unwrap_or("html")
        .to_ascii_lowercase();
    let before = args.and_then(|a| a.get("before")).and_then(Value::as_str);
    let assets = assets_from_args(args);
    let deck_mode = is_deck_source(source);

    let (payload, is_binary, mime, report) = match format.as_str() {
        "docx" => {
            let (b, r) = render_source_docx_with_assets(source, &assets);
            (
                b.map(|v| encode_base64(&v)),
                true,
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                r,
            )
        }
        "pptx" => {
            let (b, r) = render_deck_pptx_with_assets(source, &assets);
            (
                b.map(|v| encode_base64(&v)),
                true,
                "application/vnd.openxmlformats-officedocument.presentationml.presentation",
                r,
            )
        }
        "pdf" => {
            let (b, r) = if deck_mode {
                render_deck_pdf_with_assets(source, &assets)
            } else {
                render_source_pdf_with_assets(source, &assets)
            };
            (b.map(|v| encode_base64(&v)), true, "application/pdf", r)
        }
        "typ" | "typst" => {
            let (t, r) = render_source_typst(source);
            (t, false, "text/plain", r)
        }
        "html" => {
            let (h, r) = if deck_mode {
                render_deck_html_with_assets(source, &assets)
            } else if let Some(old) = before {
                render_source_html_workbench("before.md", old, source, &assets)
            } else {
                render_source_html_with_assets(source, &assets)
            };
            (h, false, "text/html", r)
        }
        other => {
            return rpc_err(
                id,
                -32602,
                &format!("unknown render format `{other}`; expected html, docx, pdf, pptx, or typ"),
            );
        }
    };

    let body = json!({
        "format": format,
        "mimeType": mime,
        "encoding": if is_binary { "base64" } else { "utf-8" },
        "ok": report.ok,
        "report": report,
        "data": payload
    });
    let text = serde_json::to_string(&body).unwrap_or_default();
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": {
            "content": [{ "type": "text", "text": text }],
            "isError": false
        }
    })
}

fn rpc_err(id: Value, code: i32, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": { "code": code, "message": message }
    })
}

/// Pure RFC 4648 base64 encoder.
#[must_use]
pub(crate) fn encode_base64(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let (chunks, rem) = input.as_chunks::<3>();
    for c in chunks {
        let n = (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2]);
        out.push(B64_ALPHA[((n >> 18) & 63) as usize] as char);
        out.push(B64_ALPHA[((n >> 12) & 63) as usize] as char);
        out.push(B64_ALPHA[((n >> 6) & 63) as usize] as char);
        out.push(B64_ALPHA[(n & 63) as usize] as char);
    }
    if rem.len() == 1 {
        let n = u32::from(rem[0]) << 16;
        out.push(B64_ALPHA[((n >> 18) & 63) as usize] as char);
        out.push(B64_ALPHA[((n >> 12) & 63) as usize] as char);
        out.push('=');
        out.push('=');
    } else if rem.len() == 2 {
        let n = (u32::from(rem[0]) << 16) | (u32::from(rem[1]) << 8);
        out.push(B64_ALPHA[((n >> 18) & 63) as usize] as char);
        out.push(B64_ALPHA[((n >> 12) & 63) as usize] as char);
        out.push(B64_ALPHA[((n >> 6) & 63) as usize] as char);
        out.push('=');
    }
    out
}

/// Pure RFC 4648 base64 decoder ignoring ASCII whitespace.
#[must_use]
pub(crate) fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let mut vals: Vec<u8> = Vec::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_whitespace() || b == b'=' {
            continue;
        }
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        vals.push(v);
    }
    let mut out = Vec::with_capacity((vals.len() * 3) / 4);
    let mut i = 0usize;
    while i + 1 < vals.len() {
        let b0 = vals[i];
        let b1 = vals[i + 1];
        out.push((b0 << 2) | (b1 >> 4));
        if i + 2 < vals.len() {
            let b2 = vals[i + 2];
            out.push((b1 << 4) | (b2 >> 2));
            if i + 3 < vals.len() {
                let b3 = vals[i + 3];
                out.push((b2 << 6) | b3);
            }
        }
        i += 4;
    }
    Some(out)
}
