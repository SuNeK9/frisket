// Alloy 6 relational model of UTF-16 sub-paragraph comment anchor alignment (#17).
//
// Models a live Google Doc with a protected trailing newline and unresolved reviewer comment
// anchors, proving that admitted UTF-16 delete ranges preserve both the terminal newline and
// at least one code unit of every unresolved comment anchor.

module AnchorAlignment

sig Unit {
  pos: one Int
}

one sig Doc {
  len: one Int,
  delStart: one Int,
  delEnd: one Int
}

sig UnresolvedComment {
  aStart: one Int,
  aEnd: one Int
}

fact DocWellFormed {
  Doc.len >= 2 and Doc.len <= 7
  Doc.delStart >= 0 and Doc.delStart < Doc.delEnd and Doc.delEnd <= Doc.len
  all c: UnresolvedComment |
    c.aStart >= 0 and c.aStart < c.aEnd and c.aEnd < Doc.len
}

pred ProtectedNewlineKept {
  Doc.delEnd < Doc.len
}

pred CommentAnchorsSurvive {
  all c: UnresolvedComment |
    not (Doc.delStart <= c.aStart and c.aEnd <= Doc.delEnd)
}

pred AdmittedPatch {
  ProtectedNewlineKept
  CommentAnchorsSurvive
}

// Every admitted patch leaves the terminal newline untouched and leaves at least one code unit
// of every unresolved reviewer comment outside [delStart, delEnd).
assert AdmittedPatchPreservesNewlineAndComments {
  AdmittedPatch implies (
    (Doc.delEnd <= minus[Doc.len, 1]) and
    (all c: UnresolvedComment |
      some p: Int | p >= c.aStart and p < c.aEnd and (p < Doc.delStart or p >= Doc.delEnd))
  )
}

// Non-vacuity probe: reachable edit on a doc with an unresolved comment where patch is admitted.
pred NonVacuousSafeEdit {
  AdmittedPatch
  some UnresolvedComment
  Doc.delStart < Doc.delEnd
}

// Negative-control mutant 1: omitting ProtectedNewlineKept allows deleting the trailing newline.
pred MutantDeletesProtectedNewline {
  CommentAnchorsSurvive
  Doc.delEnd = Doc.len
}

// Negative-control mutant 2: omitting CommentAnchorsSurvive allows wiping an entire comment span.
pred MutantWipesUnresolvedComment {
  ProtectedNewlineKept
  some c: UnresolvedComment | Doc.delStart <= c.aStart and c.aEnd <= Doc.delEnd
}

check AdmittedPatchPreservesNewlineAndComments for 4 but 5 Int
run NonVacuousSafeEdit for 4 but 5 Int
run MutantDeletesProtectedNewline for 4 but 5 Int
run MutantWipesUnresolvedComment for 4 but 5 Int
