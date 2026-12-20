# XO

A personal, Android-first music archive for organizing The Weeknd-related music and authorized media sources.

## Product direction
- Apple Music-inspired dark UI with artwork-led layouts and restrained premium styling.
- Rust-first, modular architecture with presentation separated from domain and persistence.
- Personal catalogue for official releases, authorized demos/previews, live performances, remixes, interviews, and licensed archive material.
- Source metadata keeps attribution and original links; XO does not bypass access controls or retrieve unauthorized files.

## Workspace
- `crates/xo-core` — domain models, optional album/release grouping metadata, and source-policy validation, including an explicit unverified-rights state.
- `crates/xo-data` — SQLite persistence with a version-2 migration for optional release titles, track/source writes, catalogue listing, newest-first listing, ID lookup, title/artist search, independent source deletion, and round-trip support for unverified rights metadata.
- `crates/xo-ui` — reusable egui presentation components, dark theme tokens, album/release grouping, library/search screens, track add/edit/delete controls, and a per-track source-reference manager.
- `apps/xo-android` — ARM64 Android NativeActivity host using eframe.

## Development
Install stable Rust, then run:

```sh
cargo fmt --all -- --check
cargo test --workspace --exclude xo-android
```

See `docs/ARCHITECTURE.md` for module boundaries and UI principles.

## Status
An ARM64 APK artifact was successfully built and uploaded for commit `e45b39d` (workflow run 50640474046, artifact `XO-Android-ARM64`, approximately 5.2 MB). Rust formatting and portable-crate tests passed for that build. The current branch now includes album/release grouping and a version-2 database migration; the new changes are undergoing CI and Android build verification. No physical-device installation test has been performed. Audio playback, artwork import/cropping, and backup/restore remain future milestones.
