---------------------------- MODULE LiveSlideSync ----------------------------
EXTENDS Naturals

CONSTANTS
  SkipRevisionGuard,
  ReplaceByDeleteInsert

VARIABLES
  liveRev,          \* Server presentation revision (0..3)
  baseRev,          \* Revision the SlidePatchBundle was computed against
  objectAlive,      \* Whether the target figure's objectId still exists intact
  commentAlive,     \* Whether reviewer comments anchored to objectId survive
  blobVersion,      \* Current image blob version (0 = old, 1 = updated)
  state             \* "Idle" | "Prepared" | "Synced" | "Aborted"

vars == <<liveRev, baseRev, objectAlive, commentAlive, blobVersion, state>>

TypeOK ==
  /\ liveRev \in 0..3
  /\ baseRev \in 0..3
  /\ objectAlive \in BOOLEAN
  /\ commentAlive \in BOOLEAN
  /\ blobVersion \in 0..1
  /\ state \in {"Idle", "Prepared", "Synced", "Aborted"}

Init ==
  /\ liveRev = 0
  /\ baseRev = 0
  /\ objectAlive = TRUE
  /\ commentAlive = TRUE
  /\ blobVersion = 0
  /\ state = "Idle"

PrepareBundle ==
  /\ state = "Idle"
  /\ baseRev' = liveRev
  /\ state' = "Prepared"
  /\ UNCHANGED <<liveRev, objectAlive, commentAlive, blobVersion>>

HumanSlideEdit ==
  /\ state \in {"Idle", "Prepared"}
  /\ liveRev < 2
  /\ liveRev' = liveRev + 1
  /\ UNCHANGED <<baseRev, objectAlive, commentAlive, blobVersion, state>>

\* Apply in-place SlidesApp Image.replace(blob) vs destructive delete+insert.
ApplySlidePatch ==
  /\ state = "Prepared"
  /\ IF (~SkipRevisionGuard /\ liveRev # baseRev)
     THEN /\ state' = "Aborted"
          /\ UNCHANGED <<liveRev, baseRev, objectAlive, commentAlive, blobVersion>>
     ELSE /\ liveRev' = liveRev + 1
          /\ blobVersion' = 1
          /\ IF ReplaceByDeleteInsert
             THEN /\ objectAlive' = FALSE
                  /\ commentAlive' = FALSE
             ELSE /\ objectAlive' = TRUE
                  /\ commentAlive' = commentAlive
          /\ state' = "Synced"
          /\ UNCHANGED <<baseRev>>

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

NotCleanReplaceReached ==
  ~(state = "Synced" /\ blobVersion = 1 /\ commentAlive)

EventuallyTerminal ==
  <>(state \in {"Synced", "Aborted"})

=============================================================================
