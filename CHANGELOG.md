# Changelog

All notable changes to `spatie-laravel-feed` will be documented in this file.

## Unreleased

- Consolidate entry and model conversion in `Feed::items`; replace calls to `feedables` with `items`. Empty collections now need an explicit item type.
- Add fluent feed description, language and format setters, and entry categories, enclosure and image setters.
- Split public types by topic, share timestamp selection, borrow absolute URLs and avoid intermediate XML formatting allocations.
- Enforce pedantic Clippy and test package-tools configuration defaults, application overrides and route registration.
- Rewrite guides as task lists with executable examples.
- Rename the Cargo package to `spatie-laravel-feed`, retaining the `spatie_feed` library name.
- Accept application models through `Feedable` and generic async route loaders.
- Add custom native views, per-feed response and discovery media types, grouped discovery links and opt-in XML stylesheets.
- Test native typed configuration, environment values, route groups and custom templates with `#[laravel::test]`.
- Add typed Atom, RSS and JSON Feed rendering with full HTML, stable IDs, authors, categories and enclosures.
- Add real framework responses and async GET/HEAD route registration.
- Require caller-supplied update metadata for empty Atom feeds instead of emitting invalid documents.
- Require Rust 1.99 and keep the crate unpublished.
