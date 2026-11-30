---
title: Testing
weight: 7
---

Run these checks from the package directory:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo doc --locked --no-deps --all-features
cargo package --locked
```

Set `RUSTDOCFLAGS` to `-D warnings` when running the documentation commands. In POSIX shells, prefix each command with `RUSTDOCFLAGS='-D warnings'`. In PowerShell, first run `$env:RUSTDOCFLAGS = '-D warnings'`.

README.md and all Markdown pages in docs/ participate in rustdoc tests. Setup lines prefixed with `# ` compile and execute but are hidden in rendered rustdoc. Assertions check the examples' results.

Check the minimum supported Rust version:

```sh
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --all-targets --all-features
cargo +1.99.0 test --locked --doc --all-features
```

Check security advisories:

```sh
cargo install cargo-audit --locked
cargo audit
```

CI runs stable checks on Linux, macOS and Windows, and the MSRV and audit checks on Linux. An audit requires access to the RustSec advisory database.

Rendering tests parse XML with an independent parser and JSON with `serde_json`, checking IDs, offsets, full HTML, escaped attributes, enclosure metadata and ordering. HTTP tests build the real framework application, bind an ephemeral loopback socket, and request all three blog routes plus RSS and JSON. Additional requests check fresh loaders, error propagation, HEAD, 404 and unsupported methods. Tests use synthetic posts and never access production or a database.

Customization tests use `#[laravel::test(app = create)]` and the native HTTP test client. They cover environment-backed typed config, prefixed routes, application model conversion, native MiniJinja templates, custom response media types, missing-view failures and discovery markup in a native view. No queue or event fakes are needed because this package dispatches neither jobs nor events.
