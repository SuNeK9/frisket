//! Sub-paragraph / per-cell token-level UTF-16 diff returning strictly descending disjoint hunks.

/// One UTF-16 replacement hunk anchored at exact server Kix coordinates `[start, end)`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Utf16Hunk {
    pub start: u32,
    pub end: u32,
    pub insert: String,
}

/// Tokenizes `text` into words and whitespace runs with exact relative UTF-16 `[start, end)` offsets.
fn tokenize_utf16(text: &str) -> Vec<(&str, u32, u32)> {
    let mut tokens = Vec::new();
    let mut cur_start_byte = 0usize;
    let mut cur_start_u16 = 0u32;
    let mut u16_pos = 0u32;
    let mut in_ws: Option<bool> = None;

    for (byte_idx, ch) in text.char_indices() {
        let ws = ch.is_whitespace();
        if let Some(prev_ws) = in_ws
            && prev_ws != ws
        {
            if let Some(slice) = text.get(cur_start_byte..byte_idx) {
                tokens.push((slice, cur_start_u16, u16_pos));
            }
            cur_start_byte = byte_idx;
            cur_start_u16 = u16_pos;
        }
        in_ws = Some(ws);
        u16_pos = u16_pos.saturating_add(ch.len_utf16() as u32);
    }
    if cur_start_byte < text.len()
        && let Some(slice) = text.get(cur_start_byte..)
    {
        tokens.push((slice, cur_start_u16, u16_pos));
    }
    tokens
}

/// Computes minimal token-level UTF-16 hunks for one paragraph or table cell starting at
/// `base_start` (never touching any terminal newline past `old_text`), returned in **strictly
/// descending** `start` order so applying them sequentially never shifts earlier coordinates.
#[must_use]
pub fn diff_segment_utf16(base_start: u32, old_text: &str, new_text: &str) -> Vec<Utf16Hunk> {
    if old_text == new_text {
        return Vec::new();
    }
    let old_toks = tokenize_utf16(old_text);
    let new_toks = tokenize_utf16(new_text);

    // Strip common prefix and suffix tokens first so LCS stays tiny and fast.
    let mut pfx = 0usize;
    while pfx < old_toks.len()
        && pfx < new_toks.len()
        && old_toks.get(pfx).map(|t| t.0) == new_toks.get(pfx).map(|t| t.0)
    {
        pfx = pfx.saturating_add(1);
    }
    let mut old_tail = old_toks.len();
    let mut new_tail = new_toks.len();
    while old_tail > pfx
        && new_tail > pfx
        && old_toks.get(old_tail.saturating_sub(1)).map(|t| t.0)
            == new_toks.get(new_tail.saturating_sub(1)).map(|t| t.0)
    {
        old_tail = old_tail.saturating_sub(1);
        new_tail = new_tail.saturating_sub(1);
    }

    let old_mid = old_toks.get(pfx..old_tail).unwrap_or_default();
    let new_mid = new_toks.get(pfx..new_tail).unwrap_or_default();

    // Bound DP table size (`<= 256 x 256`) so large rewritten paragraphs degrade to one clean hunk.
    if old_mid.len().saturating_mul(new_mid.len()) > 65_536 {
        let start_rel = old_mid
            .first()
            .map(|t| t.1)
            .or_else(|| old_toks.get(pfx).map(|t| t.1))
            .unwrap_or_else(|| utf16_len(old_text));
        let end_rel = old_mid.last().map_or(start_rel, |t| t.2);
        let ins: String = new_mid.iter().map(|t| t.0).collect();
        return vec![Utf16Hunk {
            start: base_start.saturating_add(start_rel),
            end: base_start.saturating_add(end_rel),
            insert: ins,
        }];
    }

    let anchors = lcs_anchors(old_mid, new_mid);
    let mut hunks = Vec::new();
    let mut oi = 0usize;
    let mut ni = 0usize;
    for (ao, an) in anchors
        .into_iter()
        .chain(std::iter::once((old_mid.len(), new_mid.len())))
    {
        if oi < ao || ni < an {
            let start_rel = old_mid
                .get(oi)
                .map(|t| t.1)
                .or_else(|| old_toks.get(pfx.saturating_add(oi)).map(|t| t.1))
                .unwrap_or_else(|| utf16_len(old_text));
            let end_rel = if oi < ao {
                old_mid.get(ao.saturating_sub(1)).map_or(start_rel, |t| t.2)
            } else {
                start_rel
            };
            let insert: String = new_mid
                .get(ni..an)
                .unwrap_or_default()
                .iter()
                .map(|t| t.0)
                .collect();
            hunks.push(Utf16Hunk {
                start: base_start.saturating_add(start_rel),
                end: base_start.saturating_add(end_rel),
                insert,
            });
        }
        oi = ao.saturating_add(1);
        ni = an.saturating_add(1);
    }

    hunks.sort_by(|a, b| b.start.cmp(&a.start).then_with(|| b.end.cmp(&a.end)));
    hunks
}

fn lcs_anchors(old: &[(&str, u32, u32)], new: &[(&str, u32, u32)]) -> Vec<(usize, usize)> {
    let m = old.len();
    let n = new.len();
    let stride = n.saturating_add(1);
    let mut dp = vec![0u16; m.saturating_add(1).saturating_mul(stride)];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            let val = if old.get(i).map(|t| t.0) == new.get(j).map(|t| t.0) {
                dp.get(
                    i.saturating_add(1)
                        .saturating_mul(stride)
                        .saturating_add(j.saturating_add(1)),
                )
                .copied()
                .unwrap_or(0)
                .saturating_add(1)
            } else {
                let down = dp
                    .get(i.saturating_add(1).saturating_mul(stride).saturating_add(j))
                    .copied()
                    .unwrap_or(0);
                let right = dp
                    .get(i.saturating_mul(stride).saturating_add(j.saturating_add(1)))
                    .copied()
                    .unwrap_or(0);
                down.max(right)
            };
            if let Some(slot) = dp.get_mut(i.saturating_mul(stride).saturating_add(j)) {
                *slot = val;
            }
        }
    }
    let mut pairs = Vec::new();
    let (mut i, mut j) = (0usize, 0usize);
    while i < m && j < n {
        if old.get(i).map(|t| t.0) == new.get(j).map(|t| t.0) {
            pairs.push((i, j));
            i = i.saturating_add(1);
            j = j.saturating_add(1);
        } else {
            let down = dp
                .get(i.saturating_add(1).saturating_mul(stride).saturating_add(j))
                .copied()
                .unwrap_or(0);
            let right = dp
                .get(i.saturating_mul(stride).saturating_add(j.saturating_add(1)))
                .copied()
                .unwrap_or(0);
            if down >= right {
                i = i.saturating_add(1);
            } else {
                j = j.saturating_add(1);
            }
        }
    }
    pairs
}

/// UTF-16 code-unit length of `s` (saturating to `u32::MAX`).
#[must_use]
pub fn utf16_len(s: &str) -> u32 {
    u32::try_from(s.encode_utf16().count()).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::diff_segment_utf16;

    #[test]
    fn preserves_unchanged_words_around_edits_in_descending_order() {
        let old = "The quick brown fox jumps over the lazy dog";
        let new = "The fast brown fox leaps over the lazy dog";
        let hunks = diff_segment_utf16(10, old, new);
        assert_eq!(hunks.len(), 2);
        assert!(
            hunks[0].start > hunks[1].end,
            "must be descending: {hunks:?}"
        );
        assert_eq!(hunks[0].insert, "leaps");
        assert_eq!(hunks[1].insert, "fast");
    }
}
