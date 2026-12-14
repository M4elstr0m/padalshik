# padalshik

![Visitor Badge](https://visitor-badge.laobi.icu/badge?page_id=M4elstr0m.padalshik&left_text=Visitors&right_color=orange)
![Stars Badge](https://img.shields.io/github/stars/M4elstr0m/padalshik?style=flat&color=yellow&label=Stars)
[![License Badge](https://img.shields.io/badge/License-MIT-green)](LICENSE)
![Rust Badge](https://img.shields.io/badge/Rust-1.100%2B-orange?logo=rust&logoColor=white)

## What is it?

Common Vulnerability and Exposures (CVE) scanner for all your operating systems & third party apps. Linux-first.

**Educational Purposes Only.** Use it only on systems you own or are authorized to audit.

It is read-only: it inventories a host (system packages, applications, language packages, Go modules), then lists the CVEs affecting those versions, with CISA KEV, EPSS and public exploit data. For hardening and authorized pentests.

Matching is heuristic: versions are compared against vendor data that is often free text, so a finding can be wrong or missing. Each finding says how it was matched (`--verbose` shows the `MATCH` column) and uncertain ones are hidden unless you ask. On Debian and Ubuntu, CVEs the distribution rates as minor or will not fix are still listed while unfixed, so a fresh install shows many findings. Treat the output as a lead to verify, not a verdict.

Data comes from the NVD, EUVD, OSV, CISA KEV, FIRST EPSS, distribution trackers and pocindex.io. This product uses data from the NVD API but is not endorsed or certified by the NVD. Report a security issue in padalshik itself as described in [SECURITY.md](SECURITY.md).

## How to use?

[![Download](https://img.shields.io/badge/Download-Releases-181717?logo=github&logoColor=white&style=for-the-badge)](https://github.com/M4elstr0m/padalshik/releases/latest)

The installer checks the download, puts `padalshik` on your PATH and adds an application menu entry that opens the web UI. Uninstall with `padalshik uninstall` (Linux, macOS; `--purge` also deletes the downloaded data), or with the installer's `-Uninstall` on Windows.

![Linux](https://img.shields.io/badge/Linux-FCC624?logo=linux&logoColor=black&style=for-the-badge)
![macOS](https://img.shields.io/badge/macOS-000000?logo=apple&logoColor=white&style=for-the-badge)

```bash
curl -fsSL https://github.com/M4elstr0m/padalshik/releases/latest/download/install.sh | sh
```

Where it installs depends on who runs it:

- Plain `sh`: for you only. The program goes in `~/.local/bin`, the menu entry in `~/.local/share/applications`, and a PATH line is added to `~/.profile` (`~/.zprofile` on macOS) if needed. `sudo padalshik` will not find it, because `sudo` ignores that folder.
- With `sudo` (`curl ... | sudo sh`, or `sudo sh install.sh`): for every user. The program goes in `/usr/local/bin` and the menu entry in `/usr/local/share/applications`, and no profile is touched. `sudo padalshik` works.
- Set `PADALSHIK_PREFIX` to choose another folder. Either way the script only writes those paths, and `padalshik uninstall` removes exactly them.

![Windows](https://img.shields.io/badge/Windows-0078D4?logo=data:image/svg%2Bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0id2hpdGUiPjxwYXRoIGQ9Ik0xIDMuNWw5LjUtMS4zdjkuMUgxek0xMS43IDJsMTEuMy0xLjZ2MTAuOUgxMS43ek0xIDEyLjVoOS41djkuMUwxIDIwLjN6TTExLjcgMTIuNUgyM3YxMWwtMTEuMy0xLjZ6Ii8+PC9zdmc+&style=for-the-badge)

```powershell
irm https://github.com/M4elstr0m/padalshik/releases/latest/download/install.ps1 | iex
```

macOS gets the command only, no menu entry. The binaries are not signed: Windows SmartScreen may warn, and a binary unpacked by hand on macOS needs `xattr -d com.apple.quarantine padalshik`.

Prefer no installer? [Download the archive](https://github.com/M4elstr0m/padalshik/releases/latest) for your platform, unpack it (`tar -xzf`, `Expand-Archive` for the zip) and run the binary.

Then, on any system:

```bash
padalshik update-db
padalshik scan
```

`update-db` downloads the NVD data (about 255 MB) once, to check applications. More:

```bash
padalshik scan --help
padalshik scan --privesc
padalshik scan admin@10.0.0.5
padalshik server
padalshik server stop
padalshik upgrade
```

`scan` and `server` ask to update first when a newer release exists (once a day at most, only in a terminal). Turn it off with `--no-update-check`.

## How to build?

![just](https://img.shields.io/badge/just-F5A97F?logo=just&logoColor=black&style=for-the-badge)

```bash
just build
```

The binary is `target/release/padalshik`. Cross-platform archives for a release are built with `just dist`, see [agent/RELEASING.md](agent/RELEASING.md).
