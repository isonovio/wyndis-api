use std::collections::HashMap;
use std::fmt;
use std::time::{Duration, Instant};

use indexmap::IndexMap;
use jiff::Timestamp;
use tracing::callsite::Identifier;

const TIME_BETWEEN_REPEATS: Duration = Duration::from_secs(60 * 60);

pub struct Line {
    pub callsite: Identifier,
    pub logged_at: Timestamp,
    pub text: String,
}

#[derive(Default)]
struct Alert {
    logged_at: Timestamp,
    text: String,
    count: usize,
}

impl fmt::Display for Alert {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let time = self.logged_at.strftime("%H:%M UTC");
        match self.count {
            1 => write!(f, "{} ({time})", self.text),
            count => write!(f, "{} ({count} times, last at {time})", self.text),
        }
    }
}

#[derive(Default)]
pub struct Queue {
    waiting: IndexMap<Identifier, Alert>,
    posted_at: HashMap<Identifier, Instant>,
}

impl Queue {
    pub fn add(&mut self, line: Line) {
        let alert = self.waiting.entry(line.callsite).or_default();
        alert.logged_at = line.logged_at;
        alert.text = line.text;
        alert.count += 1;
    }

    pub fn next_due(&self, now: Instant) -> Option<(Identifier, String)> {
        let (callsite, alert) =
            (self.waiting.iter()).find(|(callsite, _)| self.is_due(callsite, now))?;
        Some((callsite.clone(), alert.to_string()))
    }

    pub fn record_post(&mut self, callsite: Identifier, now: Instant) {
        self.waiting.shift_remove(&callsite);
        self.posted_at.insert(callsite, now);
    }

    fn is_due(&self, callsite: &Identifier, now: Instant) -> bool {
        (self.posted_at.get(callsite)).is_none_or(|posted| now - *posted >= TIME_BETWEEN_REPEATS)
    }
}

#[cfg(test)]
#[path = "../tests/alerts/queue/tests.rs"]
mod tests;
