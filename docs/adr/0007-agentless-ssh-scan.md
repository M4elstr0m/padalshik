# 0007: Scan remote hosts over ssh without writing there

Status: accepted (2026-12-05). The user requires the CVE data to stay on their machine.

## Decision

`--host USER@HOST` runs read-only commands through the system `ssh` client
(`cat`, `ls`, `test`, `find`, package queries). Parsing and matching happen locally.

## Reason

- Nothing is copied to or written on the target.
- The user's ssh configuration, keys and jump hosts work unchanged.
- The same collectors serve local and remote hosts through `Host`.

## Rejected

- Copying the binary or database to the target: writes there.
- An embedded ssh library: reimplements configuration and key handling.
- One large remote shell script: breaks on Windows targets, harder to test.

## Consequences

- About 50 ssh commands per scan. Connections are shared when `XDG_RUNTIME_DIR`
  exists. Without it, each command connects again and may prompt for a password.
- Language packages are not inventoried on remote Windows hosts.
- Running the binary on the target and `inventory --json` stay available.
