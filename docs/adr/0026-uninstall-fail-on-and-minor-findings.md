# 0026: `uninstall`, `--fail-on` and hiding distribution-minor CVEs

Status: accepted (2026-12-14, user request).

## Decision

- `padalshik uninstall` (Unix) lists, asks `[y/N]`, then removes the running
  binary, the menu entry and the exact `export PATH=...` line the installer
  wrote. `--purge` also removes the cache (NVD data, history, update check).
  `--yes` skips the question; without a terminal and without it, it refuses.
  On Windows it prints the installer's `-Uninstall` one-liner: deleting a
  running exe and editing the user PATH were not built blind.
- `scan --fail-on LEVEL` (`critical`, `high`, `medium`, `low`, `kev`) exits 1
  when a listed finding reaches the level, for CI. It sits next to `--exit-code`.
- OSV Debian records carry `ecosystem_specific.urgency`. A finding whose every
  record says `unimportant` is `minor`: hidden by default and counted in the
  header, shown with `--show-minor`. Never hidden when it is in KEV or has a
  fixed version (the user can act on it). A fresh Debian slim showed 159
  findings before, most of them such records.
- As root, `install.sh` installs to `/usr/local` (menu entry in
  `/usr/local/share/applications`), so `sudo padalshik` finds it.

## Consequences

- The "print every confirmed result" rule has a counted, documented exception,
  like patched, ruled out and uncertain: nothing is silently dropped.
- Left out on purpose: saving scan results to compare scans. Results written to
  disk stay readable by other users of the machine.
