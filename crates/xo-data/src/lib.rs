//! SQLite schema and storage boundary for XO.

use rusqlite::{Connection, Result};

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

pub fn initialize(connection: &Connection) -> Result<()> {
    connection.execute_batch(SCHEMA)
}

pub fn open_in_memory() -> Result<Connection> {
    let connection = Connection::open_in_memory()?;
    initialize(&connection)?;
    Ok(connection)
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
