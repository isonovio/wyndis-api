use std::num::NonZeroU64;

use serde::Deserialize;
use smart_default::SmartDefault;
use url::Url;

#[derive(Clone, Debug, Deserialize, SmartDefault)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    #[default("http://wyndis-ai.internal:8080".parse().expect("a literal URL"))]
    pub url: Url,
    #[default(NonZeroU64::new(3).expect("nonzero"))]
    pub timeout_secs: NonZeroU64,
}
