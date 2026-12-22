use axum::{
    Router,
    http::StatusCode,
    middleware::{from_fn, from_fn_with_state},
};

use crate::config::GlobalConfig;
use crate::endpoints::{age, ai, faceit};
use crate::middlewares::{person::extract_person, rate_limit};
use crate::sources::nightbot;
use crate::state::State;

pub fn init(
    state: State,
    global: GlobalConfig,
    faceit_rate_limit: rate_limit::Config,
    faceit_cache: faceit::cache::Config,
) -> Router {
    let faceit = || faceit::routes::init(state.faceit.clone(), faceit_rate_limit, faceit_cache);
    let normal = Router::new()
        .nest("/faceit", faceit())
        .layer(rate_limit::layer(global.rate_limit));
    let nightbot = Router::new()
        .merge(age::route::init())
        .merge(faceit())
        .merge(state.ai.map(ai::route::init).unwrap_or_default())
        .route_layer(from_fn_with_state(state.persons, extract_person))
        .route_layer(from_fn(nightbot::extract_twitch_channel))
        .fallback(|| async { StatusCode::NOT_FOUND })
        .layer(rate_limit::layer(global.rate_limit))
        .layer(from_fn(nightbot::silence_errors));
    Router::new()
        .nest("/api", normal)
        .nest("/api/nightbot", nightbot)
}
