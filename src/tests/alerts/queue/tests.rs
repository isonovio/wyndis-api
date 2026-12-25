use tracing::{Metadata, callsite::Callsite, subscriber::Interest};

use super::*;

const SECOND: Duration = Duration::from_secs(1);

static FIRST: Place = Place(1);
static OTHER: Place = Place(2);

struct Place(#[expect(dead_code, reason = "a size gives each place its own address")] u8);

impl Callsite for Place {
    fn set_interest(&self, _: Interest) {}

    fn metadata(&self) -> &Metadata<'_> {
        unimplemented!()
    }
}

fn line(place: &'static Place, time: &str, text: &str) -> Line {
    Line {
        callsite: Identifier(place),
        logged_at: format!("2026-12-19T{time}:00Z").parse().unwrap(),
        text: text.to_owned(),
    }
}

fn post_due(queue: &mut Queue, now: Instant) -> Vec<String> {
    std::iter::from_fn(|| {
        let (callsite, text) = queue.next_due(now)?;
        queue.record_post(callsite, now);
        Some(text)
    })
    .collect()
}

#[test]
fn alerts_come_in_order_and_a_kind_repeats_after_an_hour_with_its_latest_text_and_time() {
    let (mut queue, now) = (Queue::default(), Instant::now());
    queue.add(line(&OTHER, "19:00", "other"));
    queue.add(line(&FIRST, "19:01", "first"));
    assert_eq!(
        post_due(&mut queue, now),
        ["other (19:00 UTC)", "first (19:01 UTC)"]
    );
    for (time, text) in [("19:02", "second"), ("19:03", "third")] {
        queue.add(line(&FIRST, time, text));
    }
    let an_hour_later = now + TIME_BETWEEN_REPEATS;
    assert!(post_due(&mut queue, an_hour_later - SECOND).is_empty());
    assert_eq!(
        post_due(&mut queue, an_hour_later),
        ["third (2 times, last at 19:03 UTC)"]
    );
    assert!(post_due(&mut queue, an_hour_later + TIME_BETWEEN_REPEATS).is_empty());
}

#[test]
fn an_alert_keeps_its_place_and_counts_on_until_its_post_is_recorded() {
    let (mut queue, now) = (Queue::default(), Instant::now());
    queue.add(line(&FIRST, "19:00", "older"));
    queue.add(line(&OTHER, "19:01", "other"));
    assert_eq!(queue.next_due(now).unwrap().1, "older (19:00 UTC)");
    queue.add(line(&FIRST, "19:02", "newer"));
    assert_eq!(
        post_due(&mut queue, now),
        ["newer (2 times, last at 19:02 UTC)", "other (19:01 UTC)"]
    );
}
