# 0023: A ranked privilege escalation list, and CLI conventions

Status: accepted (2026-12-09, user request).

## Decision

- `scan --privesc` prints only CVE ids, one per line, best first (`--limit`
  applies, `--verbose` adds package and signals, tab separated). Kept: not
  uncertain, not patched, not ruled out, and either classified `priv esc`
  or scored local (`AV:L`), low privileges (`PR:L`), no user action
  (`UI:N`), high confidentiality or integrity impact.
- Order: CISA KEV, public exploit (more stars first), EPSS, exposure of the
  package (network, running, idle), CVSS, then id. It is a list for the
  defender to fix in the order an attacker would reach for them.
- Conventions taken from nmap, sherlock and holehe: the target is an
  argument (`scan user@host`; `--host` stays, hidden), `-o FILE` for the
  report (no color codes), `-q` without the animation, `-v -j -l` short
  flags, `--no-color` next to `--color` and `NO_COLOR`, examples and exit
  codes in `scan --help`.

## Rejected

- A `privesc` subcommand: it would repeat every scan flag.
- `-oN/-oX/-oG` style output flags: `--json`, `--csv` and `-o` compose.
- Short `-p`, `-T`, `-s...`: nothing here maps to ports, timing or scan
  types, so copying them would only mislead.
