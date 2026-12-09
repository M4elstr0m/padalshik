# State (newest first)

## 2026-12-09: handoff notes

Added [NEXT.md](NEXT.md) (what exists, what is not proven, known limits, ideas,
an hour-long review checklist) and ADRs 0018 to 0020 for decisions that only
lived in this log (SBOM/VEX, Go modules from binaries, coverage behind
`--verbose`). CLAUDE.md no longer contradicts that last decision and lists the
newer flags. No code changed.

## 2026-12-07: stale distribution advisories ruled out by NVD fix bounds

User question: is the Critical openssl CVE-2022-2068 real? No. It came from
Arch's tracker (AVG-2765, still "Vulnerable", no fix, never closed) against
openssl 4.1.1, while NVD bounds it to 1.0.2/1.1.1/3.0 branches fixed long
ago, and the vulnerable `c_rehash` script is not even installed. Now an
advisory with no fixed version is ruled out, with NVD's ranges as the
reason, when a vendor-corroborated NVD match bounds every range with a fix
version the installed one has passed (agent/MATCHING.md). A first version
also trusted `through X` and exact versions and cleared 37 findings on this
machine; tightened to fix bounds only, it clears 12 (openssl, libxml2,
systemd, perl, five libtiff, two kernel), all genuinely past the fix.

## 2026-12-06: local web UI (`padalshik server`)

ADR 0017. A searchable findings table in a browser, with NVD, pocindex,
OSV and exploit-repo links per row, a detail pane, a scan launcher with live
progress, and a Coverage tab holding everything the terminal report hides
by default (warnings, unchecked items), so the UI never looks cleaner than
the scan was. Obsidian-dark styling, React 19 and Tailwind 4 built with
esbuild into `web/dist` (committed, embedded with `include_bytes!`; 246 KB
JS, 21 KB CSS, about 82 KB gzipped). The table is windowed (about 40 DOM
rows for 800+ findings) and searches CVE, package, versions, paths and
summaries; the `LOCATIONS` data from the Go work is searchable and shown.

Security, since the data is every unpatched CVE on a host and the page can
start scans: loopback only, no `--bind`; a random per-run token in the URL
fragment (never in logs or `Referer`) required on every `/api` call, compared
in constant time; a `Host` check against DNS rebinding; a strict CSP; ssh
targets typed into the page are validated (no leading `-`, no shell
characters), WinRM refused (it prompts on the terminal).

Verified for real: scanned this machine from the browser (846 findings,
progress bar, detail pane, Go `LOCATIONS` search, sort, Coverage, stale
token screen, rejected target), plus `curl` for the 401, 421 and 405 paths.
Not verified: Windows and macOS hosts, a remote ssh scan from the page,
browsers other than the built-in one, a screen reader.

Decided by the user: the report lives in memory only, so a server restart
loses it. It holds every unpatched CVE on the host and is never written to
disk, not even to the cache.

## 2026-12-06: Go module locations, a real crash fixed, CSV shows everything

User question that started this: given a vulnerable `golang.org/x/crypto`,
is it a system library or one specific dev tool? Unanswerable before: a Go
module has no install location of its own, just "installed". Fix:
`Package.locations` (new) carries every binary path a module was found in,
threaded through `osv::scan` into `Finding.locations`; a new `LOCATIONS`
column shows it, hidden by default like `COND`/`NEW`/`AGE`/`MATCH`, visible
with `--verbose`. Live-tested against this machine's own `/usr/bin`:
correctly pinned a real `golang.org/x/crypto` CVE to one `go install`-ed
binary, not the whole system.

That same live test caught a real panic unit tests had missed: `widths()`
indexed against the full, untrimmed `HEADER` after `visible_rows()` had
already dropped the `--verbose`-gated columns, so the *default* table
indexed past the end of every row and crashed (every unit test happened to
run with all columns present). Fixed and covered by a regression test for
the non-verbose case.

`scan --csv` now always shows every column regardless of `--verbose`: a
machine export has no "too cluttered" to protect against.

## 2026-12-06: no more column truncation, CSV export, progress bar wording

The findings table rendered into a `Buffer` sized to the detected terminal
width, so a narrow terminal squeezed every column down, truncating values
that fit their own column's nominal width fine (a CVE id cut to
"CVE-2021-3"). Fixed: `findings::widths` sizes every column to its own
longest value (header included, no cap); `render::table` renders at that
natural total width, not `screen.width`. Wider than the terminal is now
the terminal's own wrapping/scroll to handle, consistent with the report
being a one-shot, non-redrawing print.

Added `scan --csv`: the same findings (`--limit`, `--verbose` both still
apply) as RFC 4180 on stdout, no file written. `findings::visible_rows`
(new) factors out row/column selection so the human table and the CSV
share it rather than drifting apart.

Progress bar: "N found so far" → "N CVE found so far" (N alone read as a
bare, unexplained number).

## 2026-12-06: Go modules, read from binaries' own embedded build info

JS, Python and Rust were already covered (npm, PyPI, crates.io via OSV); Go
was the real gap. Go binaries are statically linked: the only dependency
list is the one the linker embedded in the binary (what `go version -m`
prints), parsed in `inventory/go_buildinfo.rs` (`\xff Go buildinf:` magic,
a 32-byte header, two length-prefixed strings, the modinfo table's `dep`
lines). On Linux, read via `readelf -x .go.buildinfo <paths...>` (batched
like `exposure.rs`'s `owners()`); verified against a real `go build` binary
and against this machine's real `/usr/bin` (812 real pairs, ~2.5s).

First shipped Linux-only, which broke the project's own non-negotiable
cross-platform rule (caught on review, fixed same day). The buildinfo blob
doesn't care about container format: cross-compiled real `GOOS=windows`/
`GOOS=darwin` test binaries and confirmed by direct inspection
(`objdump`/`llvm-objdump`) that the same bytes sit inside `.rdata` (PE) or
a dedicated `__go_buildinfo` section (Mach-O), just at a different file
offset. `go_buildinfo::from_bytes` (new) runs the same decoder over a whole
file's bytes instead, confirmed against both cross-compiled binaries.
Windows/macOS are local-scan only though: `Host::read_file` (new) is
Local-only, no binary-safe way yet to pull raw bytes through
`run`/`output`'s text channel for a remote host (no PowerShell, ADR 0002;
no writing on the remote host, the read-only rule) — declared, not
silently skipped (SOURCES.md, QUESTIONS.md #13).

## 2026-12-06: CycloneDX SBOM + VEX export

`scan --sbom FILE` writes a CycloneDX 1.6 document: every installed package
as a component (`bom-ref` keyed by `source_name@version`, matching
`Finding::package`/`installed` even where the display name differs, e.g.
Debian), every finding as a `vulnerabilities` entry with a VEX `analysis`
state derived from data already on hand (ruled-out → `not_affected`,
distro-patched → `resolved`, name-only/rangeless → `in_triage`, else
`exploitable`: a fix existing upstream doesn't change whether this
installation is vulnerable). Plain `serde_json::Value`, no new dependency;
`metadata.timestamp`/`serialNumber` are spec-optional and left out.

## 2026-12-06: fixed poppler-data wrongly inheriting poppler's CVEs

Real false positive, found from the user's own scan: `poppler-data` (a pure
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

## 2026-12-05: item status, flaw type, applicability

Done: NVD product list, homepage identification, three item states, `TYPE` and
`COND` columns, rule-outs. `update` must be rerun after pulling this.

Verified: this host 1189 identified, 789 no record, 2 not comparable; all 7 ruled out
CVEs re-read by hand after tightening the rules. Debian 12 over ssh: 101 identified,
16 no record, 0 unchecked, openssh musl CVE ruled out, `docker diff` clean.

NOT verified: type labels against ground truth (about a fifth to half are `unknown`);
conditions marked `if` are not evaluated; homepage matches not spot checked.

## 2026-12-05: NVD and EUVD first, exposure, new findings, NixOS

Done: ADR 0009 and 0010, patched marking, exposure and reach, `--new`, Nix inventory,
EUVD, third party packages no longer count as checked without a match.

Verified: Debian 12 over real ssh (188 shown, 75 patched, 32 not checked);
`nixos/nix` through a stand-in (36 shown, 61 not checked, no filesystem change);
this Arch derivative (1077 of 1980 items not checked).

NOT verified: EUVD product search results (blocked with 403 during testing, only its
parser is unit tested); a real NixOS system; real ssh to Nix; Windows, macOS.

Open, most serious first:
1. Too many unchecked items: NVD product names need a proper mapping (CPE dictionary
   or package homepages).
2. NVD name matches can be wrong (`gnupg2` reported for a libksba CVE).
3. Vendor conditions are ignored (openssh CVE naming musl without PAM).
4. No tests for `complement.rs`.

## 2026-12-05: strict default, fix markers, critical review

Done: uncertain matches hidden unless `--show-uncertain`; `FIX` o/x column;
CachyOS kernels checked; missing NVD data no longer counts packages as checked.

Open defects found in review, most serious first:
1. Third party `.deb` (and likely `.rpm`, `.apk`) count as checked with no findings.
   Reproduced: `google-chrome-stable 90.0.1-1` on Debian 12, exit 0.
2. Debian "unimportant" CVEs are listed like open ones (50 of 173 in the test image).
3. No cache: every scan queries the network (about 9 s on a desktop).
4. The running kernel is not compared with installed kernels.
5. Services and users are collected but unused by the report.
6. No static binary, no CI, no accuracy test set.

## 2026-12-05: early history (first version through styled output)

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
