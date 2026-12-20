# XO

A personal, Android-first music archive for cataloguing The Weeknd-related releases and authorized media sources.

## Product direction

- Apple Music-inspired dark interface: calm typography, generous artwork space, subtle surfaces.
- Rust-first architecture with a UI layer separated from domain and persistence.
- Personal library for official releases, artist-authorized demos/previews, live performances, remixes, interviews, and other lawfully accessible material.
- Source records store attribution and links; XO does not bypass access controls, download restricted files, or index unauthorized leaks.

## Workspace

- `crates/xo-core`: domain models and source-policy validation.
- `crates/xo-data`: SQLite schema and persistence boundary.
- `crates/xo-ui`: reusable egui presentation components.
- `apps/xo-android`: Android application shell (next implementation stage).

## Development

Install a stable Rust toolchain, then run:

```sh
cargo test --workspace
cargo fmt --all -- --check
```

## Source policy

Only add sources that are official, artist-authorized, public-domain, Creative Commons-compatible, or otherwise lawfully accessible with permission. A URL is metadata, not a copy of the media. Respect each provider's terms and attribution requirements.

## Status

Foundation scaffold. Android packaging, playback integration, and the full library workflow are not implemented yet.
