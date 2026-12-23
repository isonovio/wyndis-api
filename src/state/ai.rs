use anyhow::Result;
use tracing::warn;

use crate::{
    LIFECYCLE,
    sites::wyndis_ai::{Client, Config},
};

#[derive(Clone)]
pub struct Ai {
    pub client: Client,
    pub route_key: String,
}

impl Ai {
    /// `None` without a route key, which leaves the AI route off.
    pub fn load(config: Config, route_key: Option<String>) -> Result<Option<Self>> {
        let Some(route_key) = route_key else {
            warn!(target: LIFECYCLE, "AI_ROUTE_KEY is not set, so the AI route is off");
            return Ok(None);
        };
        let client = Client::new(config)?;
        Ok(Some(Self { client, route_key }))
    }
}
