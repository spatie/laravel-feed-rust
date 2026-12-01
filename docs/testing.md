---
title: Testing
weight: 7
---

Create integration applications with `Application::configure().for_testing(env!("CARGO_MANIFEST_DIR"))`. It supplies isolated test defaults, including an application key and in-memory sessions and cache. Add scenario settings with `with_env` or `with_envs`, not `replace_env`, which discards those defaults.

- Run these checks from the package directory. Clippy includes the `pedantic` lint group:

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
cargo doc --locked --no-deps --all-features
cargo package --locked
```

- Set `RUSTFLAGS` and `RUSTDOCFLAGS` to `-D warnings` to deny compiler and documentation warnings, as CI does.
- README.md and all Markdown pages in docs/ participate in rustdoc tests. Setup lines prefixed with `# ` execute but remain hidden in rustdoc. Assertions check the examples' results.
- Check the minimum supported Rust version:

```sh
rustup toolchain install 1.99.0 --profile minimal
cargo +1.99.0 test --locked --all-targets --all-features
cargo +1.99.0 test --locked --doc --all-features
```

- Check security advisories:

```sh
cargo install cargo-audit --locked
cargo audit
```

- CI runs stable checks on Linux, macOS and Windows, with MSRV and audit checks on Linux. Audits require the RustSec advisory database.
- Rendering tests parse XML independently and JSON with `serde_json`. They check IDs, offsets, HTML, escaped attributes, enclosures and ordering.
- HTTP tests run a real framework application on an ephemeral loopback socket. They exercise GET, HEAD, fresh loaders, errors and unsupported routes.
- Customization tests use `#[laravel::test(app = create)]`. They cover package-tools defaults and routes, application overrides, model conversion, native MiniJinja views and discovery markup.
- All tests use synthetic entries without production services or a database.
