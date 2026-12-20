# XO architecture

## Dependency direction

`xo-ui` -> `xo-core` (view models only in later stages)
`xo-data` -> `xo-core`
The domain crate must not depend on UI, database, network, or platform code.

## UI customization

- Keep palette, spacing, typography, and reusable surfaces in a dedicated theme module.
- Keep screens separate from reusable components.
- Keep navigation state out of domain entities.
- Avoid hard-coding provider-specific behavior into screens.

## Android plan

1. Add an Android shell and application lifecycle integration.
2. Connect the Rust UI to Android input, window, and back navigation.
3. Add media playback only through lawful provider playback APIs or user-owned local files.
4. Add import/search adapters for official and authorized sources.
5. Add accessibility, responsive layouts, and performance tests.

## Data integrity

Every source record carries a provider, URL, and rights basis. XO stores references and metadata; it does not mirror restricted media.
