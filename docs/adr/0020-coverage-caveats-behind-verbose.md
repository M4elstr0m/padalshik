# 0020: Coverage caveats are hidden unless `--verbose`

Status: accepted (2026-12-06, user decision). Knowingly bends the rule
"never report an unchecked component as safe" for the default terminal report.

## Decision

- By default the terminal report omits the unchecked items list and every
  coverage warning (not root, partial EUVD or exploit lookups, unreadable
  homes). `--verbose` prints them, with the COND, NEW, AGE, MATCH and
  LOCATIONS columns.
- `--csv` and `--json` always carry every column.
- The web UI keeps a Coverage tab, so the gaps are one click away.
- The header still counts uncertain matches and unchecked software.

## Reason

The user found the block noisy at the end of every scan. When asked, with
the rule spelled out, they chose full hiding over a one line summary.

## Consequences

- A default run can look cleaner than the scan really was. Anyone judging
  results should read `--verbose` first.
- Revisit if a missed gap ever turns out to have mattered.
