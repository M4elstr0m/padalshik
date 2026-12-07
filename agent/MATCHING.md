# Upstream matching

Code: `src/intel/nvd/`.

## Pipeline

1. `names.rs`: package name to candidate product names, plus aliases.
2. `vendor.rs`: pick the vendor. The hint is the homepage (pacman) or publisher (Windows).
   A homepage match never hands a product to a package when another installed
   package already names that product directly (`poppler` / `poppler-data`
   share one upstream site; only `poppler` may claim `poppler`'s CVEs).
3. `version.rs`: strip epoch, package release and VCS suffixes, then compare.
4. `matching.rs`: apply ranges. Ranged data beats rangeless data for the same CVE.

## Identification, type, applicability

See ADR 0011. Code: `identity.rs`, `classify.rs`, `applicability.rs`,
`coverage.rs`. After changing a rule-out, read every ruled out finding by hand
(`--show-ruled-out`).

## Platforms and vendor text

- `platform.rs` picks the database file (ADR 0008).
- `prose.rs` reads "prior to X", "X and earlier" and `Linux(R595)` branches.
- NVIDIA lists driver lines (GeForce, RTX, Tesla): mapped to `gpu_display_driver`.
- Pacman package bases are extra candidate names.
- A date shaped limit against a normal version is flagged `all-ver?`.

## MATCH column

| Value | Meaning |
|---|---|
| `advisory` | distribution, GHSA or OSV advisory |
| `vendor` | product and vendor corroborated |
| `name?` | product name only, may be an unrelated product |
| `all-ver?` | the record gives no usable version bounds |

The last two are hidden by default. The header counts them, including KEV ones.
`--show-uncertain` lists them.

## Stale distribution advisories

A distribution advisory with no fixed version (Arch AVG-2765 on openssl 4.x)
is ruled out when NVD, matched with a corroborated vendor, bounds every range
for that CVE with a fix version (`before X`) the installed version has passed.
`through X` and exact versions never clear anything: they record what was
reported, often while unfixed. The reason is shown with `--show-ruled-out`.

## Known false positives and misses

- Same name, different product: `gd` (Perl module), `gpm`.
- Old rangeless records against new versions.
- Software bundled inside an application (Electron, static libraries) is not seen.
- A name absent from NVD is listed as NOT checked, even if it has no CVE at all.
- `defaultStatus: affected` with only `unaffected` ranges is ignored.
- Windows builds match entries whose upper bound shares the build number.

## Adding an alias

Add `(package, product, vendor)` to `ALIASES` in `names.rs`.
