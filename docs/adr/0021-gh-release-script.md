# 0021: Releases are cut by a script that uses `gh`

Status: accepted (2026-12-09, user request).

## Decision

- `scripts/release.sh` builds, packages and publishes. Publishing goes through
  the `gh` CLI, so there is no token to create or store.
- A run is a dry run unless `--publish` is given. Publishing needs a clean
  tree, `main`, a pushed `main` and an unused tag, and asks before it tags.
- The version has one source, `Cargo.toml`. The tag is `v` plus that version.
- Linux targets are musl (static), built with zig through `cargo-zigbuild`
  when it is installed. Archives are tar.gz, zip on Windows, with
  `checksums.txt` and notes grouped from conventional commits.
- fmt, clippy and tests run first, the same checks as every merge.

## Reason

The user wanted goreleaser's flow without goreleaser and without API keys.
`gh` already holds a login, and a release is visible to others, so the
default has to be harmless.

## Rejected

- goreleaser: another tool and config to learn, built around Go.
- cargo-dist: generates CI and installers, much more than asked.
- GitHub Actions: not wanted yet, and it needs a repository first.

## Consequences

- One machine must be able to cross compile every target.
- macOS from Linux through zig is untested here.
- `just release` wraps the same build with GitHub's generated notes under a
  fixed header, for when conventional commit notes are not wanted.
- No signing, no Homebrew or winget manifests, no SBOM attached.
