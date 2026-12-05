# 0010: Exposure from running processes, history in the local cache

Status: accepted (2026-12-05)

## Decision

- Exposure: executable mappings in `/proc/*/maps` and listeners from `ss`, mapped to
  packages. Values: network, running, idle, unknown.
- Reach comes from the CVSS vector.
- Each scan stores `CVE, package` pairs per host in `cache/history/`, on the user's
  machine only. Absent pairs are marked new next time.

## Reason

"Does it affect me" needs the host's state. Everything used is read-only.

## Rejected

- Probing ports from outside: offensive, and the tool is read-only.
- History on the target: writes there.

## Limits

Linux only. Without root, only the user's processes are seen. "network" means a
listening process loaded the package, not that the vulnerable code is reachable.
