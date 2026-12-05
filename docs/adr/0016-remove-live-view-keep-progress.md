# 0016: Remove the live report view, keep the scan progress view

Status: accepted (2026-12-05, user decision). Partially reverts ADR 0015.

## Decision

The post-scan live, resizable, scrollable report (`report::live`,
`report::live_draw`) is removed. The report is printed once, statically,
exactly as before ADR 0015: `report::findings`, always, piped or not.

The scan's progress view (`report::busy`, the shield animation and the
running count) stays: the user asked to keep and improve it in the same
message that removed the live report.

## Reason

The user tried the live view and asked to drop it outright ("I don't want
the live window redraw at all, lets just print it vanilla"). The progress
view is unaffected: it is not interactive (no key reading beyond Ctrl+C) and
it ends, by construction, before the first line of the report is printed.

## Consequence

CLAUDE.md's non-negotiable rule reads, once more, close to its original
wording: the report itself never redraws. The progress view remains the one
explicit, narrow exception, not the report.
