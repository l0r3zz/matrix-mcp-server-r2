//! Apply a [`Decision`](crate::bot::trigger::Decision) on the shared client.
//!
//! Fast replies are sent here. An Agent Zero question is spawned off this task
//! and posted once from here.

use super::agent_zero::{self, AgentZeroError, AgentZeroTurn};
use super::state::BotState;
use super::trigger::{self, Decision, Incoming};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

/// Values the message handler needs from process config.
pub struct Runtime {
    pub user_id: String,
    pub display_name: String,
    pub identity: String,
    pub a0_api_url: String,
    pub amctl_url: String,
    pub amctl_api_key: Option<String>,
    pub trusted_senders: Vec<String>,
    /// `true` only when `MODEL_ACCEPTS_IMAGES` is the string `true`.
    pub accepts_images: bool,
    /// Root of the Agent Zero chats tree, `<chats>/<context_id>/chat.json`.
    pub chats_dir: std::path::PathBuf,
    /// Rotate a room to a fresh context past this many bytes. `0` disables.
    pub context_cap_bytes: u64,
    pub state: Mutex<BotState>,
    pub trust: Mutex<super::trusted::TrustMemory>,
}

/// Classify, record, and send a fast reply. Agent Zero work runs on its own task.
pub async fn handle(room: &matrix_sdk::Room, ctx: &Arc<Runtime>, event: Incoming<'_>) {
    let prefixes = trigger::prefixes(&ctx.user_id, &ctx.display_name);
    let direct = room.joined_members_count() == 2;
    let decision = {
        let mut state = ctx.state.lock().await;
        let decision = trigger::classify(
            &event,
            &ctx.user_id,
            &prefixes,
            &ctx.identity,
            &state.processed_event_ids,
            now_ms(),
            direct,
        );
        if decision.claim_after_reply() {
            let fingerprint = message_fingerprint(&event);
            let extras = if event.body.unwrap_or("").is_empty() {
                Vec::new()
            } else {
                vec![fingerprint.as_str()]
            };
            if !state.begin_logical_reply(event.event_id, &extras) {
                tracing::info!(event_id = %event.event_id, "reply already in flight");
                return;
            }
        } else if decision.record_event_id() {
            trigger::push_processed(&mut state.processed_event_ids, event.event_id);
            if let Err(error) = state.save() {
                tracing::warn!("Could not save processed event ids: {error}");
            }
        }
        decision
    };
    match decision {
        Decision::FastReply(body) => {
            let content = ruma::events::room::message::RoomMessageEventContent::text_plain(body);
            if let Err(error) = send_marked(room, content).await {
                tracing::warn!(
                    room_id = %room.room_id(),
                    "Fast reply was not sent: {error}"
                );
            }
        }
        Decision::UnableToDecrypt { event_id, reason } => {
            tracing::warn!(
                event_id = %event_id,
                reason = %reason,
                "[Encrypted message - unable to decrypt ({reason})]"
            );
        }
        Decision::Dispatch(prompt) => {
            // The text task sends on this room after the handler returns.
            let room = room.clone();
            // The text task reads the runtime after the handler returns.
            let ctx = Arc::clone(ctx);
            let sender = event.sender.to_string();
            let event_id = event.event_id.to_string();
            tokio::spawn(async move {
                answer_with_agent_zero(room, ctx, sender, event_id, prompt).await;
            });
        }
        Decision::ImagePrompt { caption } => {
            // The image task sends on this room after the handler returns.
            let room = room.clone();
            // The image task reads the runtime after the handler returns.
            let ctx = Arc::clone(ctx);
            let sender = event.sender.to_string();
            let event_id = event.event_id.to_string();
            let content = event.image_content.unwrap_or("").to_string();
            tokio::spawn(async move {
                answer_image(room, ctx, sender, event_id, caption, content).await;
            });
        }
        Decision::FilePrompt { caption } => {
            // The file task sends on this room after the handler returns.
            let room = room.clone();
            // The file task reads the runtime after the handler returns.
            let ctx = Arc::clone(ctx);
            let sender = event.sender.to_string();
            let event_id = event.event_id.to_string();
            let content = event.file_content.unwrap_or("").to_string();
            tokio::spawn(async move {
                answer_file(room, ctx, sender, event_id, caption, content).await;
            });
        }
        Decision::DropSelf
        | Decision::DropDuplicate
        | Decision::DropStale
        | Decision::DropNotText
        | Decision::NoTrigger => {}
    }
}

async fn answer_with_agent_zero(
    room: matrix_sdk::Room,
    ctx: Arc<Runtime>,
    sender: String,
    event_id: String,
    prompt: String,
) {
    set_typing(&room, true).await;
    place_mark(&ctx, &room, &event_id, MARK_EYES).await;
    let room_id = room.room_id().to_string();
    let (state_dir, choice) = resolve_context(&ctx, &room_id).await;
    let context_id = choice.context_id;
    let prompt = with_rotation_note(prompt, choice.rotated);
    let turn = AgentZeroTurn {
        api_url: ctx.a0_api_url.clone(),
        state_dir,
        room_id: room_id.clone(),
        sender,
        prompt,
        identity: ctx.identity.clone(),
        user_id: ctx.user_id.clone(),
        image: None,
        file: None,
    };
    let outcome = agent_zero::ask(&turn, &context_id).await;
    let posted = match outcome {
        Ok(success) => {
            {
                let mut state = ctx.state.lock().await;
                if state.remember_context(&room_id, &success.context_id) {
                    if let Err(error) = state.save() {
                        tracing::warn!("Could not save room context: {error}");
                    }
                }
            }
            let posted = send_reply(&room, &success.reply).await;
            if posted {
                place_mark(&ctx, &room, &event_id, MARK_CHECK).await;
            }
            posted
        }
        Err(AgentZeroError::AgentZeroAuth { .. } | AgentZeroError::AgentZeroUnavailable) => {
            tracing::warn!(
                event_id = %event_id,
                "Agent Zero reply was not produced; event was not claimed"
            );
            false
        }
    };
    if !posted {
        place_mark(&ctx, &room, &event_id, MARK_FAIL).await;
    }
    settle_reply(&ctx, &event_id, posted).await;
    set_typing(&room, false).await;
}

const ERR_CAPABILITY: &str = "This agent cannot evaluate an image. The prompt was not evaluated.";
const ERR_COUNT: &str = "Only one image is supported. The prompt was not evaluated.";
const ERR_SIZE: &str = "The image is too large. The prompt was not evaluated.";
const ERR_UNREADABLE: &str = "The image could not be read. The prompt was not evaluated.";
const ERR_NO_ANSWER: &str = "The model did not answer.";
const MAX_IMAGE_BYTES: u64 = 10_000_000;

/// Why an image prompt stops before the evaluator call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ImageStop {
    Count,
    Size,
    Unreadable,
}

/// Room text for a stop that happens before `ask`.
pub(crate) fn image_stop_text(stop: ImageStop) -> &'static str {
    match stop {
        ImageStop::Count => ERR_COUNT,
        ImageStop::Size => ERR_SIZE,
        ImageStop::Unreadable => ERR_UNREADABLE,
    }
}

/// Checks that can run before the media download.
pub(crate) fn image_stop_before_download(content: &serde_json::Value) -> Result<(), ImageStop> {
    let image: ruma::events::room::message::ImageMessageEventContent =
        serde_json::from_value(content.clone()).map_err(|_| ImageStop::Unreadable)?;
    if extra_media_urls(content, &image) {
        return Err(ImageStop::Count);
    }
    if let Some(size) = image.info.as_ref().and_then(|info| info.size) {
        if u64::from(size) > MAX_IMAGE_BYTES {
            return Err(ImageStop::Size);
        }
    }
    Ok(())
}

/// Checks on the bytes that came back from the download.
pub(crate) fn image_stop_after_download(
    content: &serde_json::Value,
    bytes: &[u8],
) -> Result<(), ImageStop> {
    if bytes.is_empty() || bytes.len() as u64 > MAX_IMAGE_BYTES {
        return Err(if bytes.len() as u64 > MAX_IMAGE_BYTES {
            ImageStop::Size
        } else {
            ImageStop::Unreadable
        });
    }
    if let Some(mimetype) = declared_mimetype(content) {
        if !mimetype.to_ascii_lowercase().starts_with("image/") {
            return Err(ImageStop::Unreadable);
        }
    }
    Ok(())
}

fn declared_mimetype(content: &serde_json::Value) -> Option<&str> {
    content
        .get("info")
        .and_then(|info| info.get("mimetype"))
        .and_then(serde_json::Value::as_str)
}

fn extra_media_urls(
    content: &serde_json::Value,
    image: &ruma::events::room::message::ImageMessageEventContent,
) -> bool {
    let primary = media_url(&image.source);
    let mut urls = Vec::new();
    collect_mxc(content, &mut urls);
    let thumbnails = thumbnail_urls(content);
    urls.into_iter()
        .any(|url| url != primary && !thumbnails.iter().any(|thumb| thumb == &url))
}

fn media_url(source: &ruma::events::room::MediaSource) -> String {
    match source {
        ruma::events::room::MediaSource::Plain(uri) => uri.to_string(),
        ruma::events::room::MediaSource::Encrypted(file) => file.url.to_string(),
    }
}

fn thumbnail_urls(content: &serde_json::Value) -> Vec<String> {
    let mut urls = Vec::new();
    if let Some(info) = content.get("info") {
        if let Some(url) = info
            .get("thumbnail_url")
            .and_then(serde_json::Value::as_str)
        {
            urls.push(url.to_string());
        }
        if let Some(url) = info
            .get("thumbnail_file")
            .and_then(|file| file.get("url"))
            .and_then(serde_json::Value::as_str)
        {
            urls.push(url.to_string());
        }
    }
    urls
}

fn collect_mxc(value: &serde_json::Value, urls: &mut Vec<String>) {
    match value {
        serde_json::Value::String(text) if text.starts_with("mxc://") => {
            urls.push(text.clone());
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_mxc(item, urls);
            }
        }
        serde_json::Value::Object(map) => {
            for item in map.values() {
                collect_mxc(item, urls);
            }
        }
        _ => {}
    }
}

async fn answer_image(
    room: matrix_sdk::Room,
    ctx: Arc<Runtime>,
    sender: String,
    event_id: String,
    caption: String,
    content: String,
) {
    let room_id = room.room_id().to_string();
    let posted =
        answer_image_inner(&room, &ctx, sender, &event_id, caption, &content, &room_id).await;
    settle_reply(&ctx, &event_id, posted).await;
}

async fn answer_image_inner(
    room: &matrix_sdk::Room,
    ctx: &Arc<Runtime>,
    sender: String,
    event_id: &str,
    caption: String,
    content: &str,
    room_id: &str,
) -> bool {
    if !ctx.accepts_images {
        log_image(room_id, event_id, "refuse_capability");
        return send_plain(room, ERR_CAPABILITY).await;
    }
    let Ok(value) = serde_json::from_str::<serde_json::Value>(content) else {
        log_image(room_id, event_id, "refuse_unreadable");
        return send_plain(room, ERR_UNREADABLE).await;
    };
    if let Err(stop) = image_stop_before_download(&value) {
        log_image(room_id, event_id, stop_class(stop));
        return send_plain(room, image_stop_text(stop)).await;
    }
    let Ok(image) = serde_json::from_value::<ruma::events::room::message::ImageMessageEventContent>(
        value.clone(),
    ) else {
        log_image(room_id, event_id, "refuse_unreadable");
        return send_plain(room, ERR_UNREADABLE).await;
    };
    set_typing(room, true).await;
    place_mark(ctx, room, event_id, MARK_EYES).await;
    let downloaded = room
        .client()
        .media()
        .get_media_content(
            &matrix_sdk::media::MediaRequestParameters {
                // The media request stores its own source. The event content stays with this task.
                source: image.source.clone(),
                format: matrix_sdk::media::MediaFormat::File,
            },
            false,
        )
        .await;
    let bytes = match downloaded {
        Ok(bytes) => bytes,
        Err(_) => {
            log_image(room_id, event_id, "refuse_unreadable");
            let posted = send_plain(room, ERR_UNREADABLE).await;
            place_mark(ctx, room, event_id, MARK_FAIL).await;
            set_typing(room, false).await;
            return posted;
        }
    };
    if let Err(stop) = image_stop_after_download(&value, &bytes) {
        log_image(room_id, event_id, stop_class(stop));
        let posted = send_plain(room, image_stop_text(stop)).await;
        drop(bytes);
        place_mark(ctx, room, event_id, MARK_FAIL).await;
        set_typing(room, false).await;
        return posted;
    }
    let (state_dir, choice) = resolve_context(ctx, room_id).await;
    let context_id = choice.context_id;
    let caption = with_rotation_note(caption, choice.rotated);
    let turn = AgentZeroTurn {
        api_url: ctx.a0_api_url.clone(),
        state_dir,
        room_id: room_id.to_string(),
        sender,
        prompt: caption,
        identity: ctx.identity.clone(),
        user_id: ctx.user_id.clone(),
        image: Some(agent_zero::image_attachment(
            event_id,
            declared_mimetype(&value),
            &bytes,
        )),
        file: None,
    };
    drop(bytes);
    let outcome = agent_zero::ask(&turn, &context_id).await;
    let posted = match outcome {
        Ok(success) => {
            log_image(room_id, event_id, "sent");
            {
                let mut state = ctx.state.lock().await;
                if state.remember_context(room_id, &success.context_id) {
                    if let Err(error) = state.save() {
                        tracing::warn!("Could not save room context: {error}");
                    }
                }
            }
            let posted = send_reply(room, &success.reply).await;
            if posted {
                place_mark(ctx, room, event_id, MARK_CHECK).await;
            } else {
                place_mark(ctx, room, event_id, MARK_FAIL).await;
            }
            posted
        }
        Err(AgentZeroError::AgentZeroAuth { .. } | AgentZeroError::AgentZeroUnavailable) => {
            log_image(room_id, event_id, "evaluator_failed");
            let posted = send_plain(room, ERR_NO_ANSWER).await;
            place_mark(ctx, room, event_id, MARK_FAIL).await;
            posted
        }
    };
    set_typing(room, false).await;
    posted
}

fn stop_class(stop: ImageStop) -> &'static str {
    match stop {
        ImageStop::Count => "refuse_count",
        ImageStop::Size => "refuse_size",
        ImageStop::Unreadable => "refuse_unreadable",
    }
}

fn log_image(room_id: &str, event_id: &str, class: &'static str) {
    tracing::info!(room_id, event_id, class, "image prompt");
}

const ERR_FILE_SIZE: &str = "The file is too large. The prompt was not evaluated.";
const ERR_FILE_UNREADABLE: &str = "The file could not be read. The prompt was not evaluated.";
const MAX_FILE_BYTES: u64 = 10_485_760;

fn log_file(room_id: &str, event_id: &str, class: &'static str) {
    tracing::info!(room_id, event_id, class, "file prompt");
}

fn download_dir() -> std::path::PathBuf {
    std::env::var("MATRIX_DOWNLOAD_DIR")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("/a0/usr/workdir/downloads"))
}

fn safe_event_id(event_id: &str) -> String {
    let mut safe = String::new();
    for character in event_id.chars() {
        if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-') {
            safe.push(character);
        }
    }
    if safe.is_empty() {
        safe.push_str("event");
    }
    safe
}

fn saved_file_path(event_id: &str, filename: &str) -> std::path::PathBuf {
    let ext = std::path::Path::new(filename)
        .extension()
        .and_then(|ext| ext.to_str())
        .filter(|ext| {
            !ext.is_empty()
                && ext
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric())
        });
    let name = match ext {
        Some(ext) => format!("{}.{}", safe_event_id(event_id), ext),
        None => safe_event_id(event_id),
    };
    download_dir().join(name)
}

fn declared_file_size(file: &ruma::events::room::message::FileMessageEventContent) -> Option<u64> {
    file.info.as_ref().and_then(|info| info.size).map(u64::from)
}

fn file_prompt_text(caption: &str, path: &std::path::Path) -> String {
    let path = path.display();
    if caption.is_empty() {
        format!("Saved file: {path}")
    } else {
        format!("{caption}\nSaved file: {path}")
    }
}

async fn answer_file(
    room: matrix_sdk::Room,
    ctx: Arc<Runtime>,
    sender: String,
    event_id: String,
    caption: String,
    content: String,
) {
    let room_id = room.room_id().to_string();
    let posted =
        answer_file_inner(&room, &ctx, sender, &event_id, caption, &content, &room_id).await;
    settle_reply(&ctx, &event_id, posted).await;
}

async fn answer_file_inner(
    room: &matrix_sdk::Room,
    ctx: &Arc<Runtime>,
    sender: String,
    event_id: &str,
    caption: String,
    content: &str,
    room_id: &str,
) -> bool {
    let parsed = serde_json::from_str::<serde_json::Value>(content).ok();
    let file = parsed.as_ref().and_then(|value| {
        serde_json::from_value::<ruma::events::room::message::FileMessageEventContent>(
            value.clone(),
        )
        .ok()
    });
    if let Some(size) = file.as_ref().and_then(declared_file_size) {
        if size > MAX_FILE_BYTES {
            log_file(room_id, event_id, "refuse_size");
            return send_plain(room, ERR_FILE_SIZE).await;
        }
    }
    set_typing(room, true).await;
    place_mark(ctx, room, event_id, MARK_EYES).await;
    let Some(file) = file else {
        log_file(room_id, event_id, "refuse_unreadable");
        let posted = send_plain(room, ERR_FILE_UNREADABLE).await;
        place_mark(ctx, room, event_id, MARK_FAIL).await;
        set_typing(room, false).await;
        return posted;
    };
    let downloaded = room
        .client()
        .media()
        .get_media_content(
            &matrix_sdk::media::MediaRequestParameters {
                // The media request stores its own source. The event content stays with this task.
                source: file.source.clone(),
                format: matrix_sdk::media::MediaFormat::File,
            },
            false,
        )
        .await;
    let bytes = match downloaded {
        Ok(bytes) => bytes,
        Err(_) => {
            log_file(room_id, event_id, "refuse_unreadable");
            let posted = send_plain(room, ERR_FILE_UNREADABLE).await;
            place_mark(ctx, room, event_id, MARK_FAIL).await;
            set_typing(room, false).await;
            return posted;
        }
    };
    if bytes.is_empty() {
        log_file(room_id, event_id, "refuse_unreadable");
        let posted = send_plain(room, ERR_FILE_UNREADABLE).await;
        drop(bytes);
        place_mark(ctx, room, event_id, MARK_FAIL).await;
        set_typing(room, false).await;
        return posted;
    }
    if bytes.len() as u64 > MAX_FILE_BYTES {
        log_file(room_id, event_id, "refuse_size");
        let posted = send_plain(room, ERR_FILE_SIZE).await;
        drop(bytes);
        place_mark(ctx, room, event_id, MARK_FAIL).await;
        set_typing(room, false).await;
        return posted;
    }
    let filename = file.filename().to_string();
    let path = saved_file_path(event_id, &filename);
    if let Some(parent) = path.parent() {
        if std::fs::create_dir_all(parent).is_err() {
            log_file(room_id, event_id, "refuse_unreadable");
            let posted = send_plain(room, ERR_FILE_UNREADABLE).await;
            drop(bytes);
            place_mark(ctx, room, event_id, MARK_FAIL).await;
            set_typing(room, false).await;
            return posted;
        }
    }
    if std::fs::write(&path, &bytes).is_err() {
        log_file(room_id, event_id, "refuse_unreadable");
        let posted = send_plain(room, ERR_FILE_UNREADABLE).await;
        drop(bytes);
        place_mark(ctx, room, event_id, MARK_FAIL).await;
        set_typing(room, false).await;
        return posted;
    }
    let (state_dir, choice) = resolve_context(ctx, room_id).await;
    let context_id = choice.context_id;
    let prompt = with_rotation_note(file_prompt_text(&caption, &path), choice.rotated);
    let turn = AgentZeroTurn {
        api_url: ctx.a0_api_url.clone(),
        state_dir,
        room_id: room_id.to_string(),
        sender,
        prompt,
        identity: ctx.identity.clone(),
        user_id: ctx.user_id.clone(),
        image: None,
        file: Some(agent_zero::file_attachment(&filename, &bytes)),
    };
    drop(bytes);
    let outcome = agent_zero::ask(&turn, &context_id).await;
    let posted = match outcome {
        Ok(success) => {
            log_file(room_id, event_id, "sent");
            {
                let mut state = ctx.state.lock().await;
                if state.remember_context(room_id, &success.context_id) {
                    if let Err(error) = state.save() {
                        tracing::warn!("Could not save room context: {error}");
                    }
                }
            }
            let posted = send_reply(room, &success.reply).await;
            if posted {
                place_mark(ctx, room, event_id, MARK_CHECK).await;
            } else {
                place_mark(ctx, room, event_id, MARK_FAIL).await;
            }
            posted
        }
        Err(AgentZeroError::AgentZeroAuth { .. } | AgentZeroError::AgentZeroUnavailable) => {
            log_file(room_id, event_id, "evaluator_failed");
            place_mark(ctx, room, event_id, MARK_FAIL).await;
            false
        }
    };
    set_typing(room, false).await;
    posted
}

/// `true` when the context file size is past the cap. A `0` cap never trips.
fn context_over_cap(size: u64, cap: u64) -> bool {
    cap != 0 && size > cap
}

/// One rotation decision for a room turn.
pub(crate) struct ContextChoice {
    pub context_id: String,
    pub rotated: bool,
}

/// The Agent Zero context id for this room turn, rotated to a fresh context
/// when the mapped one is over [`Runtime::context_cap_bytes`].
///
/// A `0` cap, a missing `chat.json`, or a stat error keeps the mapped id.
/// The size check must never block a reply.
async fn resolve_context(ctx: &Arc<Runtime>, room_id: &str) -> (std::path::PathBuf, ContextChoice) {
    let state = ctx.state.lock().await;
    let state_dir = state.directory().to_path_buf();
    let mapped = state.context_id(room_id);
    drop(state);
    if mapped.is_empty() {
        return (
            state_dir,
            ContextChoice {
                context_id: mapped,
                rotated: false,
            },
        );
    }
    let chat_path = ctx.chats_dir.join(&mapped).join("chat.json");
    match std::fs::metadata(&chat_path) {
        Ok(meta) => {
            let size = meta.len();
            if context_over_cap(size, ctx.context_cap_bytes) {
                tracing::info!(
                    room_id,
                    context_id = %mapped,
                    bytes = size,
                    cap = ctx.context_cap_bytes,
                    "room context over cap; rotating to a fresh context"
                );
                (
                    state_dir,
                    ContextChoice {
                        context_id: String::new(),
                        rotated: true,
                    },
                )
            } else {
                (
                    state_dir,
                    ContextChoice {
                        context_id: mapped,
                        rotated: false,
                    },
                )
            }
        }
        Err(_) => {
            tracing::debug!(room_id, context_id = %mapped, "chat.json unreadable; keeping the mapped context");
            (
                state_dir,
                ContextChoice {
                    context_id: mapped,
                    rotated: false,
                },
            )
        }
    }
}

/// A one-line system note ahead of the prompt when the room rotated to a fresh
/// context. The old context stays on disk for Open Brain and manual review.
fn with_rotation_note(prompt: String, rotated: bool) -> String {
    if !rotated {
        return prompt;
    }
    format!(
        "[System: This room's conversation context was rotated because the previous one grew too large. You are starting fresh. Earlier history is preserved in Open Brain and in the previous Agent Zero chat log. Do not claim memory of the prior conversation unless the user provides it.]

{prompt}"
    )
}

async fn send_plain(room: &matrix_sdk::Room, body: &str) -> bool {
    let content = ruma::events::room::message::RoomMessageEventContent::text_plain(body);
    if let Err(error) = send_marked(room, content).await {
        tracing::warn!(
            room_id = %room.room_id(),
            "Image prompt error was not sent: {error}"
        );
        return false;
    }
    true
}

async fn send_reply(room: &matrix_sdk::Room, reply: &str) -> bool {
    let mut posted = false;
    for (plain, html) in agent_zero::outbound_messages(reply) {
        let content =
            ruma::events::room::message::RoomMessageEventContent::text_html(&plain, &html);
        if let Err(error) = send_marked(room, content).await {
            tracing::warn!(
                room_id = %room.room_id(),
                "Agent Zero reply was not sent: {error}"
            );
            break;
        }
        posted = true;
    }
    posted
}

async fn settle_reply(ctx: &Arc<Runtime>, event_id: &str, posted: bool) {
    let mut state = ctx.state.lock().await;
    if posted {
        if let Err(error) = state.finish_reply(event_id) {
            tracing::warn!("Could not save processed event id: {error}");
        }
    } else {
        state.abandon_reply(event_id);
        tracing::warn!(event_id, "reply was not posted; event was not claimed");
    }
}

/// Send `content` with the agent marker so a direct room does not treat the reply as a new prompt.
pub(crate) async fn send_marked(
    room: &matrix_sdk::Room,
    content: ruma::events::room::message::RoomMessageEventContent,
) -> Result<(), matrix_sdk::Error> {
    if let Some(value) = trigger::mark_agent_message(&content) {
        room.send_raw("m.room.message", value).await.map(|_| ())
    } else {
        room.send(content).await.map(|_| ())
    }
}

/// Allowed reaction keys for a triggered Agent Zero turn.
const MARK_EYES: &str = "👀";
const MARK_CHECK: &str = "✅";
const MARK_FAIL: &str = "❌";

/// Place one allowed mark unless this process already recorded that pair.
///
/// The state lock is dropped before the reaction send.
async fn place_mark(ctx: &Arc<Runtime>, room: &matrix_sdk::Room, event_id: &str, key: &str) {
    let first = {
        let mut state = ctx.state.lock().await;
        state.remember_mark(event_id, key)
    };
    if first {
        send_mark(room, event_id, key).await;
    }
}

/// Send one `m.reaction` on `event_id`. A failed send is logged and does not abort the turn.
///
/// The shared room client encrypts the reaction in an encrypted room.
async fn send_mark(room: &matrix_sdk::Room, event_id: &str, key: &str) {
    if key != MARK_EYES && key != MARK_CHECK && key != MARK_FAIL {
        tracing::warn!(
            room_id = %room.room_id(),
            event_id,
            key,
            "Reaction key was not allowed"
        );
        return;
    }
    let owned_event_id = match ruma::OwnedEventId::try_from(event_id) {
        Ok(owned_event_id) => owned_event_id,
        Err(error) => {
            tracing::warn!(
                room_id = %room.room_id(),
                event_id,
                key,
                "Reaction event id was not valid: {error}"
            );
            return;
        }
    };
    let content = ruma::events::reaction::ReactionEventContent::new(
        ruma::events::relation::Annotation::new(owned_event_id, key.to_string()),
    );
    if let Err(error) = room.send(content).await {
        tracing::warn!(
            room_id = %room.room_id(),
            event_id,
            key,
            "Reaction was not sent: {error}"
        );
    }
}

async fn set_typing(room: &matrix_sdk::Room, typing: bool) {
    use ruma::api::client::typing::create_typing_event::v3::{Request, Typing, TypingInfo};
    let state = if typing {
        Typing::Yes(TypingInfo::new(Duration::from_millis(60_000)))
    } else {
        Typing::No
    };
    let request = Request::new(
        room.own_user_id().to_owned(),
        room.room_id().to_owned(),
        state,
    );
    if let Err(error) = room.client().send(request).await {
        tracing::warn!(
            room_id = %room.room_id(),
            "Typing notice was not updated: {error}"
        );
    }
}

fn message_fingerprint(event: &Incoming<'_>) -> String {
    format!(
        "fp:{}:{}:{}",
        event.sender,
        event.origin_server_ts,
        event.body.unwrap_or("")
    )
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| i64::try_from(duration.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content(value: serde_json::Value) -> serde_json::Value {
        value
    }

    #[test]
    fn context_over_cap_trips_only_past_the_boundary() {
        assert!(context_over_cap(1_048_577, 1_048_576));
        assert!(!context_over_cap(1_048_576, 1_048_576));
        assert!(!context_over_cap(1_048_575, 1_048_576));
        assert!(!context_over_cap(u64::MAX, 0));
    }

    #[test]
    fn two_non_thumbnail_urls_are_more_than_one_image() {
        let value = content(serde_json::json!({
            "body": "agent0-5: look",
            "url": "mxc://example.com/one",
            "extra": "mxc://example.com/two",
            "info": { "mimetype": "image/png", "size": 4 }
        }));
        assert_eq!(image_stop_before_download(&value), Err(ImageStop::Count));
    }

    #[test]
    fn a_thumbnail_url_does_not_count_as_a_second_image() {
        let value = content(serde_json::json!({
            "body": "agent0-5: look",
            "url": "mxc://example.com/one",
            "info": {
                "mimetype": "image/png",
                "size": 4,
                "thumbnail_url": "mxc://example.com/thumb"
            }
        }));
        assert_eq!(image_stop_before_download(&value), Ok(()));
    }

    #[test]
    fn a_declared_size_over_the_limit_refuses_before_download() {
        let value = content(serde_json::json!({
            "body": "agent0-5: look",
            "url": "mxc://example.com/one",
            "info": { "mimetype": "image/png", "size": 10_000_001 }
        }));
        assert_eq!(image_stop_before_download(&value), Err(ImageStop::Size));
    }

    #[test]
    fn a_downloaded_length_over_the_limit_uses_the_size_error() {
        let value = content(serde_json::json!({
            "body": "agent0-5: look",
            "url": "mxc://example.com/one",
            "info": { "mimetype": "image/png" }
        }));
        let bytes = vec![0_u8; 10_000_001];
        assert_eq!(
            image_stop_after_download(&value, &bytes).map(|_| ()),
            Err(ImageStop::Size)
        );
        assert_eq!(
            image_stop_text(ImageStop::Size),
            "The image is too large. The prompt was not evaluated."
        );
    }

    #[test]
    fn empty_bytes_refuse() {
        let value = content(serde_json::json!({
            "body": "agent0-5: look",
            "url": "mxc://example.com/one"
        }));
        assert_eq!(
            image_stop_after_download(&value, &[]),
            Err(ImageStop::Unreadable)
        );
    }

    #[test]
    fn a_declared_type_other_than_image_refuses_and_a_missing_type_does_not() {
        let other = content(serde_json::json!({
            "body": "agent0-5: look",
            "url": "mxc://example.com/one",
            "info": { "mimetype": "application/pdf", "size": 4 }
        }));
        assert_eq!(
            image_stop_after_download(&other, b"abcd"),
            Err(ImageStop::Unreadable)
        );
        let missing = content(serde_json::json!({
            "body": "agent0-5: look",
            "url": "mxc://example.com/one",
            "info": { "size": 4 }
        }));
        assert_eq!(image_stop_after_download(&missing, b"abcd"), Ok(()));
    }
}
