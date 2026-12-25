use std::sync::{
    Arc,
    atomic::{AtomicU16, Ordering},
};

use super::*;
use axum::{Json, Router, http::StatusCode, routing::post};
use serde_json::Value;
use tokio::{net::TcpListener, sync::mpsc};
use tracing::{info, instrument::WithSubscriber, subscriber::with_default};
use tracing_subscriber::{layer::SubscriberExt, registry};

struct Discord {
    url: Url,
    status: Arc<AtomicU16>,
    posts: mpsc::UnboundedReceiver<String>,
}

impl Discord {
    async fn start() -> Self {
        let status = Arc::new(AtomicU16::new(204));
        let (sender, posts) = mpsc::unbounded_channel();
        let reply = status.clone();
        let receive = move |Json(message): Json<Value>| async move {
            let status = StatusCode::from_u16(reply.load(Ordering::SeqCst)).unwrap();
            if status.is_success() {
                let content = message["content"].as_str().unwrap().to_owned();
                sender.send(content).unwrap();
            }
            status
        };
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let app = Router::new().route("/", post(receive));
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let url = url.parse().unwrap();
        Self { url, status, posts }
    }

    fn posted(&mut self) -> Vec<String> {
        std::iter::from_fn(|| self.posts.try_recv().ok())
            .map(with_a_fixed_time)
            .collect()
    }
}

fn with_a_fixed_time(post: String) -> String {
    const TIME: &str = "19:00 UTC)";
    let (text, time) = post.split_at(post.len() - TIME.len());
    assert!(time.ends_with(" UTC)"), "{post}");
    format!("{text}{TIME}")
}

fn warn_about(id: u32) {
    warn!(id, reason = %"gone\ndetails", "Match lost");
}

#[tokio::test]
async fn warnings_errors_and_lifecycle_lines_are_posted_with_their_fields_and_others_are_not() {
    let mut discord = Discord::start().await;
    let (layer, poster) = open(Some(discord.url.clone())).unwrap();
    with_default(registry().with(layer), || {
        info!("Quiet");
        warn_about(1);
        warn_about(2);
        error!("Broken");
        info!(target: LIFECYCLE, port = 3000, "listening");
    });
    poster.close().await;
    let target = module_path!();
    assert_eq!(
        discord.posted(),
        [
            format!("WARN {target} Match lost id=2 reason=gone (2 times, last at 19:00 UTC)"),
            format!("ERROR {target} Broken (19:00 UTC)"),
            "INFO wyndis_api::lifecycle listening port=3000 (19:00 UTC)".to_owned(),
        ]
    );
}

#[tokio::test]
async fn lines_are_posted_while_the_poster_is_open_and_once_only() {
    let mut discord = Discord::start().await;
    let (layer, poster) = open(Some(discord.url.clone())).unwrap();
    with_default(registry().with(layer), || error!("Broken"));
    assert!(discord.posts.recv().await.unwrap().contains("Broken ("));
    poster.close().await;
    assert!(discord.posted().is_empty());
}

#[tokio::test]
async fn what_could_not_be_posted_is_posted_later_with_the_reason() {
    let mut discord = Discord::start().await;
    let (tx, rx) = unbounded_channel();
    let layer = AlertLayer { tx: tx.downgrade() };
    let mut posting = Posting::new(Webhook::new(discord.url.clone()).unwrap(), rx);
    async {
        error!("Broken");
        posting.queue.add(posting.rx.recv().await.unwrap());
        discord.status.store(503, Ordering::SeqCst);
        posting.post_due().await;
        discord.status.store(204, Ordering::SeqCst);
        drop(tx);
        posting.run().await;
    }
    .with_subscriber(registry().with(layer))
    .await;
    let posted = discord.posted();
    assert_eq!(posted.len(), 2, "{posted:?}");
    assert!(posted[0].ends_with("Broken (19:00 UTC)"));
    assert!(posted[1].contains("Alerts not posted") && posted[1].contains("503"));
}

#[tokio::test]
async fn without_an_address_closing_waits_for_nothing() {
    let (layer, poster) = open(None).unwrap();
    with_default(registry().with(layer), || error!("Broken"));
    poster.close().await;
}
