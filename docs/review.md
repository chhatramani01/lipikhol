# Reviewing a Nepali document

Try the [live workspace](https://chhatramani01.github.io/lipikhol/) with **Try a sample** or **Try OCR**. Neither demo needs a personal file.

## Start with the visible text

1. Drop an original file. Use the collection selector for a known category or keep automatic classification. A category is a filing aid.
2. For searchable PDFs, compare the blue line against its Unicode reading. If many lines have the same problem, inspect **Fonts** before editing. A document-wide remap starts over after confirmation.
3. Double-click a line or select part of it. The pencil opens a preview. Use **Fix font** for a line with a single known layout. In a mixed run, select just the affected phrase and type your replacement.
4. Check names, case identifiers, dates, amounts and every digit. A check next to a line is a reading aid. **Mark verified** is the separate page-level decision used for training-pair export.
5. **Save to library** retains a local snapshot. Export the audit JSON to carry text and run metadata elsewhere. Save the original file separately.

![Corrections and inline editor](editing.webp)

## Work from an image

**OCR** runs general Nepali + English recognition. **OCR studio** lets you draw a region and choose the engine. Run one reader and then the other. The previous reading stays available, including your changes. Check both against the scan. The general reader reports its own confidence. Lekha highlights accepted and rejected regions and lets you inspect each word. A green chip can still be wrong.

A region inserts at the text cursor or replaces the selected text after confirmation. For precise placement, select text in **Text** mode first. A full-page reading replaces the current page after confirmation. Reset restores the initial text. Saving or exporting the audit retains the source material.

- **Word boxes** downloads the raw Lekha hypothesis and coordinates alongside the reviewed text. Word locations refer to the original hypothesis. They do not move as you type.
- **Image + text ZIP** contains the exact image submitted to the reader and a JSONL label. The record includes the document hash, one-based page number, engine, normalized crop, dimensions, raw prediction and current text. It starts unverified. Keep sensitive source images private.
- **Verified correction pairs** exports changed, page-verified examples. The input for a reviewed OCR page is the OCR hypothesis. A page verified without any changes produces no correction pair.

## Move quickly

Use shortcuts outside text fields. Escape returns from an input. The shortcuts dialog is available with **?**.

| Keys | Action |
| --- | --- |
| j / k, gg / G | Next or previous line, first or last line |
| h / l, H / L, colon | Previous or next page, first or last page, jump to page |
| /, n / N | Search, next or previous match |
| + / − / z | Zoom in, zoom out or reset |
| i / e, a, m, f | Edit, start Roman input, toggle Roman mode, remap line |
| v, Shift+V, s | Check a line and advance, verify a page, save locally |
| [ / ] | Previous or next edited line |
| y / Y | Copy the current line or page |
| r, t, o, E | Proofreading, translation, OCR studio, translation view |
| gl / gs on the home screen | Library or scratchpad |

## Optional integrations

Model requests are manual. Choose an OpenAI-compatible or Anthropic endpoint and model. A compatible local server can run elsewhere on your own machine. The browser does not install or start one. A provider may deny browser connections. Check the host before confirming. **List models** requests identifiers from that endpoint. The reviewer checks numeric differences, but human review is still necessary.

Where the browser exposes WebMCP, **Developers** has two independent controls. The conversion tool accepts supplied text. Review controls enable navigation, state, editor selection, input mode, notice dismissal and the AI dialog. A separate confirmation is required to share open page text. Reload to disable the tools. Avoid activating them on sensitive documents.

## Choose an export

Use reflowed print or Word when line breaks can change. The searchable original preserves a picture of the source. Position-based Unicode or local Preeti output repaints a raster copy. Long replacements, changed line counts and rotations may be rejected. Complex pages can have overlapping runs or missing geometry. Inspect the result at high zoom. No export is a secure way to remove confidential content.

[Back to the project](../README.md) · [Training and measurements](../models/README.md)
