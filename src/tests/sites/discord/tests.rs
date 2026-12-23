use super::*;
use axum::{Json, Router, http::StatusCode, routing::post};
use serde_json::Value;
use tokio::{net::TcpListener, sync::mpsc};

const SECRET: &str = "secret-token";

async fn webhook(status: StatusCode) -> (Webhook, mpsc::UnboundedReceiver<Value>) {
    let (sender, messages) = mpsc::unbounded_channel();
    let receive = move |Json(message): Json<Value>| async move {
        sender.send(message).unwrap();
        status
    };
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/{SECRET}", listener.local_addr().unwrap());
    let app = Router::new().route(&format!("/{SECRET}"), post(receive));
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (Webhook::new(url.parse().unwrap()).unwrap(), messages)
}

#[tokio::test]
async fn a_post_mentions_nobody_shows_no_preview_and_fits_a_message() {
    let (webhook, mut messages) = webhook(StatusCode::NO_CONTENT).await;
    webhook.post(&"é".repeat(2001)).await.unwrap();
    let expected =
        json!({"content": "é".repeat(2000), "allowed_mentions": {"parse": []}, "flags": 4});
    assert_eq!(messages.recv().await, Some(expected));
}

#[tokio::test]
async fn an_error_tells_what_failed_but_never_the_address() {
    let (refusing, _messages) = webhook(StatusCode::UNAUTHORIZED).await;
    let gone = Webhook::new(format!("http://127.0.0.1:1/{SECRET}").parse().unwrap()).unwrap();
    for (webhook, reason) in [(refusing, "401"), (gone, "error sending request")] {
        let error = webhook.post("hi").await.unwrap_err();
        assert!(format!("{error:#}").contains(reason), "{error:#}");
        for text in [format!("{error:#}"), format!("{error:?}")] {
            assert!(!text.contains(SECRET), "{text}");
        }
    }
}
