//! Domain types and validation for the XO music archive.

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ReleaseKind {
    #[default]
    Official,
    ArtistAuthorizedDemo,
    LivePerformance,
    Remix,
    Interview,
    Preview,
    OtherAuthorized,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SourceLicense {
    #[default]
    Unverified,
    Official,
    ArtistAuthorized,
    PublicDomain,
    CreativeCommons,
    PermissionGranted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    /// Optional album or release grouping; None represents a standalone track.
    pub release_title: Option<String>,
    pub release_kind: ReleaseKind,
    pub artwork_uri: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaSource {
    pub id: String,
    pub track_id: String,
    pub label: String,
    pub url: String,
    pub provider: String,
    pub license: SourceLicense,
    pub attribution: Option<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SourceValidationError {
    #[error("source URL must use HTTPS")]
    InsecureUrl,
    #[error("source URL must be an absolute HTTPS URL with a host")]
    InvalidUrl,
    #[error("source ID and track ID are required")]
    MissingMetadata,
    #[error("source provider and label cannot be empty")]
    MissingDescription,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TrackValidationError {
    #[error("track ID, title, and artist are required")]
    MissingMetadata,
}

impl Track {
    pub fn validate(&self) -> Result<(), TrackValidationError> {
        if self.id.trim().is_empty()
            || self.title.trim().is_empty()
            || self.artist.trim().is_empty()
        {
            return Err(TrackValidationError::MissingMetadata);
        }
        Ok(())
    }
}

impl MediaSource {
    /// Validate source metadata before it enters the personal archive.
    /// Only HTTPS references are accepted; XO does not fetch or mirror media.
    pub fn validate(&self) -> Result<(), SourceValidationError> {
        if self.id.trim().is_empty() || self.track_id.trim().is_empty() {
            return Err(SourceValidationError::MissingMetadata);
        }

        if self.label.trim().is_empty() || self.provider.trim().is_empty() {
            return Err(SourceValidationError::MissingDescription);
        }

        let Some(authority) = self.url.strip_prefix("https://") else {
            return Err(if self.url.starts_with("http://") {
                SourceValidationError::InsecureUrl
            } else {
                SourceValidationError::InvalidUrl
            });
        };

        let host = authority.split(['/', '?', '#']).next().unwrap_or_default();

        if host.is_empty() || host.chars().any(char::is_whitespace) {
            return Err(SourceValidationError::InvalidUrl);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(url: &str) -> MediaSource {
        MediaSource {
            id: "source-1".into(),
            track_id: "track-1".into(),
            label: "Official video".into(),
            url: url.into(),
            provider: "YouTube".into(),
            license: SourceLicense::Official,
            attribution: None,
        }
    }

    #[test]
    fn accepts_https_source() {
        assert!(source("https://youtube.com/watch?v=example")
            .validate()
            .is_ok());
    }

    #[test]
    fn rejects_http_source() {
        assert_eq!(
            source("http://example.com/audio").validate(),
            Err(SourceValidationError::InsecureUrl)
        );
    }

    #[test]
    fn rejects_https_without_host() {
        assert_eq!(
            source("https://").validate(),
            Err(SourceValidationError::InvalidUrl)
        );
    }

    #[test]
    fn rejects_source_without_track_reference() {
        let mut item = source("https://example.com");
        item.track_id.clear();
        assert_eq!(item.validate(), Err(SourceValidationError::MissingMetadata));
    }

    #[test]
    fn rejects_empty_provider() {
        let mut item = source("https://example.com");
        item.provider.clear();
        assert_eq!(
            item.validate(),
            Err(SourceValidationError::MissingDescription)
        );
    }

    #[test]
    fn rejects_track_without_required_metadata() {
        let track = Track {
            id: "track-1".into(),
            title: "  ".into(),
            artist: "The Weeknd".into(),
            release_title: None,
            release_kind: ReleaseKind::Official,
            artwork_uri: None,
        };
        assert_eq!(track.validate(), Err(TrackValidationError::MissingMetadata));
    }
}
