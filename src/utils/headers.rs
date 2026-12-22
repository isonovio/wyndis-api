use std::fmt;

use axum::http::HeaderMap;
use serde::de::DeserializeOwned;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeaderError {
    Missing,
    Invalid,
}

impl fmt::Display for HeaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Missing => "Missing",
            Self::Invalid => "Invalid",
        })
    }
}

pub fn text<'a>(headers: &'a HeaderMap, name: &str) -> Result<&'a str, HeaderError> {
    let value = headers.get(name).ok_or(HeaderError::Missing)?;
    value.to_str().map_err(|_| HeaderError::Invalid)
}

/// The fields of a header written like a URL query, `name=value&name=value`.
pub fn fields<T: DeserializeOwned>(headers: &HeaderMap, name: &str) -> Result<T, HeaderError> {
    serde_urlencoded::from_str(text(headers, name)?).map_err(|_| HeaderError::Invalid)
}

#[cfg(test)]
#[path = "../tests/utils/headers/tests.rs"]
mod tests;
