# State (newest first)

## 2026-12-05: first working version on `dev`

Done: documentation system, git hooks, inventory (Linux, macOS, Windows), CVE scan
(Debian, Raspberry Pi OS, Ubuntu, Alpine, Rocky, AlmaLinux, Arch and derivatives),
KEV, EPSS, CVSS, filters, table and JSON output. `main` holds only the first commit.

Verified:
- `fmt`, `clippy -D warnings`, 15 unit tests.
- Real `inventory` and `scan` on one host (Arch derivative, x86_64).
- Live matching with hand-written inventories: debian 11/12, raspbian 12,
  ubuntu 22.04, alpine 3.18, almalinux 9, rocky 9 (before the source name fix,
  by passing source names directly), unsupported fedora exits 2.
- `vercmp` port agreed with pacman on 20000 random pairs (one-off run).

NOT verified:
- Collectors on real Debian, Ubuntu, Alpine, RPM, Raspberry Pi, macOS or Windows.
  The dpkg, apk, rpm, macOS and Windows parsers only saw hand-written fixtures.
- Builds for any target other than x86_64 Linux glibc.
- Behaviour behind a proxy or on a slow link.

Known weaknesses:
- No CVE source for Windows, macOS, Red Hat, Fedora, CentOS, SUSE (see SOURCES).
- Only distribution packages are checked. No third party apps, no language packages.
- Arch tracker has stale open entries (example: openssl `CVE-2022-2068`).
- Debian and Ubuntu results include unfixed and low urgency CVEs. `--fixable` helps.
- Running services and users are listed but not correlated with findings.
- The kernel is matched by installed packages, not by the running kernel.
- No cache: every scan downloads everything again.

Next, in suggested order:
1. Container tests for the Linux collectors.
2. Static release builds and CI.
3. Windows source (MSRC) and macOS source.
4. Red Hat, Fedora, SUSE.
5. Cache, running kernel check, language packages, hardening checks.
