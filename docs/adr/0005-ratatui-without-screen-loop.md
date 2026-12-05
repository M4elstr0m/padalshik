# 0005: Ratatui renders into a buffer, then prints

Status: accepted (2026-12-05)

## Decision

Widgets render into an in-memory `Buffer`. Rows are written as plain lines.
Cell styles are converted to ANSI. Auto color: terminal only, not on Windows, honors
`NO_COLOR`. `--color always|never` overrides.
Control characters are removed from all host and network text.

## Reason

- The tool is not interactive. Output must work in pipes and over any SSH session.
- Old Windows consoles print ANSI sequences as garbage.
- Package names and summaries are untrusted and could carry terminal escapes.

## Rejected

- `Viewport::Inline` with a terminal backend: needs a real terminal and queries the
  cursor, which fails in pipes and some remote shells.
- Alternate screen UI: excluded by the user.
- A plain table crate: the user asked for Ratatui.

## Order

Uncertain matches are hidden unless `--show-uncertain` (user decision), and
then listed after confirmed ones. Within a group: KEV, severity, CVSS, EPSS.

## Exit codes

`0` done. `1` findings match and `--exit-code` is set. `2` error, or nothing could
be checked.
