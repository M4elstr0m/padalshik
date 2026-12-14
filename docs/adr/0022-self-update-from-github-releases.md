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
- The NVD download is `update-db` (`update` stays as an alias) so the two never mix.
- Amended 2026-12-14: `scan` and `server` ask first, see Amendment below.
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

## Amendment (2026-12-14): the start-up question

The first version made no network call from any command but `upgrade`. On the
owner's request `scan` and `server` now ask before they start when a newer
release exists: `padalshik X is available (you have Y). Update before
continuing? [y/N]`. `y` runs the upgrade, then reruns the same command with the
new binary. `n`, an error or being offline simply continues.

- Only on a terminal (stdin and stderr). Never when piped, in scripts or CI.
- GitHub is asked at most once a day, with a 4 second limit and no retry; the
  answer is kept in `update-check.json` in the cache directory. A failed check is
  recorded as "up to date" for the day so offline use never stalls.
- Off with `--no-update-check` or `PADALSHIK_NO_UPDATE_CHECK`. The rerun sets it
  so it cannot loop.
- It asks again on every run while a newer release exists and the cached answer
  is fresh. It reads GitHub from the machine running padalshik, never from a
  scanned host. It never installs without the `y`.
- Versions before this one cannot ask: they need one manual `padalshik upgrade`.

