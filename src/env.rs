use std::env::VarError;

use anyhow::{Context, Result};
use tracing_subscriber::EnvFilter;

use crate::TARGET;

pub struct Env {
    pub log_filter: EnvFilter,
    pub ai_route_key: Option<String>,
}

impl Env {
    pub fn load() -> Result<Self> {
        Self::from_values(read_env("RUST_LOG")?.as_deref(), read_env("AI_ROUTE_KEY")?)
    }

    fn from_values(log_filter: Option<&str>, ai_route_key: Option<String>) -> Result<Self> {
        Ok(Self {
            log_filter: EnvFilter::try_new(log_filter.unwrap_or(&format!("{TARGET}=info")))
                .context("invalid RUST_LOG filter")?,
            ai_route_key: ai_route_key.filter(|key| !key.is_empty()),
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
