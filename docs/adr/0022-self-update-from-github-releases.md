# 0022: `upgrade` installs the latest GitHub release

Status: accepted (2026-12-09, user request).

## Decision

- `padalshik upgrade` (alias `self-update`, kept for scripts; `upgrade` is the name documented) reads
  `api.github.com/repos/M4elstr0m/padalshik/releases/latest`, shows the notes
  and asks `[y/N]`. `--yes` skips the question, `--check` only looks and
  exits 1 when a newer release exists. Without a terminal and without
  `--yes` it refuses.
- It downloads the archive for this OS and architecture
  (`padalshik_VERSION_OS_ARCH.tar.gz`, zip on Windows, the names
  `scripts/release.sh` builds), checks its SHA-256 against `checksums.txt` from
  the same release, extracts the binary and swaps it in next to the old one
  (rename on Unix, old copy kept as `.old` on Windows). A mismatch installs
  nothing.
- No background check and no network call from any other command. The NVD
  download is `update-db` (`update` stays as an alias) so the two never mix.
- `PADALSHIK_UPDATE_URL` replaces the release URL, for tests.

## Reason

The README-less install story was "build from source". `gh`, `rustup` and
`cargo-binstall` set the habit: check, show what changes, ask, verify.

## Consequences

- The program writes its own executable: the one write outside the cache,
  and only on the user's own machine, never on a scanned host.
- The checksum comes from the same release as the archive, so it catches
  corruption and a wrong asset, not a compromised release. Signing
  (minisign, cosign) would be the next step.
- Verified for real on Linux with a local HTTP server standing in for GitHub
  (update, refusal without a terminal, mismatch). NOT verified: Windows (zip
  and the `.old` swap are only unit tested), macOS, the real GitHub API.
