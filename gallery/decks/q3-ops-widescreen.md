+++
title = "Q3 Operations Review"
subtitle = "Widescreen 960x540 pt executive readout"
kit = "frisket"
kind = "deck"
theme = "light"
slide_size = "widescreen"
+++

::: slide intro { template = section, kicker = "Q3 2026", title = "Reliability & Capacity Summary" }
:::

::: slide split-view { template = split, title = "Regional Rollout Status" }
::: slot
- US-East and EU-West completed zero-downtime migration.
- APAC canary active at 25% production traffic.
- Automated rollback triggers verified under chaos drills.
:::

::: slot
| Region | Traffic | p99 Latency |
| --- | ---: | ---: |
| US-East | 100% | 190~ms |
| EU-West | 100% | 215~ms |
| APAC | 25% | 240~ms |
:::

::: notes
Walk through APAC timeline and confirm final cutover window for October 12.
:::
:::
