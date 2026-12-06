# 0017: A local web UI behind `cve-finder server`

Status: accepted (2026-12-06, user request). Adds a surface to the "CLI only"
rule; does not change the CLI's own output.

## Decision

- `cve-finder server [--port N]` serves a web UI: a searchable findings table
  with links to NVD, OSV and pocindex, a scan launcher with live progress, and
  the coverage gaps the CLI hides by default.
- It listens on loopback only. There is no `--bind`.
- Every API call needs a random per-run token, printed in the startup URL
  after a `#` so it never reaches logs or a `Referer`. Requests whose `Host`
  is not loopback are refused (DNS rebinding).
- The UI is React and Tailwind, built once with esbuild and the Tailwind CLI
  into `web/dist`, committed, and embedded with `include_bytes!`. `cargo
  build` needs no Node. Rebuild with `cd web && npm ci && npm run build`.
- HTTP is `tiny_http` (blocking, a few small dependencies), four worker
  threads. Scans run on one background thread and reuse `Progress`.
- Scans from the UI are local or over ssh. WinRM asks for a password on the
  terminal, so it stays CLI only.

## Reason

- A table of thousands of findings is easier to search and filter in a browser
  than in a terminal, and the user asked for it.
- The data is sensitive (every unpatched CVE on a host), and any local user or
  web page could otherwise read it or start scans on a fixed local port.

## Rejected

- `axum` or `hyper`: pulls the full async stack for a handful of routes.
- A hand written HTTP server: a bug there is a security bug.
- Assets from a CDN: needs the network and trusts a third party with a page
  that can start scans. Assets read from disk: needs an install location.
- Node in `build.rs`: every contributor and CI job would need Node.

## Consequences

- The binary grows by the bundle (about 200 KB) and `tiny_http`.
- `web/dist` is generated output kept in git, like `Cargo.lock`.
- The last report is memory only (user decision): a restart loses it.
- Another local user on a shared host can still reach the port, but not the
  data without the token.
