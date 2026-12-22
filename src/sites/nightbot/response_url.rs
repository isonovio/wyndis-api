use axum::http::HeaderMap;

use crate::error::Error;
use crate::utils::headers::{self, HeaderError};

use super::error::bad_header;

const PREFIX: &str = "https://api.nightbot.tv/1/channel/send/";

pub fn parse_response_url(headers: &HeaderMap) -> Result<String, Error> {
    headers::text(headers, "nightbot-response-url")
        .and_then(validated)
        .map_err(|error| bad_header("response URL", error))
}

fn validated(url: &str) -> Result<String, HeaderError> {
    match url.starts_with(PREFIX) {
        false => Err(HeaderError::Invalid),
        true => Ok(url.to_owned()),
    }
}

#[cfg(test)]
#[path = "../../tests/sites/nightbot/response_url/tests.rs"]
mod tests;
