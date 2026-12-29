module DocLowering

open util/ordering[Pos]

/*
 * Bounded relational model of Frisket Mark AST -> Google Docs Kix structural lowering.
 *
 * Kix structural invariants:
 *   1. Every Table in the top-level body is immediately preceded by a Paragraph
 *      (never two adjacent Tables without a separating Paragraph, and never a Table at Pos/first).
 *   2. Every TableCell contains at least one Paragraph (non-empty cell terminating in Paragraph).
 *   3. Every semantic CrossRef resolves to a declared Target of matching RefNs.
 */

abstract sig RefNs {}
one sig NsSec, NsFig, NsTbl extends RefNs {}

sig Target {
  ns: one RefNs
}

sig CrossRef {
  refNs: one RefNs,
  target: one Target
}

sig Pos {}

abstract sig KixNode {}
sig KixPara extends KixNode {}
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

pred ValidSema {
  -- Every cross-reference targets a declared anchor of matching namespace.
  all r: Doc.refs | r.target in Doc.targets and r.refNs = r.target.ns
}

pred ValidLowering {
  -- Contiguous prefix of slots starting from Pos/first.
  all p: Pos | some Doc.slots[p] => (p = first or some Doc.slots[p.prev])
  -- Kix rule 1: Every KixTable is strictly preceded by a KixPara (never first, never after Table).
  all p: Pos | (some Doc.slots[p] and Doc.slots[p] in KixTable) => (p != first and some Doc.slots[p.prev] and Doc.slots[p.prev] in KixPara)
  -- Kix rule 2: Every cell of every placed table has at least one paragraph.
  all t: KixTable | t in Pos.(Doc.slots) => (all c: t.cells | some c.body)
}

pred KixStructurallySound {
  -- No two adjacent tables.
  no p: Pos | some Doc.slots[p] and Doc.slots[p] in KixTable and some p.next and some Doc.slots[p.next] and Doc.slots[p.next] in KixTable
  -- No table at index 0.
  not (some Doc.slots[first] and Doc.slots[first] in KixTable)
  -- No empty table cells.
  all t: Pos.(Doc.slots) & KixTable | all c: t.cells | some c.body
  -- No dangling or mistyped cross-references.
  all r: Doc.refs | r.target in Doc.targets and r.refNs = r.target.ns
}

assert EveryValidDocLowersToValidKix {
  (ValidSema and ValidLowering) => KixStructurallySound
}

-- Non-vacuity probe: there exists a rich doc with >= 2 tables, cells, and typed refs.
run NonVacuousMultiBlockLowering {
  ValidSema
  ValidLowering
  #(Pos.(Doc.slots) & KixTable) >= 2
  #(Doc.refs) >= 2
} for 6

-- Negative-control mutant 1: forgets the "preceded by KixPara" rule.
assert MutantAdjacentTablesAllowed {
  (ValidSema
   and (all p: Pos | some Doc.slots[p] => (p = first or some Doc.slots[p.prev]))
   and (all t: KixTable | t in Pos.(Doc.slots) => (all c: t.cells | some c.body)))
  => KixStructurallySound
}

-- Negative-control mutant 2: forgets the non-empty TableCell rule.
assert MutantEmptyTableCellAllowed {
  (ValidSema
   and (all p: Pos | some Doc.slots[p] => (p = first or some Doc.slots[p.prev]))
   and (all p: Pos | (some Doc.slots[p] and Doc.slots[p] in KixTable) => (p != first and some Doc.slots[p.prev] and Doc.slots[p.prev] in KixPara)))
  => KixStructurallySound
}

check EveryValidDocLowersToValidKix for 6
check MutantAdjacentTablesAllowed for 6
check MutantEmptyTableCellAllowed for 6
