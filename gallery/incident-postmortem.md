+++
title = "Incident Postmortem: Ledger Queue Stall"
subtitle = "23-minute settlement delay during regional lease rotation"
kit = "frisket"
page = "letter"
kind = "postmortem"

[meta]
incident = "INC-2026-412"
severity = "SEV-2"
owner = "Platform Storage"
date = "2026-12-29"
+++

# Impact Summary {#impact}

Between 14:12 UTC and 14:35 UTC, settlement confirmations queued for 23 minutes. Zero funds were
lost and all queued batches drained cleanly once lease renewal resumed.

::: callout { role = risk, title = "Root Cause" }
A stale circuit breaker pinned the partition leader after a 400~ms network blip without resetting
its exponential backoff window.
:::

# Timeline {#timeline}

| UTC | Event | Owner | Status |
| --- | --- | --- | --- |
| 14:12 | Partition 7 lease timeout alert fires | On-call | [Logged]{ badge = slate } |
| 14:19 | Backoff lockup isolated in worker logs | Storage | [Mitigated]{ badge = orange } |
| 14:35 | Queue depth returns to 0 | Platform | [Resolved]{ badge = jade } |

# Fix Applied {#fix}

```rust
fn renew_lease(backoff_ms: u32, healthy: bool) -> u32 {
    if healthy { 50 } else { (backoff_ms * 2).min(2_000) }
}
```
