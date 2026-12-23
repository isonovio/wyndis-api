use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use crate::alerts::AlertLayer;

pub fn init(filter: EnvFilter, alerts: AlertLayer) {
    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer())
        .with(alerts)
        .init();
}

#[cfg(test)]
#[path = "tests/logging/tests.rs"]
mod tests;
