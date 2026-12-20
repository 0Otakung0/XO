//! SQLite persistence boundary for XO.

use rusqlite::{params, Connection, Result as SqliteResult};
use std::{path::Path, time::Duration};
use thiserror::Error;
use xo_core::{MediaSource, ReleaseKind, SourceLicense, SourceValidationError, Track};

/// An open connection to the user's local XO archive.
pub type Database = Connection;

const SCHEMA_VERSION: i32 = 3;

const SCHEMA: &str = r#"
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS tracks (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    artist TEXT NOT NULL,
    release_kind TEXT NOT NULL,
    artwork_uri TEXT
);

CREATE TABLE IF NOT EXISTS sources (
    id TEXT PRIMARY KEY NOT NULL,
    track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    label TEXT NOT NULL,
    url TEXT NOT NULL,
    provider TEXT NOT NULL,
    license TEXT NOT NULL,
    attribution TEXT
);

CREATE INDEX IF NOT EXISTS idx_sources_track_id ON sources(track_id);
CREATE INDEX IF NOT EXISTS idx_tracks_artist ON tracks(artist);

CREATE TABLE IF NOT EXISTS external_cache (
    provider TEXT NOT NULL,
    cache_key TEXT NOT NULL,
    payload TEXT NOT NULL,
    fetched_at INTEGER NOT NULL,
    PRIMARY KEY (provider, cache_key)
);
"#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalCacheEntry {
    pub payload: String,
    pub fetched_at: i64,
}

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database operation failed: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("source validation failed: {0}")]
    InvalidSource(#[from] SourceValidationError),
    #[error("track validation failed: {0}")]
    InvalidTrack(#[from] xo_core::TrackValidationError),
    #[error("database contains an unknown release kind: {0}")]
    InvalidStoredReleaseKind(String),
    #[error("database contains an unknown source license: {0}")]
    InvalidStoredSourceLicense(String),
}

pub fn initialize(connection: &Connection) -> SqliteResult<()> {
    let current_version: i32 =
        connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if current_version > SCHEMA_VERSION {
        return Err(rusqlite::Error::InvalidQuery);
    }

    // Foreign-key enforcement must be enabled before opening the migration transaction.
    connection.execute_batch("PRAGMA foreign_keys = ON; BEGIN IMMEDIATE;")?;

    let migration = (|| {
        connection.execute_batch(SCHEMA)?;
        if current_version < 2 {
            connection.execute_batch("ALTER TABLE tracks ADD COLUMN release_title TEXT;")?;
        }
        connection.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        Ok(())
    })();

    match migration {
        Ok(()) => connection.execute_batch("COMMIT;"),
        Err(error) => {
            // Preserve the original migration error while ensuring no partial schema is kept.
            let _ = connection.execute_batch("ROLLBACK;");
            Err(error)
        }
    }
}

/// Run SQLite's lightweight integrity check for the local archive.
pub fn verify_integrity(connection: &Connection) -> SqliteResult<bool> {
    let result: String = connection.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    Ok(result == "ok")
}

fn configure_connection(connection: Connection) -> SqliteResult<Connection> {
    connection.busy_timeout(Duration::from_secs(5))?;
    initialize(&connection)?;
    Ok(connection)
}

/// Open or create the user's persistent archive database.
pub fn open_database(path: impl AsRef<Path>) -> SqliteResult<Connection> {
    configure_connection(Connection::open(path)?)
}

pub fn open_in_memory() -> SqliteResult<Connection> {
    configure_connection(Connection::open_in_memory()?)
}

fn release_kind_name(kind: ReleaseKind) -> &'static str {
    match kind {
        ReleaseKind::Official => "official",
        ReleaseKind::ArtistAuthorizedDemo => "artist_authorized_demo",
        ReleaseKind::LivePerformance => "live_performance",
        ReleaseKind::Remix => "remix",
        ReleaseKind::Interview => "interview",
        ReleaseKind::Preview => "preview",
        ReleaseKind::OtherAuthorized => "other_authorized",
    }
}

fn source_license_name(license: SourceLicense) -> &'static str {
    match license {
        SourceLicense::Unverified => "unverified",
        SourceLicense::Official => "official",
        SourceLicense::ArtistAuthorized => "artist_authorized",
        SourceLicense::PublicDomain => "public_domain",
        SourceLicense::CreativeCommons => "creative_commons",
        SourceLicense::PermissionGranted => "permission_granted",
    }
}

/// Insert or update a track in the local catalogue.
pub fn save_track(connection: &Connection, track: &Track) -> Result<(), StorageError> {
    track.validate()?;
    connection.execute(
        "INSERT INTO tracks (id, title, artist, release_kind, artwork_uri, release_title)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(id) DO UPDATE SET
            title = excluded.title,
            artist = excluded.artist,
            release_kind = excluded.release_kind,
            artwork_uri = excluded.artwork_uri,
            release_title = excluded.release_title",
        params![
            track.id,
            track.title,
            track.artist,
            release_kind_name(track.release_kind),
            track.artwork_uri,
            track.release_title
        ],
    )?;
    Ok(())
}

/// Store a source reference only after its rights basis and HTTPS URL are validated.
pub fn save_source(connection: &Connection, source: &MediaSource) -> Result<(), StorageError> {
    source.validate()?;
    connection.execute(
        "INSERT INTO sources (id, track_id, label, url, provider, license, attribution)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(id) DO UPDATE SET
            track_id = excluded.track_id,
            label = excluded.label,
            url = excluded.url,
            provider = excluded.provider,
            license = excluded.license,
            attribution = excluded.attribution",
        params![
            source.id,
            source.track_id,
            source.label,
            source.url,
            source.provider,
            source_license_name(source.license),
            source.attribution
        ],
    )?;
    Ok(())
}

pub fn delete_track(connection: &Connection, track_id: &str) -> SqliteResult<usize> {
    connection.execute("DELETE FROM tracks WHERE id = ?1", [track_id])
}

/// Remove one saved source reference without affecting its parent track.
pub fn delete_source(connection: &Connection, source_id: &str) -> SqliteResult<usize> {
    connection.execute("DELETE FROM sources WHERE id = ?1", [source_id])
}

fn parse_release_kind(value: String) -> Result<ReleaseKind, StorageError> {
    match value.as_str() {
        "official" => Ok(ReleaseKind::Official),
        "artist_authorized_demo" => Ok(ReleaseKind::ArtistAuthorizedDemo),
        "live_performance" => Ok(ReleaseKind::LivePerformance),
        "remix" => Ok(ReleaseKind::Remix),
        "interview" => Ok(ReleaseKind::Interview),
        "preview" => Ok(ReleaseKind::Preview),
        "other_authorized" => Ok(ReleaseKind::OtherAuthorized),
        _ => Err(StorageError::InvalidStoredReleaseKind(value)),
    }
}

fn row_to_track(
    row: &rusqlite::Row<'_>,
) -> SqliteResult<(
    String,
    String,
    String,
    String,
    Option<String>,
    Option<String>,
)> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
    ))
}

fn tuple_to_track(
    value: (
        String,
        String,
        String,
        String,
        Option<String>,
        Option<String>,
    ),
) -> Result<Track, StorageError> {
    Ok(Track {
        id: value.0,
        title: value.1,
        artist: value.2,
        release_kind: parse_release_kind(value.3)?,
        artwork_uri: value.4,
        release_title: value.5,
    })
}

/// Return the complete catalogue in stable artist/title order.
pub fn list_tracks(connection: &Connection) -> Result<Vec<Track>, StorageError> {
    let mut statement = connection.prepare(
        "SELECT id, title, artist, release_kind, artwork_uri, release_title FROM tracks ORDER BY artist COLLATE NOCASE, title COLLATE NOCASE, id",
    )?;
    let rows = statement.query_map([], row_to_track)?;
    let mut tracks = Vec::new();
    for row in rows {
        tracks.push(tuple_to_track(row?)?);
    }
    Ok(tracks)
}

/// Return the most recently inserted tracks, newest first.
pub fn list_recent_tracks(connection: &Connection, limit: u32) -> Result<Vec<Track>, StorageError> {
    let mut statement = connection.prepare(
        "SELECT id, title, artist, release_kind, artwork_uri, release_title
         FROM tracks ORDER BY rowid DESC LIMIT ?1",
    )?;
    let rows = statement.query_map([limit.clamp(1, 200)], row_to_track)?;
    let mut tracks = Vec::new();
    for row in rows {
        tracks.push(tuple_to_track(row?)?);
    }
    Ok(tracks)
}

/// Find a track by its stable identifier.
pub fn get_track(connection: &Connection, track_id: &str) -> Result<Option<Track>, StorageError> {
    let mut statement = connection
        .prepare("SELECT id, title, artist, release_kind, artwork_uri, release_title FROM tracks WHERE id = ?1")?;
    let mut rows = statement.query([track_id])?;
    match rows.next()? {
        Some(row) => Ok(Some(tuple_to_track(row_to_track(row)?)?)),
        None => Ok(None),
    }
}

/// Search track titles, artists, and album/release titles. Wildcards in user input are literal.
pub fn search_tracks(
    connection: &Connection,
    query: &str,
    limit: u32,
) -> Result<Vec<Track>, StorageError> {
    let escaped = query
        .trim()
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    let pattern = format!("%{escaped}%");
    let mut statement = connection.prepare(
        "SELECT id, title, artist, release_kind, artwork_uri, release_title
         FROM tracks
         WHERE title LIKE ?1 ESCAPE '\\' COLLATE NOCASE
            OR artist LIKE ?1 ESCAPE '\\' COLLATE NOCASE
            OR release_title LIKE ?1 ESCAPE '\\' COLLATE NOCASE
         ORDER BY artist COLLATE NOCASE, title COLLATE NOCASE, id
         LIMIT ?2",
    )?;
    let rows = statement.query_map(params![pattern, limit.clamp(1, 200)], row_to_track)?;
    let mut tracks = Vec::new();
    for row in rows {
        tracks.push(tuple_to_track(row?)?);
    }
    Ok(tracks)
}

fn parse_source_license(value: String) -> Result<SourceLicense, StorageError> {
    match value.as_str() {
        "unverified" => Ok(SourceLicense::Unverified),
        "official" => Ok(SourceLicense::Official),
        "artist_authorized" => Ok(SourceLicense::ArtistAuthorized),
        "public_domain" => Ok(SourceLicense::PublicDomain),
        "creative_commons" => Ok(SourceLicense::CreativeCommons),
        "permission_granted" => Ok(SourceLicense::PermissionGranted),
        _ => Err(StorageError::InvalidStoredSourceLicense(value)),
    }
}

/// List saved source references for a track without fetching or mirroring media.
pub fn list_sources(
    connection: &Connection,
    track_id: &str,
) -> Result<Vec<MediaSource>, StorageError> {
    let mut statement = connection.prepare(
        "SELECT id, track_id, label, url, provider, license, attribution
         FROM sources WHERE track_id = ?1 ORDER BY label COLLATE NOCASE, id",
    )?;
    let rows = statement.query_map([track_id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, Option<String>>(6)?,
        ))
    })?;
    let mut sources = Vec::new();
    for row in rows {
        let (id, track_id, label, url, provider, license, attribution) = row?;
        sources.push(MediaSource {
            id,
            track_id,
            label,
            url,
            provider,
            license: parse_source_license(license)?,
            attribution,
        });
    }
    Ok(sources)
}

/// Store a metadata-only external snapshot for offline reference.
pub fn save_external_cache(
    connection: &Connection,
    provider: &str,
    cache_key: &str,
    payload: &str,
    fetched_at: i64,
) -> SqliteResult<()> {
    connection.execute(
        "INSERT INTO external_cache (provider, cache_key, payload, fetched_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(provider, cache_key) DO UPDATE SET
            payload = excluded.payload,
            fetched_at = excluded.fetched_at",
        params![provider, cache_key, payload, fetched_at],
    )?;
    Ok(())
}

/// Load a previously saved external metadata snapshot.
pub fn load_external_cache(
    connection: &Connection,
    provider: &str,
    cache_key: &str,
) -> SqliteResult<Option<ExternalCacheEntry>> {
    let mut statement = connection.prepare(
        "SELECT payload, fetched_at FROM external_cache WHERE provider = ?1 AND cache_key = ?2",
    )?;
    let mut rows = statement.query(params![provider, cache_key])?;
    match rows.next()? {
        Some(row) => Ok(Some(ExternalCacheEntry {
            payload: row.get(0)?,
            fetched_at: row.get(1)?,
        })),
        None => Ok(None),
    }
}

pub fn count_tracks(connection: &Connection) -> SqliteResult<u32> {
    connection.query_row("SELECT COUNT(*) FROM tracks", [], |row| row.get(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use xo_core::{MediaSource, ReleaseKind, SourceLicense, Track};

    fn sample_track() -> Track {
        Track {
            id: "track-1".into(),
            title: "Blinding Lights".into(),
            artist: "The Weeknd".into(),
            release_kind: ReleaseKind::Official,
            artwork_uri: None,
            release_title: None,
        }
    }

    fn sample_source(url: &str) -> MediaSource {
        MediaSource {
            id: "source-1".into(),
            track_id: "track-1".into(),
            label: "Official video".into(),
            url: url.into(),
            provider: "YouTube".into(),
            license: SourceLicense::Official,
            attribution: Some("The Weeknd".into()),
        }
    }

    #[test]
    fn initializes_archive_schema() {
        let connection = open_in_memory().expect("in-memory database should open");
        let count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('tracks', 'sources', 'external_cache')",
                [],
                |row| row.get(0),
            )
            .expect("schema query should work");
        assert_eq!(count, 3);
    }

    #[test]
    fn external_metadata_cache_round_trips_and_updates() {
        let connection = open_in_memory().unwrap();
        save_external_cache(
            &connection,
            "artistgrid",
            "the-weeknd",
            r#"{"tracks":[]}"#,
            100,
        )
        .unwrap();
        let cached = load_external_cache(&connection, "artistgrid", "the-weeknd")
            .unwrap()
            .unwrap();
        assert_eq!(cached.payload, r#"{"tracks":[]}"#);
        assert_eq!(cached.fetched_at, 100);

        save_external_cache(
            &connection,
            "artistgrid",
            "the-weeknd",
            r#"{"tracks":[1]}"#,
            200,
        )
        .unwrap();
        let updated = load_external_cache(&connection, "artistgrid", "the-weeknd")
            .unwrap()
            .unwrap();
        assert_eq!(updated.payload, r#"{"tracks":[1]}"#);
        assert_eq!(updated.fetched_at, 200);
        assert!(load_external_cache(&connection, "other", "the-weeknd")
            .unwrap()
            .is_none());
    }

    #[test]
    fn initializes_versioned_schema_and_passes_integrity_check() {
        let connection = open_in_memory().unwrap();
        let version: i32 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        let column_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('tracks') WHERE name = 'release_title'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(column_count, 1);
        assert!(verify_integrity(&connection).unwrap());
    }

    #[test]
    fn migrates_version_one_database_and_preserves_existing_tracks() {
        let connection = Connection::open_in_memory().unwrap();
        connection.execute_batch(
            "CREATE TABLE tracks (
                id TEXT PRIMARY KEY NOT NULL,
                title TEXT NOT NULL,
                artist TEXT NOT NULL,
                release_kind TEXT NOT NULL,
                artwork_uri TEXT
            );
            INSERT INTO tracks VALUES ('legacy-1', 'Legacy Song', 'Legacy Artist', 'official', NULL);
            PRAGMA user_version = 1;"
        ).unwrap();
        initialize(&connection).unwrap();
        let track = get_track(&connection, "legacy-1").unwrap().unwrap();
        assert_eq!(track.title, "Legacy Song");
        assert_eq!(track.release_title, None);
        let version: i32 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, 3);
    }

    #[test]
    fn initialization_is_idempotent_and_enforces_source_foreign_keys() {
        let connection = open_in_memory().unwrap();
        initialize(&connection).unwrap();

        let foreign_keys_enabled: i64 = connection
            .pragma_query_value(None, "foreign_keys", |row| row.get(0))
            .unwrap();
        assert_eq!(foreign_keys_enabled, 1);

        let version: i32 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
    }

    #[test]
    fn refuses_to_open_a_database_from_a_newer_schema_version() {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        assert!(initialize(&connection).is_err());
    }

    #[test]
    fn saves_and_counts_tracks() {
        let connection = open_in_memory().unwrap();
        save_track(&connection, &sample_track()).unwrap();
        assert_eq!(count_tracks(&connection).unwrap(), 1);
    }

    #[test]
    fn lists_tracks_in_stable_order_and_round_trips_metadata() {
        let connection = open_in_memory().unwrap();
        let mut second = sample_track();
        second.id = "track-2".into();
        second.title = "After Hours".into();
        second.artist = "The Weeknd".into();
        save_track(&connection, &second).unwrap();
        save_track(&connection, &sample_track()).unwrap();

        let tracks = list_tracks(&connection).unwrap();
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].title, "After Hours");
        assert_eq!(
            get_track(&connection, "track-1").unwrap(),
            Some(sample_track())
        );
        assert_eq!(get_track(&connection, "missing").unwrap(), None);
    }

    #[test]
    fn release_title_round_trips_with_track_metadata() {
        let connection = open_in_memory().unwrap();
        let mut track = sample_track();
        track.release_title = Some("After Hours".into());
        save_track(&connection, &track).unwrap();
        assert_eq!(
            get_track(&connection, "track-1").unwrap(),
            Some(track.clone())
        );
        assert_eq!(list_tracks(&connection).unwrap(), vec![track]);
    }

    #[test]
    fn lists_recent_tracks_newest_first() {
        let connection = open_in_memory().unwrap();
        let first = sample_track();
        let mut second = sample_track();
        second.id = "track-2".into();
        second.title = "After Hours".into();
        save_track(&connection, &first).unwrap();
        save_track(&connection, &second).unwrap();

        let recent = list_recent_tracks(&connection, 10).unwrap();
        assert_eq!(recent[0].id, "track-2");
        assert_eq!(recent[1].id, "track-1");
    }

    #[test]
    fn searches_title_and_artist_and_treats_wildcards_literally() {
        let connection = open_in_memory().unwrap();
        save_track(&connection, &sample_track()).unwrap();
        let mut other = sample_track();
        other.id = "track-2".into();
        other.title = "Starboy".into();
        other.artist = "Daft Punk".into();
        other.release_title = Some("Discovery".into());
        save_track(&connection, &other).unwrap();

        assert_eq!(search_tracks(&connection, "weeknd", 20).unwrap().len(), 1);
        assert_eq!(
            search_tracks(&connection, "Star", 20).unwrap()[0].id,
            "track-2"
        );
        assert_eq!(
            search_tracks(&connection, "Discovery", 20).unwrap()[0].id,
            "track-2"
        );
        assert!(search_tracks(&connection, "%", 20).unwrap().is_empty());
        assert_eq!(search_tracks(&connection, "", 20).unwrap().len(), 2);
    }

    #[test]
    fn unverified_source_rights_state_round_trips() {
        let connection = open_in_memory().unwrap();
        save_track(&connection, &sample_track()).unwrap();
        let mut source = sample_source("https://example.com/artist-page");
        source.license = SourceLicense::Unverified;
        save_source(&connection, &source).unwrap();
        assert_eq!(list_sources(&connection, "track-1").unwrap(), vec![source]);
    }

    #[test]
    fn lists_sources_for_track_with_license_metadata() {
        let connection = open_in_memory().unwrap();
        save_track(&connection, &sample_track()).unwrap();
        let source = sample_source("https://youtube.com/watch?v=example");
        save_source(&connection, &source).unwrap();
        assert_eq!(list_sources(&connection, "track-1").unwrap(), vec![source]);
        assert!(list_sources(&connection, "missing").unwrap().is_empty());
    }

    #[test]
    fn save_track_updates_existing_record_without_duplicates() {
        let connection = open_in_memory().unwrap();
        let mut track = sample_track();
        save_track(&connection, &track).unwrap();
        track.title = "Blinding Lights (Remastered)".into();
        save_track(&connection, &track).unwrap();
        assert_eq!(count_tracks(&connection).unwrap(), 1);
        assert_eq!(
            get_track(&connection, "track-1").unwrap().unwrap().title,
            track.title
        );
    }

    #[test]
    fn rejects_invalid_track_metadata() {
        let connection = open_in_memory().unwrap();
        let mut track = sample_track();
        track.title.clear();
        assert!(matches!(
            save_track(&connection, &track),
            Err(StorageError::InvalidTrack(_))
        ));
    }

    #[test]
    fn saves_source_for_existing_track() {
        let connection = open_in_memory().unwrap();
        save_track(&connection, &sample_track()).unwrap();
        save_source(
            &connection,
            &sample_source("https://youtube.com/watch?v=example"),
        )
        .unwrap();
        let count: i64 = connection
            .query_row("SELECT COUNT(*) FROM sources", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn rejects_unverified_insecure_source() {
        let connection = open_in_memory().unwrap();
        save_track(&connection, &sample_track()).unwrap();
        assert!(matches!(
            save_source(&connection, &sample_source("http://example.com/audio")),
            Err(StorageError::InvalidSource(_))
        ));
    }

    #[test]
    fn deletes_one_source_without_deleting_its_track() {
        let connection = open_in_memory().unwrap();
        save_track(&connection, &sample_track()).unwrap();
        save_source(
            &connection,
            &sample_source("https://youtube.com/watch?v=example"),
        )
        .unwrap();

        assert_eq!(delete_source(&connection, "source-1").unwrap(), 1);
        assert!(list_sources(&connection, "track-1").unwrap().is_empty());
        assert_eq!(count_tracks(&connection).unwrap(), 1);
    }

    #[test]
    fn deleting_track_cascades_to_sources() {
        let connection = open_in_memory().unwrap();
        save_track(&connection, &sample_track()).unwrap();
        save_source(
            &connection,
            &sample_source("https://youtube.com/watch?v=example"),
        )
        .unwrap();
        delete_track(&connection, "track-1").unwrap();
        let count: i64 = connection
            .query_row("SELECT COUNT(*) FROM sources", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }
}
