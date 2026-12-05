# cve-finder

Non-interactive CLI that inventories a host and lists the CVEs affecting it.

## Dev

```bash
git config core.hooksPath .githooks
```

```bash
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Build

```bash
cargo build --release
```

```bash
cargo run --release -- update
```

```bash
cargo run --release -- scan --host winrm://user@windows-host
```

```bash
cargo run --release -- scan --help
```
