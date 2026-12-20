use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceKind { OfficialRelease, ArtistAuthorized, PublicDomain, CreativeCommons, LicensedArchive, ThirdPartyUpload }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceRecord {
    pub title: String,
    pub url: String,
    pub kind: SourceKind,
    pub permission_confirmed: bool,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SourcePolicyError {
    #[error("Permission must be confirmed before adding this source.")]
    PermissionRequired,
    #[error("Only HTTP and HTTPS source URLs are supported.")]
    InvalidUrl,
    #[error("A title and URL are required.")]
    MissingMetadata,
}

impl SourceRecord {
    pub fn new(title: String, url: String, kind: SourceKind, permission_confirmed: bool) -> Result<Self, SourcePolicyError> {
        if title.trim().is_empty() || url.trim().is_empty() { return Err(SourcePolicyError::MissingMetadata); }
        if !(url.starts_with("https://") || url.starts_with("http://")) { return Err(SourcePolicyError::InvalidUrl); }
        let allowed = matches!(kind, SourceKind::OfficialRelease | SourceKind::ArtistAuthorized | SourceKind::PublicDomain | SourceKind::CreativeCommons | SourceKind::LicensedArchive);
        if !allowed || !permission_confirmed { return Err(SourcePolicyError::PermissionRequired); }
        Ok(Self { title, url, kind, permission_confirmed })
    }
}
