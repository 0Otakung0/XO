//! SQLite persistence boundary for XO.

use rusqlite::{params, Connection, Result as SqliteResult};
use thiserror::Error;
use xo_core::{MediaSource, ReleaseKind, SourceLicense, SourceValidationError, Track};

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
"#;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database operation failed: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("source validation failed: {0}")]
    InvalidSource(#[from] SourceValidationError),
    #[error("track validation failed: {0}")]
    InvalidTrack(#[from] xo_core::TrackValidationError),
}

pub fn initialize(connection: &Connection) -> SqliteResult<()> {
    connection.execute_batch(SCHEMA)
}

pub fn open_in_memory() -> SqliteResult<Connection> {
    let connection = Connection::open_in_memory()?;
    initialize(&connection)?;
    Ok(connection)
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
        "INSERT INTO tracks (id, title, artist, release_kind, artwork_uri)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
            title = excluded.title,
            artist = excluded.artist,
            release_kind = excluded.release_kind,
            artwork_uri = excluded.artwork_uri",
        params![
            track.id,
            track.title,
            track.artist,
            release_kind_name(track.release_kind),
            track.artwork_uri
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
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN ('tracks', 'sources')",
                [],
                |row| row.get(0),
            )
            .expect("schema query should work");
        assert_eq!(count, 2);
    }

    #[test]
    fn saves_and_counts_tracks() {
        let connection = open_in_memory().unwrap();
        save_track(&connection, &sample_track()).unwrap();
        assert_eq!(count_tracks(&connection).unwrap(), 1);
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
