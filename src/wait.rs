//! Process-wide room-message observer for `send_and_wait`.
//!
//! The observer uses the shared client. It does not open a crypto store and
//! does not start a second sync loop.

use std::sync::OnceLock;
use tokio::sync::broadcast;

/// One later `m.room.message` published to waiters.
#[derive(Clone, Debug)]
pub struct ObservedMessage {
    /// Room that received the message.
    pub room_id: String,
    /// Event id of the message.
    pub event_id: String,
    /// Sender of the message.
    pub sender: String,
    /// Plain body. Not logged by the observer.
    pub body: String,
}

static BUS: OnceLock<broadcast::Sender<ObservedMessage>> = OnceLock::new();

fn bus() -> &'static broadcast::Sender<ObservedMessage> {
    BUS.get_or_init(|| broadcast::channel(256).0)
}

/// Subscribe to later room messages. Call this before sending.
pub fn subscribe() -> broadcast::Receiver<ObservedMessage> {
    bus().subscribe()
}

fn publish(message: ObservedMessage) {
    let _ = bus().send(message);
}

/// Register the process-wide observer on `client`.
///
/// Call this even when `BOT_ENABLED` is false. The observer does not depend on
/// `src/bot/` handlers.
pub fn register(client: &matrix_sdk::Client) {
    let _ = bus();
    register_plain(client);
    #[cfg(feature = "e2ee")]
    register_encrypted(client);
}

fn register_plain(client: &matrix_sdk::Client) {
    use ruma::events::room::message::SyncRoomMessageEvent;

    client.add_event_handler(
        |ev: SyncRoomMessageEvent, room: matrix_sdk::Room| async move {
            if let SyncRoomMessageEvent::Original(original) = ev {
                publish(ObservedMessage {
                    room_id: room.room_id().to_string(),
                    event_id: original.event_id.to_string(),
                    sender: original.sender.to_string(),
                    body: original.content.body().to_string(),
                });
            }
        },
    );
}

#[cfg(feature = "e2ee")]
fn register_encrypted(client: &matrix_sdk::Client) {
    use matrix_sdk::deserialized_responses::TimelineEventKind;
    use matrix_sdk::event_handler::RawEvent;
    use ruma::events::room::encrypted::OriginalSyncRoomEncryptedEvent;
    use ruma::serde::Raw;

    client.add_event_handler(
        move |ev: OriginalSyncRoomEncryptedEvent, raw: RawEvent, room: matrix_sdk::Room| async move {
            let _ = ev;
            let encrypted: Raw<OriginalSyncRoomEncryptedEvent> = Raw::from_json(raw.0);
            let Ok(timeline) = room.decrypt_event(&encrypted, None).await else {
                return;
            };
            if matches!(timeline.kind, TimelineEventKind::UnableToDecrypt { .. }) {
                return;
            }
            let raw_event = timeline.raw();
            let event_type = raw_event
                .get_field::<String>("type")
                .ok()
                .flatten()
                .unwrap_or_default();
            if event_type != "m.room.message" {
                return;
            }
            let content = raw_event
                .get_field::<serde_json::Value>("content")
                .ok()
                .flatten();
            let body = content
                .as_ref()
                .and_then(|value| value.get("body"))
                .and_then(serde_json::Value::as_str)
                .unwrap_or("")
                .to_string();
            let event_id = raw_event
                .get_field::<String>("event_id")
                .ok()
                .flatten()
                .unwrap_or_default();
            let sender = raw_event
                .get_field::<String>("sender")
                .ok()
                .flatten()
                .unwrap_or_default();
            publish(ObservedMessage {
                room_id: room.room_id().to_string(),
                event_id,
                sender,
                body,
            });
        },
    );
}

/// Default wait when the caller omits `timeoutSeconds`.
pub const DEFAULT_TIMEOUT_SECS: u64 = 60;
/// Minimum accepted `timeoutSeconds`.
pub const MIN_TIMEOUT_SECS: u64 = 1;
/// Maximum accepted `timeoutSeconds`.
pub const MAX_TIMEOUT_SECS: u64 = 300;

/// Parse `timeoutSeconds`. `None` means the 60-second default.
pub fn parse_timeout(timeout_seconds: Option<i64>) -> Result<std::time::Duration, &'static str> {
    let seconds = match timeout_seconds {
        None => DEFAULT_TIMEOUT_SECS,
        Some(value) if value < MIN_TIMEOUT_SECS as i64 => {
            return Err("timeoutSeconds must be between 1 and 300");
        }
        Some(value) if value > MAX_TIMEOUT_SECS as i64 => {
            return Err("timeoutSeconds must be between 1 and 300");
        }
        Some(value) => value as u64,
    };
    Ok(std::time::Duration::from_secs(seconds))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omitted_timeout_is_sixty_seconds() {
        assert_eq!(
            parse_timeout(None).expect("default"),
            std::time::Duration::from_secs(60)
        );
        assert!(parse_timeout(Some(0)).is_err());
        assert!(parse_timeout(Some(301)).is_err());
        assert_eq!(
            parse_timeout(Some(1)).expect("min"),
            std::time::Duration::from_secs(1)
        );
    }
}
