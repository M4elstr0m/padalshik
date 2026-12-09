# 0024: Releases ship install scripts, not packages

Status: accepted (2026-12-09, user request).

## Decision

- Every release carries `install.sh` (Linux, macOS) and `install.ps1`
  (Windows), from `scripts/install/`. As release assets they have a stable
  URL: `releases/latest/download/install.sh`.
- Both find the latest version, download the archive and `checksums.txt`,
  check the SHA-256, and install for the current user only, with no admin
  rights: `~/.local/bin` or `%LOCALAPPDATA%\Programs\padalshik`.
- Both put the directory on PATH (a line in `~/.profile` or `~/.zprofile`,
  the user PATH on Windows) and add a menu entry that runs
  `padalshik server --open`: a `.desktop` file on Linux, a Start menu
  shortcut on Windows. macOS gets no entry.
- `--uninstall` / `-Uninstall` removes the binary, entry and Windows PATH
  entry; the cache and shell profile lines stay.
- `server --open` starts the default browser. The token is then briefly in
  a process argument, visible to other users of a shared machine.
- `PADALSHIK_BASE_URL`, `PADALSHIK_VERSION` and `PADALSHIK_PREFIX` exist for
  tests.

## Rejected

- `.deb`, `.rpm`, `.msi`, `.pkg`: each needs its own toolchain (WiX only
  runs on Windows, `.pkg` on macOS) and the release is built on one machine.
- A macOS `.app` bundle: a CLI in a Terminal window needs more plumbing
  than it is worth for now.

## Consequences

- Verified for real: `install.sh` on Linux with a local release layout
  (install, PATH line once, menu entry, bad checksum, uninstall).
  NOT verified: `install.ps1` (no PowerShell here), macOS, `curl | sh`
  from the real GitHub URL, a desktop menu actually listing the entry.
- Binaries are unsigned: SmartScreen and Gatekeeper may warn.
