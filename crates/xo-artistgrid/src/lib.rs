//! Read-only ArtistGrid metadata connector.
//!
//! The connector fetches the public artist directory and tracker JSON. It deliberately
//! discards all media URLs: XO stores and displays tracker metadata only.

use serde::{Deserialize, Serialize};
use std::time::Duration;
use thiserror::Error;

const ARTISTS_CSV_URL: &str = "https://artists.artistgrid.cx/artists.csv";
const TRACKER_API_BASE: &str = "https://trackerapi.artistgrid.cx";
const ARTISTGRID_SITE: &str = "https://artistgrid.cx";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArtistGridTab {
    pub name: String,
    pub slug: String,
    pub gid: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArtistGridTrack {
    pub title: String,
    pub era: String,
    pub track_type: Option<String>,
    pub length: Option<String>,
    pub available_length: Option<String>,
    pub quality: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArtistGridSnapshot {
    pub artist_name: String,
    pub tracker_url: String,
    pub tab_name: String,
    pub tab_slug: String,
    pub tabs: Vec<ArtistGridTab>,
    pub tracks: Vec<ArtistGridTrack>,
    pub last_updated_unix: Option<i64>,
    pub credits: Option<String>,
}

#[derive(Debug, Error)]
pub enum ArtistGridError {
    #[error("ArtistGrid network request failed: {0}")]
    Network(#[from] ureq::Error),
    #[error("ArtistGrid response could not be read: {0}")]
    Io(#[from] std::io::Error),
    #[error("ArtistGrid returned invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("ArtistGrid artist directory could not be parsed: {0}")]
    Csv(#[from] csv::Error),
    #[error("The Weeknd was not found in the ArtistGrid directory")]
    ArtistNotFound,
    #[error("The ArtistGrid directory entry has no usable tracker ID")]
    InvalidTrackerId,
    #[error("ArtistGrid did not return any tracker tabs")]
    MissingTabs,
    #[error("ArtistGrid has no tab matching: {0}")]
    TabNotFound(String),
    #[error("ArtistGrid returned no tracker metadata for this tab")]
    EmptyTracker,
}

#[derive(Debug, Deserialize)]
struct ArtistDirectoryRow {
    name: String,
    url: String,
    #[serde(default)]
    links_work: Option<String>,
}

fn http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(8))
        .timeout_read(Duration::from_secs(15))
        .timeout_write(Duration::from_secs(8))
        .user_agent("XO-Personal-Archive/0.1 (read-only ArtistGrid metadata)")
        .build()
}

fn fetch_text(agent: &ureq::Agent, url: &str) -> Result<String, ArtistGridError> {
    Ok(agent.get(url).call()?.into_string()?)
}

fn resolve_weeknd_tracker_id(agent: &ureq::Agent) -> Result<String, ArtistGridError> {
    let csv_text = fetch_text(agent, ARTISTS_CSV_URL)?;
    let mut reader = csv::Reader::from_reader(csv_text.as_bytes());
    let mut candidates = Vec::new();

    for row in reader.deserialize::<ArtistDirectoryRow>() {
        let row = row?;
        if row.name.trim().eq_ignore_ascii_case("the weeknd") {
            candidates.push(row);
        }
    }

    let row = candidates
        .iter()
        .find(|row| row.links_work.as_deref() == Some("1"))
        .or_else(|| candidates.first())
        .ok_or(ArtistGridError::ArtistNotFound)?;

    extract_tracker_id(&row.url).ok_or(ArtistGridError::InvalidTrackerId)
}

fn extract_tracker_id(input: &str) -> Option<String> {
    let input = input.trim();

    if let Some((_, tail)) = input.split_once("/sh/") {
        let id = tail.split(['/', '?', '#']).next()?.trim();
        if !id.is_empty() {
            return Some(id.to_owned());
        }
    }

    if let Some((_, tail)) = input.split_once("/view?") {
        for pair in tail.split('&') {
            let (key, value) = pair.split_once('=')?;
            if key == "id" && !value.is_empty() {
                return Some(value.to_owned());
            }
        }
    }

    if let Some((_, tail)) = input.split_once("/spreadsheets/d/") {
        let id = tail.split(['/', '?', '#']).next()?.trim();
        if !id.is_empty() {
            return Some(id.to_owned());
        }
    }

    if input.len() >= 20
        && input
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
    {
        return Some(input.to_owned());
    }

    None
}

fn api_url(tracker_id: &str, suffix: &str) -> String {
    format!(
        "{TRACKER_API_BASE}/sh/{tracker_id}/{suffix}",
        tracker_id = tracker_id,
        suffix = suffix
    )
}

fn clean_optional(value: Option<&serde_json::Value>) -> Option<String> {
    value
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
}

fn track_from_json(value: &serde_json::Value, era: &str) -> Option<ArtistGridTrack> {
    let name = value.get("name")?;
    let title = clean_optional(name.get("title")).or_else(|| clean_optional(name.get("raw")))?;
    Some(ArtistGridTrack {
        title,
        era: if era.is_empty() {
            clean_optional(value.get("era")).unwrap_or_else(|| "Unsorted".into())
        } else {
            era.to_owned()
        },
        track_type: clean_optional(value.get("type")),
        length: clean_optional(value.get("track_length")),
        available_length: clean_optional(value.get("available_length")),
        quality: clean_optional(value.get("quality")),
    })
}

fn extract_tracks(payload: &serde_json::Value) -> Vec<ArtistGridTrack> {
    let mut tracks = Vec::new();

    if let Some(eras) = payload.get("eras").and_then(serde_json::Value::as_array) {
        for era in eras {
            let era_name = clean_optional(era.get("name")).unwrap_or_default();
            if let Some(era_tracks) = era.get("tracks").and_then(serde_json::Value::as_array) {
                for track in era_tracks {
                    if let Some(track) = track_from_json(track, &era_name) {
                        tracks.push(track);
                    }
                }
            }
        }
    }

    if tracks.is_empty() {
        if let Some(flat_tracks) = payload.get("tracks").and_then(serde_json::Value::as_array) {
            for track in flat_tracks {
                if let Some(track) = track_from_json(track, "") {
                    tracks.push(track);
                }
            }
        }
    }

    tracks.truncate(500);
    tracks
}

fn parse_tabs(payload: &serde_json::Value) -> Vec<ArtistGridTab> {
    payload
        .get("tabs")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|tab| {
            Some(ArtistGridTab {
                name: clean_optional(tab.get("name"))?,
                slug: clean_optional(tab.get("slug"))?,
                gid: clean_optional(tab.get("gid")).unwrap_or_default(),
            })
        })
        .collect()
}

fn fetch_tracker_payload(
    agent: &ureq::Agent,
    tracker_id: &str,
    tab: Option<&ArtistGridTab>,
) -> Result<serde_json::Value, ArtistGridError> {
    let url = match tab {
        Some(tab) if !tab.gid.is_empty() => api_url(tracker_id, &format!("gid/{}", tab.gid)),
        Some(tab) => api_url(tracker_id, &format!("tab/{}", tab.slug)),
        None => api_url(tracker_id, ""),
    };
    let body = fetch_text(agent, &url)?;
    Ok(serde_json::from_str(&body)?)
}

/// Fetch The Weeknd's public ArtistGrid tracker metadata without importing media URLs.
pub fn fetch_weeknd_tracker(
    selected_tab: Option<&str>,
) -> Result<ArtistGridSnapshot, ArtistGridError> {
    let agent = http_agent();
    let tracker_id = resolve_weeknd_tracker_id(&agent)?;
    let base_payload: serde_json::Value =
        serde_json::from_str(&fetch_text(&agent, &api_url(&tracker_id, ""))?)?;
    let tabs = parse_tabs(&base_payload);
    if tabs.is_empty() {
        return Err(ArtistGridError::MissingTabs);
    }

    let selected = selected_tab
        .and_then(|slug| tabs.iter().find(|tab| tab.slug == slug || tab.name == slug))
        .or_else(|| {
            base_payload
                .get("tab")
                .and_then(|tab| clean_optional(tab.get("slug")))
                .and_then(|slug| tabs.iter().find(|tab| tab.slug == slug))
        })
        .or_else(|| tabs.first())
        .ok_or(ArtistGridError::MissingTabs)?;

    let payload = if base_payload
        .get("tab")
        .and_then(|tab| clean_optional(tab.get("slug")))
        .as_deref()
        == Some(selected.slug.as_str())
    {
        base_payload
    } else {
        fetch_tracker_payload(&agent, &tracker_id, Some(selected))?
    };

    let tracks = extract_tracks(&payload);
    if tracks.is_empty() {
        return Err(ArtistGridError::EmptyTracker);
    }

    let last_updated_unix = payload
        .get("last_updated")
        .and_then(serde_json::Value::as_i64);
    let credits = clean_optional(payload.get("credits"));

    Ok(ArtistGridSnapshot {
        artist_name: "The Weeknd".into(),
        tracker_url: format!("{ARTISTGRID_SITE}/sh/{tracker_id}/"),
        tab_name: selected.name.clone(),
        tab_slug: selected.slug.clone(),
        tabs,
        tracks,
        last_updated_unix,
        credits,
    })
}

pub fn encode_snapshot(snapshot: &ArtistGridSnapshot) -> Result<String, ArtistGridError> {
    Ok(serde_json::to_string(snapshot)?)
}

pub fn decode_snapshot(payload: &str) -> Result<ArtistGridSnapshot, ArtistGridError> {
    Ok(serde_json::from_str(payload)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_tracker_ids_from_artistgrid_and_sheet_links() {
        assert_eq!(
            extract_tracker_id("https://artistgrid.cx/sh/abc123/"),
            Some("abc123".into())
        );
        assert_eq!(
            extract_tracker_id(
                "https://docs.google.com/spreadsheets/d/1Abcdefghijklmnopqrstu/edit"
            ),
            Some("1Abcdefghijklmnopqrstu".into())
        );
        assert_eq!(extract_tracker_id("not a tracker"), None);
    }

    #[test]
    fn extracts_metadata_without_retaining_media_urls() {
        let payload = serde_json::json!({
            "eras": [{
                "name": "After Hours",
                "tracks": [{
                    "name": {"title": "Example Track", "raw": "Example Track"},
                    "track_length": "3:45",
                    "quality": "Lossless",
                    "links": [{"url": "https://example.invalid/audio"}]
                }]
            }]
        });
        let tracks = extract_tracks(&payload);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "Example Track");
        assert_eq!(tracks[0].era, "After Hours");
        let encoded = serde_json::to_string(&tracks).unwrap();
        assert!(!encoded.contains("example.invalid"));
    }

    #[test]
    fn limits_tracker_rows_to_a_bounded_count() {
        let track = serde_json::json!({
            "name": {"title": "Track", "raw": "Track"}
        });
        let payload = serde_json::json!({
            "tracks": vec![track; 510]
        });
        assert_eq!(extract_tracks(&payload).len(), 500);
    }

    #[test]
    fn snapshot_round_trips_through_local_json_cache() {
        let snapshot = ArtistGridSnapshot {
            artist_name: "The Weeknd".into(),
            tracker_url: "https://artistgrid.cx/sh/example/".into(),
            tab_name: "Released".into(),
            tab_slug: "released".into(),
            tabs: vec![ArtistGridTab {
                name: "Released".into(),
                slug: "released".into(),
                gid: "1".into(),
            }],
            tracks: vec![ArtistGridTrack {
                title: "Blinding Lights".into(),
                era: "After Hours".into(),
                track_type: None,
                length: Some("3:20".into()),
                available_length: None,
                quality: None,
            }],
            last_updated_unix: Some(1_700_000_000),
            credits: None,
        };
        let encoded = encode_snapshot(&snapshot).unwrap();
        assert_eq!(decode_snapshot(&encoded).unwrap(), snapshot);
    }
}
