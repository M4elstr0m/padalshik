# padalshik

![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white&style=for-the-badge)
![Linux](https://img.shields.io/badge/Linux-FCC624?logo=linux&logoColor=black&style=for-the-badge)
![macOS](https://img.shields.io/badge/macOS-000000?logo=apple&logoColor=white&style=for-the-badge)
![Windows](https://img.shields.io/badge/Windows-0078D4?logo=data:image/svg%2Bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0id2hpdGUiPjxwYXRoIGQ9Ik0xIDMuNWw5LjUtMS4zdjkuMUgxek0xMS43IDJsMTEuMy0xLjZ2MTAuOUgxMS43ek0xIDEyLjVoOS41djkuMUwxIDIwLjN6TTExLjcgMTIuNUgyM3YxMWwtMTEuMy0xLjZ6Ii8+PC9zdmc+&style=for-the-badge)

## What is it?

Common Vulnerability and Exposures (CVE) scanner for all your operating systems & third party apps. Linux-first.

It is read-only: it inventories a host (system packages, applications, language packages, Go modules), then lists the CVEs affecting those versions, with CISA KEV, EPSS and public exploit data. For hardening and authorized pentests.

## How to use?

[![Download](https://img.shields.io/badge/Download-Releases-181717?logo=github&logoColor=white&style=for-the-badge)](https://github.com/M4elstr0m/padalshik/releases/latest)

Download the archive for your platform from the releases page (`padalshik_VERSION_OS_ARCH`), together with `checksums.txt`.

![Linux](https://img.shields.io/badge/Linux-FCC624?logo=linux&logoColor=black&style=for-the-badge)

```bash
sha256sum -c checksums.txt --ignore-missing
tar -xzf padalshik_*_linux_*.tar.gz
cd padalshik_*_linux_*
./padalshik update-db
./padalshik scan
```

![macOS](https://img.shields.io/badge/macOS-000000?logo=apple&logoColor=white&style=for-the-badge)

```bash
shasum -a 256 -c checksums.txt --ignore-missing
tar -xzf padalshik_*_macos_*.tar.gz
cd padalshik_*_macos_*
xattr -d com.apple.quarantine padalshik
./padalshik update-db
./padalshik scan
```

![Windows](https://img.shields.io/badge/Windows-0078D4?logo=data:image/svg%2Bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0id2hpdGUiPjxwYXRoIGQ9Ik0xIDMuNWw5LjUtMS4zdjkuMUgxek0xMS43IDJsMTEuMy0xLjZ2MTAuOUgxMS43ek0xIDEyLjVoOS41djkuMUwxIDIwLjN6TTExLjcgMTIuNUgyM3YxMWwtMTEuMy0xLjZ6Ii8+PC9zdmc+&style=for-the-badge)

```powershell
Expand-Archive padalshik_*_windows_*.zip -DestinationPath .
cd padalshik_*_windows_*
.\padalshik.exe update-db
.\padalshik.exe scan
```

`update-db` downloads the NVD data (about 255 MB) once, to check applications. Then:

```bash
padalshik scan --help
padalshik scan --privesc
padalshik scan admin@10.0.0.5
padalshik server
padalshik upgrade
```

## How to build?

![just](https://img.shields.io/badge/just-F5A97F?logo=just&logoColor=black&style=for-the-badge)

```bash
just build
```

The binary is `target/release/padalshik`. Cross-platform archives for a release are built with `just dist`, see [agent/RELEASING.md](agent/RELEASING.md).
