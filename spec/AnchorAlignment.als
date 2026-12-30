// Alloy 6 relational model of UTF-16 sub-paragraph comment anchor alignment,
// multi-tab isolation, and non-clamping typed Phase 2 image slots (#17, #31).

module AnchorAlignment

sig Unit {
  pos: one Int
}

sig Tab {}

one sig Doc {
  len: one Int,
  delStart: one Int,
  delEnd: one Int,
  targetTab: one Tab,
  appliedTab: one Tab,
  numChildren: one Int,
  imgIdx: one Int,
  imgIsPara: one Int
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
  Doc.numChildren >= 1 and Doc.numChildren <= 4
  Doc.imgIdx >= 0 and Doc.imgIdx <= 5
  Doc.imgIsPara = 0 or Doc.imgIsPara = 1
}

pred ProtectedNewlineKept {
  Doc.delEnd < Doc.len
}

pred CommentAnchorsSurvive {
  all c: UnresolvedComment |
    not (Doc.delStart <= c.aStart and c.aEnd <= Doc.delEnd)
}

pred TabIdMatchesTarget {
  Doc.appliedTab = Doc.targetTab
}

pred ImageSlotStrictlyValid {
  Doc.imgIdx < Doc.numChildren
  Doc.imgIsPara = 1
}

pred AdmittedPatch {
  ProtectedNewlineKept
  CommentAnchorsSurvive
  TabIdMatchesTarget
  ImageSlotStrictlyValid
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

// Every admitted multi-tab patch mutates only its declared targetTab (never a sibling tab).
assert TabScopedPatchNeverMutatesSiblingTab {
  AdmittedPatch implies (all sibling: Tab - Doc.targetTab | Doc.appliedTab != sibling)
}

// Every admitted Phase 2 image target lies strictly in-bounds on a PARAGRAPH child (never clamped,
// never landing on a TABLE child).
assert ImageTargetNeverHitsTableOrClamps {
  AdmittedPatch implies (Doc.imgIdx >= 0 and Doc.imgIdx < Doc.numChildren and Doc.imgIsPara = 1)
}

// Non-vacuity probe: reachable edit on a multi-tab doc with an unresolved comment.
pred NonVacuousSafeEdit {
  AdmittedPatch
  some UnresolvedComment
  #Tab >= 2
  Doc.delStart < Doc.delEnd
}

// Negative-control mutant 1: omitting ProtectedNewlineKept allows deleting the trailing newline.
pred MutantDeletesProtectedNewline {
  CommentAnchorsSurvive
  TabIdMatchesTarget
  ImageSlotStrictlyValid
  Doc.delEnd = Doc.len
}

// Negative-control mutant 2: omitting CommentAnchorsSurvive allows wiping an entire comment span.
pred MutantWipesUnresolvedComment {
  ProtectedNewlineKept
  TabIdMatchesTarget
  ImageSlotStrictlyValid
  some c: UnresolvedComment | Doc.delStart <= c.aStart and c.aEnd <= Doc.delEnd
}

// Negative-control mutant 3: omitting tabId allows mutating a sibling tab.
pred MutantOmittedTabId {
  ProtectedNewlineKept
  CommentAnchorsSurvive
  ImageSlotStrictlyValid
  Doc.appliedTab != Doc.targetTab
}

// Negative-control mutant 4: clamping out-of-bounds image index allows imgIdx >= numChildren.
pred MutantClampedImageIndex {
  ProtectedNewlineKept
  CommentAnchorsSurvive
  TabIdMatchesTarget
  Doc.imgIsPara = 1
  Doc.imgIdx >= Doc.numChildren
}

// Negative-control mutant 5: calling asParagraph() on a TABLE child (imgIsPara = 0).
pred MutantImageOnTableChild {
  ProtectedNewlineKept
  CommentAnchorsSurvive
  TabIdMatchesTarget
  Doc.imgIdx < Doc.numChildren
  Doc.imgIsPara = 0
}

check AdmittedPatchPreservesNewlineAndComments for 4 but 5 Int
check TabScopedPatchNeverMutatesSiblingTab for 4 but 5 Int
check ImageTargetNeverHitsTableOrClamps for 4 but 5 Int
run NonVacuousSafeEdit for 4 but 5 Int
run MutantDeletesProtectedNewline for 4 but 5 Int
run MutantWipesUnresolvedComment for 4 but 5 Int
run MutantOmittedTabId for 4 but 5 Int
run MutantClampedImageIndex for 4 but 5 Int
run MutantImageOnTableChild for 4 but 5 Int
