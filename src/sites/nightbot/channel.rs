use axum::http::HeaderMap;
use serde::Deserialize;

use crate::error::Error;
use crate::sites::twitch::TwitchChannelName;
use crate::utils::headers::{self, HeaderError};

use super::error::bad_header;

#[derive(Deserialize)]
struct Channel {
    provider: String,
    name: String,
}

pub fn parse_channel(headers: &HeaderMap) -> Result<TwitchChannelName, Error> {
    headers::fields(headers, "nightbot-channel")
        .and_then(|channel| twitch_name(channel).ok_or(HeaderError::Invalid))
        .map_err(|error| bad_header("channel", error))
}

fn twitch_name(channel: Channel) -> Option<TwitchChannelName> {
    match channel.provider == "twitch" {
        true => TwitchChannelName::try_from(channel.name).ok(),
        false => None,
    }
}
