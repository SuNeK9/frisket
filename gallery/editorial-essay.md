+++
title = "Why Total Document Calculi Beat Scripting"
subtitle = "Notes on Bringhurst measure, Knuth-Plass breaking, and proved page geometry"
kit = "editorial"
page = "letter"
kind = "paper"

[meta]
author = "Tarek Nawara"
date = "2026-12-29"
series = "Frisket Technical Notes"
+++

# The Cost of Turing Completeness {#turing}

Macro languages gave early typographers limitless reach, yet they made simple promises -- "no line
crosses the margin", "no heading strands at the bottom of a page" -- undecidable. An author learns
that a table broke only by inspecting every page by hand.

::: callout { role = iris, title = "Thesis" }
A document typesetter should be **strongly normalizing** and **typographically complete** over four
decidable calculi: regular tree types, boxes-and-glue flow, integer grid tracks, and monotone patch
monoids.
:::

# Exact Integer Units {#units}

Choosing `1 in = 92,160` sub-units makes every typographic, screen, and office coordinate an exact
integer multiple. See @eq:unit-law below:

$$ {#unit-law}
1\text{ in} = 72 \times 1280 = 96 \times 960 = 1440 \times 64 = 92160
$$

Because there is zero floating-point drift between `10.5 pt` body prose and `14`-unit diagram box
labels in Tympan, prose and figures speak in one calm editorial voice.
