# 0006: Check non-distribution software against a local NVD copy

Status: accepted (2026-12-05, local copy chosen by the user)

## Decision

- Every inventory item must be checked or listed as NOT checked.
- `update` downloads the NVD yearly feeds and keeps a compact index in the cache.
- Distribution packages use distribution advisories. Applications use NVD.
  Arch packages use both, because Arch ships upstream versions.
- Language packages (PyPI, npm, crates.io) use OSV.
- NVD `configurations` are used first, else the vendor `affected` data.

## Reason

- No distribution tracker covers AUR, Windows or macOS applications.
- A local copy is fast and does not send the application list anywhere.
- Most recent records have no NVD configurations. Ignoring `affected` would miss them.

## Rejected

- NVD API per application: 5 requests per 30 seconds without a key.
- NVD for Debian-like distributions: backported fixes become false positives.
- Dropping uncertain matches: hides real risks. They are labelled instead.

## Consequences

- About 255 MB to download and 205 MB on disk.
- Names are mapped to products by heuristics. See [MATCHING](../../agent/MATCHING.md).
