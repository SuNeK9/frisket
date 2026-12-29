//! Balanced ragged-right Knuth-Plass wrapping for headings, titles, and card headlines (`#25`).
//!
//! Unlike body-paragraph breaking (which fills every line except the last), display headings and
//! card titles look ragged if line 1 is 95% wide and line 2 has a single trailing runt word.
//! [`break_balanced`] finds the minimum line count that fits `max_width_sub`, then chooses the
//! exact integer break sequence minimizing variance around the mean line width while heavily
//! penalizing any 1-word final runt line.

use crate::measure::{FaceKind, Measurer};

/// Break display text (`H1`–`H3`, banner titles, slide titles, card headlines) into balanced lines
/// that fit within `max_width_sub` and avoid 1-word runts whenever `>= 2` lines are needed.
#[must_use]
pub fn break_balanced(
    text: &str,
    max_width_sub: i32,
    size_sub: i32,
    face: FaceKind,
    measurer: &Measurer<'_>,
) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let widths: Vec<i32> = words
        .iter()
        .map(|w| measurer.width_sub(w, face, size_sub))
        .collect();
    let space_w = measurer.space_sub(face, size_sub);
    let total_w = span_width(&widths, 0, words.len(), space_w);
    if total_w <= max_width_sub || words.len() == 1 {
        return vec![words.join(" ")];
    }

    let min_lines = greedy_line_count(&widths, max_width_sub, space_w).max(2);
    let target_w = total_w / (min_lines as i32);
    let breaks = solve_balanced_dp(&widths, max_width_sub, target_w, space_w, min_lines);
    breaks
        .into_iter()
        .map(|(s, e)| words[s..e].join(" "))
        .collect()
}

fn span_width(widths: &[i32], i: usize, j: usize, space_w: i32) -> i32 {
    let mut w: i32 = 0;
    for (k, &ww) in widths.iter().enumerate().take(j).skip(i) {
        w = w.saturating_add(ww);
        if k + 1 < j {
            w = w.saturating_add(space_w);
        }
    }
    w
}

fn greedy_line_count(widths: &[i32], max_width_sub: i32, space_w: i32) -> usize {
    let mut lines = 1usize;
    let mut cur = 0i32;
    for &w in widths {
        if cur == 0 {
            cur = w;
        } else if cur.saturating_add(space_w).saturating_add(w) <= max_width_sub {
            cur = cur.saturating_add(space_w).saturating_add(w);
        } else {
            lines += 1;
            cur = w;
        }
    }
    lines
}

fn solve_balanced_dp(
    widths: &[i32],
    max_width_sub: i32,
    target_w: i32,
    space_w: i32,
    max_lines: usize,
) -> Vec<(usize, usize)> {
    const INF: i128 = i128::MAX / 4;
    let n = widths.len();
    let mut dp = vec![vec![INF; n + 1]; max_lines + 1];
    let mut prev = vec![vec![0usize; n + 1]; max_lines + 1];
    dp[0][0] = 0;

    for l in 1..=max_lines {
        for j in l..=n {
            let is_last = l == max_lines && j == n;
            fill_dp_cell(
                widths,
                max_width_sub,
                target_w,
                space_w,
                l,
                j,
                is_last,
                &mut dp,
                &mut prev,
            );
        }
    }

    let mut best_l = max_lines;
    let mut best_cost = INF;
    for (l, row) in dp.iter().enumerate().skip(1) {
        if row[n] < best_cost {
            best_cost = row[n];
            best_l = l;
        }
    }

    let mut breaks = Vec::new();
    let mut cur_j = n;
    let mut cur_l = best_l;
    while cur_l > 0 && cur_j > 0 {
        let start = prev[cur_l][cur_j];
        breaks.push((start, cur_j));
        cur_j = start;
        cur_l -= 1;
    }
    breaks.reverse();
    breaks
}

#[allow(clippy::too_many_arguments)]
fn fill_dp_cell(
    widths: &[i32],
    max_width_sub: i32,
    target_w: i32,
    space_w: i32,
    l: usize,
    j: usize,
    is_last: bool,
    dp: &mut [Vec<i128>],
    prev: &mut [Vec<usize>],
) {
    const INF: i128 = i128::MAX / 4;
    for i in (l - 1..j).rev() {
        let w = span_width(widths, i, j, space_w);
        if w > max_width_sub && j > i + 1 {
            break;
        }
        if dp[l - 1][i] == INF {
            continue;
        }
        let cost = line_cost(w, max_width_sub, target_w, i, j, l, is_last);
        let cand = dp[l - 1][i].saturating_add(cost);
        if cand < dp[l][j] {
            dp[l][j] = cand;
            prev[l][j] = i;
        }
    }
}

fn line_cost(
    w: i32,
    max_width_sub: i32,
    target_w: i32,
    i: usize,
    j: usize,
    l: usize,
    is_last: bool,
) -> i128 {
    if w > max_width_sub {
        let over = i128::from(w - max_width_sub);
        return 10_000_000_000_000_000_000_i128 + over * over;
    }
    let diff = i128::from(w - target_w);
    let mut cost = diff * diff;
    // Strongly discourage a 1-word final runt when we have 2+ lines.
    if is_last && l >= 2 && j == i + 1 {
        let runt = i128::from(max_width_sub.max(1));
        cost = cost.saturating_add(runt * runt * 4);
    }
    cost
}

#[cfg(test)]
mod tests {
    use super::break_balanced;
    use crate::measure::{FaceKind, FontBundle, Measurer};
    use frisket_kernel::pt_to_sub;

    const SERIF: &[u8] = include_bytes!("../../../kits/frisket/fonts/SourceSerif4-Variable.ttf");

    #[test]
    fn heading_wrapping_avoids_single_word_runt() {
        let fonts = FontBundle {
            body_regular: SERIF,
            body_bold: SERIF,
            body_italic: SERIF,
            heading_regular: SERIF,
            heading_bold: SERIF,
            mono: SERIF,
        };
        let measurer = Measurer::new(fonts).expect("fonts load");
        let lines = break_balanced(
            "Architecture Overview and Formal Verification Pipeline",
            pt_to_sub(280),
            pt_to_sub(15),
            FaceKind::Bold,
            &measurer,
        );
        assert!(lines.len() >= 2, "expected wrapped lines, got {lines:?}");
        let last_words = lines.last().map_or(0, |l| l.split_whitespace().count());
        assert!(
            last_words >= 2,
            "balanced wrap should avoid 1-word runt: {lines:?}"
        );
    }
}
