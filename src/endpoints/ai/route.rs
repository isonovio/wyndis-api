use axum::{
    Extension, Router,
    extract::{Query, State},
    http::{HeaderMap, Uri},
    routing::get,
};
use serde::Deserialize;
use tracing::warn;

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
    let question = query.question.trim();
    if question.is_empty() {
        return Err(Error::bad_request("Missing question"));
    }
    let asker = parse_user(headers)?;
    Ok(Question {
        twitch_channel: channel.to_string(),
        asker: asker.display_name,
        asker_id: asker.id,
        question: question.to_owned(),
        response_url: parse_response_url(headers)?,
    })
}
