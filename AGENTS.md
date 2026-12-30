# Frisket — Agent Rules

This repository is `tympan-dev/frisket`, companion document typesetter to `tympan-dev/tympan`.

## Hard Rules

1. **No network in the core workspace.** Every library crate has `effects = []` in `tauten.v2.toml`;
   `deny.toml` bans HTTP/TLS crates.
2. **Integer-only, `no_std`, dependency-free kernel.** `crates/frisket-kernel` has zero
   dependencies, zero floats, zero `as` casts, and uses exact integer sub-units (`1 in = 3,657,600`,
   `1 mm = 144,000`, `1 pt = 50,800`, `1 Tympan unit = 38,100`, `1 twip = 2,540`, `1 EMU = 4`).
   Every kernel predicate owes Lean 4 theorems (`Audit.lean` + `Calibrate.lean`).
3. **Star topology.** Stage crates (`frisket-source`, `frisket-kit`, `frisket-layout`,
   `frisket-diff`, `frisket-export-*`) depend on `frisket-model` (and optionally `frisket-kernel`),
   never on each other. Enforced by `tauten.v2.toml` and `scripts/check_star.py`.
4. **Deterministic output.** Same inputs produce identical bytes across Linux glibc and musl builds.
   Transcendentals go through `libm` (`clippy.toml`).
5. **Grammar honesty.** The source language is strictly the LL(2) grammar in
   `docs/spec/grammar.ebnf`. Raw HTML and tabs are rejected; unknown keys and invalid references are
   compile errors with exact byte spans.
6. **Gate before push.** Run `scripts/gate` and keep `docs/rfcs/README.md`, `proofs/claims.json`,
   `bounded.json`, and `tauten-persisted.lock` in sync.
7. **Do not edit `../tympan` from this repo.** If Frisket needs a change in Tympan, file an issue
   on `tympan-dev/tympan`.
