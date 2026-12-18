# Changelog

All notable changes to `spatie-laravel-feed` will be documented in this file.

## 0.1.5 - Unreleased

- Require Laravel Rust >=0.3.0, <1.0 and Package Tools >=0.1.10, <1.0 for the configuration example and tests. Keep the runtime's existing Laravel Rust requirement; Package Tools remains a development dependency.
- Use `Package::<Feed>::new(...)` in the guide and tests so nested package providers have distinct identities. There is still no package-owned service provider or public provider return type to change.
- Test Laravel Rust 0.3, 0.4 and latest without older Package Tools pins.

## 0.1.4 - 2026-12-07

- Require serde_json 1.0.157 or later to address RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## 0.1.3 - Unreleased

- Allow Laravel Rust and package-tools releases below 1.0 while retaining the existing minimum versions.
- Add lowest/latest Laravel Rust compatibility checks and refresh the yanked pin-project-lite lockfile dependency.

## Unreleased

## 0.1.2 - 2026-12-01

- Preserve isolated framework defaults in HTTP tests and executable guides with `for_testing` and additive environment overrides.

## 0.1.1 - 2026-12-01

- Document and test application-owned named feed handlers with native `route!` URL generation.
- Show native head discovery for Atom, RSS and JSON feeds, including spatie.be examples. Keep standalone HTML discovery helpers unchanged.
- Use the registry package-tools dependency in the configuration guide.

## 0.1.0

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
