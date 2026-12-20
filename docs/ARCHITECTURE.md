# XO architecture

## Dependency direction

`xo-ui` -> `xo-core` (track and release-kind domain types)
`xo-data` -> `xo-core`
`xo-artistgrid` -> ArtistGrid public metadata API
`apps/xo-android` -> `xo-ui`, `xo-data`, `xo-artistgrid`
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

## Current persistence boundary

- `xo-core` owns the track and source domain models and validates required metadata. Tracks may optionally carry a release title to group tracks into albums/releases without forcing standalone singles into an album.
- `xo-data` owns SQLite schema creation and persistence. Schema version 3 adds a generic external metadata cache after the version-2 release-title migration. It supports a quick integrity check, track upsert, stable catalogue listing, newest-first listing, ID lookup, title/artist search, source upsert/listing/deletion, cascading track deletion, and metadata snapshot caching.
- The UI supports adding and editing track title, artist, optional album/release title, release kind, and an optional artwork reference URI. Library browsing includes artist-scoped album/release groups and a separate Singles group. The URI is stored as metadata only; artwork import and rendering are not implemented yet.
- The Library includes a per-track source-reference manager. It stores provider, HTTPS URL, attribution, and rights basis; users can remove individual references without deleting the track. New references default to `Unverified — review rights` so the UI never assumes a link is authorized.
- Track deletion requires an explicit confirmation. The Android host persists add, edit, and delete operations through `xo-data`.
- The Library view remains alphabetical; the Listen Now recent section uses a separate newest-first query.
- Search input is parameterized and SQL wildcard characters are escaped. Results are ordered consistently and capped to a bounded result count.
- Source records are references only. The database layer does not download, cache, or mirror audio.
- `xo-artistgrid` resolves The Weeknd's tracker through ArtistGrid's published artist directory and reads tracker JSON through the public tracker API. It extracts tab labels and descriptive track metadata only; media URLs are discarded before data reaches the UI or SQLite cache.
- Android starts ArtistGrid requests on a background thread and displays the last cached metadata snapshot while offline. The integration does not add audio playback or media download behavior.

## Build verification

- Linux CI runs formatting and tests for portable crates. On code commit `d08a563a`, formatting passed and portable-crate tests passed (including ArtistGrid fixture tests and metadata-cache round trips) (workflow run `50642335550`). The Android host is excluded from Linux tests because its windowing dependency is platform-specific.
- Android native compilation is a separate validation target. The ARM64 APK built successfully from code commit `d08a563a` and was uploaded as `XO-Android-ARM64` in workflow run `50642335552` (5,205,569 bytes). A successful package build does not mean the APK has been installed or tested on a physical device.
