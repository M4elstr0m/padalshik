# 0019: Go modules are read from the binaries that embed them

Status: accepted (2026-12-06).

## Decision

- Go links statically: there is no `node_modules` style directory. The only
  dependency list is the one the linker embeds in each binary, the data
  `go version -m` prints. `inventory/go_buildinfo.rs` decodes it.
- Linux reads it with `readelf -x .go.buildinfo`, batched over `/usr/bin`,
  `/usr/local/bin`, `~/go/bin` and `~/.local/bin`; local and over ssh.
- The blob is identical in ELF, PE and Mach-O (checked on cross compiled
  Windows and macOS binaries), so a whole file magic scan decodes any of them.
- That needs raw bytes, and `run` and `output` are a text channel. Windows and
  macOS are therefore local scans only (`Host::read_file`); remote ones say
  so in a warning.
- `Package.locations` and `Finding.locations` keep every binary path, so a
  vulnerable module can be traced to the tool that embeds it.

## Reason

Software bundled in a binary counts (CLAUDE.md), and "installed" alone does
not say which program to rebuild.

## Rejected

- PowerShell or `certutil` for remote Windows bytes: ADR 0002, and writing
  on the target breaks the read-only rule.
- Shelling out to `go version -m`: needs a Go toolchain on the target.

## Consequences

- Go before 1.18 (pointer based build info) is skipped.
- A module only changes when its binary is rebuilt by someone.
