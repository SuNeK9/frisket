---------------------------- MODULE DocFixLoop ----------------------------
EXTENDS Naturals

CONSTANTS
  MaxRounds,
  AcceptWorse,
  SkipBudgetCheck

VARIABLES
  initErrors,
  initWarnings,
  errors,
  warnings,
  rounds,
  applied,
  phase           \* "Checking" | "Done"

vars == <<initErrors, initWarnings, errors, warnings, rounds, applied, phase>>

TypeOK ==
  /\ initErrors \in 0..3
  /\ initWarnings \in 0..2
  /\ errors \in 0..4
  /\ warnings \in 0..3
  /\ rounds \in 0..(MaxRounds + 2)
  /\ applied \in 0..(MaxRounds + 2)
  /\ phase \in {"Checking", "Done"}

Init ==
  /\ initErrors \in 0..3
  /\ initWarnings \in 0..2
  /\ errors = initErrors
  /\ warnings = initWarnings
  /\ rounds = 0
  /\ applied = 0
  /\ phase = "Checking"

StrictlyBetter(e1, w1, e0, w0) ==
  (e1 < e0) \/ (e1 = e0 /\ w1 < w0)

\* Try a candidate fix; accept only if it strictly improves (errors, warnings).
TryFix ==
  /\ phase = "Checking"
  /\ (SkipBudgetCheck \/ rounds < MaxRounds)
  /\ rounds < MaxRounds + 2
  /\ \E candE \in 0..4, candW \in 0..3 :
       IF AcceptWorse \/ StrictlyBetter(candE, candW, errors, warnings)
       THEN /\ errors' = candE
            /\ warnings' = candW
            /\ rounds' = rounds + 1
            /\ applied' = applied + 1
            /\ phase' = IF (candE = 0 /\ candW = 0) THEN "Done" ELSE "Checking"
            /\ UNCHANGED <<initErrors, initWarnings>>
       ELSE /\ rounds' = rounds + 1
            /\ phase' = "Done"
            /\ UNCHANGED <<initErrors, initWarnings, errors, warnings, applied>>

\* Stop when clean or when the round budget is exhausted.
StopCleanOrExhausted ==
  /\ phase = "Checking"
  /\ ((errors = 0 /\ warnings = 0) \/ (~SkipBudgetCheck /\ rounds = MaxRounds))
  /\ phase' = "Done"
  /\ UNCHANGED <<initErrors, initWarnings, errors, warnings, rounds, applied>>

Done ==
  /\ phase = "Done"
  /\ UNCHANGED vars

Next ==
  \/ TryFix
  \/ StopCleanOrExhausted
  \/ Done

Spec == Init /\ [][Next]_vars /\ WF_vars(TryFix \/ StopCleanOrExhausted)

\* Safety invariants
BudgetBounded ==
  rounds <= MaxRounds

NeverRegresses ==
  (errors < initErrors) \/ (errors = initErrors /\ warnings <= initWarnings)

AppliedBounded ==
  applied <= rounds

\* Reachability probe (falsified when a multi-step fix sequence is reachable)
NotMultiStepFixReached ==
  ~(phase = "Done" /\ applied >= 2 /\ errors = 0)

\* Liveness property
EventuallyDone ==
  <>(phase = "Done")

=============================================================================
