//! Attribute map parsing, trailing ID extraction, and low-level syntax helpers.

use std::collections::BTreeMap;

use frisket_model::ast::AttrValue;
use frisket_model::diag::{Diagnostic, Fix, Severity};
use frisket_model::span::Span;

pub(crate) fn split_trailing_id(s: &str) -> (&str, Option<String>) {
    let t = s.trim_end();
    if let Some(open) = t.rfind("{#") {
        if t.ends_with('}') && open > 0 && t.as_bytes()[open - 1] == b' ' {
            let id = t[open + 2..t.len() - 1].trim().to_owned();
            return (t[..open].trim_end(), Some(id));
        }
        if open == 0 && t.ends_with('}') {
            let id = t[2..t.len() - 1].trim().to_owned();
            return ("", Some(id));
        }
    }
    (t, None)
}

pub(crate) fn parse_fence_header(
    s: &str,
    base: usize,
    diags: &mut Vec<Diagnostic>,
) -> (Option<String>, BTreeMap<String, AttrValue>) {
    if s.is_empty() {
        return (None, BTreeMap::new());
    }
    let (first, rest) = split_first_word(s);
    if first.starts_with('{') {
        let (_, attrs) = parse_id_and_attrs(s, base, diags);
        return (None, attrs);
    }
    let (_, attrs) = parse_id_and_attrs(rest, base + first.len(), diags);
    (Some(first.to_owned()), attrs)
}

pub(crate) fn parse_id_and_attrs(
    s: &str,
    base: usize,
    diags: &mut Vec<Diagnostic>,
) -> (Option<String>, BTreeMap<String, AttrValue>) {
    let mut id = None;
    let mut attrs = BTreeMap::new();
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return (id, attrs);
    }
    let Some(brace_pos) = trimmed.find('{') else {
        return (Some(trimmed.to_owned()), attrs);
    };
    let before = trimmed[..brace_pos].trim();
    if !before.is_empty() {
        id = Some(before.to_owned());
    }
    let attr_str = &trimmed[brace_pos..];
    if !attr_str.ends_with('}') {
        let lo = u32::try_from(base).unwrap_or(0);
        diags.push(err(
            "S007",
            "unclosed attribute map (`{...}`)",
            Some(Span { lo, hi: lo + 1 }),
            Vec::new(),
        ));
        return (id, attrs);
    }

    for pair in split_attr_pairs(&attr_str[1..attr_str.len() - 1]) {
        parse_single_attr(pair.trim(), base, &mut id, &mut attrs, diags);
    }
    (id, attrs)
}

fn parse_single_attr(
    p: &str,
    base: usize,
    id: &mut Option<String>,
    attrs: &mut BTreeMap<String, AttrValue>,
    diags: &mut Vec<Diagnostic>,
) {
    if p.is_empty() {
        return;
    }
    if let Some(hash_id) = p.strip_prefix('#') {
        *id = Some(hash_id.to_owned());
        return;
    }
    let Some((k, v)) = p.split_once('=') else {
        let lo = u32::try_from(base).unwrap_or(0);
        diags.push(err(
            "S007",
            &format!("malformed attribute `{p}`"),
            Some(Span { lo, hi: lo + 1 }),
            Vec::new(),
        ));
        return;
    };
    let val_str = v.trim();
    let val = if val_str.starts_with('"') && val_str.ends_with('"') && val_str.len() >= 2 {
        AttrValue::Str(
            val_str[1..val_str.len() - 1]
                .replace("\\\"", "\"")
                .replace("\\\\", "\\"),
        )
    } else if val_str == "true" {
        AttrValue::Bool(true)
    } else if val_str == "false" {
        AttrValue::Bool(false)
    } else if let Ok(n) = val_str.parse::<i64>() {
        AttrValue::Int(n)
    } else {
        AttrValue::Ident(val_str.to_owned())
    };
    attrs.insert(k.trim().to_owned(), val);
}

fn split_attr_pairs(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut esc = false;
    for ch in s.chars() {
        if esc {
            cur.push(ch);
            esc = false;
        } else if in_str {
            cur.push(ch);
            if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
        } else if ch == '"' {
            in_str = true;
            cur.push(ch);
        } else if ch == ',' {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(ch);
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

pub(crate) fn split_first_word(s: &str) -> (&str, &str) {
    match s.find(char::is_whitespace) {
        Some(idx) => (&s[..idx], s[idx..].trim_start()),
        None => (s, ""),
    }
}

pub(crate) fn ordered_prefix_len(s: &str) -> Option<usize> {
    let dlen = s.bytes().take_while(u8::is_ascii_digit).count();
    if dlen > 0
        && s.as_bytes().get(dlen) == Some(&b'.')
        && s.as_bytes().get(dlen + 1) == Some(&b' ')
    {
        Some(dlen + 2)
    } else {
        None
    }
}

pub(crate) fn starts_with_raw_html(s: &str) -> bool {
    if s.starts_with("<!--") {
        return true;
    }
    if let Some(after) = s.strip_prefix('<') {
        let first = after
            .strip_prefix('/')
            .unwrap_or(after)
            .as_bytes()
            .first()
            .copied();
        return matches!(first, Some(b'a'..=b'z' | b'A'..=b'Z'));
    }
    false
}

pub(crate) fn span_from(start: usize, end: usize) -> Span {
    Span {
        lo: u32::try_from(start).unwrap_or(u32::MAX),
        hi: u32::try_from(end).unwrap_or(u32::MAX),
    }
}

pub(crate) fn err(code: &str, msg: &str, span: Option<Span>, fixes: Vec<Fix>) -> Diagnostic {
    Diagnostic {
        code: code.to_owned(),
        severity: Severity::Error,
        message: msg.to_owned(),
        span,
        fixes,
    }
}
