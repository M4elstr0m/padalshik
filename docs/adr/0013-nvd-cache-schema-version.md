# 0013: Version the local NVD cache

Status: accepted (2026-12-05). Found while re-testing the Windows 11 scan.

## Decision

`update` writes a `schema-version` file. `scan` checks it before reading
`cves.tsv`/`products-*.tsv` and fails with a "run `cve-finder update`" style
error on a mismatch, the same path already used for a missing cache.

## Reason

`details.rs` reads a fixed number of tab-separated fields. Adding the
`published` column (ADR 0012) made an old five-field file fail that
destructuring on every line, silently dropping CVSS, vector, weaknesses and
date for every finding while still reporting them as checked. No error, no
warning: the report looked complete with nulled-out fields. Found by
comparing CVE-2025-59287 (`CVSS:3.1`, scored 9.8 in the cache file) against
its finding in a scan (`cvss: null`) run against a cache from before that
column was added.

## Rejected

- A column count check without a version: brittle, and gives no name to the
  mismatch in a warning.
- Auto-migrating the file: more code for a cache that is one `update` away
  from correct, and masks the same bug happening again under a new format.
