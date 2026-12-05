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

## Applications

NVD yearly feeds, `nvd.nist.gov/feeds/json/cve/2.0/`, downloaded by `update`.
See [MATCHING.md](MATCHING.md). Language packages go to OSV (PyPI, npm, crates.io).

## Not covered yet

Distribution advisories for Red Hat, Fedora, CentOS, SUSE (matched upstream instead).
Microsoft MSRC and Apple security releases (OS matched through NVD only).
Third party `.deb` and `.rpm` repositories on supported distributions.
AppImages, hand-installed programs, Go binaries, gems, containers and their images.
