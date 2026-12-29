//! Two-phase deterministic LL(2) parser matching `docs/spec/grammar.ebnf`.

use std::collections::BTreeMap;

use frisket_kernel::syntax::{ByteSpan, spans_ordered};
use frisket_model::ast::{
    AttrValue, Block, BlockKind, ContainerKind, Document, Frontmatter, Inline, LeafKind, PageSize,
    RefNamespace, TableAlign,
};
use frisket_model::diag::{Diagnostic, Fix, Severity};
use frisket_model::span::Span;
use serde::Deserialize;

/// Maximum admitted source size (4 MiB).
pub const MAX_SOURCE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct RawFrontmatter {
    title: Option<String>,
    subtitle: Option<String>,
    kit: Option<String>,
    page: Option<PageSize>,
    kind: Option<String>,
    #[serde(default)]
    meta: BTreeMap<String, String>,
}

/// Parse a Frisket Mark document, returning the AST (if structurally valid) and all syntax findings.
#[must_use]
pub fn parse_document(src: &str) -> (Option<Document>, Vec<Diagnostic>) {
    let mut diags = Vec::new();
    if src.len() > MAX_SOURCE_BYTES {
        diags.push(err("S001", "source exceeds 4 MiB limit", None, Vec::new()));
        return (None, diags);
    }

    // Hard rule: raw TAB is a syntax error (S002) with a deterministic 2-space fix.
    for (idx, b) in src.bytes().enumerate() {
        if b == b'\t' {
            let lo = u32::try_from(idx).unwrap_or(u32::MAX);
            let span = Span {
                lo,
                hi: lo.saturating_add(1),
            };
            diags.push(err(
                "S002",
                "raw tab character is forbidden in Frisket Mark; use spaces",
                Some(span),
                vec![Fix {
                    description: "replace tab with two spaces".to_owned(),
                    span,
                    replacement: "  ".to_owned(),
                }],
            ));
        }
    }

    // Split into (byte_start, byte_end_excl_newline, line_str) records preserving exact byte spans.
    let lines = split_lines(src);
    let mut pos = 0usize;
    let mut frontmatter = Frontmatter {
        kit: "frisket".to_owned(),
        ..Frontmatter::default()
    };

    if pos < lines.len() && lines[pos].text == "+++" {
        let start_line = pos;
        pos += 1;
        let body_start = if pos < lines.len() {
            lines[pos].start
        } else {
            src.len()
        };
        let mut closed = None;
        while pos < lines.len() {
            if lines[pos].text == "+++" {
                closed = Some(pos);
                break;
            }
            pos += 1;
        }
        match closed {
            Some(end_line) => {
                let body_end = lines[end_line].start;
                let toml_text = &src[body_start..body_end];
                match toml::from_str::<RawFrontmatter>(toml_text) {
                    Ok(raw) => {
                        frontmatter = Frontmatter {
                            title: raw.title,
                            subtitle: raw.subtitle,
                            kit: raw.kit.unwrap_or_else(|| "frisket".to_owned()),
                            page: raw.page.unwrap_or_default(),
                            kind: raw.kind,
                            meta: raw.meta,
                        };
                    }
                    Err(e) => {
                        diags.push(err(
                            "S005",
                            &format!("invalid TOML frontmatter: {e}"),
                            Some(Span {
                                lo: u32::try_from(lines[start_line].start).unwrap_or(0),
                                hi: u32::try_from(lines[end_line].end).unwrap_or(0),
                            }),
                            Vec::new(),
                        ));
                    }
                }
                pos = end_line + 1;
            }
            None => {
                diags.push(err(
                    "S003",
                    "unclosed TOML frontmatter (`+++`)",
                    Some(Span {
                        lo: u32::try_from(lines[start_line].start).unwrap_or(0),
                        hi: u32::try_from(lines[start_line].end).unwrap_or(0),
                    }),
                    Vec::new(),
                ));
                return (None, diags);
            }
        }
    }

    let blocks = parse_blocks(src, &lines, &mut pos, false, &mut diags);

    let source_len = u32::try_from(src.len()).unwrap_or(u32::MAX);
    let kernel_spans: Vec<ByteSpan> = blocks.iter().map(|b| b.span.into()).collect();
    if !spans_ordered(&kernel_spans, source_len) {
        diags.push(err(
            "S099",
            "internal span ordering violation",
            None,
            Vec::new(),
        ));
    }

    let doc = if diags.iter().any(|d| d.severity == Severity::Error) {
        None
    } else {
        Some(Document {
            frontmatter,
            blocks,
            source_len,
        })
    };
    (doc, diags)
}

#[derive(Clone, Copy)]
struct LineRec<'a> {
    start: usize,
    end: usize,
    text: &'a str,
}

fn split_lines(src: &str) -> Vec<LineRec<'_>> {
    let mut out = Vec::new();
    let bytes = src.as_bytes();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'\n' {
            let line_end = if i > start && bytes[i - 1] == b'\r' {
                i - 1
            } else {
                i
            };
            out.push(LineRec {
                start,
                end: i + 1,
                text: &src[start..line_end],
            });
            start = i + 1;
        }
        i += 1;
    }
    if start < bytes.len() {
        out.push(LineRec {
            start,
            end: bytes.len(),
            text: &src[start..],
        });
    }
    out
}

fn parse_blocks(
    src: &str,
    lines: &[LineRec<'_>],
    pos: &mut usize,
    stop_on_close_dir: bool,
    diags: &mut Vec<Diagnostic>,
) -> Vec<Block> {
    let mut blocks = Vec::new();
    while *pos < lines.len() {
        let line = lines[*pos];
        let trimmed = line.text.trim();

        if trimmed.is_empty() {
            *pos += 1;
            continue;
        }

        if stop_on_close_dir && trimmed == ":::" {
            break;
        }

        // Reject raw HTML tags / comments (S008).
        if starts_with_raw_html(trimmed) {
            diags.push(err(
                "S008",
                "raw HTML is forbidden in Frisket Mark; use typed `:::` blocks",
                Some(line_span(line)),
                Vec::new(),
            ));
            *pos += 1;
            continue;
        }

        // Headings (#, ##, ###; ####+ is S014).
        if line.text.starts_with('#') {
            let hashes = line.text.bytes().take_while(|&b| b == b'#').count();
            if line.text.as_bytes().get(hashes) == Some(&b' ') {
                if hashes > 3 {
                    diags.push(err(
                        "S014",
                        "heading depth > 3 (`####`) is forbidden; restructure under `###`",
                        Some(line_span(line)),
                        Vec::new(),
                    ));
                    *pos += 1;
                    continue;
                }
                let rest = &line.text[hashes + 1..];
                let (title_part, id) = split_trailing_id(rest);
                let inlines = parse_inlines(title_part, line.start + hashes + 1, diags);
                blocks.push(Block {
                    span: line_span(line),
                    kind: BlockKind::Heading {
                        level: u8::try_from(hashes).unwrap_or(3),
                        id,
                        inlines,
                    },
                });
                *pos += 1;
                continue;
            }
        }

        // Code fence (```).
        if let Some(after) = line.text.strip_prefix("```") {
            let start_byte = line.start;
            let (lang, attrs) = parse_fence_header(after.trim(), line.start + 3, diags);
            *pos += 1;
            let mut code_lines = Vec::new();
            let mut closed = false;
            let mut end_byte = line.end;
            while *pos < lines.len() {
                if lines[*pos].text.trim() == "```" {
                    end_byte = lines[*pos].end;
                    *pos += 1;
                    closed = true;
                    break;
                }
                code_lines.push(lines[*pos].text);
                end_byte = lines[*pos].end;
                *pos += 1;
            }
            if !closed {
                diags.push(err(
                    "S003",
                    "unclosed code fence (` ``` `)",
                    Some(line_span(line)),
                    Vec::new(),
                ));
            }
            blocks.push(Block {
                span: span_from(start_byte, end_byte),
                kind: BlockKind::CodeFence {
                    lang,
                    attrs,
                    code: code_lines.join("\n"),
                },
            });
            continue;
        }

        // Math block ($$).
        if let Some(after) = line.text.strip_prefix("$$") {
            let start_byte = line.start;
            let (_, id) = split_trailing_id(after.trim());
            *pos += 1;
            let mut math_lines = Vec::new();
            let mut closed = false;
            let mut end_byte = line.end;
            while *pos < lines.len() {
                if lines[*pos].text.trim() == "$$" {
                    end_byte = lines[*pos].end;
                    *pos += 1;
                    closed = true;
                    break;
                }
                math_lines.push(lines[*pos].text);
                end_byte = lines[*pos].end;
                *pos += 1;
            }
            if !closed {
                diags.push(err(
                    "S003",
                    "unclosed display math block (`$$`)",
                    Some(line_span(line)),
                    Vec::new(),
                ));
            }
            blocks.push(Block {
                span: span_from(start_byte, end_byte),
                kind: BlockKind::MathBlock {
                    id,
                    body: math_lines.join("\n"),
                },
            });
            continue;
        }

        // Directives (`::: kind [id] [{attrs}]`).
        if let Some(after) = line.text.strip_prefix(":::") {
            let after = after.trim();
            if after.is_empty() {
                diags.push(err(
                    "S004",
                    "unexpected closing `:::` without an open directive",
                    Some(line_span(line)),
                    Vec::new(),
                ));
                *pos += 1;
                continue;
            }
            if let Some(block) = parse_directive(src, lines, pos, diags) {
                blocks.push(block);
            }
            continue;
        }

        // Pipe table (`| ... |` followed by `| --- |`).
        if line.text.starts_with('|')
            && line.text.ends_with('|')
            && *pos + 1 < lines.len()
            && is_pipe_align_row(lines[*pos + 1].text)
        {
            blocks.push(parse_pipe_table(lines, pos, diags));
            continue;
        }

        // Bullet list (`- `).
        if line.text.starts_with("- ") {
            let start_byte = line.start;
            let mut end_byte = line.end;
            let mut items = Vec::new();
            while *pos < lines.len() {
                if let Some(item_text) = lines[*pos].text.strip_prefix("- ") {
                    items.push(parse_inlines(item_text, lines[*pos].start + 2, diags));
                    end_byte = lines[*pos].end;
                    *pos += 1;
                } else {
                    break;
                }
            }
            blocks.push(Block {
                span: span_from(start_byte, end_byte),
                kind: BlockKind::List {
                    ordered: false,
                    items,
                },
            });
            continue;
        }

        // Ordered list (`1. `).
        if ordered_prefix_len(line.text).is_some() {
            let start_byte = line.start;
            let mut end_byte = line.end;
            let mut items = Vec::new();
            while *pos < lines.len() {
                if let Some(plen) = ordered_prefix_len(lines[*pos].text) {
                    let item_text = &lines[*pos].text[plen..];
                    items.push(parse_inlines(item_text, lines[*pos].start + plen, diags));
                    end_byte = lines[*pos].end;
                    *pos += 1;
                } else {
                    break;
                }
            }
            blocks.push(Block {
                span: span_from(start_byte, end_byte),
                kind: BlockKind::List {
                    ordered: true,
                    items,
                },
            });
            continue;
        }

        // Paragraph: consecutive non-blank prose lines not starting a new block.
        let start_byte = line.start;
        let mut end_byte = line.end;
        let mut para_text = String::new();
        while *pos < lines.len() {
            let cur = lines[*pos];
            let t = cur.text.trim();
            if t.is_empty()
                || (stop_on_close_dir && t == ":::")
                || starts_block(cur.text)
                || starts_with_raw_html(t)
            {
                break;
            }
            if !para_text.is_empty() {
                para_text.push(' ');
            }
            para_text.push_str(cur.text);
            end_byte = cur.end;
            *pos += 1;
        }
        let inlines = parse_inlines(&para_text, start_byte, diags);
        blocks.push(Block {
            span: span_from(start_byte, end_byte),
            kind: BlockKind::Paragraph { inlines },
        });
    }
    blocks
}

fn parse_directive(
    src: &str,
    lines: &[LineRec<'_>],
    pos: &mut usize,
    diags: &mut Vec<Diagnostic>,
) -> Option<Block> {
    let header_line = lines[*pos];
    let header = header_line.text.trim_start_matches(":::").trim();
    let (kind_str, rest) = split_first_word(header);
    let (id, attrs) = parse_id_and_attrs(rest, header_line.start, diags);

    if let Some(ckind) = match kind_str {
        "callout" => Some(ContainerKind::Callout),
        "theorem" => Some(ContainerKind::Theorem),
        "lemma" => Some(ContainerKind::Lemma),
        "proof" => Some(ContainerKind::Proof),
        "decision" => Some(ContainerKind::Decision),
        "figure-grid" => Some(ContainerKind::FigureGrid),
        _ => None,
    } {
        *pos += 1;
        let children = parse_blocks(src, lines, pos, true, diags);
        let end_byte = if *pos < lines.len() && lines[*pos].text.trim() == ":::" {
            let eb = lines[*pos].end;
            *pos += 1;
            eb
        } else {
            diags.push(err(
                "S004",
                &format!("unclosed `::: {kind_str}` directive (missing closing `:::`)"),
                Some(line_span(header_line)),
                Vec::new(),
            ));
            lines.last().map_or(header_line.end, |l| l.end)
        };
        return Some(Block {
            span: span_from(header_line.start, end_byte),
            kind: BlockKind::Container {
                kind: ckind,
                id,
                attrs,
                children,
            },
        });
    }

    if let Some(lkind) = match kind_str {
        "figure" => Some(LeafKind::Figure),
        "asset" => Some(LeafKind::Asset),
        "divider" => Some(LeafKind::Divider),
        "table" => Some(LeafKind::Table),
        _ => None,
    } {
        *pos += 1;
        if lkind == LeafKind::Table {
            let body_start = if *pos < lines.len() {
                lines[*pos].start
            } else {
                src.len()
            };
            let mut closed = None;
            while *pos < lines.len() {
                if lines[*pos].text.trim() == ":::" {
                    closed = Some(*pos);
                    break;
                }
                *pos += 1;
            }
            let (body, end_byte) = match closed {
                Some(close_idx) => {
                    let body_str = src[body_start..lines[close_idx].start].to_owned();
                    let eb = lines[close_idx].end;
                    *pos = close_idx + 1;
                    (Some(body_str), eb)
                }
                None => {
                    diags.push(err(
                        "S004",
                        "unclosed `::: table` directive (missing closing `:::`) ",
                        Some(line_span(header_line)),
                        Vec::new(),
                    ));
                    (None, header_line.end)
                }
            };
            return Some(Block {
                span: span_from(header_line.start, end_byte),
                kind: BlockKind::Leaf {
                    kind: lkind,
                    id,
                    attrs,
                    body,
                },
            });
        }
        return Some(Block {
            span: line_span(header_line),
            kind: BlockKind::Leaf {
                kind: lkind,
                id,
                attrs,
                body: None,
            },
        });
    }

    diags.push(err(
        "S009",
        &format!("unknown directive `::: {kind_str}`"),
        Some(line_span(header_line)),
        Vec::new(),
    ));
    *pos += 1;
    None
}

fn parse_pipe_table(lines: &[LineRec<'_>], pos: &mut usize, diags: &mut Vec<Diagnostic>) -> Block {
    let start_byte = lines[*pos].start;
    let headers = parse_pipe_row(lines[*pos], diags);
    *pos += 1;
    let aligns = parse_pipe_aligns(lines[*pos].text);
    let mut end_byte = lines[*pos].end;
    *pos += 1;
    let mut rows = Vec::new();
    while *pos < lines.len() && lines[*pos].text.starts_with('|') && lines[*pos].text.ends_with('|')
    {
        rows.push(parse_pipe_row(lines[*pos], diags));
        end_byte = lines[*pos].end;
        *pos += 1;
    }
    Block {
        span: span_from(start_byte, end_byte),
        kind: BlockKind::PipeTable {
            headers,
            aligns,
            rows,
        },
    }
}

fn parse_pipe_row(line: LineRec<'_>, diags: &mut Vec<Diagnostic>) -> Vec<Vec<Inline>> {
    let inner = line.text.trim_start_matches('|').trim_end_matches('|');
    inner
        .split('|')
        .map(|cell| parse_inlines(cell.trim(), line.start, diags))
        .collect()
}

fn parse_pipe_aligns(line: &str) -> Vec<TableAlign> {
    let inner = line.trim_start_matches('|').trim_end_matches('|');
    inner
        .split('|')
        .map(|cell| {
            let t = cell.trim();
            match (t.starts_with(':'), t.ends_with(':')) {
                (true, true) => TableAlign::Center,
                (false, true) => TableAlign::Right,
                _ => TableAlign::Left,
            }
        })
        .collect()
}

fn is_pipe_align_row(line: &str) -> bool {
    if !line.starts_with('|') || !line.ends_with('|') {
        return false;
    }
    let inner = line.trim_start_matches('|').trim_end_matches('|');
    let cells: Vec<&str> = inner.split('|').collect();
    !cells.is_empty()
        && cells.iter().all(|c| {
            let t = c.trim();
            let core = t.trim_start_matches(':').trim_end_matches(':');
            core.len() >= 3 && core.bytes().all(|b| b == b'-')
        })
}

/// Phase 2 bounded LL(2) inline parser.
fn parse_inlines(text: &str, base_offset: usize, diags: &mut Vec<Diagnostic>) -> Vec<Inline> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let mut buf = String::new();

    let flush = |buf: &mut String, out: &mut Vec<Inline>| {
        if !buf.is_empty() {
            out.push(Inline::Text(std::mem::take(buf)));
        }
    };

    while i < bytes.len() {
        let b = bytes[i];

        // Escape sequence.
        if b == b'\\' && i + 1 < bytes.len() {
            let next = bytes[i + 1] as char;
            buf.push(next);
            i += 2;
            continue;
        }

        // Raw inline HTML rejection (`<tag` or `<!--`).
        if b == b'<' && starts_with_raw_html(&text[i..]) {
            let lo = u32::try_from(base_offset + i).unwrap_or(u32::MAX);
            diags.push(err(
                "S008",
                "raw inline HTML is forbidden in Frisket Mark",
                Some(Span {
                    lo,
                    hi: lo.saturating_add(1),
                }),
                Vec::new(),
            ));
            i += 1;
            continue;
        }

        // Non-breaking tie (`~`).
        if b == b'~' {
            flush(&mut buf, &mut out);
            out.push(Inline::Nbsp);
            i += 1;
            continue;
        }

        // Strong (`**...**`).
        if b == b'*' && bytes.get(i + 1) == Some(&b'*') {
            if let Some(rel_end) = text[i + 2..].find("**") {
                flush(&mut buf, &mut out);
                let inner = &text[i + 2..i + 2 + rel_end];
                out.push(Inline::Strong(parse_inlines(
                    inner,
                    base_offset + i + 2,
                    diags,
                )));
                i = i + 2 + rel_end + 2;
                continue;
            }
            let lo = u32::try_from(base_offset + i).unwrap_or(u32::MAX);
            diags.push(err(
                "S003",
                "unclosed strong delimiter (`**`)",
                Some(Span { lo, hi: lo + 2 }),
                Vec::new(),
            ));
            i += 2;
            continue;
        }

        // Emphasis (`*...*`).
        if b == b'*' {
            if let Some(rel_end) = text[i + 1..].find('*') {
                flush(&mut buf, &mut out);
                let inner = &text[i + 1..i + 1 + rel_end];
                out.push(Inline::Emph(parse_inlines(
                    inner,
                    base_offset + i + 1,
                    diags,
                )));
                i = i + 1 + rel_end + 1;
                continue;
            }
            let lo = u32::try_from(base_offset + i).unwrap_or(u32::MAX);
            diags.push(err(
                "S003",
                "unclosed emphasis delimiter (`*`)",
                Some(Span { lo, hi: lo + 1 }),
                Vec::new(),
            ));
            i += 1;
            continue;
        }

        // Inline code (`` `...` ``).
        if b == b'`' {
            if let Some(rel_end) = text[i + 1..].find('`') {
                flush(&mut buf, &mut out);
                out.push(Inline::Code(text[i + 1..i + 1 + rel_end].to_owned()));
                i = i + 1 + rel_end + 1;
                continue;
            }
            let lo = u32::try_from(base_offset + i).unwrap_or(u32::MAX);
            diags.push(err(
                "S003",
                "unclosed inline code delimiter (`` ` ``)",
                Some(Span { lo, hi: lo + 1 }),
                Vec::new(),
            ));
            i += 1;
            continue;
        }

        // Inline math (`$...$`).
        if b == b'$' {
            if let Some(rel_end) = text[i + 1..].find('$') {
                flush(&mut buf, &mut out);
                out.push(Inline::Math(text[i + 1..i + 1 + rel_end].to_owned()));
                i = i + 1 + rel_end + 1;
                continue;
            }
            let lo = u32::try_from(base_offset + i).unwrap_or(u32::MAX);
            diags.push(err(
                "S003",
                "unclosed inline math delimiter (`$`)",
                Some(Span { lo, hi: lo + 1 }),
                Vec::new(),
            ));
            i += 1;
            continue;
        }

        // Footnote (`[^id]`), Link (`[text](url)`), or Role span (`[text]{attrs}`).
        if b == b'[' {
            if text[i..].starts_with("[^")
                && let Some(rel_end) = text[i + 2..].find(']')
            {
                flush(&mut buf, &mut out);
                let id = text[i + 2..i + 2 + rel_end].to_owned();
                let span = span_from(base_offset + i, base_offset + i + 2 + rel_end + 1);
                out.push(Inline::FootnoteRef { id, span });
                i = i + 2 + rel_end + 1;
                continue;
            }
            if let Some(close_br) = text[i + 1..].find(']') {
                let after_idx = i + 1 + close_br + 1;
                let inner = &text[i + 1..i + 1 + close_br];
                if bytes.get(after_idx) == Some(&b'(')
                    && let Some(close_par) = text[after_idx + 1..].find(')')
                {
                    flush(&mut buf, &mut out);
                    let url = text[after_idx + 1..after_idx + 1 + close_par].to_owned();
                    out.push(Inline::Link {
                        text: parse_inlines(inner, base_offset + i + 1, diags),
                        url,
                    });
                    i = after_idx + 1 + close_par + 1;
                    continue;
                } else if bytes.get(after_idx) == Some(&b'{')
                    && let Some(close_cur) = text[after_idx + 1..].find('}')
                {
                    flush(&mut buf, &mut out);
                    let attr_src = &text[after_idx..=after_idx + 1 + close_cur];
                    let (_, attrs) = parse_id_and_attrs(attr_src, base_offset + after_idx, diags);
                    out.push(Inline::RoleSpan {
                        text: parse_inlines(inner, base_offset + i + 1, diags),
                        attrs,
                    });
                    i = after_idx + 1 + close_cur + 1;
                    continue;
                }
            }
            let lo = u32::try_from(base_offset + i).unwrap_or(u32::MAX);
            let span = Span {
                lo,
                hi: lo.saturating_add(1),
            };
            diags.push(err(
                "S006",
                "bare `[` must be followed by `(url)` or `{attrs}`; escape literal brackets as `\\[`",
                Some(span),
                vec![Fix {
                    description: "escape literal `[`".to_owned(),
                    span,
                    replacement: "\\[".to_owned(),
                }],
            ));
            i += 1;
            continue;
        }

        // Cross-reference (`@ns:id`).
        if b == b'@'
            && let Some((ns, id, consumed)) = parse_cross_ref(&text[i..])
        {
            flush(&mut buf, &mut out);
            let span = span_from(base_offset + i, base_offset + i + consumed);
            out.push(Inline::CrossRef { ns, id, span });
            i += consumed;
            continue;
        }

        // Ordinary UTF-8 char.
        if let Some(ch) = text[i..].chars().next() {
            buf.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    flush(&mut buf, &mut out);
    out
}

fn parse_cross_ref(s: &str) -> Option<(RefNamespace, String, usize)> {
    let rest = s.strip_prefix('@')?;
    let colon = rest.find(':')?;
    let ns_str = &rest[..colon];
    let ns = match ns_str {
        "sec" => RefNamespace::Sec,
        "fig" => RefNamespace::Fig,
        "tbl" => RefNamespace::Tbl,
        "eq" => RefNamespace::Eq,
        "thm" => RefNamespace::Thm,
        "cite" => RefNamespace::Cite,
        _ => return None,
    };
    let after_colon = &rest[colon + 1..];
    let id_len = after_colon
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'-' || *b == b'_')
        .count();
    if id_len == 0 {
        return None;
    }
    let id = after_colon[..id_len].to_owned();
    Some((ns, id, 1 + colon + 1 + id_len))
}

fn split_trailing_id(s: &str) -> (&str, Option<String>) {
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

fn parse_fence_header(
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

fn parse_id_and_attrs(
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

    let attr_str = if let Some(brace_pos) = trimmed.find('{') {
        let before = trimmed[..brace_pos].trim();
        if !before.is_empty() {
            id = Some(before.to_owned());
        }
        &trimmed[brace_pos..]
    } else {
        id = Some(trimmed.to_owned());
        return (id, attrs);
    };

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

    let inner = &attr_str[1..attr_str.len() - 1];
    let tokens = split_attr_pairs(inner);
    for pair in tokens {
        let p = pair.trim();
        if p.is_empty() {
            continue;
        }
        if let Some(hash_id) = p.strip_prefix('#') {
            id = Some(hash_id.to_owned());
            continue;
        }
        if let Some((k, v)) = p.split_once('=') {
            let key = k.trim().to_owned();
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
            attrs.insert(key, val);
        } else {
            let lo = u32::try_from(base).unwrap_or(0);
            diags.push(err(
                "S007",
                &format!("malformed attribute `{p}`"),
                Some(Span { lo, hi: lo + 1 }),
                Vec::new(),
            ));
        }
    }
    (id, attrs)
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
            continue;
        }
        if in_str {
            if ch == '\\' {
                cur.push(ch);
                esc = true;
            } else if ch == '"' {
                cur.push(ch);
                in_str = false;
            } else {
                cur.push(ch);
            }
            continue;
        }
        if ch == '"' {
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

fn split_first_word(s: &str) -> (&str, &str) {
    match s.find(char::is_whitespace) {
        Some(idx) => (&s[..idx], s[idx..].trim_start()),
        None => (s, ""),
    }
}

fn ordered_prefix_len(s: &str) -> Option<usize> {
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

fn starts_block(line: &str) -> bool {
    line.starts_with('#')
        || line.starts_with("```")
        || line.starts_with("$$")
        || line.starts_with(":::")
        || line.starts_with("- ")
        || ordered_prefix_len(line).is_some()
        || (line.starts_with('|') && line.ends_with('|'))
}

fn starts_with_raw_html(s: &str) -> bool {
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

fn line_span(line: LineRec<'_>) -> Span {
    span_from(line.start, line.end)
}

fn span_from(start: usize, end: usize) -> Span {
    Span {
        lo: u32::try_from(start).unwrap_or(u32::MAX),
        hi: u32::try_from(end).unwrap_or(u32::MAX),
    }
}

fn err(code: &str, msg: &str, span: Option<Span>, fixes: Vec<Fix>) -> Diagnostic {
    Diagnostic {
        code: code.to_owned(),
        severity: Severity::Error,
        message: msg.to_owned(),
        span,
        fixes,
    }
}
