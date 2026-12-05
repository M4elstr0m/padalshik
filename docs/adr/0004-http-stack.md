# 0004: Blocking HTTP with ureq and rustls

Status: accepted (2026-12-05)

## Decision

`ureq` 3 with its default rustls stack and bundled web roots. Parallelism through
a small pool of scoped threads.

## Reason

- No async runtime for a short-lived CLI.
- No system OpenSSL, so static builds are possible and old hosts work.

## Rejected

- `reqwest` and `tokio`: more code and compile time for no gain here.
- `native-tls`: depends on the host's TLS library and certificate store.
- `ring` as the provider: deprecated by rustls, fails `clippy -D warnings`.

## Limits

- Corporate proxies with a private root CA are not trusted.
- The default crypto provider (`aws-lc-rs`) needs a C toolchain per target.
