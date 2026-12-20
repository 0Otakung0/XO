# XO Android host

Reserved for Android lifecycle, permissions, packaging, and native entry point.

The Rust workspace currently contains:
- xo-core: domain models and source validation.
- xo-data: SQLite persistence.
- xo-ui: reusable egui presentation components.

Next milestone: add the Gradle project, Android manifest, Rust Android target configuration, and Activity/native entry point. Keep platform lifecycle in this layer; domain and design-system logic remain in the shared crates.
