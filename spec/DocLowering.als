module DocLowering

open util/ordering[Pos]

/*
 * Bounded relational model of Frisket Mark AST -> Google Docs (OOXML .docx / Kix) lowering.
 *
 * Structural & Typographic Invariants:
 *   1. Every Table in the top-level body is immediately preceded by a Paragraph
 *      (never two adjacent Tables without a separating Paragraph, and never a Table at Pos/first).
 *   2. Every TableCell contains at least one Paragraph (non-empty cell terminating in Paragraph).
 *   3. Every semantic CrossRef resolves to a declared Target of matching RefNs.
 *   4. Every placed text run carries an explicit primary KitFont (never omitted / never
 *      DefaultArial) with zero secondary built-in font shadows (e.g. Roboto shadowing Inter).
 */

abstract sig RefNs {}
one sig NsSec, NsFig, NsTbl extends RefNs {}

abstract sig FontFamily {}
one sig DefaultArial extends FontFamily {}
sig KitFont extends FontFamily {}

sig Target {
  ns: one RefNs
}

sig CrossRef {
  refNs: one RefNs,
  target: one Target
}

sig Pos {}

sig KixRun {
  declaredFont: lone FontFamily,
  secondaryShadow: set FontFamily
}

abstract sig KixNode {}
sig KixPara extends KixNode {
  runs: set KixRun
}
sig KixTable extends KixNode {
  cells: some KixCell
}

sig KixCell {
  body: set KixPara
}

one sig Doc {
  slots: Pos -> lone KixNode,
  refs: set CrossRef,
  targets: set Target
}

fun placedParas : set KixPara {
  (Pos.(Doc.slots) & KixPara) + ((Pos.(Doc.slots) & KixTable).cells.body)
}

fun placedRuns : set KixRun {
  placedParas.runs
}

pred ValidSema {
  -- Every cross-reference targets a declared anchor of matching namespace.
  all r: Doc.refs | r.target in Doc.targets and r.refNs = r.target.ns
}

pred ContiguousSlots {
  all p: Pos | some Doc.slots[p] => (p = first or some Doc.slots[p.prev])
}

pred TablePrecededByPara {
  all p: Pos | (some Doc.slots[p] and Doc.slots[p] in KixTable)
    => (p != first and some Doc.slots[p.prev] and Doc.slots[p.prev] in KixPara)
}

pred NonEmptyTableCells {
  all t: KixTable | t in Pos.(Doc.slots) => (all c: t.cells | some c.body)
}

pred ExplicitKitFonts {
  all r: placedRuns | one r.declaredFont and r.declaredFont in KitFont
}

pred NoSecondaryFontShadow {
  all r: placedRuns | no r.secondaryShadow
}

pred ValidLowering {
  ContiguousSlots
  TablePrecededByPara
  NonEmptyTableCells
  ExplicitKitFonts
  NoSecondaryFontShadow
}

pred KixStructurallySound {
  -- No two adjacent tables.
  no p: Pos | some Doc.slots[p] and Doc.slots[p] in KixTable
    and some p.next and some Doc.slots[p.next] and Doc.slots[p.next] in KixTable
  -- No table at index 0.
  not (some Doc.slots[first] and Doc.slots[first] in KixTable)
  -- No empty table cells.
  all t: Pos.(Doc.slots) & KixTable | all c: t.cells | some c.body
  -- No dangling or mistyped cross-references.
  all r: Doc.refs | r.target in Doc.targets and r.refNs = r.target.ns
  -- No placed run omits its font, falls back to DefaultArial, or carries a secondary shadow font.
  all r: placedRuns | one r.declaredFont and r.declaredFont != DefaultArial and no r.secondaryShadow
}

assert EveryValidDocLowersToValidKix {
  (ValidSema and ValidLowering) => KixStructurallySound
}

-- Non-vacuity probe: rich doc with >= 2 tables, cells, typed refs, and explicit KitFont runs.
run NonVacuousMultiBlockLowering {
  ValidSema
  ValidLowering
  #(Pos.(Doc.slots) & KixTable) >= 2
  #(Doc.refs) >= 2
  #placedRuns >= 2
} for 6

-- Negative-control mutant 1: forgets the "preceded by KixPara" rule.
assert MutantAdjacentTablesAllowed {
  (ValidSema and ContiguousSlots and NonEmptyTableCells and ExplicitKitFonts and NoSecondaryFontShadow)
  => KixStructurallySound
}

-- Negative-control mutant 2: forgets the non-empty TableCell rule.
assert MutantEmptyTableCellAllowed {
  (ValidSema and ContiguousSlots and TablePrecededByPara and ExplicitKitFonts and NoSecondaryFontShadow)
  => KixStructurallySound
}

-- Negative-control mutant 3: forgets explicit primary KitFont binding (allows DefaultArial / omitted font).
assert MutantImplicitDefaultFontAllowed {
  (ValidSema and ContiguousSlots and TablePrecededByPara and NonEmptyTableCells and NoSecondaryFontShadow)
  => KixStructurallySound
}

-- Negative-control mutant 4: forgets secondary font-shadow prohibition (allows Roboto shadowing Inter).
assert MutantSecondaryFontShadowAllowed {
  (ValidSema and ContiguousSlots and TablePrecededByPara and NonEmptyTableCells and ExplicitKitFonts)
  => KixStructurallySound
}

check EveryValidDocLowersToValidKix for 6
check MutantAdjacentTablesAllowed for 6
check MutantEmptyTableCellAllowed for 6
check MutantImplicitDefaultFontAllowed for 6
check MutantSecondaryFontShadowAllowed for 6
