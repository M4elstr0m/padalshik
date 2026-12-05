# Testing

## Every change

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

Unit tests need no network. Parsers take text, so add a fixture per format.

## Live check (needs network)

```bash
cargo run --release -- scan --limit 10
```

## Other distributions without a host

Write an inventory file (shape: `inventory --json`) with an old package version,
then run `scan --inventory file.json`. Known positive: debian `11`, source
`apache-log4j2` `2.14.1-1` must report `CVE-2021-44228` with KEV.

This tests matching only, not the collectors.

## Remote collection without a server

Put a script named `ssh` on `PATH` that runs its last argument with `sh -c`, then
compare `inventory --json` with `inventory --json --host fake`. They must match.

## Arch tracker

Compare `(package, CVE)` pairs of findings with an `AVG` advisory against
`arch-audit -f '%n|%c'`. They must be identical.

## NVIDIA

An `nvidia-utils` `595.58.03-1` inventory must report `CVE-2026-47489`.

## Changing version comparison

Compare against `vercmp` from pacman with many random pairs before merging.
