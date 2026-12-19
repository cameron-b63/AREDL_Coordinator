use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct UpstreamLevel {
    pub id: String,
    pub name: String,
    pub position: i32,
    #[serde(default)]
    pub points: i32,
    #[serde(default)]
    pub level_id: i32,
    #[serde(default)]
    pub two_player: bool,
    #[serde(default)]
    pub tags: Vec<Option<String>>,
    #[serde(default)]
    pub nlw_tier: Option<String>,
}

/// `GET /aredl/tags` — tag catalog used to resolve level tag IDs to names.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
}

/// `GET /aredl/profile/clan/{id}` — clan profile with completed records.
#[derive(Debug, Deserialize, Serialize)]
pub struct ClanProfile {
    pub records: Vec<ClanRecord>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ClanRecord {
    pub level: ClanRecordLevel,
    pub submitted_by: ClanRecordUser,
    pub achieved_at: String,
    pub video_url: String,
    #[serde(default)]
    pub is_verification: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ClanRecordLevel {
    pub id: String,
    #[serde(default)]
    pub points: i32,
}

#[derive(Debug, Deserialize)]
pub struct LevelVerification {
    pub video_url: String,
}

/// `GET /aredl/levels/{id}` — includes official list verifications (showcase).
#[derive(Debug, Deserialize)]
pub struct ResolvedLevelDetail {
    pub verifications: Vec<LevelVerification>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ClanRecordUser {
    pub username: String,
    pub global_name: Option<String>,
    pub discord_id: String,
    pub discord_avatar: Option<String>,
}

/// `GET /aredl/profile/user/{id}` — user AREDL profile with completion records.
#[derive(Debug, Deserialize, Serialize)]
pub struct UserProfile {
    pub records: Vec<ProfileRecord>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProfileRecord {
    pub level: ProfileRecordLevel,
    #[serde(default)]
    pub is_verification: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ProfileRecordLevel {
    pub id: String,
    pub name: String,
    pub position: i32,
}
