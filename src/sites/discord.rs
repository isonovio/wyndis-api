use std::time::Duration;

use anyhow::Result;
use serde_json::json;
use url::Url;

const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_MESSAGE_CHARS: usize = 2000;
const WITHOUT_LINK_PREVIEWS: u32 = 1 << 2;

#[derive(Clone)]
pub struct Webhook {
    http: reqwest::Client,
    url: Url,
}

impl Webhook {
    pub fn new(url: Url) -> Result<Self> {
        let http = reqwest::Client::builder().timeout(TIMEOUT).build()?;
        Ok(Self { http, url })
    }

    pub async fn post(&self, text: &str) -> Result<()> {
        let message = json!({
            "content": text.chars().take(MAX_MESSAGE_CHARS).collect::<String>(),
            "allowed_mentions": {"parse": []},
            "flags": WITHOUT_LINK_PREVIEWS,
        });
        (self.http.post(self.url.clone()).json(&message).send().await)
            .and_then(|response| response.error_for_status())
            .map_err(|error| error.without_url())?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "../tests/sites/discord/tests.rs"]
mod tests;
