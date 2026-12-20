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
- `crates/xo-ui` — reusable egui presentation components, dark theme tokens, album/release grouping, library/search screens, track add/edit/delete controls, source references, and an ArtistGrid metadata panel.
- `crates/xo-artistgrid` — read-only ArtistGrid connector that resolves The Weeknd's tracker from the public artist directory, fetches tab metadata in the background, and intentionally discards media URLs.
- `apps/xo-android` — ARM64 Android NativeActivity host using eframe.

## Development
Install stable Rust, then run:

```sh
cargo fmt --all -- --check
cargo test --workspace --exclude xo-android
```

See `docs/ARCHITECTURE.md` for module boundaries and UI principles.

## Status
The latest ARM64 APK was successfully built from code commit `d08a563a` (Android workflow run `50642335552`) and uploaded as `XO-Android-ARM64` (5,205,569 bytes; artifact expires 2027-01-03). Rust CI passed on that code commit in run `50642335550`: formatting passed and all 29 portable-crate tests passed. No physical-device installation or playback test has been performed. Audio playback, artwork import/cropping, backup/restore, and physical-device verification remain future milestones. The ArtistGrid connector has automated fixture tests; live API behavior still needs verification from the Android app.
