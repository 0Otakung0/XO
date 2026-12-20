# XO

A personal, Android-first music archive for organizing The Weeknd-related music and authorized media sources.

## Product direction
- Apple Music-inspired dark UI with artwork-led layouts and restrained premium styling.
- Rust-first, modular architecture with presentation separated from domain and persistence.
- Personal catalogue for official releases, authorized demos/previews, live performances, remixes, interviews, and licensed archive material.
- Source metadata keeps attribution and original links; XO does not bypass access controls or retrieve unauthorized files.

## Workspace
- `crates/xo-core` — domain models and source-policy validation.
- `crates/xo-data` — SQLite persistence boundary with track/source writes and cascade deletion.
- `crates/xo-ui` — reusable egui presentation components and theme tokens.
- `apps/xo-android` — ARM64 Android NativeActivity host using eframe.

## Development
Install stable Rust, then run:

```sh
cargo fmt --all -- --check
cargo test --workspace
```

See `docs/ARCHITECTURE.md` for module boundaries and UI principles.

## Status
The shared Rust workspace and Android host entry point are implemented. Linux CI validates formatting and workspace tests. Android SDK/NDK packaging, APK creation, device testing, media playback, artwork management, and full library workflows remain future milestones.
