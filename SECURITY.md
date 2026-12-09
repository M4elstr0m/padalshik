# Security policy

## Reporting a vulnerability in padalshik

Please do not open a public issue. Use GitHub's private reporting: the
Security tab of this repository, then "Report a vulnerability".

Include the version (`padalshik --version`), your system, and the steps to
reproduce. Expect an answer within a week. A fix ships in a new release and
the report is credited, if you want.

Only the latest release is supported.

## What counts

- The local web UI (`padalshik server`): token or `Host` check bypass,
  reading a report without the token, starting a scan to an unintended target.
- `padalshik upgrade` and the installers: installing something that did not
  pass the checksum check, or writing outside the install directory.
- Remote scans (`--host`): command injection through the target string, or
  any write to the scanned host.
- Memory safety or parsing flaws on hostile input (an inventory file, a Go
  binary, a vendor record).

## What does not

- A wrong, missing or extra CVE in a scan. Open a normal issue with the
  package, its version and the CVE: matching is heuristic (see the README).
- Findings in software that padalshik reports on.

## Using it

Educational Purposes Only. Scan only systems you own or are authorized to
audit.
