---
title: Installation
weight: 3
---

- Requires Rust 1.99 or newer and `laravel-rust >=0.1.0, <1.0` with its default features disabled.
- Rendering built-in formats needs no database, template engine or running application.
- Install version 0.1.5 from crates.io:

```toml
[dependencies]
spatie-laravel-feed = "0.1.5"
```

- Applications using HTTP routes also depend on `laravel-rust >=0.1.0, <1.0`. Cargo unifies the application's framework features with this package's dependency.
- Keep `Cargo.lock` under version control. For local development, use `path = "../laravel-feed-rust"`.
- Import the library as `spatie_feed`. Register each feed on the application's router; no install command or package-owned service provider is required.
- Use `spatie-laravel-package-tools >=0.1.10, <1.0` on Laravel Rust 0.3 or later to group feed defaults and routes in an application-owned provider. Package Tools is optional for applications using Feed. See the runnable [setup example](customization.md#use-typed-configuration).
- Views and stylesheets remain application-owned. Enable the framework's `minijinja` feature or register another native view engine for custom templates.
