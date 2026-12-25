use jiff::Timestamp;
use tokio::sync::mpsc::WeakUnboundedSender;
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::{
    Layer,
    fmt::{
        FormatFields,
        format::{DefaultFields, Writer},
    },
    layer::Context,
};

use crate::LIFECYCLE;

use super::queue::Line;

pub struct AlertLayer {
    pub(super) tx: WeakUnboundedSender<Line>,
}

/// Takes `WARN` and up, and every lifecycle line;
/// Determines kind by callsite.
impl<S: Subscriber> Layer<S> for AlertLayer {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let metadata = event.metadata();
        let (level, target) = (metadata.level(), metadata.target());
        if (*level <= Level::WARN || target == LIFECYCLE)
            && let Some(tx) = self.tx.upgrade()
        {
            // Nobody receives while alerts are off.
            let _ = tx.send(Line {
                callsite: metadata.callsite(),
                logged_at: Timestamp::now(),
                text: format!("{level} {target} {}", first_line(event)),
            });
        }
    }
}

fn first_line(event: &Event<'_>) -> String {
    let mut fields = String::new();
    DefaultFields::new()
        .format_fields(Writer::new(&mut fields), event)
        .expect("writing to a String cannot fail");
    fields.lines().next().unwrap_or_default().to_owned()
}
