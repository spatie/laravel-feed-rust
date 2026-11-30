---
title: Introduction
weight: 1
---

Generate Atom, RSS and JSON feeds from typed entries. Render a string for storage or return a framework HTTP response. Register an async loader to fetch fresh entries for each request.

The application selects entries, prepares HTML and chooses their order. The package handles serialization, URL resolution, timestamps and response content types. It never strips markup, adds tracking parameters, sanitizes HTML or caches entries.

Use `Feedable` to convert application models, select a native view per feed, or render discovery links for several feeds. [Customization](customization.md) covers these options and typed configuration.

Continue with [installation](installation-and-setup.md), [usage](usage.md) and [HTTP integration](http.md).
