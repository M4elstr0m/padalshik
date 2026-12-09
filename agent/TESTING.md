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

## Windows over winrm, without a real Windows host

`dockur/windows` in Docker (KVM required): downloads and installs Windows
unattended. WinRM is not enabled by default; bootstrap it once over RDP with
`xfreerdp3`, blind keystrokes through a headless `Xvfb` (never shown), typing
`winrm quickconfig -quiet` and a firewall rule. After that, `--host
winrm+http://user@host` works like any other target.

## Remote collection without a server

Put a script named `ssh` on `PATH` that runs its last argument with `sh -c`, then
compare `inventory --json` with `inventory --json --host fake`. They must match.

## Real ssh against a container

Run `debian:12-slim` with `--memory 256m --cpus 1`, install `openssh-server` in it,
publish port 22 on `127.0.0.1` only. Use a temporary key and an `ssh` wrapper on
`PATH` that passes `-F` with a scratch config. `docker diff` before and after a scan
must be identical.

Screenshot: `xvfb-run` with a terminal emulator, then ImageMagick `import -window root`.

## NixOS stand-in

`nixos/nix` image (874 MB), not a full NixOS. Its `ssh` stand-in runs
`docker exec <name> sh -c "$line"`. `docker diff` must stay empty.

## Arch tracker

Compare `(package, CVE)` pairs of findings with an `AVG` advisory against
`arch-audit -f '%n|%c'`. They must be identical.

## NVIDIA

An `nvidia-utils` `595.58.03-1` inventory must report `CVE-2026-47489`.

## Changing version comparison

Compare against `vercmp` from pacman with many random pairs before merging.

## Web UI

`cargo run --release -- server`, open the printed URL. After touching
`web/src`, run `cd web && npm ci && npm run build` and rebuild the binary:
`web/dist` is what gets embedded. For a quick check without a real scan,
serve a saved `/api/report` JSON and `/api/status` from a throwaway script
next to `web/dist`. The server must answer: 401 without the token, 421 for
a wrong `Host`, 405 for `POST /app.js`, 400 for a target starting with `-`.

## Debian container, install and read-only proof

`scripts/test-debian.sh` (needs `dist/` from `release.sh` and `sudo`, or `DOCKER=podman` rootless): installs
the release with `install.sh` in `debian:stable-slim`, runs `update-db` and
three scans, and prints what `docker diff` shows changed by the scans. Only the
cache and history may appear.
