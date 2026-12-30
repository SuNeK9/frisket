---------------------------- MODULE LiveSlideSync ----------------------------
EXTENDS Naturals

CONSTANTS
  SkipRevisionGuard,
  ReplaceByDeleteInsert,
  AllowSilentSkip

VARIABLES
  liveRev,          \* Server presentation revision (0..3)
  baseRev,          \* Revision the SlidePatchBundle was computed against
  objectAlive,      \* Whether the target figure's objectId still exists intact
  commentAlive,     \* Whether reviewer comments anchored to objectId survive
  missingTarget,    \* Whether at least one op references a missing slide/object/cell
  partialMutated,   \* Whether any op mutated the deck despite a missing target
  blobVersion,      \* Current image blob version (0 = old, 1 = updated)
  state             \* "Idle" | "Prepared" | "Synced" | "Aborted"

vars == <<liveRev, baseRev, objectAlive, commentAlive, missingTarget, partialMutated, blobVersion, state>>

TypeOK ==
  /\ liveRev \in 0..3
  /\ baseRev \in 0..3
  /\ objectAlive \in BOOLEAN
  /\ commentAlive \in BOOLEAN
  /\ missingTarget \in BOOLEAN
  /\ partialMutated \in BOOLEAN
  /\ blobVersion \in 0..1
  /\ state \in {"Idle", "Prepared", "Synced", "Aborted"}

Init ==
  /\ liveRev = 0
  /\ baseRev = 0
  /\ objectAlive = TRUE
  /\ commentAlive = TRUE
  /\ missingTarget \in BOOLEAN
  /\ partialMutated = FALSE
  /\ blobVersion = 0
  /\ state = "Idle"

PrepareBundle ==
  /\ state = "Idle"
  /\ baseRev' = liveRev
  /\ state' = "Prepared"
  /\ UNCHANGED <<liveRev, objectAlive, commentAlive, missingTarget, partialMutated, blobVersion>>

HumanSlideEdit ==
  /\ state \in {"Idle", "Prepared"}
  /\ liveRev < 2
  /\ liveRev' = liveRev + 1
  /\ UNCHANGED <<baseRev, objectAlive, commentAlive, missingTarget, partialMutated, blobVersion, state>>

\* Strict preflight + revision guard + in-place SlidesApp replacement.
ApplySlidePatch ==
  /\ state = "Prepared"
  /\ IF (~SkipRevisionGuard /\ liveRev # baseRev) \/ (~AllowSilentSkip /\ missingTarget)
     THEN /\ state' = "Aborted"
          /\ UNCHANGED <<liveRev, baseRev, objectAlive, commentAlive, missingTarget, partialMutated, blobVersion>>
     ELSE /\ liveRev' = liveRev + 1
          /\ blobVersion' = 1
          /\ partialMutated' = missingTarget
          /\ IF ReplaceByDeleteInsert
             THEN /\ objectAlive' = FALSE
                  /\ commentAlive' = FALSE
             ELSE /\ objectAlive' = TRUE
                  /\ commentAlive' = commentAlive
          /\ state' = "Synced"
          /\ UNCHANGED <<baseRev, missingTarget>>

Done ==
  /\ state \in {"Synced", "Aborted"}
  /\ UNCHANGED vars

Next ==
  \/ PrepareBundle
  \/ HumanSlideEdit
  \/ ApplySlidePatch
  \/ Done

Spec == Init /\ [][Next]_vars /\ WF_vars(PrepareBundle \/ ApplySlidePatch)

ObjectIdAndCommentsPreserved ==
  objectAlive /\ commentAlive

NoStaleRevisionOverwrite ==
  (state = "Synced") => (liveRev = baseRev + 1)

AllOrNothingStrictApply ==
  ~partialMutated

NotCleanReplaceReached ==
  ~(state = "Synced" /\ blobVersion = 1 /\ commentAlive /\ ~missingTarget)

EventuallyTerminal ==
  <>(state \in {"Synced", "Aborted"})

=============================================================================
