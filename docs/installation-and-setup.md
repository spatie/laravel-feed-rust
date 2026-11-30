---
title: Installation
weight: 3
---

Requires Rust 1.99 or newer. The package depends on the real `laravel-rust =0.1.0` crate with its default features disabled. No database, template engine or running application is required to render a document.

This is a private, unpublished package. Add a local dependency:

```toml
[dependencies]
spatie-feed = { path = "../laravel-feed-rust" }
```

Applications using HTTP routes also depend on `laravel-rust =0.1.0`. Keep their own framework feature selection; Cargo unifies it with this package's dependency. Keep `Cargo.lock` under version control.
