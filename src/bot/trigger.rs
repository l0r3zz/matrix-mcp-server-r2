//! Trigger prefixes and the event decision order.
//!
//! Prefixes come from the session Matrix user id. This module does not open a
//! socket and does not name a fleet instance.

/// Processed event ids kept in memory and on disk. Newest stay at the end.
pub const MAX_PROCESSED_EVENT_IDS: usize = 1000;

const STALE_AFTER_MS: i64 = 300_000;

/// Content field set on every `m.room.message` this process sends.
pub const AGENT_MESSAGE_FIELD: &str = "com.agentmatrix.bot";

/// One timeline event, already decrypted when decryption succeeded.
pub struct Incoming<'a> {
    pub event_id: &'a str,
    pub sender: &'a str,
    pub origin_server_ts: i64,
    /// `true` when the readable type is `m.room.message`.
    pub is_room_message: bool,
    pub msgtype: Option<&'a str>,
    pub body: Option<&'a str>,
    /// Set when decryption failed. The message body is not available.
    pub decrypt_error: Option<&'a str>,
    /// Raw `m.image` content JSON. Absent on every other event.
    pub image_content: Option<&'a str>,
    /// Raw `m.file` content JSON. Absent on every other event.
    pub file_content: Option<&'a str>,
    /// `true` when the content was sent by this dispatcher.
    pub from_agent: bool,
}

/// What the dispatcher does with one event. The first match wins.
#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    DropSelf,
    DropDuplicate,
    DropStale,
    DropNotText,
    /// Decryption failed. Carries the event id and reason, and no message body.
    UnableToDecrypt {
        event_id: String,
        reason: String,
    },
    NoTrigger,
    FastReply(String),
    /// A trigger that is not a fast command. Phase 3 does not send it.
    Dispatch(String),
    /// One triggered `m.image`. `caption` is the trimmed remainder and may be empty.
    /// An image is never a fast reply.
    ImagePrompt {
        caption: String,
    },
    /// One `m.file` in a two-member room. `caption` may be empty or the file name.
    /// A file prompt is never a fast reply.
    FilePrompt {
        caption: String,
    },
}

impl Decision {
    /// Reply body, when this decision sends one.
    #[cfg(test)]
    pub fn reply_body(&self) -> Option<&str> {
        match self {
            Decision::FastReply(body) => Some(body),
            Decision::DropSelf
            | Decision::DropDuplicate
            | Decision::DropStale
            | Decision::DropNotText
            | Decision::UnableToDecrypt { .. }
            | Decision::NoTrigger
            | Decision::Dispatch(_)
            | Decision::ImagePrompt { .. }
            | Decision::FilePrompt { .. } => None,
        }
    }

    /// Duplicate ids are already stored. Every other decision is recorded.
    pub fn record_event_id(&self) -> bool {
        !matches!(self, Decision::DropDuplicate)
    }

    /// Agent Zero work is claimed only after the reply is posted.
    /// A timed-out turn must not become a permanent duplicate.
    pub fn claim_after_reply(&self) -> bool {
        matches!(
            self,
            Decision::Dispatch(_) | Decision::ImagePrompt { .. } | Decision::FilePrompt { .. }
        )
    }
}

/// Localpart of a Matrix user id, without the leading `@`.
pub fn agent_short(user_id: &str) -> String {
    user_id
        .split(':')
        .next()
        .unwrap_or(user_id)
        .trim_start_matches('@')
        .to_string()
}

/// Prefixes for `user_id`. A non-empty display name that differs from the
/// localpart adds three more. A prefix is required in every room except one
/// with exactly two joined members.
pub fn prefixes(user_id: &str, display_name: &str) -> Vec<String> {
    let short = agent_short(user_id);
    let mut prefixes = vec![
        format!("{short}:"),
        format!("{short},"),
        format!("@{short}"),
        "@all-agents:".to_string(),
        "@all-agents,".to_string(),
    ];
    let display = display_name.trim();
    if !display.is_empty() && !display.eq_ignore_ascii_case(&short) {
        prefixes.push(format!("{display}:"));
        prefixes.push(format!("{display},"));
        prefixes.push(format!("@{display}"));
    }
    prefixes
}

/// Replace Element mention pills with the plain `@user:server` text.
pub fn strip_mention_pills(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let len = chars.len();
    let mut index = 0;
    while index < len {
        if chars[index] == '[' && index + 1 < len && chars[index + 1] == '@' {
            if let Some(relative_close) = chars[index..].iter().position(|c| *c == ']') {
                let bracket_close = index + relative_close;
                let after = bracket_close + 1;
                if after < len && chars[after] == '(' {
                    if let Some(relative_paren) = chars[after..].iter().position(|c| *c == ')') {
                        let paren_close = after + relative_paren;
                        let link: String = chars[after + 1..paren_close].iter().collect();
                        if link.starts_with("https://matrix.to/") {
                            let mention: String = chars[index + 1..bracket_close].iter().collect();
                            result.push_str(&mention);
                            index = paren_close + 1;
                            continue;
                        }
                    }
                }
            }
        }
        result.push(chars[index]);
        index += 1;
    }
    result
}

/// `true` when `content` carries [`AGENT_MESSAGE_FIELD`].
pub fn is_agent_message(content: Option<&serde_json::Value>) -> bool {
    content
        .and_then(|value| value.get(AGENT_MESSAGE_FIELD))
        .and_then(serde_json::Value::as_bool)
        == Some(true)
}

/// The same content plus [`AGENT_MESSAGE_FIELD`], so another agent does not
/// treat this reply as a new prompt.
pub fn mark_agent_message(content: &impl serde::Serialize) -> Option<serde_json::Value> {
    let mut value = serde_json::to_value(content).ok()?;
    value.as_object_mut()?.insert(
        AGENT_MESSAGE_FIELD.to_string(),
        serde_json::Value::Bool(true),
    );
    Some(value)
}

/// Remainder after the first matching prefix, trimmed. `None` when no prefix matches.
pub fn triggered_remainder(body: &str, prefixes: &[String]) -> Option<String> {
    let stripped = strip_mention_pills(body).trim().to_string();
    if stripped.is_empty() {
        return None;
    }
    let lower = stripped.to_lowercase();
    for prefix in prefixes {
        let prefix_lower = prefix.to_lowercase();
        if lower.starts_with(&prefix_lower) {
            let remainder: String = stripped.chars().skip(prefix.chars().count()).collect();
            return Some(remainder.trim().to_string());
        }
    }
    None
}

/// Append `event_id` and drop from the front past 1000. An empty id is ignored.
pub fn push_processed(ids: &mut Vec<String>, event_id: &str) {
    if event_id.is_empty() {
        return;
    }
    ids.push(event_id.to_string());
    if ids.len() > MAX_PROCESSED_EVENT_IDS {
        let drop_count = ids.len() - MAX_PROCESSED_EVENT_IDS;
        ids.drain(0..drop_count);
    }
}

/// Prompt text for one body.
///
/// A matching prefix wins in every room. In a direct room the whole body is
/// the prompt when no prefix matches, unless this process sent the message.
fn prompt_body(body: &str, prefixes: &[String], direct: bool, from_agent: bool) -> Option<String> {
    if let Some(remainder) = triggered_remainder(body, prefixes) {
        return Some(remainder);
    }
    if direct && !from_agent {
        let stripped = strip_mention_pills(body);
        let trimmed = stripped.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    None
}

/// Classify one event. `processed` is the list already stored, newest at the end.
///
/// `direct` is true only for a room with exactly two joined members. Those
/// rooms accept the other member's text with no prefix.
pub fn classify(
    event: &Incoming<'_>,
    session_user_id: &str,
    prefixes: &[String],
    identity: &str,
    processed: &[String],
    now_ms: i64,
    direct: bool,
) -> Decision {
    if event.sender == session_user_id {
        return Decision::DropSelf;
    }
    if !event.event_id.is_empty() && processed.iter().any(|id| id == event.event_id) {
        return Decision::DropDuplicate;
    }
    if now_ms
        .checked_sub(event.origin_server_ts)
        .is_some_and(|age| age > STALE_AFTER_MS)
    {
        return Decision::DropStale;
    }
    if let Some(reason) = event.decrypt_error {
        return Decision::UnableToDecrypt {
            event_id: event.event_id.to_string(),
            reason: reason.to_string(),
        };
    }
    if event.is_room_message && event.msgtype == Some("m.image") {
        let Some(remainder) =
            prompt_body(event.body.unwrap_or(""), prefixes, direct, event.from_agent)
        else {
            return Decision::NoTrigger;
        };
        return Decision::ImagePrompt { caption: remainder };
    }
    if event.is_room_message && event.msgtype == Some("m.file") {
        if direct && !event.from_agent {
            let caption = event.body.unwrap_or("").trim().to_string();
            return Decision::FilePrompt { caption };
        }
        return Decision::DropNotText;
    }
    if !event.is_room_message || event.msgtype != Some("m.text") {
        return Decision::DropNotText;
    }
    let Some(remainder) = prompt_body(event.body.unwrap_or(""), prefixes, direct, event.from_agent)
    else {
        return Decision::NoTrigger;
    };
    if remainder.is_empty() {
        return Decision::NoTrigger;
    }
    if let Some(reply) = fast_reply(&remainder, identity, session_user_id) {
        return Decision::FastReply(reply);
    }
    Decision::Dispatch(remainder)
}

fn fast_reply(remainder: &str, identity: &str, user_id: &str) -> Option<String> {
    match remainder.trim().to_lowercase().as_str() {
        "ping" => Some("PONG".to_string()),
        "hello" => Some(format!("Hello! I'm {identity}, online and ready.")),
        "whoami" => Some(format!("I'm {identity} ({user_id}).")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SESSION: &str = "@agent0-5:example.com";
    const OTHER: &str = "@other:example.com";
    const IDENTITY: &str = "Agent Zero";

    fn text<'a>(sender: &'a str, body: &'a str) -> Incoming<'a> {
        Incoming {
            event_id: "$evt",
            sender,
            origin_server_ts: 1_000_000,
            is_room_message: true,
            msgtype: Some("m.text"),
            body: Some(body),
            decrypt_error: None,
            image_content: None,
            file_content: None,
            from_agent: false,
        }
    }

    #[test]
    fn prefixes_come_from_each_user_id() {
        let session = prefixes(SESSION, "");
        let other = prefixes(OTHER, "");
        assert!(session.iter().any(|prefix| prefix == "agent0-5:"));
        assert!(session.iter().any(|prefix| prefix == "@all-agents:"));
        assert!(other.iter().any(|prefix| prefix == "other:"));
        assert!(!other.iter().any(|prefix| prefix == "agent0-5:"));
        assert_eq!(prefixes(SESSION, "agent0-5").len(), session.len());
        assert!(prefixes(SESSION, "Galadriel")
            .iter()
            .any(|prefix| prefix == "Galadriel:"));
    }

    #[test]
    fn mention_pills_become_plain_mentions() {
        let pill = "[@agent0-5:example.com](https://matrix.to/#/@agent0-5:example.com)";
        assert_eq!(strip_mention_pills(pill), "@agent0-5:example.com");
        let body = format!("{pill} ping");
        let remainder = triggered_remainder(&body, &prefixes(SESSION, "")).expect("prefix");
        assert!(remainder.contains("ping"));
    }

    #[test]
    fn prefix_match_is_case_insensitive() {
        let decision = classify(
            &text("@other:example.com", "AGENT0-5: PiNg"),
            SESSION,
            &prefixes(SESSION, ""),
            IDENTITY,
            &[],
            1_000_000,
            false,
        );
        assert_eq!(decision, Decision::FastReply("PONG".to_string()));
        assert_eq!(
            classify(
                &text("@other:example.com", "agent0-5: hello"),
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                false
            ),
            Decision::FastReply("Hello! I'm Agent Zero, online and ready.".to_string())
        );
        assert_eq!(
            classify(
                &text("@other:example.com", "@all-agents, whoami"),
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                false
            ),
            Decision::FastReply(format!("I'm {IDENTITY} ({SESSION})."))
        );
    }

    #[test]
    fn processed_ids_drop_from_the_front_past_1000() {
        let mut ids: Vec<String> = (0..1000).map(|n| format!("$e{n}")).collect();
        push_processed(&mut ids, "$e1000");
        assert_eq!(ids.len(), 1000);
        assert_eq!(ids.first().map(String::as_str), Some("$e1"));
        assert_eq!(ids.last().map(String::as_str), Some("$e1000"));
    }

    #[test]
    fn stale_event_is_dropped_past_300000_ms() {
        let event = text("@other:example.com", "agent0-5: ping");
        assert_eq!(
            classify(
                &event,
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_300_000,
                false
            ),
            Decision::FastReply("PONG".to_string())
        );
        let stale = Incoming {
            origin_server_ts: 1_000_000,
            ..event
        };
        assert_eq!(
            classify(
                &stale,
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000 + 300_001,
                false
            ),
            Decision::DropStale
        );
    }

    #[test]
    fn agent_zero_work_is_claimed_after_the_reply() {
        let dispatch = Decision::Dispatch("ping".to_string());
        assert!(dispatch.claim_after_reply());
        assert!(dispatch.record_event_id());
        let image = Decision::ImagePrompt {
            caption: String::new(),
        };
        assert!(image.claim_after_reply());
        let file = Decision::FilePrompt {
            caption: String::new(),
        };
        assert!(file.claim_after_reply());
        assert!(file.reply_body().is_none());
        assert!(!Decision::FastReply("PONG".to_string()).claim_after_reply());
        assert!(!Decision::DropDuplicate.claim_after_reply());
    }

    #[test]
    fn self_sender_is_dropped() {
        let decision = classify(
            &text(SESSION, "agent0-5: ping"),
            SESSION,
            &prefixes(SESSION, ""),
            IDENTITY,
            &[],
            1_000_000,
            false,
        );
        assert_eq!(decision, Decision::DropSelf);
        assert!(decision.record_event_id());
        assert!(decision.reply_body().is_none());
    }

    #[test]
    fn non_text_is_dropped() {
        let event = Incoming {
            msgtype: Some("m.notice"),
            ..text("@other:example.com", "agent0-5: ping")
        };
        assert_eq!(
            classify(
                &event,
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                false
            ),
            Decision::DropNotText
        );
    }

    #[test]
    fn unable_to_decrypt_has_event_id_and_reason_and_no_body() {
        let event = Incoming {
            event_id: "$secret",
            sender: "@other:example.com",
            origin_server_ts: 1_000_000,
            is_room_message: false,
            msgtype: None,
            body: None,
            decrypt_error: Some("missing_key"),
            image_content: None,
            file_content: None,
            from_agent: false,
        };
        let decision = classify(
            &event,
            SESSION,
            &prefixes(SESSION, ""),
            IDENTITY,
            &[],
            1_000_000,
            false,
        );
        match &decision {
            Decision::UnableToDecrypt { event_id, reason } => {
                assert_eq!(event_id, "$secret");
                assert_eq!(reason, "missing_key");
            }
            other => panic!("expected unable to decrypt, got {other:?}"),
        }
        assert!(decision.reply_body().is_none());
    }

    #[test]
    fn bare_ping_and_other_users_prefix_are_not_triggers() {
        let session_prefixes = prefixes(SESSION, "");
        assert_eq!(
            classify(
                &text("@other:example.com", "ping"),
                SESSION,
                &session_prefixes,
                IDENTITY,
                &[],
                1_000_000,
                false
            ),
            Decision::NoTrigger
        );
        assert_eq!(
            classify(
                &text("@other:example.com", "agent0-5: what is the time"),
                SESSION,
                &session_prefixes,
                IDENTITY,
                &["$evt".to_string()],
                1_000_000,
                false
            ),
            Decision::DropDuplicate
        );
        assert_eq!(
            classify(
                &text("@agent0-5:example.com", "other: ping"),
                OTHER,
                &prefixes(OTHER, ""),
                IDENTITY,
                &[],
                1_000_000,
                false
            ),
            Decision::FastReply("PONG".to_string())
        );
    }

    #[test]
    fn a_question_is_recognized_and_has_no_reply_body() {
        let decision = classify(
            &text("@other:example.com", "agent0-5: what is the time"),
            SESSION,
            &prefixes(SESSION, ""),
            IDENTITY,
            &[],
            1_000_000,
            false,
        );
        assert_eq!(decision, Decision::Dispatch("what is the time".to_string()));
        assert!(decision.reply_body().is_none());
    }

    fn image<'a>(body: &'a str, msgtype: &'a str) -> Incoming<'a> {
        Incoming {
            msgtype: Some(msgtype),
            ..text(OTHER, body)
        }
    }

    #[test]
    fn an_image_without_a_prefix_is_ignored() {
        let event = image("photo.png", "m.image");
        assert_eq!(
            classify(
                &event,
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                false
            ),
            Decision::NoTrigger
        );
    }

    #[test]
    fn an_image_prefix_with_an_empty_remainder_is_an_image_prompt() {
        let event = image("agent0-5:", "m.image");
        assert_eq!(
            classify(
                &event,
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                false
            ),
            Decision::ImagePrompt {
                caption: String::new()
            }
        );
    }

    #[test]
    fn ping_hello_and_whoami_on_an_image_are_not_fast_replies() {
        for body in ["agent0-5: ping", "agent0-5: hello", "agent0-5: whoami"] {
            let event = image(body, "m.image");
            let decision = classify(
                &event,
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                false,
            );
            assert!(
                matches!(decision, Decision::ImagePrompt { .. }),
                "{body} was {decision:?}"
            );
        }
    }

    #[test]
    fn a_file_video_or_audio_message_stays_dropped() {
        for msgtype in ["m.file", "m.video", "m.audio"] {
            let event = image("agent0-5: look", msgtype);
            assert_eq!(
                classify(
                    &event,
                    SESSION,
                    &prefixes(SESSION, ""),
                    IDENTITY,
                    &[],
                    1_000_000,
                    false
                ),
                Decision::DropNotText,
                "{msgtype}"
            );
        }
    }

    #[test]
    fn a_two_member_file_is_a_file_prompt_including_an_empty_body() {
        for body in ["", "notes.pdf", "please read this"] {
            let event = image(body, "m.file");
            assert_eq!(
                classify(
                    &event,
                    SESSION,
                    &prefixes(SESSION, ""),
                    IDENTITY,
                    &[],
                    1_000_000,
                    true
                ),
                Decision::FilePrompt {
                    caption: body.to_string()
                },
                "{body:?}"
            );
        }
    }

    #[test]
    fn a_file_in_a_larger_room_stays_dropped_even_when_the_caption_addresses_the_agent() {
        let event = image("agent0-5: look", "m.file");
        assert_eq!(
            classify(
                &event,
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                false
            ),
            Decision::DropNotText
        );
    }

    #[test]
    fn audio_and_video_stay_dropped_in_a_two_member_room() {
        for msgtype in ["m.video", "m.audio"] {
            let event = image("clip", msgtype);
            assert_eq!(
                classify(
                    &event,
                    SESSION,
                    &prefixes(SESSION, ""),
                    IDENTITY,
                    &[],
                    1_000_000,
                    true
                ),
                Decision::DropNotText,
                "{msgtype}"
            );
        }
    }

    #[test]
    fn an_image_stays_on_the_image_path_in_a_two_member_room() {
        let event = image("photo.png", "m.image");
        assert_eq!(
            classify(
                &event,
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                true
            ),
            Decision::ImagePrompt {
                caption: "photo.png".to_string()
            }
        );
    }

    #[test]
    fn an_image_that_failed_to_decrypt_stays_unable_to_decrypt() {
        let event = Incoming {
            event_id: "$secret",
            sender: OTHER,
            origin_server_ts: 1_000_000,
            is_room_message: true,
            msgtype: Some("m.image"),
            body: Some("agent0-5: look"),
            decrypt_error: Some("missing_key"),
            image_content: None,
            file_content: None,
            from_agent: false,
        };
        match classify(
            &event,
            SESSION,
            &prefixes(SESSION, ""),
            IDENTITY,
            &[],
            1_000_000,
            false,
        ) {
            Decision::UnableToDecrypt { event_id, reason } => {
                assert_eq!(event_id, "$secret");
                assert_eq!(reason, "missing_key");
            }
            other => panic!("expected unable to decrypt, got {other:?}"),
        }
    }

    #[test]
    fn a_direct_room_accepts_text_without_a_prefix() {
        let decision = classify(
            &text(OTHER, "ping"),
            SESSION,
            &prefixes(SESSION, ""),
            IDENTITY,
            &[],
            1_000_000,
            true,
        );
        assert_eq!(decision, Decision::FastReply("PONG".to_string()));
        assert_eq!(
            classify(
                &text(OTHER, "what is the time"),
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                true,
            ),
            Decision::Dispatch("what is the time".to_string())
        );
        assert_eq!(
            classify(
                &text(OTHER, "agent0-5: hello"),
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                true,
            ),
            Decision::FastReply("Hello! I'm Agent Zero, online and ready.".to_string())
        );
    }

    #[test]
    fn a_direct_room_ignores_an_unprefixed_agent_message() {
        let mut event = text(OTHER, "PONG");
        event.from_agent = true;
        assert_eq!(
            classify(
                &event,
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                true,
            ),
            Decision::NoTrigger
        );
        let mut addressed = text(OTHER, "agent0-5: ping");
        addressed.from_agent = true;
        assert_eq!(
            classify(
                &addressed,
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                true,
            ),
            Decision::FastReply("PONG".to_string())
        );
    }

    #[test]
    fn a_direct_room_accepts_an_image_without_a_prefix() {
        let event = image("photo.png", "m.image");
        assert_eq!(
            classify(
                &event,
                SESSION,
                &prefixes(SESSION, ""),
                IDENTITY,
                &[],
                1_000_000,
                true,
            ),
            Decision::ImagePrompt {
                caption: "photo.png".to_string()
            }
        );
    }

    #[test]
    fn an_agent_message_field_marks_and_detects_our_content() {
        let content = ruma::events::room::message::RoomMessageEventContent::text_plain("PONG");
        let marked = mark_agent_message(&content).expect("content");
        assert_eq!(
            marked
                .get(AGENT_MESSAGE_FIELD)
                .and_then(serde_json::Value::as_bool),
            Some(true)
        );
        assert!(is_agent_message(Some(&marked)));
        assert!(!is_agent_message(Some(
            &serde_json::json!({"body": "ping"})
        )));
    }
}
