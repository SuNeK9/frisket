---------------------------- MODULE LiveDocSync ----------------------------
EXTENDS Naturals, Sequences, FiniteSets

CONSTANTS
  SkipBaseRevCheck,
  IgnoreCommentGuard,
  NonIdempotentImage,
  SkipPreflight

VARIABLES
  liveRev,          \* Current Google Docs server revision (0..4)
  humanEdited,      \* Whether a human edited the live doc since baseRev
  commentAlive,     \* Whether the reviewer's unresolved comment anchor is still intact
  patchTouchesCmt,  \* Whether the prepared patch would delete the comment's anchored span
  preflightBad,     \* Whether preflight detects missing tab / invalid slot / missing Docs service
  hasNewTables,     \* Whether the bundle requires two-sub-batch 1A -> get -> 1B table fill
  tablePopulated,   \* Whether Sub-batch 1B populated newly inserted tables
  imagesInserted,   \* Number of times the figure blob has been inserted (must never exceed 1)
  baseRev,          \* Revision the agent built its PatchBundle against
  revAfter1A,       \* Server revision returned by Docs.Documents.get after Sub-batch 1A
  state             \* "Idle" | "Prepared" | "Batch1ADone" | "TextApplied" | "Synced" | "Aborted"

vars == <<liveRev, humanEdited, commentAlive, patchTouchesCmt, preflightBad, hasNewTables, tablePopulated, imagesInserted, baseRev, revAfter1A, state>>

TypeOK ==
  /\ liveRev \in 0..4
  /\ humanEdited \in BOOLEAN
  /\ commentAlive \in BOOLEAN
  /\ patchTouchesCmt \in BOOLEAN
  /\ preflightBad \in BOOLEAN
  /\ hasNewTables \in BOOLEAN
  /\ tablePopulated \in BOOLEAN
  /\ imagesInserted \in 0..2
  /\ baseRev \in 0..4
  /\ revAfter1A \in 0..4
  /\ state \in {"Idle", "Prepared", "Batch1ADone", "TextApplied", "Synced", "Aborted"}

Init ==
  /\ liveRev = 0
  /\ humanEdited = FALSE
  /\ commentAlive = TRUE
  /\ patchTouchesCmt \in BOOLEAN
  /\ preflightBad \in BOOLEAN
  /\ hasNewTables \in BOOLEAN
  /\ tablePopulated = FALSE
  /\ imagesInserted = 0
  /\ baseRev = 0
  /\ revAfter1A = 0
  /\ state = "Idle"

\* Agent reads live snapshot and prepares a PatchBundle at liveRev (incorporating prior edits).
PreparePatch ==
  /\ state = "Idle"
  /\ baseRev' = liveRev
  /\ humanEdited' = FALSE
  /\ state' = "Prepared"
  /\ UNCHANGED <<liveRev, commentAlive, patchTouchesCmt, preflightBad, hasNewTables, tablePopulated, imagesInserted, revAfter1A>>

\* Concurrent reviewer edits the live Google Doc before the agent applies the patch.
HumanConcurrentEdit ==
  /\ state \in {"Idle", "Prepared"}
  /\ liveRev < 2
  /\ liveRev' = liveRev + 1
  /\ humanEdited' = TRUE
  /\ UNCHANGED <<commentAlive, patchTouchesCmt, preflightBad, hasNewTables, tablePopulated, imagesInserted, baseRev, revAfter1A, state>>

\* Executor runs strict preflight + revision + comment guard and applies Sub-batch 1A.
ApplyTextPhase ==
  /\ state = "Prepared"
  /\ IF (~SkipPreflight /\ preflightBad)
        \/ (~SkipBaseRevCheck /\ liveRev # baseRev)
        \/ (~IgnoreCommentGuard /\ patchTouchesCmt)
     THEN /\ state' = "Aborted"
          /\ UNCHANGED <<liveRev, humanEdited, commentAlive, patchTouchesCmt, preflightBad, hasNewTables, tablePopulated, imagesInserted, baseRev, revAfter1A>>
     ELSE /\ liveRev' = liveRev + 1
          /\ revAfter1A' = liveRev + 1
          /\ commentAlive' = IF patchTouchesCmt THEN FALSE ELSE commentAlive
          /\ state' = IF hasNewTables THEN "Batch1ADone" ELSE "TextApplied"
          /\ UNCHANGED <<humanEdited, patchTouchesCmt, preflightBad, hasNewTables, tablePopulated, imagesInserted, baseRev>>

\* Sub-batch 1B: reads exact cell startIndex via Docs.Documents.get and commits guarded by revAfter1A.
ApplyTableSubBatch1B ==
  /\ state = "Batch1ADone"
  /\ IF (~SkipBaseRevCheck /\ liveRev # revAfter1A)
     THEN /\ state' = "Aborted"
          /\ UNCHANGED <<liveRev, humanEdited, commentAlive, patchTouchesCmt, preflightBad, hasNewTables, tablePopulated, imagesInserted, baseRev, revAfter1A>>
     ELSE /\ liveRev' = liveRev + 1
          /\ tablePopulated' = TRUE
          /\ state' = "TextApplied"
          /\ UNCHANGED <<humanEdited, commentAlive, patchTouchesCmt, preflightBad, hasNewTables, imagesInserted, baseRev, revAfter1A>>

\* Executor applies Phase 2 (DocumentApp.insertImage blob) with SHA-256 altTitle idempotency check.
ApplyImagePhase ==
  /\ state = "TextApplied"
  /\ IF NonIdempotentImage
     THEN imagesInserted' = imagesInserted + 1
     ELSE imagesInserted' = IF imagesInserted = 0 THEN 1 ELSE imagesInserted
  /\ state' = "Synced"
  /\ UNCHANGED <<liveRev, humanEdited, commentAlive, patchTouchesCmt, preflightBad, hasNewTables, tablePopulated, baseRev, revAfter1A>>

\* Transient crash during Phase 2 after image insertion before client ack -> retry re-enters TextApplied.
CrashAndRetryPhase2 ==
  /\ state = "TextApplied"
  /\ imagesInserted = 0
  /\ imagesInserted' = 1
  /\ state' = "TextApplied"
  /\ UNCHANGED <<liveRev, humanEdited, commentAlive, patchTouchesCmt, preflightBad, hasNewTables, tablePopulated, baseRev, revAfter1A>>

Done ==
  /\ state \in {"Synced", "Aborted"}
  /\ UNCHANGED vars

Next ==
  \/ PreparePatch
  \/ HumanConcurrentEdit
  \/ ApplyTextPhase
  \/ ApplyTableSubBatch1B
  \/ ApplyImagePhase
  \/ CrashAndRetryPhase2
  \/ Done

Spec == Init /\ [][Next]_vars /\ WF_vars(PreparePatch \/ ApplyTextPhase \/ ApplyTableSubBatch1B \/ ApplyImagePhase)

\* ---- Safety Invariants ----

NoSilentHumanEditClobber ==
  (state \in {"Batch1ADone", "TextApplied", "Synced"}) => ~humanEdited

NoUnexcusedCommentLoss ==
  commentAlive = TRUE

StaleRevisionAbortsAtomically ==
  (humanEdited /\ state = "Aborted") => imagesInserted = 0

StrictPreflightZeroPartialMutation ==
  preflightBad => (state \notin {"Batch1ADone", "TextApplied", "Synced"} /\ imagesInserted = 0)

CrashRetryIdempotent ==
  imagesInserted <= 1

NewTablesPopulatedBeforeSync ==
  (state = "Synced" /\ hasNewTables) => tablePopulated = TRUE

\* ---- Liveness ----

EventuallySyncedOrAborted ==
  <>(state \in {"Synced", "Aborted"})

\* ---- Reachability probe (falsified when a clean end-to-end sync with new tables occurs) ----

NotCleanApplyReached ==
  ~(state = "Synced" /\ hasNewTables /\ tablePopulated /\ imagesInserted = 1 /\ commentAlive = TRUE)

=============================================================================
