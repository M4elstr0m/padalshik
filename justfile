app := "padalshik"
linux_windows := "x86_64-unknown-linux-musl aarch64-unknown-linux-musl x86_64-pc-windows-gnu"
macos := "x86_64-apple-darwin aarch64-apple-darwin"
# macOS binaries need a Mac, or SDKROOT pointing at a MacOSX.sdk when cross compiling
targets := if os() == "macos" { linux_windows + " " + macos } else if env("SDKROOT", "") != "" { linux_windows + " " + macos } else { linux_windows }

# Optimized binary for this machine in target/release/
build:
    cargo build --release

# Archives and checksums for Linux, Windows and macOS in dist/
dist:
    scripts/release.sh --targets "{{targets}}"
    rm -f dist/RELEASE_NOTES.md

# Tag and publish a release such as v0.1.0: dist/ uploaded, header above generated notes
release tag: (check tag) dist
    #!/usr/bin/env bash
    set -euo pipefail
    flags=()
    case "{{tag}}" in *-*) flags+=(--prerelease) ;; esac
    git tag -a "{{tag}}" -m "{{app}} {{tag}}"
    git push origin "{{tag}}"
    # gh puts the notes file first and appends the notes GitHub generates
    gh release create "{{tag}}" dist/* \
        --title "{{app}} {{tag}}" \
        --notes-file .github/release-header.md \
        --generate-notes \
        --verify-tag \
        "${flags[@]+"${flags[@]}"}" ||
        { echo "{{tag}} is pushed but the release failed: rerun gh release create" >&2; exit 1; }

[private]
check tag:
    #!/usr/bin/env bash
    set -euo pipefail
    version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
    [ "{{tag}}" = "v$version" ] || { echo "{{tag}} is not v$version from Cargo.toml" >&2; exit 1; }
    [ "$(git branch --show-current)" = main ] || { echo "release from main" >&2; exit 1; }
    [ -z "$(git status --porcelain)" ] || { echo "the working tree is not clean" >&2; exit 1; }
    [ -f .github/release-header.md ] || { echo "missing .github/release-header.md" >&2; exit 1; }
