# 0009: NVD and EUVD lead, other sources complement

Status: accepted (2026-12-05, user decision). Supersedes the routing in 0003 and 0006.

## Decision

- Every system package is matched against NVD, distribution packages included.
- Distribution data (OSV, Arch tracker) marks a CVE `open` or `patched`, and adds
  CVEs it knows that NVD matching missed.
- EUVD adds its exploited list and is asked about items NVD does not know.
- Language packages stay on OSV (not distribution specific).
- Patched findings are hidden by default and counted.

## Reason

The user wants the most current sources to lead. Distribution data is needed because
of backports: on a Debian 12 image, 54 of 60 CVEs found by NVD alone were already
patched by Debian.

## Rejected

- NVD and EUVD only: mostly false positives on backporting distributions.
- Distribution data first: third party packages looked checked with no findings.
- HackerWire: `hackerwire.com` is a parked domain; `thehackerwire.com` republishes NVD.

## Limits

EUVD refuses bursts (HTTP 403). Ask slowly, at most 40 items, stop when refused.
