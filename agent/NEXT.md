# Where things stand

Read this first in a new chat. [STATE.md](STATE.md) is the dated log; this file
is the current picture: what exists, what is not proven, what to check next.

## What exists

- `scan` (terminal report), `--csv`, `--json`, `--sbom FILE` (CycloneDX with VEX),
  `inventory`, `update-db`, `upgrade`, `server` (local web UI, port 8787).
- Sources: NVD and EUVD lead, distribution advisories, OSV for language
  packages (PyPI, npm, crates.io, Go), CISA KEV, EPSS, pocindex.io.
- Go modules are read from the binaries that embed them (ADR 0019).
- Default output is trimmed: `--verbose` brings back COND, NEW, AGE, MATCH,
  LOCATIONS, the unchecked list and every coverage warning (ADR 0020).

## Not proven yet

- Windows and macOS: Go detection and `server` were never run there. Windows
  over WinRM was verified only in 2026-12-05 (Windows 11, Server 2008 R2).
- Ubuntu, Alpine and the RPM families were not rerun in a container since the
  rename and the Go, SBOM and web work. Debian 13 was (`scripts/test-debian.sh`):
  install, scan and `docker diff` clean; a fresh slim shows 159 findings, many
  old CVEs Debian rates unimportant (noted in the README).
- `install.ps1`, Windows `upgrade` and macOS archives never ran (no Windows or
  Mac host, no Apple SDK).
- The web UI has unit tests for its guard, API shape and target check, but no
  automated browser test. It was checked by hand in one browser.
- Releases: Linux and Windows cross builds, archives, checksums, `install.sh`
  and `upgrade` ran against a local server. A real `gh release create` and the
  GitHub `latest` redirect have not run (agent/RELEASING.md).
- Accuracy of findings in general: spot checks only, no ground-truth set.

## Known limits

- Go modules: only `/usr/bin`, `/usr/local/bin`, `~/go/bin`, `~/.local/bin`
  are searched; Windows and macOS are local scans only; Go before 1.18 is skipped.
- Software bundled inside an app (Electron, static libraries) is not seen.
- EUVD second opinion covers 40 items and pocindex.io 30 CVEs per scan, by
  design (both block bursts). Most CVEs therefore carry no exploit data.
- A scan takes minutes mostly because of those throttled loops. Parallelising
  them (tokio or threads) would get the tool blocked, so it was declined.
- Stale distribution advisories are ruled out only when NVD names a fix
  version (MATCHING.md). Other stale entries still show.
- Reports from `server` live in memory only (ADR 0017).

## Ideas not built

- "Last used" time per package next to Exposure. Needs a file list per
  package from pacman, dpkg or rpm and its atime; relatime makes it coarse.
- Trend report between two scans (new, fixed, oldest open).
- More ecosystems through OSV: Maven, RubyGems, NuGet.
- SBOM export from the web UI.

## How to judge it (an hour)

1. `padalshik scan --verbose`, then pick ten findings and verify each by hand
   against the vendor page. Note the wrong ones in MATCHING.md.
2. `padalshik scan --show-ruled-out`: read every "NVD lists ..." reason.
3. `padalshik scan --csv | head`, `--sbom out.json`: open both elsewhere.
4. `padalshik server`: search a Go path, open a row, resize the window.
5. Prove read-only: `docker diff` around a scan of a Debian container.
