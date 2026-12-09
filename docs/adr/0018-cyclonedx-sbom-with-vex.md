# 0018: A CycloneDX SBOM with a VEX state per finding

Status: accepted (2026-12-06, user request).

## Decision

- `scan --sbom FILE` writes CycloneDX 1.6 JSON: every installed package is a
  component, every finding a `vulnerabilities` entry.
- `bom-ref` is `source_name@version`, the same key `Finding::package` and
  `installed` carry, so `affects` always resolves even where the display
  name differs (Debian).
- The VEX `analysis.state` comes from data already on hand: ruled out is
  `not_affected`, distribution patched is `resolved`, name-only or rangeless
  is `in_triage`, everything else `exploitable`. A fix existing upstream does
  not change whether this installation is vulnerable.
- Built as a plain `serde_json::Value`. `metadata.timestamp` and
  `serialNumber` are optional in the spec and left out.

## Reason

CycloneDX carries SBOM and VEX in one document and is the format most
vulnerability platforms import. SPDX has weaker VEX support.

## Rejected

- A CycloneDX crate: a dependency for a few dozen lines of JSON.
- Hand rolled dates and UUIDs just to fill optional fields.

## Consequences

- The file is written locally and never touches the audited host.
- It reflects the active filters, like `--json`.
