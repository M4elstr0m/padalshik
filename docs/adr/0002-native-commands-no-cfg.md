# 0002: Inventory through native tools, one build for all code

Status: accepted (2026-12-05)

## Decision

- Collectors read well-known files or run the OS's own tools
  (`dpkg-query`, `rpm`, `reg`, `sc`, `net`, `sw_vers`, `dscl`).
- The OS is chosen at run time. There is no `cfg(target_os)` code.
- Windows uses `reg`, `sc`, `net` and `cmd`, not PowerShell.

## Reason

- Every target compiles the same code, so parsers are testable on Linux.
- `reg`, `sc` and `net` exist on old Windows. `ConvertTo-Json` does not.

## Rejected

- Native bindings (`windows-sys`, `libalpm`, `librpm`): per-platform builds,
  system libraries, harder static binaries.
- A generic system crate: no installed package or application lists.

## Limits

- `net user` output is parsed by column and may misread unusual account names.
- Applications without a registry or bundle version are not listed.
