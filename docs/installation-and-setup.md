---
title: Installation
weight: 3
---

Requires Rust 1.99 or newer. The package depends on the real `laravel-rust =0.1.0` crate with its default features disabled. No database, template engine or running application is required to render a document.

This is a private, unpublished package. Add a local dependency:

```toml
[dependencies]
spatie-laravel-feed = { path = "../laravel-feed-rust" }
```

Applications using HTTP routes also depend on `laravel-rust =0.1.0`. Keep their own framework feature selection; Cargo unifies it with this package's dependency. Keep `Cargo.lock` under version control.

The library name remains `spatie_feed`. No service provider or install command is required. Register each feed on the application's router; there are no package migrations, database models, jobs or event listeners to install. Views and stylesheets remain application-owned.

For custom templates, enable the framework's `minijinja` feature or register another native view engine. See [customization](customization.md).
