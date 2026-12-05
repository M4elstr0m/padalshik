# 0011: Every item gets a status; unusable CVEs are ruled out with a reason

Status: accepted (2026-12-05). The user wants all items checked, and unusable CVEs told apart.

## Item status

- identified: a product or advisory matches, CVEs were evaluated.
- searched, no record anywhere: NVD records, NVD product list, distribution data,
  PyPI. This is not proof of safety and is never called safe.
- could not be checked: no database, or a version that cannot be compared.

Identification uses names, aliases, package bases and project homepages from the
NVD product list.

## Applicability

A CVE is ruled out only when its text limits the whole flaw to something the host
lacks (another operating system, musl). The reason is shown. It stays listable.
Other stated conditions are marked `if`, not judged.

## Flaw type

From description phrases, then CWE, then reach. `unknown` when none applies.

## Rejected

- Guessing that a condition does not hold: a wrong rule-out hides a real risk.
- Loose "mentions Windows" matching: it wrongly ruled out a cross-platform flaw.

## Limits

Text heuristics. Ambiguous vendors now give uncertain matches instead of "unchecked".
