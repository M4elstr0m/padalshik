# State archive (newest first)

Older entries moved out of [STATE.md](STATE.md).

## 2026-12-05: removed the live report, made the progress bar determinate

Added, then a day later removed outright on user call ("I don't want the
live window redraw at all"), a live resizable report view (ADR 0015,
reverted by ADR 0016); `report::findings` prints once, as before. Verified
while it existed with a hand-written pty harness, not a screenshot
(`pty.fork` + a small ANSI-to-grid renderer).

Kept and improved the scan progress view: it showed a phase name and a
running count with no sense of how much work was left. `Progress` gained
`phase(name, total)`/`step()`; the NVD match, EUVD lookup and
public-exploit lookup loops report a real current/total, and
`report::busy` renders `[####----] current/total` when a phase has one.

## 2026-12-05: windows over winrm verified, two real bugs fixed

Agentless Windows (`--host winrm://`, `winrm+http://`) and pocindex.io
exploit links were verified against real VMs (`dockur/windows`): Windows 11
(build 26100.1742), 5 apps identified, 5691 findings, 46 KEV, build
comparison correct; Windows Server 2008 R2 (`cvf-win2008`), 3 packages, 1130
findings.

Two real bugs came out of it. Server 2008 R2 answers Create Shell with an
older WS-Transfer body (id as a selector), which broke `winrm-rs`: vendored
and patched (ADR 0014). A cache built before the `published` column made
every NVD finding enrich to empty with no warning, because `details.rs`
reads a fixed field count: fixed with a cache `schema-version` file (ADR 0013).

Still open: pre-Windows-10 systems are versioned in NVD by service pack and
edition, not build number, so the Windows OS itself is unchecked on 2008 R2
(QUESTIONS.md #12). NOT verified: winrm over real HTTPS with a certificate,
a persistent winrm shell, SSH to a real non-container host. The container may
still run: `docker rm -f cvf-win2008 && docker volume rm cvf-win2008-storage`.

## 2026-12-05: early history (first version through critical review)

Condensed; see git log for detail. Built up, in order: first working
version (Linux/macOS/Windows inventory, KEV/EPSS/CVSS, table and JSON
output) → third-party software coverage (AUR, Flatpak, Snap, PyPI, npm,
cargo, local NVD index via `update`) → remote scan over ssh and
per-platform matching → styled output and the first real ssh verification
(`debian:12-slim`, `docker diff` clean).

Each stage was verified against a real system before the next began. One
finding from that era is still true today: Arch tracker entries can go
stale (example: openssl `CVE-2022-2068`). Language-package findings not
showing an install path, also flagged then, is the direct ancestor of the
`LOCATIONS` column added above, for Go.

Also in that era: NVD and EUVD first with exposure, `--new` and a Nix
inventory; item states with `TYPE` and `COND` rule-outs; strict defaults
(uncertain hidden unless `--show-uncertain`) and a `FIX` column. Open items
from those reviews that the log never shows closed: the running kernel is not
compared with installed kernels, Debian "unimportant" CVEs are listed like
open ones, there is no CI and no accuracy test set.

## 2026-12-06: fixed poppler-data wrongly inheriting poppler's CVEs

Real false positive, found in a real scan: `poppler-data` (a pure
encoding-tables package, pinned at 0.4.12 upstream) was matched against
every CVE actually filed against `poppler` (now 26.11.0), because both
share one upstream homepage and only `poppler-data` lacked a direct NVD
product of its own; `matching.rs`'s homepage fallback picked up `poppler`
as a substitute, inheriting its whole CVE history.

Fixed in `match_package`: a homepage-derived candidate is now dropped when
a different installed package already claims that product by name
directly. Covered by a regression test.

## 2026-12-06: default output trimmed, --verbose added

Removed the "How an intruder would rank this host" section outright (user
call: "useless"). `COND`/`NEW`/`AGE`/`MATCH` columns hidden unless
`--verbose`.

`--verbose` also now gates the unmatched-items list and every coverage
warning, hidden entirely by default. Knowingly cuts against CLAUDE.md's
"never report an unchecked component as safe" rule: asked directly, the
user chose full hiding over an always-on summary. A deliberate exception,
not an oversight.

Older entries: [STATE-ARCHIVE.md](STATE-ARCHIVE.md).
