use std::time::{Duration, Instant};

use anyhow::Result;
use tokio::{
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    task::JoinHandle,
};
use tracing::{error, warn};
use url::Url;

use crate::{LIFECYCLE, sites::discord::Webhook};

use super::{
    layer::AlertLayer,
    queue::{Line, Queue},
};

const TIME_BETWEEN_CHECKS: Duration = Duration::from_secs(10);

/// Starts posting in the background;
/// Without an address, alerts are off.
pub fn open(webhook_url: Option<Url>) -> Result<(AlertLayer, AlertPoster)> {
    let webhook = webhook_url.map(Webhook::new).transpose()?;
    let (tx, rx) = unbounded_channel();
    let layer = AlertLayer { tx: tx.downgrade() };
    let task = match webhook {
        Some(webhook) => tokio::spawn(Posting::new(webhook, rx).run()),
        None => tokio::spawn(warn_that_alerts_are_off(rx)),
    };
    Ok((layer, AlertPoster { tx, task }))
}

/// Holds the only strong sender, so dropping it ends the channel.
pub struct AlertPoster {
    tx: UnboundedSender<Line>,
    task: JoinHandle<()>,
}

impl AlertPoster {
    /// Waits until what is left is posted.
    pub async fn close(self) {
        drop(self.tx);
        if let Err(error) = self.task.await {
            error!(%error, "Alert poster failed");
        }
    }
}

/// Waits for the first line, because logging starts only after `open`.
async fn warn_that_alerts_are_off(mut rx: UnboundedReceiver<Line>) {
    if rx.recv().await.is_some() {
        warn!(target: LIFECYCLE, "DISCORD_WEBHOOK_URL is not set, so alerts are off");
    }
}

struct Posting {
    webhook: Webhook,
    rx: UnboundedReceiver<Line>,
    queue: Queue,
}

impl Posting {
    fn new(webhook: Webhook, rx: UnboundedReceiver<Line>) -> Self {
        let queue = Queue::default();
        Self { webhook, rx, queue }
    }

    async fn run(mut self) {
        let mut checks = tokio::time::interval(TIME_BETWEEN_CHECKS);
        loop {
            tokio::select! {
                biased;
                line = self.rx.recv() => match line {
                    Some(line) => self.queue.add(line),
                    None => break,
                },
                _ = checks.tick() => self.post_due().await,
            }
        }
        self.post_due().await;
    }

    async fn post_due(&mut self) {
        let now = Instant::now();
        while let Some(Line { callsite, text }) = self.queue.next_due(now) {
            if let Err(error) = self.webhook.post(&text).await {
                warn!(error = %format!("{error:#}"), "Alerts not posted");
                return;
            }
            self.queue.record_post(callsite, now);
        }
    }
}

#[cfg(test)]
#[path = "../tests/alerts/poster/tests.rs"]
mod tests;
