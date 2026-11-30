# Changelog

All notable changes to `spatie-laravel-feed` will be documented in this file.

## Unreleased

- Rename the Cargo package to `spatie-laravel-feed`, retaining the `spatie_feed` library name.
- Accept application models through `Feedable` and generic async route loaders.
- Add custom native views, per-feed response and discovery media types, grouped discovery links and opt-in XML stylesheets.
- Test native typed configuration, environment values, route groups and custom templates with `#[laravel::test]`.
- Add typed Atom, RSS and JSON Feed rendering with full HTML, stable IDs, authors, categories and enclosures.
- Add real framework responses and async GET/HEAD route registration.
- Require caller-supplied update metadata for empty Atom feeds instead of emitting invalid documents.
- Require Rust 1.99 and keep the crate unpublished.
