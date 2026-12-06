# CVE sources

| Source | Use | Code |
|---|---|---|
| `api.osv.dev/v1/querybatch`, `/vulns/{id}` | matching, CVSS, fixed version | `src/intel/osv.rs` |
| `security.archlinux.org/issues/all.json` | Arch matching | `src/intel/arch.rs` |
| CISA KEV JSON feed | known exploited flag | `src/intel/enrich.rs` |
| `api.first.org/data/v1/epss` | EPSS probability | `src/intel/enrich.rs` |

## Facts learned

- Debian, Ubuntu and Alpine: query source package name and source version.
- Rocky Linux: query the SOURCE name. Binary names return only part of the advisories.
- AlmaLinux: query the BINARY name. Its records list binary packages.
- `querybatch` returns only ids and paginates per query (`next_page_token`).
- Advisory records (RLSA, ALSA, DSA) list CVEs in `upstream`.
- Distribution records often lack CVSS. The `CVE-...` record usually has it.
- openSUSE returned nothing for a binary package name. Not supported yet.
- Red Hat ecosystems are keyed by CPE and repository. Not supported yet.

## Privacy

A scan sends package names and versions to OSV, and CVE ids to OSV and FIRST.
The Arch tracker and KEV are plain downloads. Nothing about users or services leaves
the host.

## Primary

- NVD product list `feeds/json/cpe/2.0/nvdcpe-2.0.tar.gz` (86 MB), by `update`.
- NVD yearly feeds, downloaded by `update`. See [MATCHING.md](MATCHING.md).
- EUVD `euvdservices.enisa.europa.eu/api/`: `kev/dump`, `search?product=`.

Distribution sources above only complement NVD (ADR 0009). Language packages
(PyPI, npm, crates.io, Go): OSV. Go modules are read from binaries' own
embedded build info, Go 1.18+'s inline string format (the same bytes in
ELF, PE and Mach-O alike, just at different file offsets): `readelf -x
.go.buildinfo` on Linux (local and remote); a direct magic-byte scan of the
whole file on Windows and macOS, local scans only (no remote-safe raw byte
read over WinRM/SSH's text channel yet, agent/QUESTIONS.md).

## Exploits and dates

`pocindex.io` for public exploit links (see ADR 0012). Dates come with NVD,
OSV and distribution records.

## Not covered

Microsoft MSRC and Apple security releases. Distribution data for Red Hat, Fedora,
SUSE, NixOS. AppImages, hand-installed programs, gems. Go binaries on a
remote Windows or macOS host (`--host`), local scans on either are covered.
