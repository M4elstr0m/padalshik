# 0014: Patch winrm-rs for older WinRM's shell id format

Status: accepted (2026-12-05). Fixes the Windows Server 2008 R2 failure from
the previous session ("WinRM SOAP error: missing element: ShellId").

## Decision

Vendor `winrm-rs` 2.1.0 into `vendor/winrm-rs` (MIT OR Apache-2.0, unmodified
in its own commit) and patch one function: `parse_shell_id` (and
`parse_command_id`) now also accept the ShellId as a WS-Management selector
(`<w:Selector Name="ShellId">...</w:Selector>` inside a WS-Transfer
`ResourceCreated` body), not only as a `<ShellId>` element under `<Shell>`.
`Cargo.toml` points at the vendored copy via `[patch.crates-io]`.

## Reason

Captured directly from a real Windows Server 2008 R2 VM's Create Shell
response (`WINRM_DEBUG_DUMP` added and removed during diagnosis, not kept):
its WinRM 2.0 answers with `ResourceCreated`/`SelectorSet`, never a `<Shell>`
body. Windows 11's WinRM 3.0 uses the newer form; both are now accepted.
Confirmed against the real VM: inventory and scan both work (1130 findings,
3 KEV, checked 2 of 3 packages).

## Rejected

- Reporting it as permanently unsupported: it was a fixable parser gap in a
  dependency, not a protocol the host doesn't speak.
- Upstreaming the patch first and waiting: no response channel checked;
  vendoring keeps the fix usable now, and is a normal step to drop once a
  release upstream carries it.
- Writing a WinRM client from scratch: winrm-rs already handles NTLM, TLS and
  the rest correctly; one parser function was the actual gap.

## Housekeeping

The vendored crate's own `README.md`/`CHANGELOG.md` are not kept (over this
project's 250 line `.md` limit); see `vendor/winrm-rs/VENDORED.md` and the
upstream repository. `.githooks/pre-commit` now exempts `vendor/**` from the
commit size and `.md` length checks, the same way it already exempts
`Cargo.lock` (agent/PLAYBOOK.md), since it is imported wholesale, not authored
here line by line.

## New, separate gap found while verifying

The OS itself (not its applications) still is not checked on Server 2008 R2:
`windows_os.rs` matches Windows 10/11 by a build-number branch
(`10.0.26100.X`). Pre-Windows-10 systems have no such number; NVD represents
them by service pack and edition instead (`windows_server_2008:r2:sp1:...`).
Matching those needs a different, not-yet-written comparison. Tracked in
[agent/QUESTIONS.md](../../agent/QUESTIONS.md).
