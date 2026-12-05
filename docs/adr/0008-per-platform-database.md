# 0008: One database file per platform

Status: accepted (2026-12-05)

## Decision

NVD entries are stored in `products-any`, `-linux`, `-windows` and `-macos` files.
A scan loads `any` and the target's file. The platform comes from the CPE target
field, `AND` operating system conditions, or the vendor `platforms` field.

## Reason

One CVE often has different affected versions per system (NVIDIA drivers).
Mixing them reports Windows ranges against Linux hosts.

## Rejected

- Three full copies: triples disk use.
- One file filtered at scan time: works, but the user asked for the split.
