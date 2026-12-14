# State (newest first)

## 2026-12-14: 0.3.0 additions

`padalshik uninstall [--purge] [-y]` (Unix only; Windows prints the PowerShell
one-liner): removes the binary, the menu entry and the installer's PATH line,
`--purge` the cache too. `scan --fail-on critical|high|medium|low|kev` exits 1
when a listed finding reaches the level. Debian and Ubuntu CVEs that OSV marks
`urgency: unimportant` are hidden by default (unless exploited or fixable) and
counted in the header (`--show-minor`, "Distro minor" in the web UI). `install.sh`
installs to `/usr/local` as root, warns about `sudo` otherwise, and both
installers print the new `✓ ›` marks. Not run on real Windows.

## 2026-12-14: 0.3.0 in progress, styled messages

Version is 0.3.0 in `Cargo.toml`, not released. Messages that are not the final
report now go through `report::notice` (`say`, `prompt`, `link`, `panel`):
`✓ ! ✗ ›` marks, a boxed "new release" panel for `upgrade`, and release notes
rendered by `report::markdown` (headings, bullets, bold, code, links, quotes,
wrapping; control characters from the network are stripped). `Screen` has a
stderr view (`err_color`) so stderr messages color on their own terminal check.
Errors, `server`, `server stop`, `update-db` and `--help` use the same style.

## 2026-12-14: update question at start-up

`scan` and `server` ask `Update before continuing? [y/N]` when a newer release
exists (ADR 0022 amendment). Tried for real on a 0.0.9 build against the v0.1.0
release in a pty: decline continues, `y` installs and reruns the command with
the new binary; not a terminal, `--no-update-check`, the env var and an
unreachable GitHub all stay silent. v0.1.0 itself has no such question.

## 2026-12-12: v0.1.0 released

`just release v0.1.0` from `main` published the release (Linux x86_64 and aarch64,
Windows x86_64, `checksums.txt`, both installers; no macOS). Checked against the
real public release: on `debian:stable-slim` (podman) the `curl | sh` one-liner
installed it, `upgrade --check` said up to date (exit 0), and a build labelled
0.0.9 upgraded itself to 0.1.0 through the real GitHub API, with the notes shown
(a `[y/N]` answer plus Enter). `install.ps1` parses and, with the Start menu
shortcut and registry PATH calls stubbed, installed and uninstalled under
PowerShell 7 on Linux; the Windows exe ran `--version`, `upgrade --check` and
`inventory --json` under Wine. Not run: the shortcut and PATH writes on real
Windows, and macOS.

## 2026-12-12: web UI columns and theme

The findings table has the terminal's default columns in the same order
(SEVERITY to SUMMARY; NEW, COND, AGE, MATCH, LOCATIONS stay in the row detail).
Dark is the default; a lucide sun/moon button in the sidebar switches to a light
theme (kept in localStorage). Checked by hand in the browser pane, both themes.

## 2026-12-12: `server stop`

`padalshik server stop` stops the running web UI through `POST /api/shutdown`
(token protected). The server records its port and token in `server.json` in
the cache directory (mode 0600) and removes it on a clean stop; a stale record
is reported and deleted. A server started by an older build has no record: kill
its process. The port-in-use error now points at `server stop`.

## 2026-12-09: pre-launch pass

MIT license (ADR 0025), `SECURITY.md`, NVD attribution and an accuracy note in
the README, a scan notice when the NVD data was never downloaded (a first-time
user saw a clean report with no hint; `--verbose` was the only place saying
so), no secrets or personal emails in history (author is the GitHub noreply
address). Cross compiling verified for real: musl x86_64 and aarch64 and
Windows build (static ELF, PE). macOS does not link without Apple's SDK, see
RELEASING.md. `scripts/test-debian.sh` is the Debian container test.

Debian test, run for real (`debian:stable-slim`, Debian 13, run under sudo):
`install.sh` installed the static binary, `scan`, `scan --privesc` (18 ids) and
`scan --json` ran, and `docker diff` showed no path created by the scans beyond
what the copied cache already held. Caveat: `docker diff` lists paths, not
content, so a change inside the cache directory is not visible. It also found
three real bugs, all fixed: a download retry that did not cover an NVD feed
dropping mid-body, retries too impatient for NVD's 503s, and the script itself
dying on `head` under `pipefail`. A fresh Debian slim shows 159 findings, many
old CVEs Debian marks unimportant or will not fix (NEXT.md open item).

## 2026-12-09: installers shipped with releases

ADR 0024. `install.sh` and `install.ps1` are release assets: checksum check,
per-user install, PATH, menu entry running `server --open` (new flag). Real
test only of `install.sh` on Linux against a local release layout; the
PowerShell script is unrun (no PowerShell here), macOS and the real
`curl | sh` path untried since no release exists yet.

## 2026-12-09: upgrade, `scan --privesc`, CLI conventions

ADR 0022, 0023. `upgrade` installs the latest GitHub release after a
`[y/N]` and a SHA-256 check (tested against a local HTTP server on Linux; not
on Windows or macOS, and the repository has no release yet, so the real
GitHub path is untried). `scan --privesc` prints local privilege escalation
CVE ids, best first; run on a dev machine it listed 8. The CLI now takes the
target as an argument, `-o FILE`, `-q`, `-v -j -l`, `--no-color`; `update` is
`update-db` (alias kept). The web UI message now says `update-db`.

## 2026-12-09: `just release`, notes scrubbed of machine details

`justfile` (`just dist`, `just release vX.Y.Z`) wraps `scripts/release.sh` and
publishes with `gh release create`: title `padalshik vX.Y.Z`, every file in
`dist/`, `.github/release-header.md` first, then `--generate-notes`. Not run
(no GitHub repository yet); only parsed with `just --list`. The notes no
longer name the dev machine's distro, kernel or terminal emulator.

## 2026-12-09: release script (`scripts/release.sh`)

ADR 0021. `gh` only, no API token: build per target, tar.gz (zip for
Windows), `checksums.txt`, notes from conventional commits, then tag, push
and `gh release create`. A run without `--publish` is a dry run. Tested for
real on the host target (reproducible archive, identical checksum on a
rebuild) and, with a stub `cargo`/`gh` and a throwaway bare remote, for all
six targets, every refusal, `--draft`, `--prerelease` and a failed release
after the tag push. NOT tested: real cross compilation, since the build machine
has no `zig`, `cargo-zigbuild` or extra rustup targets (agent/RELEASING.md).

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

Verified for real: scanned a Linux dev machine from the browser (846 findings,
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
with `--verbose`. Live-tested against a dev machine's own `/usr/bin`:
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
and against a dev machine's real `/usr/bin` (812 real pairs, ~2.5s).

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
