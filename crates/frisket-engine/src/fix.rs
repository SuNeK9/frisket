//! Bounded tried-fix engine (`frisket fix`, `#15`), verified by `spec/DocFixLoop.tla`.
//!
//! Every candidate fix is re-checked through [`check_source_with_assets`] and kept ONLY when
//! `(new.errors, new.warnings) < (old.errors, old.warnings)` (strict lexicographic improvement).
//! Round count is hard-bounded by `max_rounds.min(HARD_MAX_ROUNDS)`.

use frisket_model::diag::{AppliedFix, Diagnostic, Fix, FixOutcome, Report};
use frisket_model::layout::AssetMap;

use crate::{check_deck_with_assets, check_source_with_assets, is_deck_source};

/// Hard upper bound on fix rounds (mirrors `MaxRounds` in `spec/DocFixLoop.tla`).
pub const HARD_MAX_ROUNDS: usize = 16;

fn check_any(src: &str, assets: &AssetMap) -> Report {
    if is_deck_source(src) {
        check_deck_with_assets(src, assets).1
    } else {
        check_source_with_assets(src, assets).1
    }
}

/// Apply tried fixes iteratively up to `max_rounds` (capped at [`HARD_MAX_ROUNDS`]).
#[tauten::pure]
#[must_use]
pub fn fix_source(src: &str, assets: &AssetMap, max_rounds: usize) -> FixOutcome {
    let budget = max_rounds.min(HARD_MAX_ROUNDS);
    let mut cur = src.to_owned();
    let mut report = check_any(&cur, assets);
    let mut applied = Vec::new();
    let mut rounds = 0usize;

    while rounds < budget {
        if report.errors == 0 && report.warnings == 0 {
            break;
        }
        let candidates = collect_candidates(&cur, &report.diagnostics);
        if candidates.is_empty() {
            break;
        }
        rounds += 1;
        let Some((next_src, next_rep, kept)) =
            try_best_candidate(&cur, &report, &candidates, assets)
        else {
            break;
        };
        applied.push(AppliedFix {
            round: rounds,
            code: kept.0,
            description: kept.1.description,
            span: kept.1.span,
            replacement: kept.1.replacement,
        });
        cur = next_src;
        report = next_rep;
    }

    let changed = cur != src;
    FixOutcome {
        fixed_source: cur,
        changed,
        rounds,
        applied,
        report,
    }
}

fn collect_candidates(src: &str, diags: &[Diagnostic]) -> Vec<(String, Fix)> {
    let mut out = Vec::new();
    for d in diags {
        for f in &d.fixes {
            out.push((d.code.clone(), f.clone()));
        }
        if let Some(synth) = synthesize_syntax_fix(src, d) {
            out.push((d.code.clone(), synth));
        }
    }
    out.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.span.lo.cmp(&b.1.span.lo))
            .then_with(|| a.1.span.hi.cmp(&b.1.span.hi))
    });
    out
}

fn synthesize_syntax_fix(src: &str, d: &Diagnostic) -> Option<Fix> {
    let span = d.span?;
    let s = span.lo as usize;
    let e = span.hi as usize;
    if s > e || e > src.len() || !src.is_char_boundary(s) || !src.is_char_boundary(e) {
        return None;
    }
    let slice = &src[s..e];
    if d.code == "S002" && slice.contains('\t') {
        return Some(Fix {
            description: "replace tabs with two spaces".to_owned(),
            span,
            replacement: slice.replace('\t', "  "),
        });
    }
    if d.code == "S014" && slice.starts_with("####") {
        let rest = slice.trim_start_matches('#');
        return Some(Fix {
            description: "promote heading depth to `###` (maximum allowed level 3)".to_owned(),
            span,
            replacement: format!("###{rest}"),
        });
    }
    None
}

fn try_best_candidate(
    cur: &str,
    cur_rep: &Report,
    candidates: &[(String, Fix)],
    assets: &AssetMap,
) -> Option<(String, Report, (String, Fix))> {
    let mut best: Option<(String, Report, (String, Fix))> = None;
    for (code, fix) in candidates {
        let Some(next_src) = apply_span_fix(cur, fix) else {
            continue;
        };
        let next_rep = check_any(&next_src, assets);
        let strictly_better =
            (next_rep.errors, next_rep.warnings) < (cur_rep.errors, cur_rep.warnings);
        if !strictly_better {
            continue;
        }
        let beats_best = best.as_ref().is_none_or(|(_, br, _)| {
            (next_rep.errors, next_rep.warnings) < (br.errors, br.warnings)
        });
        if beats_best {
            best = Some((next_src, next_rep, (code.clone(), fix.clone())));
        }
    }
    best
}

fn apply_span_fix(src: &str, fix: &Fix) -> Option<String> {
    let s = fix.span.lo as usize;
    let e = fix.span.hi as usize;
    if s > e || e > src.len() || !src.is_char_boundary(s) || !src.is_char_boundary(e) {
        return None;
    }
    let mut out = String::with_capacity(src.len() - (e - s) + fix.replacement.len());
    out.push_str(&src[..s]);
    out.push_str(&fix.replacement);
    out.push_str(&src[e..]);
    Some(out)
}
