# 0025: MIT license

Status: accepted (2026-12-09, user request). Replaces the PolyForm Internal
Use choice made earlier the same day.

## Decision

The code is under the MIT license (`LICENSE`, `license = "MIT"` in
`Cargo.toml`, README badge).

## Reason

The project is to be shared and promoted. PolyForm Internal Use forbids
distribution and is not open source, which security communities (r/netsec,
r/rust) tend to reject, and it blocks packaging (AUR, Homebrew, distros).

## Consequences

- Anyone may use, copy, modify and redistribute it, commercially too, with
  the copyright notice kept.
- The vendored `winrm-rs` keeps its own `LICENSE-MIT` and `LICENSE-APACHE`.
- Releases published under the earlier license, if any, stay under it.
