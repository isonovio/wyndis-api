use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    body::Body,
    http::{Request, StatusCode},
    routing::post,
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;
use wyndis_api::{
    config::Config,
    routes,
    sites::wyndis_ai,
    state::{Ai, State},
};

const ASK: &str = "/api/nightbot/ai?key=secret&question=what%20rank%3F";
const CHANNEL: (&str, &str) = ("nightbot-channel", "provider=twitch&name=Qiyarah");
const USER: (&str, &str) = (
    "nightbot-user",
    "name=viewer_one&displayName=Viewer_One&provider=twitch&providerId=1001&userLevel=everyone",
);
const RESPONSE_URL: (&str, &str) = (
    "nightbot-response-url",
    "https://api.nightbot.tv/1/channel/send/abc",
);

struct Bot {
    url: String,
    asked: Arc<Mutex<Vec<Value>>>,
    server: tokio::task::JoinHandle<()>,
}

impl Bot {
    async fn replying(status: StatusCode, after: std::time::Duration) -> Self {
        let asked = Arc::new(Mutex::new(Vec::new()));
        let record = asked.clone();
        let ask = move |Json(question): Json<Value>| async move {
            record.lock().unwrap().push(question);
            tokio::time::sleep(after).await;
            status
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            axum::serve(listener, Router::new().route("/ask", post(ask)))
                .await
                .unwrap();
        });
        Self { url, asked, server }
    }

    async fn accepting() -> Self {
        Self::replying(StatusCode::ACCEPTED, Default::default()).await
    }

    fn asked(&self) -> Vec<Value> {
        self.asked.lock().unwrap().clone()
    }
}

impl Drop for Bot {
    fn drop(&mut self) {
        self.server.abort();
    }
}

fn app(bot_url: Option<&str>) -> Router {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("config.toml");
    let config = Config::load(path).unwrap();
    let (url, key) = match bot_url {
        Some(url) => (url.parse().unwrap(), Some("secret".into())),
        None => (config.ai.url, None),
    };
    let ai = wyndis_ai::Config {
        url,
        timeout_secs: 1.try_into().unwrap(),
    };
    let ai = Ai::load(ai, key).unwrap();
    let state = State::new(config.persons, config.faceit.client, ai).unwrap();
    routes::init(
        state,
        config.global,
        config.faceit.rate_limit,
        config.faceit.cache,
    )
}

async fn is_silent(app: &Router, uri: &str, headers: &[(&str, &str)]) -> bool {
    let request = (headers.iter()).fold(Request::builder().uri(uri), |request, (name, value)| {
        request.header(*name, *value)
    });
    let response = (app.clone())
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    status == StatusCode::OK && body == " "
}

#[tokio::test]
async fn a_question_reaches_the_bot_and_chat_stays_quiet() {
    let bot = Bot::accepting().await;
    let app = app(Some(&bot.url));
    assert!(is_silent(&app, ASK, &[CHANNEL, USER, RESPONSE_URL]).await);
    assert_eq!(
        bot.asked(),
        [json!({
            "twitch_channel": "qiyarah",
            "asker": {"id": "1001", "name": "viewer_one", "display_name": "Viewer_One"},
            "question": "what rank?",
            "response_url": RESPONSE_URL.1,
        })]
    );
}

#[tokio::test]
async fn what_is_not_a_question_from_nightbot_never_reaches_the_bot() {
    let bot = Bot::accepting().await;
    let app = app(Some(&bot.url));
    let all = vec![CHANNEL, USER, RESPONSE_URL];
    for uri in [
        "/api/nightbot/ai?question=hi",
        "/api/nightbot/ai?key=&question=hi",
        "/api/nightbot/ai?key=wrong&question=hi",
        "/api/nightbot/ai?key=secret",
        "/api/nightbot/ai?key=secret&question=%20",
        "/api/nightbot/ai?key=secret&question=a&question=b",
    ] {
        assert!(is_silent(&app, uri, &all).await, "{uri}");
    }
    let unknown = ("nightbot-channel", "provider=twitch&name=unknown");
    let elsewhere = ("nightbot-response-url", "https://example.com/send");
    for headers in [
        vec![USER, RESPONSE_URL],
        vec![unknown, USER, RESPONSE_URL],
        vec![CHANNEL, RESPONSE_URL],
        vec![CHANNEL, USER],
        vec![CHANNEL, USER, elsewhere],
    ] {
        assert!(is_silent(&app, ASK, &headers).await, "{headers:?}");
    }
    assert_eq!(bot.asked(), [] as [Value; 0]);
}

#[tokio::test]
async fn a_bot_that_refuses_hangs_or_is_gone_stays_silent() {
    let refusing = Bot::replying(StatusCode::BAD_REQUEST, Default::default()).await;
    let hanging = Bot::replying(StatusCode::ACCEPTED, std::time::Duration::from_secs(30)).await;
    let gone = String::from("http://127.0.0.1:1");
    for url in [&refusing.url, &hanging.url, &gone] {
        let app = app(Some(url));
        let answer = is_silent(&app, ASK, &[CHANNEL, USER, RESPONSE_URL]);
        let in_time = tokio::time::timeout(std::time::Duration::from_secs(5), answer).await;
        assert!(in_time.expect("the client gives up after a second"));
    }
    assert_eq!((refusing.asked().len(), hanging.asked().len()), (1, 1));
}

#[tokio::test]
async fn without_a_key_only_the_ai_route_is_off() {
    let app = app(None);
    assert!(is_silent(&app, ASK, &[CHANNEL, USER, RESPONSE_URL]).await);
    assert!(!is_silent(&app, "/api/nightbot/age", &[CHANNEL]).await);
}
