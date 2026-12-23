use std::env::VarError;

use anyhow::{Context, Result};
use tracing_subscriber::EnvFilter;
use url::Url;

use crate::TARGET;

pub struct Env {
    pub log_filter: EnvFilter,
    pub ai_route_key: Option<String>,
    pub discord_webhook_url: Option<Url>,
}

impl Env {
    pub fn load() -> Result<Self> {
        Self::from_values(
            read_env("RUST_LOG")?.as_deref(),
            read_env("AI_ROUTE_KEY")?,
            read_env("DISCORD_WEBHOOK_URL")?,
        )
    }

    fn from_values(
        log_filter: Option<&str>,
        ai_route_key: Option<String>,
        discord_webhook_url: Option<String>,
    ) -> Result<Self> {
        Ok(Self {
            log_filter: EnvFilter::try_new(log_filter.unwrap_or(&format!("{TARGET}=info")))
                .context("invalid RUST_LOG filter")?,
            ai_route_key: ai_route_key.filter(|key| !key.is_empty()),
            discord_webhook_url: (discord_webhook_url.filter(|url| !url.is_empty()))
                .map(|url| url.parse())
                .transpose()
                .context("invalid DISCORD_WEBHOOK_URL")?,
        })
    }
}

fn read_env(name: &str) -> Result<Option<String>> {
    match std::env::var(name) {
        Ok(value) => Ok(Some(value)),
        Err(VarError::NotPresent) => Ok(None),
        Err(error) => Err(error).with_context(|| format!("{name} must be valid Unicode")),
    }
}

#[cfg(test)]
#[path = "tests/env/tests.rs"]
mod tests;
