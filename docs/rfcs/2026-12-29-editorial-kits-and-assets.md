---
rfc: "2026-12-29-editorial-kits-and-assets"
title: "Dual-Target Editorial Kits, Micro-Typography, and Asset Framing"
status: accepted
implementation: complete
authors:
  - tknawara
created: 2026-12-29
updated: 2026-12-29
issue: "https://github.com/tympan-dev/frisket/issues/3"
milestone: "0.2.0"
supersedes: []
superseded_by: []
blocked_on: []
---

# RFC: Dual-Target Editorial Kits, Micro-Typography, and Asset Framing

## Summary and motivation

Document quality is won in the kit: unified typography across prose and diagrams, disciplined
vertical rhythm, restrained Tufte tables, and crisp framing of light screenshots.

## Design and boundaries

1. **Two built-in dual-target kits** (both 100% Google-Docs-native AND bundled OFL `.ttf`s):
   - `frisket` (default for RFCs/specs): `Inter Variable` prose/headings/tables (`10.5 pt / 15.5 pt`),
     `JetBrains Mono Variable` optically scaled to `0.88×` (`9.25 pt`, `calt = 0`), `Noto Sans Math`.
     On US Letter (`1 in` margins), printable column = `468 pt` = `624` Tympan scene units.
   - `editorial` (whitepapers/essays): `Source Serif 4 Variable` prose (`442 pt` Bringhurst measure)
     paired with `Inter Variable` headings/tables/captions and `JetBrains Mono`.
2. **Exact Tympan parity (`0.75 pt / scene unit`)**:
   - Tympan `Inter 14` box text = `10.5 pt` body prose; `Inter 12` note/edge = `9.0 pt` captions.
   - Figures with canvas width `W <= column` are placed at exact `0.75 * W pt` (never upscaled).
3. **`2.25 : 1` heading binding ratio & Tufte tables**:
   - `H1 15/20pt` (`before 22pt`, `after 8pt`), `H2 12.5/17pt` (`16/6pt`), `H3 10.5/15pt` (`12/4pt`),
     all `keep_with_next = true`.
   - Tables use `1 pt` header rule, `0.5 pt` horizontal dividers, `0 pt` vertical borders, and
     `tnum, lnum` on numeric columns.
4. **Asset discipline**:
   - Raster perimeter luminance check: light screenshots (`|ΔL| < 0.08` vs paper) automatically gain
     a `0.75 pt` hairline border + `4 pt` radius (vector clip in PDF; baked into 3× PNG for Docs).
   - Minimum `144 DPI` hard error (`F002`), `< 192 DPI` warning, with exact max `width` fix.
   - `::: figure-grid` aligns paired `(a)/(b)` subfigures with `14 pt` gutter.

5. **Slide deck display scale & dark theme (amended 2026-12-29):**
   - Adds `[theme.dark]` (matching Tympan's APCA-verified dark palette) and `[deck]` display scale
     (`Title 28pt`, `H2 20pt`, `Body 15pt`, `Card/Table 13pt`, `Caption/Footer 10.5pt`).
   - Balanced ragged-right wrapping on headings/slide titles (`tympan#432`) and `2:3` optical
     vertical slack (`tympan#433`).

## Proof obligations

- Contrast checking uses APCA/WCAG over exact kit tokens; figure placement parity is verified in
  `frisket-kernel::typeset::check_figure_parity`.

## Decision log

- 2026-12-29: Accepted by `@tknawara`.
- 2026-12-29: Amended with `[theme.dark]`, `[deck]` display scale, balanced heading wrapping, and `2:3` optical slack.
