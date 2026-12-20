# XO

A personal, Android-first music archive for organizing The Weeknd-related music and authorized media sources.

## Product direction
- Apple Music-inspired dark UI with artwork-led layouts and restrained premium styling.
- Rust-first, modular architecture with presentation separated from domain and persistence.
- Personal catalogue for official releases, authorized demos/previews, live performances, remixes, interviews, and licensed archive material.
- Source metadata keeps attribution and original links; XO does not bypass access controls or retrieve unauthorized files.

## Workspace
- crates/xo-core — domain models and source-policy validation.
- crates/xo-data — SQLite persistence boundary.
- crates/xo-ui — reusable egui presentation components.
- apps/xo-android — Android host and packaging (next milestone).

## Development
Install stable Rust, then run cargo test --workspace and cargo fmt --all -- --check.

See docs/ARCHITECTURE.md for module boundaries and UI principles.

## Status
Initial Rust foundation. Android packaging, playback, artwork management, and full library workflows are planned next.
