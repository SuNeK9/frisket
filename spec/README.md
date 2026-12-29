# Frisket Bounded Formal Models (Alloy 6 & TLA+ / TLC)

Every model declared in `bounded.toml` is run inside `tympan-bounded:v1` (`scripts/bounded run`)
and verified offline in `scripts/gate` (`scripts/bounded check`). Each model must provide:
- Passing assertions / invariants + temporal properties,
- At least one non-vacuity / reachability probe,
- At least two negative-control mutants that fail the exact target property.

## Models

- **`DocLowering.als` (Alloy 6)**: verifies Frisket Mark AST → Google Docs Kix structural lowering
  (tables preceded by paragraphs, non-empty table cells, typed cross-reference resolution).
- **`LiveDocSync.tla` (TLA+ / TLC)**: verifies concurrent human edits, reviewer comment anchors,
  stale-revision atomic abort, and crash-retry idempotency for two-phase Google Docs patching.
