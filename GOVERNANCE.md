# Governance

`tympan-dev/frisket` is a solo-owned project maintained by Tarek Nawara (`@tknawara`) and coding
agents operating under his delegation.

- Architectural decisions live in `docs/rfcs/` with YAML frontmatter checked by
  `scripts/rfc_frontmatter.py`.
- Labels in `.github/labels.yml` are synced via `scripts/labels.sh`.
- Releases follow semantic milestones (`0.1.0` through `0.5.0`) tracked on GitHub.
- Every kernel rule carries a Lean 4 proof record (`proofs/claims.json`), every bounded relational
  and protocol invariant carries calibrated Alloy 6 / TLC records (`bounded.json`), and crate
  boundaries/effects are enforced by Tauten 2.0 (`tauten.v2.toml`).
