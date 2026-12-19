use super::types::{ClanProfile, ResolvedLevelDetail, Tag, UpstreamLevel};
use crate::env;
use serde::Deserialize;
use worker::{Env, Fetch, Method, Request};

#[derive(Debug)]
pub struct UpstreamError {
    pub status: u16,
}

pub async fn fetch_levels(
    env: &Env,
    exclude_legacy: bool,
) -> std::result::Result<Vec<UpstreamLevel>, UpstreamError> {
    let base = env::aredl_api_base(env).map_err(|_| UpstreamError { status: 0 })?;
    let url = if exclude_legacy {
        format!("{base}/aredl/levels?exclude_legacy=true")
    } else {
        format!("{base}/aredl/levels")
    };
    fetch_json(&url).await
}

pub async fn fetch_clan_profile(
    env: &Env,
    clan_id: &str,
) -> std::result::Result<ClanProfile, UpstreamError> {
    let base = env::aredl_api_base(env).map_err(|_| UpstreamError { status: 0 })?;
    // AREDL moved this from `/aredl/clan/{id}`. The old path 308s to a Location
    // that drops `/v2`, which Cloudflare answers with 403.
    let url = format!("{base}/aredl/profile/clan/{clan_id}");
    fetch_json(&url).await
}

pub async fn fetch_user_profile(
    env: &Env,
    user_id: &str,
) -> std::result::Result<super::types::UserProfile, UpstreamError> {
    let base = env::aredl_api_base(env).map_err(|_| UpstreamError { status: 0 })?;
    // Same move as clan profiles: `/aredl/profile/{id}` now redirects incorrectly.
    let url = format!("{base}/aredl/profile/user/{user_id}");
    fetch_json(&url).await
}

pub async fn fetch_tags(env: &Env) -> std::result::Result<Vec<Tag>, UpstreamError> {
    let base = env::aredl_api_base(env).map_err(|_| UpstreamError { status: 0 })?;
    let url = format!("{base}/aredl/tags");
    fetch_json(&url).await
}

/// Official AREDL showcase (list verification) YouTube URL for one level.
pub async fn fetch_level_showcase(
    env: &Env,
    level_id: &str,
) -> std::result::Result<Option<String>, UpstreamError> {
    let base = env::aredl_api_base(env).map_err(|_| UpstreamError { status: 0 })?;
    let url = format!("{base}/aredl/levels/{level_id}");
    let detail: ResolvedLevelDetail = fetch_json(&url).await?;
    let video_url = detail
        .verifications
        .first()
        .map(|record| record.video_url.clone())
        .filter(|url| !url.is_empty());
    Ok(video_url)
}

async fn fetch_json<T>(url: &str) -> std::result::Result<T, UpstreamError>
where
    T: for<'de> Deserialize<'de>,
{
    let request = Request::new(url, Method::Get)
        .map_err(|_| UpstreamError { status: 0 })?;
    let mut response = Fetch::Request(request)
        .send()
        .await
        .map_err(|_| UpstreamError { status: 0 })?;
    let status = response.status_code();

    if !(200..300).contains(&status) {
        return Err(UpstreamError { status });
    }

    response.json().await.map_err(|_| UpstreamError { status: 0 })
}

impl std::fmt::Display for UpstreamError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "AREDL API returned {}", self.status)
    }
}
