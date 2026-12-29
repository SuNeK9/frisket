// Alloy 6 relational model of Swiss 16:9 slide grid & Müller-Brockmann peer-card harmonization (#26).
//
// Verifies that:
// 1. Peer-card row height harmonization never shrinks any card below its natural minimum (L010 safe).
// 2. Peer-card harmonization is idempotent (harmonizing twice == harmonizing once).
// 3. Harmonized peer cards in a row share one exact unified height (no ragged staircase cards).
// 4. All harmonized cards remain within the slide safe height.

module SlideGridAlgebra

sig Card {
  row: one Row,
  natH: one Int,     // natural shaped content height (in discrete grid units 1..5)
  harmH: one Int,    // harmonized height after first pass
  harmH2: one Int    // harmonized height after second pass
}

sig Row {
  safeMaxH: one Int  // available slot height in the slide safe zone
}

fact ValidNaturalHeights {
  all c: Card | c.natH >= 1 and c.natH <= 5
  all r: Row | r.safeMaxH >= 1 and r.safeMaxH <= 6
  all c: Card | c.natH <= c.row.safeMaxH
}

// First harmonization pass: each card in a row takes max(natH) over all sibling cards in its row.
pred HarmonizePass1 {
  all c: Card |
    c.harmH = max[c.row.~row.natH]
}

// Second harmonization pass: applied to harmH.
pred HarmonizePass2 {
  all c: Card |
    c.harmH2 = max[c.row.~row.harmH]
}

assert PeerHarmonizationSoundAndIdempotent {
  (HarmonizePass1 and HarmonizePass2) implies (
    // Monotonicity: never shrinks below natural content minimum.
    (all c: Card | c.harmH >= c.natH) and
    // Fits within slide safe height.
    (all c: Card | c.harmH <= c.row.safeMaxH) and
    // Row uniformity: all peers in a row have identical height.
    (all c1, c2: Card | c1.row = c2.row implies c1.harmH = c2.harmH) and
    // Idempotence: a second pass changes nothing.
    (all c: Card | c.harmH2 = c.harmH)
  )
}

// Non-vacuity probe: reachable multi-card row with differing natural heights harmonized cleanly.
pred NonVacuousPeerRowHarmonization {
  HarmonizePass1
  HarmonizePass2
  some c1, c2: Card | c1 != c2 and c1.row = c2.row and c1.natH < c2.natH and c1.harmH = c2.harmH
}

// Negative-control mutant 1: harmonizing by min instead of max shrinks tall cards below natH!
pred MutantShrinkBelowMin {
  all c: Card | c.harmH = min[c.row.~row.natH]
  some c: Card | c.harmH < c.natH
}

// Negative-control mutant 2: unharmonized sibling cards leave ragged heights in one row.
pred MutantRaggedPeerRow {
  all c: Card | c.harmH = c.natH
  some c1, c2: Card | c1.row = c2.row and c1.harmH != c2.harmH
}

check PeerHarmonizationSoundAndIdempotent for 4 but 5 Int
run NonVacuousPeerRowHarmonization for 4 but 5 Int
run MutantShrinkBelowMin for 4 but 5 Int
run MutantRaggedPeerRow for 4 but 5 Int
