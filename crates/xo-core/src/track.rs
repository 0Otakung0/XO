use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TrackId(pub Uuid);
impl TrackId { pub fn new() -> Self { Self(Uuid::new_v4()) } }
impl Default for TrackId { fn default() -> Self { Self::new() } }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReleaseGroup { Official, Live, Remix, Interview, AuthorizedDemo, Other }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Track {
    pub id: TrackId,
    pub title: String,
    pub release: Option<String>,
    pub group: ReleaseGroup,
    pub year: Option<u16>,
    pub artwork_uri: Option<String>,
    pub source_url: Option<String>,
    pub notes: Option<String>,
}
