//! Domain types and validation for the XO music archive.

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseKind {
    Official,
    ArtistAuthorizedDemo,
    LivePerformance,
    Remix,
    Interview,
    Preview,
    OtherAuthorized,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceLicense {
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
    #[error("source URL must be an absolute HTTPS URL")]
    InvalidUrl,
    #[error("source must have a recognized authorization or reuse basis")]
    MissingRightsBasis,
    #[error("source provider and label cannot be empty")]
    MissingDescription,
}

impl MediaSource {
    /// Validate source metadata before it enters the personal archive.
    pub fn validate(&self) -> Result<(), SourceValidationError> {
        if self.label.trim().is_empty() || self.provider.trim().is_empty() {
            return Err(SourceValidationError::MissingDescription);
        }
        if self.url.trim().is_empty() || !self.url.starts_with("https://") {
            return Err(if self.url.starts_with("http://") {
                SourceValidationError::InsecureUrl
            } else {
                SourceValidationError::InvalidUrl
            });
        }
        // The enum deliberately has no "unknown" or "leaked" value. Callers must
        // explicitly classify a source under a valid rights basis.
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
        assert!(source("https://youtube.com/watch?v=example").validate().is_ok());
    }

    #[test]
    fn rejects_http_source() {
        assert_eq!(
            source("http://example.com/audio").validate(),
            Err(SourceValidationError::InsecureUrl)
        );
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
}
