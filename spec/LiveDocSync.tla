---------------------------- MODULE LiveDocSync ----------------------------
EXTENDS Naturals, Sequences, FiniteSets

CONSTANTS
  SkipBaseRevCheck,
  IgnoreCommentGuard,
  NonIdempotentImage

VARIABLES
  liveRev,          \* Current Google Docs server revision (0..3)
  humanEdited,      \* Whether a human edited the live doc since baseRev
  commentAlive,     \* Whether the reviewer's unresolved comment anchor is still intact
  patchTouchesCmt,  \* Whether the prepared patch would delete the comment's anchored span
  imagesInserted,   \* Number of times the figure blob has been inserted (must never exceed 1)
  baseRev,          \* Revision the agent built its PatchBundle against
  state             \* "Idle" | "Prepared" | "TextApplied" | "Synced" | "Aborted"

vars == <<liveRev, humanEdited, commentAlive, patchTouchesCmt, imagesInserted, baseRev, state>>

TypeOK ==
  /\ liveRev \in 0..3
  /\ humanEdited \in BOOLEAN
  /\ commentAlive \in BOOLEAN
  /\ patchTouchesCmt \in BOOLEAN
  /\ imagesInserted \in 0..2
  /\ baseRev \in 0..3
  /\ state \in {"Idle", "Prepared", "TextApplied", "Synced", "Aborted"}

Init ==
  /\ liveRev = 0
  /\ humanEdited = FALSE
  /\ commentAlive = TRUE
  /\ patchTouchesCmt \in BOOLEAN
  /\ imagesInserted = 0
  /\ baseRev = 0
  /\ state = "Idle"

\* Agent reads live snapshot and prepares a PatchBundle at liveRev (incorporating prior edits).
PreparePatch ==
  /\ state = "Idle"
  /\ baseRev' = liveRev
  /\ humanEdited' = FALSE
  /\ state' = "Prepared"
  /\ UNCHANGED <<liveRev, commentAlive, patchTouchesCmt, imagesInserted>>

\* Concurrent reviewer edits the live Google Doc before the agent applies the patch.
HumanConcurrentEdit ==
  /\ state \in {"Idle", "Prepared"}
  /\ liveRev < 2
  /\ liveRev' = liveRev + 1
  /\ humanEdited' = TRUE
  /\ UNCHANGED <<commentAlive, patchTouchesCmt, imagesInserted, baseRev, state>>

\* Executor checks revision + comment guard and applies Phase 1 (UTF-16 batchUpdate).
ApplyTextPhase ==
  /\ state = "Prepared"
  /\ IF (~SkipBaseRevCheck /\ liveRev # baseRev) \/ (~IgnoreCommentGuard /\ patchTouchesCmt)
     THEN /\ state' = "Aborted"
          /\ UNCHANGED <<liveRev, humanEdited, commentAlive, patchTouchesCmt, imagesInserted, baseRev>>
     ELSE /\ liveRev' = liveRev + 1
          /\ commentAlive' = IF patchTouchesCmt THEN FALSE ELSE commentAlive
          /\ state' = "TextApplied"
          /\ UNCHANGED <<humanEdited, patchTouchesCmt, imagesInserted, baseRev>>

\* Executor applies Phase 2 (DocumentApp.insertImage blob) with idempotency key check.
ApplyImagePhase ==
  /\ state = "TextApplied"
  /\ IF NonIdempotentImage
     THEN imagesInserted' = imagesInserted + 1
     ELSE imagesInserted' = IF imagesInserted = 0 THEN 1 ELSE imagesInserted
  /\ state' = "Synced"
  /\ UNCHANGED <<liveRev, humanEdited, commentAlive, patchTouchesCmt, baseRev>>

\* Transient crash during Phase 2 after image insertion before client ack -> retry re-enters TextApplied.
CrashAndRetryPhase2 ==
  /\ state = "TextApplied"
  /\ imagesInserted = 0
  /\ imagesInserted' = 1
  /\ state' = "TextApplied"
  /\ UNCHANGED <<liveRev, humanEdited, commentAlive, patchTouchesCmt, baseRev>>

Done ==
  /\ state \in {"Synced", "Aborted"}
  /\ UNCHANGED vars

Next ==
  \/ PreparePatch
  \/ HumanConcurrentEdit
  \/ ApplyTextPhase
  \/ ApplyImagePhase
  \/ CrashAndRetryPhase2
  \/ Done

Spec == Init /\ [][Next]_vars /\ WF_vars(PreparePatch \/ ApplyTextPhase \/ ApplyImagePhase)

\* ---- Safety Invariants ----

NoSilentHumanEditClobber ==
  (state \in {"TextApplied", "Synced"}) => ~humanEdited

NoUnexcusedCommentLoss ==
  commentAlive = TRUE

StaleRevisionAbortsAtomically ==
  (humanEdited /\ state = "Aborted") => imagesInserted = 0

CrashRetryIdempotent ==
  imagesInserted <= 1

\* ---- Liveness ----

EventuallySyncedOrAborted ==
  <>(state \in {"Synced", "Aborted"})

\* ---- Reachability probe (falsified when a clean end-to-end sync occurs) ----

NotCleanApplyReached ==
  ~(state = "Synced" /\ imagesInserted = 1 /\ commentAlive = TRUE)

=============================================================================
