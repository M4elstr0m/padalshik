# State (newest first)

## 2026-12-06: Go modules, read from binaries' own embedded build info

JS, Python and Rust were already covered (npm, PyPI, crates.io via OSV); Go
was the real gap. Go binaries are statically linked, so there is no
`node_modules`-style directory: the only dependency list is the one the
linker embedded in the binary (what `go version -m` prints).

Read via `readelf -x .go.buildinfo <paths...>` (batched like `exposure.rs`'s
`owners()`) over the usual bin directories, parsed in
`inventory/go_buildinfo.rs`: `\xff Go buildinf:` magic, a 32-byte header
(16 bytes magic/pointer-size/flags, 16 reserved padding before the inline
strings start, easy to get wrong), two length-prefixed strings (version,
then modinfo wrapped in 16-byte sentinels), then the modinfo table's `dep`
lines. Verified against a real `go build` binary (bytes captured with
`readelf`, cross-checked against `go version -m`) and against this
machine's real `/usr/bin`: 812 real module/version pairs, ~2.5s for a full
inventory. Shipped Linux/ELF only at first (see above for Windows/macOS);
pre-1.18 Go (pointer-based, no inline strings) stays out of scope.

## 2026-12-06: Go modules now cross-platform (Windows and macOS, local scans)

Shipping Linux-only for this (above) broke the project's own non-negotiable
cross-platform rule; caught on review. Fix: the buildinfo blob doesn't care
about the container format. Cross-compiled a real test binary for
`GOOS=windows`/`GOOS=darwin` and confirmed by direct inspection
(`objdump`/`llvm-objdump`) that the same magic, header and encoding sits
inside `.rdata` (PE) or a dedicated `__go_buildinfo` section (Mach-O), just
at a different file offset than ELF's named section.

`go_buildinfo::from_bytes` (new) runs the same decoder over a whole file's
bytes, format-agnostic; confirmed against both cross-compiled binaries. The
remaining gap is transport, not format: `Host::read_file` (new) is
Local-only, no binary-safe way yet to pull raw bytes through
`run`/`output`'s text channel for a remote Windows/macOS host (no
PowerShell, ADR 0002; no writing on the remote host, the read-only rule).
Declared, not silently skipped (SOURCES.md, QUESTIONS.md #13). Linux
unchanged (local and remote, via `readelf`).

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
every CVE actually filed against `poppler` (the library, now at 26.11.0),
because both share one upstream homepage (`poppler.freedesktop.org`) and
only `poppler-data` lacked a direct NVD product of its own; `matching.rs`'s
homepage fallback picked up `poppler` as a substitute, inheriting its
vendor-corroborated confidence along with its whole CVE history.

Fixed in `match_package` (`matching.rs`): a homepage-derived candidate is
now dropped when a different installed package already claims that product
by name directly. `poppler` still matches `poppler`; `poppler-data` now
correctly falls back to unrecorded. Covered by a regression test.

## 2026-12-06: default output trimmed, --verbose added

Removed the "How an intruder would rank this host" section outright (user
call: "useless"). `COND`, `NEW`, `AGE` and `MATCH` columns are now hidden
unless `--verbose` is passed.

`--verbose` also now gates the unmatched-items list and every coverage
warning, hidden entirely by default. Knowingly cuts against CLAUDE.md's
"never report an unchecked component as safe" rule: asked directly, with
the conflict spelled out, the user chose full hiding over an always-on
summary. A deliberate exception, not an oversight; revisit if it hides
something that mattered.

## 2026-12-05: removed the live report, made the progress bar determinate

Added, then a day later removed outright on user call ("I don't want the
live window redraw at all"), a live resizable report view (ADR 0015,
reverted by ADR 0016); `report::findings` prints once, as before. Verified
while it existed with a hand-written pty harness, not a screenshot
(`pty.fork` + a small ANSI-to-grid renderer).

Kept and improved the scan progress view: it showed a phase name and a
running "found so far" count with no sense of how much work was left.
`Progress` gained `phase(name, total)`/`step()`; the NVD match loop, the
EUVD lookup loop and the public-exploit lookup loop report a real
current/total, and `report::busy` renders `[####----] current/total` when
a phase has one. Uncounted phases (language packages, distro advisories,
KEV/EPSS enrichment) still just show their name.

## 2026-12-05: fixed windows server 2008 r2 over winrm

The crash reported at the end of the previous session ("missing element:
ShellId") was a real, fixable bug in the `winrm-rs` dependency, not a
protocol the server doesn't speak: it answers Create Shell with an older
WS-Transfer body, the id given as a selector rather than an element. Vendored
the crate and patched the parser (ADR 0014).

Verified against the real `cvf-win2008` VM: inventory and scan both work now
(3 packages, 2 checked, 1130 findings, 3 KEV). Windows 11 re-checked
unaffected (still 5691 findings, 46 KEV).

Found while verifying: the Windows OS itself (not its apps) is still not
checked on this VM, because pre-Windows-10 systems are versioned in NVD by
service pack and edition, not by build number like `windows_os.rs` expects.
Separate, open task (agent/QUESTIONS.md).

The Windows 11 container and its volume were removed at the user's request
(the ISO is not kept). `cvf-win2008` is still running for this verification;
remove with `docker rm -f cvf-win2008 && docker volume rm cvf-win2008-storage`.

## 2026-12-05: fixed a silent stale-cache bug, re-verified windows 11

Found while re-testing: a cache built before the `published` column (ADR 0012)
made every NVD-sourced finding enrich to null/empty (cvss, vector, weaknesses,
summary, known_since) with no warning, because `details.rs` reads a fixed
field count. Fixed with a cache `schema-version` file (ADR 0013); a mismatch
now fails like a missing cache, with the existing "run `update`" warning.

Re-verified Windows 11 after the fix, real data this time: 4 identified, 1 no
record, 5691 shown findings, 46 KEV, CVSS and kind populated for nearly all
(`unknown` kind down to 860 of 5691). 3 Firefox CVEs correctly ruled out
("only affects android"). Oldest open: 1444 days (a Firefox CVE).

## 2026-12-05: public exploits, exposure age, agentless windows

Done: pocindex.io exploit links (one per CVE, most starred, polite rate),
exposure age and oldest-open header line, `--host winrm://` and `winrm+http://`.

Verified against real VMs (`dockur/windows` in Docker, KVM):
- Windows 11 (build 26100.1742): inventory and scan over `winrm+http`, 5 apps
  identified, 5691-5694 findings, 46 KEV, Windows build comparison correct
  (confirmed a listed fix build above the installed one). `net user` initially
  came back empty; fixed (ADR: read its output regardless of exit code).
- Windows Server 2008 R2: WinRM enabled and reachable, but `winrm-rs` cannot
  parse its SOAP responses (`missing element: ShellId`). Documented as
  unsupported, not silently wrong.
- pocindex.io: CVE-2021-44228 and others returned the correct top repository.

NOT verified: EUVD as the public exploit source was not used (pocindex only);
a persistent winrm shell (every command opens a fresh one); winrm over real
HTTPS with a certificate; SSH to a real (non-container) host.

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

## 2026-12-05: styled output, first real ssh test

Done: summary box, severity bars, "fix these first", criticality order, `--color`.

Verified: `scan --host` over real ssh against a `debian:12-slim` container: 111
packages, 173 findings, `docker diff` unchanged by the scan. Terminal screenshot
checked. The test added `openssh-server`, so openssh findings come from that.

NOT verified: Windows consoles, light color schemes, terminals under 100 columns.

Known weak: Debian "unimportant" or ignored CVEs are not separated. The listed KEV
openssh CVE names musl without PAM, which Debian does not use.

## 2026-12-05: remote scan, platform split, accuracy fixes

Done: `--host` over ssh, per platform database, vendor sentence parsing, NVIDIA
mapping, pacman bases, unchecked reasons, full output by default.

Verified on the Arch derivative:
- Tracker findings identical to `arch-audit` (51 pairs).
- 433 findings, 61 with CVSS 8 or more, 10 of those weak matches.
- 895 items checked, 1058 by tracker only, 27 not checked (no NVD record).
- Remote collection equals local through a stand-in `ssh` script.

NOT verified: a real ssh connection; remote macOS or Windows; NVIDIA matching on
Windows; the 61 high findings were not checked one by one.

Known weak: stale Arch tracker entries (openssl `CVE-2022-2068` on 4.1.1);
findings do not show install paths.

## 2026-12-05: third party software coverage

Done: AUR, Flatpak, Snap, PyPI, npm, cargo inventory; `update` with a local NVD index;
match labels, `--strict`, list of unchecked items.

Verified on one Arch derivative: 1980 items, 1949 checked, 31 listed as unchecked
(mostly AUR names absent from NVD), 409 findings. `update` and `scan` ran end to end.

NOT verified:
- Accuracy of the findings. Only a few were spot checked. `gd` and `gpm` matches are
  probably unrelated products.
- Windows, macOS, Snap collectors and Windows build matching: fixtures only or never run.
- Memory use of `update` on small hosts such as a Raspberry Pi.

Gaps: findings do not show where a language package is installed; other users' unreadable
homes are skipped with a warning; several commits in `feat/nvd-matching` do not compile
alone (the branch head does).

## 2026-12-05: first working version on `dev`

First cut: documentation system, git hooks, inventory (Linux, macOS, Windows),
CVE scan (Debian, Raspberry Pi OS, Ubuntu, Alpine, Rocky, AlmaLinux, Arch and
derivatives), KEV, EPSS, CVSS, filters, table and JSON output. Most of that
era's open weaknesses (no cache, no language packages, Windows/macOS sources,
Red Hat family) are resolved by later entries above; see git history for the
detail this entry used to carry.
