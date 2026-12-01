---
title: Installation
weight: 3
---

- Requires Rust 1.99 or newer and `laravel-rust =0.1.0` with its default features disabled.
- Rendering built-in formats needs no database, template engine or running application.
- The package is not published to crates.io. Add the Git dependency:

```toml
[dependencies]
spatie-laravel-feed = { git = "https://github.com/spatie/laravel-feed-rust" }
```

- Applications using HTTP routes also depend on `laravel-rust =0.1.0`. Cargo unifies the application's framework features with this package's dependency.
- Keep `Cargo.lock` under version control. Use `rev` to pin a reviewed commit. For local development, use `path = "../laravel-feed-rust"`.
- Import the library as `spatie_feed`. Register each feed on the application's router; no install command or package-owned service provider is required.
- Use package-tools to group feed defaults and routes in an application-owned provider. See the runnable [setup example](customization.md#use-typed-configuration).
- Views and stylesheets remain application-owned. Enable the framework's `minijinja` feature or register another native view engine for custom templates.
