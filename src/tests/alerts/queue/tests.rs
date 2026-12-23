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

fn line(place: &'static Place, text: &str) -> Line {
    Line {
        callsite: Identifier(place),
        text: text.to_owned(),
    }
}

fn post_due(queue: &mut Queue, now: Instant) -> Vec<String> {
    std::iter::from_fn(|| {
        let Line { callsite, text } = queue.next_due(now)?;
        queue.record_post(callsite, now);
        Some(text)
    })
    .collect()
}

#[test]
fn alerts_come_in_order_and_a_kind_repeats_after_an_hour_with_its_latest_text() {
    let (mut queue, now) = (Queue::default(), Instant::now());
    queue.add(line(&OTHER, "other"));
    queue.add(line(&FIRST, "first"));
    assert_eq!(post_due(&mut queue, now), ["other", "first"]);
    for text in ["second", "third"] {
        queue.add(line(&FIRST, text));
    }
    let an_hour_later = now + TIME_BETWEEN_REPEATS;
    assert!(post_due(&mut queue, an_hour_later - SECOND).is_empty());
    assert_eq!(post_due(&mut queue, an_hour_later), ["third (2 times)"]);
    assert!(post_due(&mut queue, an_hour_later + TIME_BETWEEN_REPEATS).is_empty());
}

#[test]
fn an_alert_keeps_its_place_and_counts_on_until_its_post_is_recorded() {
    let (mut queue, now) = (Queue::default(), Instant::now());
    queue.add(line(&FIRST, "older"));
    queue.add(line(&OTHER, "other"));
    assert_eq!(queue.next_due(now).unwrap().text, "older");
    queue.add(line(&FIRST, "newer"));
    assert_eq!(post_due(&mut queue, now), ["newer (2 times)", "other"]);
}
