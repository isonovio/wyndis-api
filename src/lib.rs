pub mod alerts;
pub mod args;
pub mod config;
pub mod endpoints;
pub mod env;
pub mod error;
pub mod logging;
pub mod middlewares;
pub mod models;
pub mod routes;
pub mod sites;
pub mod sources;
pub mod state;
pub mod utils;

pub const APP: &str = "Wyndis API";
pub const TARGET: &str = "wyndis_api";
pub const LIFECYCLE: &str = "wyndis_api::lifecycle";
