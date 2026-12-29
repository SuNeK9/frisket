+++
title = "Order Pipeline v2"
subtitle = "Cut p99 settlement latency from 4.2 s to under 400 ms"
kit = "frisket"
page = "letter"
kind = "rfc"

[meta]
author = "Tarek"
status = "In Review"
date = "2026-12-29"
+++

# Summary {#summary}

This RFC replaces the polling settlement worker with an event-driven ledger queue. See @sec:arch
and @fig:pipeline for the full flow and 50~ms ingest budget.

::: callout { role = decision, title = "TL;DR" }
Rollout is reversible per tenant with zero schema breaking changes and [Accepted]{ badge = jade }
sign-off from storage owners.
:::

# Architecture {#arch}

::: figure pipeline { src = "figures/pipeline.toml", caption = "End-to-end order pipeline at 624 Tympan units (6.5 in)" }

## Latency Targets {#targets}

| Stage | Current p99 | Target p99 | Status |
| --- | ---: | ---: | --- |
| Ingest | 180~ms | 40~ms | [On track]{ badge = jade } |
| Settlement | 3900~ms | 280~ms | [At risk]{ badge = orange } |
