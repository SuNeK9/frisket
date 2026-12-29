+++
title = "ADR-014: Hybrid Apps Script Transport for Google Docs"
subtitle = "Preserving review comments and raw PNG figures inside locked-down Workspace domains"
kit = "frisket"
page = "letter"
kind = "adr"

[meta]
status = "Accepted"
author = "Tarek Nawara"
date = "2026-12-29"
+++

# Context {#context}

Google Docs REST `InsertInlineImageRequest` rejects base64 data URIs and private Drive URLs,
requiring unauthenticated public URLs that enterprise Workspace domains prohibit. Meanwhile,
whole-block `NamedRange` replacement destroys reviewer comments anchored inside modified paragraphs.

# Decision {#decision}

We pair a **sub-paragraph UTF-16 diff engine** with a bound `@OnlyCurrentDoc` Apps Script sidebar
that executes reverse-index `Docs.Documents.batchUpdate` calls for prose/table styling and
`DocumentApp.insertImage(Utilities.newBlob(...))` for raw in-memory PNG figures.

| Transport | Comment Safe | Private PNGs | Zero External OAuth |
| --- | --- | --- | --- |
| `.docx` re-import | [No]{ badge = red } | [Yes]{ badge = jade } | [Yes]{ badge = jade } |
| Pure REST `batchUpdate` | [Yes]{ badge = jade } | [No]{ badge = red } | [No]{ badge = red } |
| `@OnlyCurrentDoc` Hybrid | [Yes]{ badge = jade } | [Yes]{ badge = jade } | [Yes]{ badge = jade } |
