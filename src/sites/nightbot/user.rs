use axum::http::HeaderMap;
use serde::Deserialize;

use crate::error::Error;
use crate::utils::headers::{self, HeaderError};

use super::error::bad_header;

#[derive(Debug, Eq, PartialEq)]
pub struct TwitchUser {
    pub id: String,
    pub display_name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct User {
    provider: String,
    provider_id: String,
    display_name: String,
}

pub fn parse_user(headers: &HeaderMap) -> Result<TwitchUser, Error> {
    headers::fields(headers, "nightbot-user")
        .and_then(|user| twitch_user(user).ok_or(HeaderError::Invalid))
        .map_err(|error| bad_header("user", error))
}

fn twitch_user(user: User) -> Option<TwitchUser> {
    (user.provider == "twitch").then_some(TwitchUser {
        id: user.provider_id,
        display_name: user.display_name,
    })
}

#[cfg(test)]
#[path = "../../tests/sites/nightbot/user/tests.rs"]
mod tests;
