use axum::{
    Extension, Router,
    extract::{Query, State},
    http::{HeaderMap, Uri},
    routing::get,
};
use serde::Deserialize;
use tracing::{info, warn};

use crate::error::Error;
use crate::sites::nightbot::{parse_response_url, parse_user};
use crate::sites::twitch::TwitchChannelName;
use crate::sites::wyndis_ai::Question;
use crate::sources::nightbot::SILENCE;
use crate::state::Ai;

#[derive(Default, Deserialize)]
#[serde(default)]
struct AiQuery {
    key: String,
    question: String,
}

pub fn init(ai: Ai) -> Router {
    Router::new().route("/ai", get(ask)).with_state(ai)
}

async fn ask(
    State(ai): State<Ai>,
    Extension(channel): Extension<TwitchChannelName>,
    headers: HeaderMap,
    uri: Uri,
) -> Result<&'static str, Error> {
    let question = extract_question(&ai.route_key, &channel, &headers, &uri)
        .inspect_err(|error| warn!(%channel, %error, "Question rejected"))?;
    if question.question.is_empty() {
        info!(%channel, "Missing question");
        return Err(Error::bad_request("Missing question"));
    }
    ai.client.ask(&question).await?;
    Ok(SILENCE)
}

fn extract_question(
    route_key: &str,
    channel: &TwitchChannelName,
    headers: &HeaderMap,
    uri: &Uri,
) -> Result<Question, Error> {
    let Query(query) = Query::<AiQuery>::try_from_uri(uri)
        .map_err(|_| Error::bad_request("Invalid query parameters"))?;
    if query.key != route_key {
        return Err(Error::forbidden("Wrong key"));
    }
    Ok(Question {
        twitch_channel: channel.to_string(),
        asker: parse_user(headers)?,
        question: query.question.trim().to_owned(),
        response_url: parse_response_url(headers)?,
    })
}
