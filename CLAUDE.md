# padalshik

START HERE: read [agent/PLAYBOOK.md](agent/PLAYBOOK.md), [agent/NEXT.md](agent/NEXT.md),
[agent/STATE.md](agent/STATE.md), [agent/QUESTIONS.md](agent/QUESTIONS.md), then
[docs/adr/](docs/adr/).

## What it is

A non-interactive Rust CLI, run on a host over a remote shell. It lists the system,
packages, services and users, then reports the CVEs affecting those versions.
For hardening and authorized pentests. Educational Purposes Only: every
release and the README say so. Origin: [INITIAL_PROMPT.md](INITIAL_PROMPT.md).

## Non negotiable rules

- CLI only. Ratatui renders output: a plain, static report, printed once,
  never redrawn (ADR 0016 reverts the live view 0015 briefly added). The scan
  itself may show an animated progress view (ADR 0015); it never reads input
  beyond a Ctrl+C passthrough, and ends before the report is printed.
- The one other surface is `padalshik server`, a local web UI (ADR 0017):
  loopback only, token protected. The CLI's own output never depends on it.
- Cross-platform: Windows (old to new), macOS, major Linux distros.
- Read-only on the audited host, always. Never offensive: no exploitation, no probing.
  The only files written are the tool's own local cache (data and history), a
  report or SBOM the user names with `-o`/`--sbom`, and the program itself
  during `upgrade` (ADR 0022). `uninstall` deletes what the installer added (ADR 0026).
- Check ALL software, not only the distribution's: AUR, Windows and macOS applications,
  Flatpak, Snap, language packages. Every CVE on the system counts.
- Never report an unchecked component as safe. Show what was not covered: the
  header counts it, `--verbose` and the web UI's Coverage tab list it. The
  default report hides the list by user decision (ADR 0020).
- NVD and EUVD lead. Other sources complement them (ADR 0009).
- Think both ways: whatever makes it efficient helps defenders and attackers. Report
  from an attacker's view too, while the tool itself stays read-only.
- Every `.md` file is at most 250 lines. README has three parts only: what is it, how to use, how to build.
- Never edit `INITIAL_PROMPT.md` unless the owner asks (the hook then needs `ALLOW_PROMPT_EDIT=1`).
- Branch from `dev`. Conventional commits, present tense, at most 120 changed lines.
- No AI attribution in commits or PRs. No explanatory doc comments in code.
- No em dash, no spaced hyphen as a sentence connector.

## Commands

```bash
git config core.hooksPath .githooks
```

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

```bash
cargo run --release -- scan
```

```bash
cargo run --release -- update-db
```

```bash
cargo run --release -- inventory --json
```

Filtered, full-column and exported views of a scan:

```bash
cargo run --release -- scan --min-cvss 7 --verbose
```

```bash
cargo run --release -- scan --csv
```

```bash
cargo run --release -- scan --sbom sbom.json
```

Attacker's view: local privilege escalation CVE ids, best first (ADR 0023):

```bash
cargo run --release -- scan --privesc
```

Upgrade from the latest GitHub release (asks, verifies the checksum):

```bash
padalshik upgrade
```

Web UI (prints a URL with the access token), and its frontend rebuild:

```bash
cargo run --release -- server
```

```bash
cargo run --release -- server stop
```

```bash
cd web && npm ci && npm run build
```

Release archives (dry run), and publishing through `gh` (ADR 0021):

```bash
scripts/release.sh --targets host
```

```bash
scripts/release.sh --publish --draft
```

The justfile recipe: same build, then tag, push and `gh release create` with
`.github/release-header.md` above GitHub's generated notes (tag must match
`Cargo.toml`):

```bash
just release v0.1.0
```

Remote, nothing written on the target:

```bash
cargo run --release -- scan user@server
```

```bash
cargo run --release -- scan winrm://user@windows-host
```

Offline target: save `inventory --json` there, run `scan --inventory file` elsewhere.

## Layout

- `src/` code. `src/inventory/` reads the host, `src/intel/` queries CVE sources,
  `src/report/` filters and prints.
- `agent/` working notes: [PLAYBOOK](agent/PLAYBOOK.md), [STATE](agent/STATE.md),
  [QUESTIONS](agent/QUESTIONS.md), [NEXT](agent/NEXT.md), [TESTING](agent/TESTING.md), [SOURCES](agent/SOURCES.md),
  [MATCHING](agent/MATCHING.md).
- `web/` the web UI source (React, Tailwind). `web/dist` is the built output,
  committed and embedded in the binary.
- `scripts/`, `justfile`, `.github/release-header.md` release automation, see
  [RELEASING](agent/RELEASING.md). `scripts/install/` holds the installers
  shipped with each release (ADR 0024).
- `docs/adr/` decisions.
- `.githooks/` enforces commit size, message format, `.md` length, prompt immutability.

## Gotchas

- `web/dist` is generated but committed: rebuild it after touching `web/src`.
- The `core.hooksPath` setting is local. Set it after every clone.
- OSV matches Debian, Ubuntu and Alpine on the SOURCE package name and version.
- Rocky matches on source names, AlmaLinux on binary names.
- `cargo fmt` can push a file past the commit limit. Format, then check
  `git diff --stat` before committing. A rejected commit leaves work staged: check
  that each commit succeeded before merging.
- Git does not store the read-only mode of `INITIAL_PROMPT.md`. The hook protects it.
- Unsupported systems must exit 2 and say nothing was checked.
- The CVE database lives on the user's machine only. Remote scans must not write.
- Uncertain matches are hidden by default but always counted in the header.
  Print every confirmed result. Never hide results behind a magic value.
- Vendor data is often free text and per branch (NVIDIA). A silently skipped record
  is a false "safe": test new formats against real records.
- Compare Arch tracker results with `arch-audit` after touching `arch.rs`.
- "Read-only" must be proven: `docker diff` around a scan. `nix-store` writes SQLite
  side files unless the store is opened read-only.
- EUVD blocks bursts. Never query it in parallel.
- A changed `cves.tsv`/`products-*.tsv` column layout needs a `SCHEMA_VERSION`
  bump (`nvd/store.rs`). Without it, an old cache silently enriches nothing
  (fixed-arity destructuring in `details.rs` fails on every line) instead of
  telling the user to run `update-db`.
- `pocindex.io` blocks bursts too and is asked slowly, capped per scan.
- A winrm-rs `Shell` borrows its `WinrmClient`: opening a new shell per command
  avoids that lifetime, at the cost of one extra round trip each.
