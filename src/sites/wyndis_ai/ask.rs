use axum::http::StatusCode;
use serde::Serialize;
use tracing::warn;

use crate::error::Error;
use crate::sites::twitch::TwitchUser;

use super::Client;

#[derive(Serialize)]
pub struct Question {
    pub twitch_channel: String,
    pub asker: TwitchUser,
    pub question: String,
    pub response_url: String,
}

impl Client {
    /// Submits the question;
    /// The answer will come back from its response URL later.
    pub async fn ask(&self, question: &Question) -> Result<(), Error> {
        let response = self.post("ask", question).await?;
        let status = response.status();
        if status != StatusCode::ACCEPTED {
            let reason = response.text().await.unwrap_or_default();
            warn!(%status, reason, "Question refused");
            return Err(Error::bad_gateway("Wyndis AI refused the question"));
        }
        Ok(())
    }
}
