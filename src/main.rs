use std::net::SocketAddr;
use std::path::PathBuf;

use anyhow::Result;
use axum::Router;
use clap::Parser;
use tokio::net::TcpListener;
use tracing::{error, info};

use wyndis_api::{
    LIFECYCLE, alerts,
    args::Args,
    config::Config,
    env::Env,
    logging, routes,
    state::{Ai, State},
};

#[tokio::main]
async fn main() -> Result<()> {
    let Args { config } = Args::parse();

    let Env {
        log_filter,
        ai_route_key,
        discord_webhook_url,
    } = Env::load()?;
    let (alert_layer, alert_poster) = alerts::open(discord_webhook_url)?;
    logging::init(log_filter, alert_layer);

    let outcome = run(config, ai_route_key).await;
    if let Err(error) = &outcome {
        error!(target: LIFECYCLE, error = %format!("{error:#}"), "stopped");
    }
    alert_poster.close().await;
    outcome
}

async fn run(config: PathBuf, ai_route_key: Option<String>) -> Result<()> {
    let Config {
        bind_addr,
        global,
        faceit,
        ai,
        persons,
    } = Config::load(config)?;

    let ai = Ai::load(ai, ai_route_key)?;
    let state = State::new(persons, faceit.client, ai)?;

    let router = routes::init(state, global, faceit.rate_limit, faceit.cache);
    serve(bind_addr, router).await
}

async fn serve(addr: SocketAddr, router: Router) -> Result<()> {
    let listener = TcpListener::bind(addr).await?;
    info!(target: LIFECYCLE, address = %listener.local_addr()?, "listening");
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        error!(target: LIFECYCLE, %error, "failed to listen for shutdown signal");
    }
}
