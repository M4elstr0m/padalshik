# Releasing

`scripts/release.sh` builds the archives and, with `--publish`, creates the
GitHub release through `gh`. No API token: `gh auth login` is enough.

## Cut a release

1. Raise `version` in `Cargo.toml` and commit it on `dev`.
2. Merge `dev` into `main` and push `main` (your call, see the playbook).
3. On `main`, a dry run: `scripts/release.sh`. It runs fmt, clippy and tests,
   builds every target and writes `dist/` (archives, `checksums.txt`,
   `RELEASE_NOTES.md`). Nothing is tagged or pushed.
4. Read the notes, then `scripts/release.sh --publish --draft`. It asks, tags
   `vX.Y.Z`, pushes the tag and creates a draft release. Publish it on GitHub
   once the assets look right. Drop `--draft` to publish at once.

A version with a `-` (`0.2.0-rc.1`) becomes a pre-release. Publishing refuses a
dirty tree, a branch other than `main` (`RELEASE_BRANCH`), a `main` that is
not pushed, and a tag that already exists locally or on origin.

## With just

`just dist` builds the default targets into `dist/` through the script.
`just release v0.1.0` checks that the tag matches `Cargo.toml`, that you are
on `main` with a clean tree, runs `dist`, creates and pushes the tag, then runs
`gh release create` with every file in `dist/`, the title `padalshik v0.1.0`,
the text of `.github/release-header.md` first and GitHub's generated notes
after it. A tag with a `-` is a pre-release. It is the alternative to
`scripts/release.sh --publish`, whose notes come from conventional commits.
Neither has run against GitHub yet.

## Targets

Default: `x86_64`, `aarch64` and `armv7` Linux (musl, static, so any distro and
Raspberry Pi OS), `x86_64` Windows (gnu), `x86_64` and `aarch64` macOS.
`--targets "a b"` picks others, `--targets host` builds only the build machine's.
All targets must build on the machine that publishes.

Cross compiling from one machine needs zig. Nothing here installs it:

```bash
cargo install cargo-zigbuild
```

```bash
rustup target add x86_64-unknown-linux-musl aarch64-unknown-linux-musl armv7-unknown-linux-musleabihf x86_64-pc-windows-gnu x86_64-apple-darwin aarch64-apple-darwin
```

Install `zig` from your package manager or `pip install ziglang`. The script
uses `cargo zigbuild` for any target other than the host when it is present,
and stops with the `rustup target add` line when a target is missing. The
Windows archive needs `zip`, `bsdtar` or `python3`.

## If it fails half way

- Before the tag push: nothing changed remotely, fix and rerun.
- After it (`was pushed but the release failed`): run `gh release create vX.Y.Z`
  with the files in `dist/`, or delete the tag with
  `git push --delete origin vX.Y.Z` and `git tag -d vX.Y.Z`, then rerun.

## Notes

`scripts/release-notes.sh [PREVIOUS_TAG]` prints the notes alone: `feat`, `fix`,
`perf` and `refactor` commits since the last tag, breaking (`type!:`) ones
first. `docs`, `test`, `chore` and merge commits are left out.

`upgrade` finds its download by name, so keep archives called
`padalshik_VERSION_OS_ARCH.tar.gz` (zip on Windows) plus `checksums.txt`.

`scripts/install/install.sh` and `install.ps1` are copied into `dist/` and
uploaded with the archives; they download archives by the same names.

## macOS binaries

Verified on 2026-12-09: the two musl Linux targets and `x86_64-pc-windows-gnu`
cross compile with zig and `cargo-zigbuild` (static ELF, PE). The macOS
targets do NOT: the linker needs Apple's SDK (Security and CoreFoundation
frameworks), which is not installed on Linux and is not ours to ship. The
script stops early with that message, and the justfile only adds the macOS
targets on a Mac or when `SDKROOT` points at a `MacOSX.sdk`. So build the
macOS archives on a Mac (`scripts/release.sh --targets "x86_64-apple-darwin
aarch64-apple-darwin"`) and add them with `gh release upload vX.Y.Z dist/*`.
Until then `install.sh` has nothing to download on macOS.
