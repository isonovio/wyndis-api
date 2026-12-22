use std::net::SocketAddr;

use anyhow::Result;
use axum::Router;
use clap::Parser;
use tokio::net::TcpListener;
use tracing::{error, info};

use wyndis_api::{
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
    } = Env::load()?;
    logging::init(log_filter);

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
    info!(target: "wyndis_api::lifecycle", address = %listener.local_addr()?, "listening");
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        error!(target: "wyndis_api::lifecycle", %error, "failed to listen for shutdown signal");
    }
}
