use std::time::Duration;

use reqwest::Response;
use serde::Serialize;
use tracing::warn;
use url::Url;

use crate::error::Error;

use super::Config;

#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    base_url: Url,
}

impl Client {
    pub fn new(config: Config) -> anyhow::Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(config.timeout_secs.get()))
                .build()?,
            base_url: config.url,
        })
    }

    pub(super) async fn post(&self, path: &str, body: &impl Serialize) -> Result<Response, Error> {
        let url = format!("{}{path}", self.base_url);
        (self.http.post(url).json(body).send().await)
            .inspect_err(|error| warn!(?error, "Wyndis AI request failed"))
            .map_err(|error| match error.is_timeout() {
                true => Error::gateway_timeout("Wyndis AI timed out"),
                false => Error::bad_gateway("Wyndis AI unreachable"),
            })
    }
}
