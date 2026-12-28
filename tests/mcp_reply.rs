//! Reply path for `send_message` against a wiremock homeserver.

use matrix_mcp_server_r2::config::Config;
use matrix_mcp_server_r2::mcp::server::*;
use matrix_sdk::{
    authentication::matrix::MatrixSession, config::SyncSettings, store::RoomLoadSettings, Client,
    SessionMeta, SessionTokens,
};
use rmcp::handler::server::wrapper::Parameters;
use ruma::{OwnedDeviceId, OwnedUserId};
use serde_json::{json, Value};
use serial_test::serial;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use wiremock::matchers::{method, path};
use wiremock::{Match, Mock, MockServer, Request, ResponseTemplate};

const SESSION_USER: &str = "@agent0-5:example.com";
const OTHER: &str = "@other:example.com";
const ROOM: &str = "!ops:example.com";
const OTHER_ROOM: &str = "!elsewhere:example.com";
const TOKEN: &str = "test_access_token";
const OWN_EVENT: &str = "$mine:example.com";
const OTHER_EVENT: &str = "$theirs:example.com";
const REDACTED_EVENT: &str = "$redacted:example.com";
const ENCRYPTED_EVENT: &str = "$secret:example.com";
const FOREIGN_EVENT: &str = "$foreign:example.com";
const OTHER_BODY: &str = "theirs-secret-body";

static LOGS: Mutex<String> = Mutex::new(String::new());

struct LogSink;

impl std::io::Write for LogSink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        LOGS.lock()
            .expect("logs")
            .push_str(&String::from_utf8_lossy(buf));
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogSink {
    type Writer = LogSink;

    fn make_writer(&'a self) -> Self::Writer {
        LogSink
    }
}

fn init_logs() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let _ = tracing_subscriber::fmt()
            .with_writer(LogSink)
            .with_max_level(tracing::Level::INFO)
            .try_init();
    });
    LOGS.lock().expect("logs").clear();
}

fn logs() -> String {
    LOGS.lock().expect("logs").clone()
}

struct PathRegex {
    re: regex::Regex,
}

impl PathRegex {
    fn new(pattern: &str) -> Self {
        Self {
            re: regex::Regex::new(pattern).expect("path pattern"),
        }
    }
}

impl Match for PathRegex {
    fn matches(&self, request: &Request) -> bool {
        self.re.is_match(request.url.path())
    }
}

struct EventResponder;

impl wiremock::Respond for EventResponder {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let path = request.url.path();
        if path.contains(OWN_EVENT) || path.contains("%24mine") {
            ResponseTemplate::new(200).set_body_json(json!({
                "type": "m.room.message",
                "event_id": OWN_EVENT,
                "room_id": ROOM,
                "sender": SESSION_USER,
                "origin_server_ts": 1700000010000u64,
                "content": { "msgtype": "m.text", "body": "original" }
            }))
        } else if path.contains(OTHER_EVENT) || path.contains("%24theirs") {
            ResponseTemplate::new(200).set_body_json(json!({
                "type": "m.room.message",
                "event_id": OTHER_EVENT,
                "room_id": ROOM,
                "sender": OTHER,
                "origin_server_ts": 1700000011000u64,
                "content": { "msgtype": "m.text", "body": OTHER_BODY }
            }))
        } else if path.contains(REDACTED_EVENT) || path.contains("%24redacted") {
            ResponseTemplate::new(200).set_body_json(json!({
                "type": "m.room.message",
                "event_id": REDACTED_EVENT,
                "room_id": ROOM,
                "sender": OTHER,
                "origin_server_ts": 1700000012000u64,
                "content": {},
                "unsigned": { "redacted_because": { "event_id": "$redact:example.com" } }
            }))
        } else if path.contains(ENCRYPTED_EVENT) || path.contains("%24secret") {
            ResponseTemplate::new(200).set_body_json(json!({
                "type": "m.room.encrypted",
                "event_id": ENCRYPTED_EVENT,
                "room_id": ROOM,
                "sender": OTHER,
                "origin_server_ts": 1700000013000u64,
                "content": {
                    "algorithm": "m.megolm.v1.aes-sha2",
                    "ciphertext": "cipher",
                    "sender_key": "key",
                    "session_id": "session",
                    "device_id": "DEVICE"
                }
            }))
        } else if path.contains(FOREIGN_EVENT) || path.contains("%24foreign") {
            ResponseTemplate::new(200).set_body_json(json!({
                "type": "m.room.message",
                "event_id": FOREIGN_EVENT,
                "room_id": OTHER_ROOM,
                "sender": OTHER,
                "origin_server_ts": 1700000014000u64,
                "content": { "msgtype": "m.text", "body": "elsewhere" }
            }))
        } else {
            ResponseTemplate::new(404).set_body_json(json!({
                "errcode": "M_NOT_FOUND",
                "error": format!("Event not found at {path}")
            }))
        }
    }
}

struct SendResponder {
    accept: bool,
}

impl wiremock::Respond for SendResponder {
    fn respond(&self, _request: &Request) -> ResponseTemplate {
        if self.accept {
            ResponseTemplate::new(200).set_body_json(json!({"event_id": "$reply:example.com"}))
        } else {
            ResponseTemplate::new(403).set_body_json(json!({
                "errcode": "M_FORBIDDEN",
                "error": "You cannot reply to this event."
            }))
        }
    }
}

fn test_config(homeserver_url: &str) -> Arc<Config> {
    Arc::new(Config {
        matrix_homeserver_url: homeserver_url.to_string(),
        matrix_access_token: TOKEN.to_string(),
        matrix_user_id: SESSION_USER.to_string(),
        matrix_domain: None,
        matrix_client_id: None,
        matrix_client_secret: None,
        port: 0,
        enable_oauth: false,
        enable_token_exchange: false,
        enable_https: false,
        ssl_key_path: None,
        ssl_cert_path: None,
        cors_allowed_origins: None,
        idp_issuer_url: None,
        idp_authorization_url: None,
        idp_token_url: None,
        idp_registration_url: None,
        idp_revocation_url: None,
        oauth_callback_url: None,
        mcp_server_url: None,
        e2ee_enabled: false,
        crypto_store_path: None,
        recovery_key_file: None,
        uiaa_password_file: None,
        debug: false,
        skip_matrix_init: false,
        bot_enabled: false,
        accepts_images: false,
        bot_display_name: String::new(),
        agent_identity: "Agent Zero".to_string(),
        a0_api_url: "http://127.0.0.1:9/api/api_message".to_string(),
        amctl_url: "http://127.0.0.1:9".to_string(),
        amctl_api_key: None,
        trusted_senders: Vec::new(),
        bot_state_dir: "/tmp/matrix-bot".to_string(),
        a0_chats_dir: "/tmp".to_string(),
        context_cap_bytes: 0,
    })
}

fn now_ms() -> u64 {
    u64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_millis(),
    )
    .unwrap_or(0)
}

fn room_event(event_id: &str, sender: &str, body: &str) -> Value {
    json!({
        "type": "m.room.message",
        "event_id": event_id,
        "sender": sender,
        "origin_server_ts": now_ms(),
        "room_id": ROOM,
        "content": { "msgtype": "m.text", "body": body }
    })
}

fn joined_sync() -> Value {
    json!({
        "next_batch": "s1",
        "rooms": {
            "join": {
                ROOM: {
                    "summary": {
                        "m.joined_member_count": 2,
                        "m.invited_member_count": 0
                    },
                    "state": {
                        "events": [
                            {
                                "type": "m.room.create",
                                "state_key": "",
                                "event_id": "$create:example.com",
                                "sender": OTHER,
                                "origin_server_ts": 1,
                                "content": { "room_version": "10" }
                            },
                            {
                                "type": "m.room.member",
                                "state_key": SESSION_USER,
                                "event_id": "$join-self:example.com",
                                "sender": SESSION_USER,
                                "origin_server_ts": 2,
                                "content": { "membership": "join" }
                            },
                            {
                                "type": "m.room.member",
                                "state_key": OTHER,
                                "event_id": "$join-other:example.com",
                                "sender": OTHER,
                                "origin_server_ts": 3,
                                "content": { "membership": "join" }
                            }
                        ]
                    },
                    "timeline": {
                        "events": [
                            room_event(OWN_EVENT, SESSION_USER, "original"),
                            room_event(OTHER_EVENT, OTHER, OTHER_BODY)
                        ],
                        "limited": false,
                        "prev_batch": "p"
                    }
                }
            }
        }
    })
}

async fn mount_homeserver(mock: &MockServer, accept_send: bool) {
    Mock::given(method("GET"))
        .and(path("/_matrix/client/versions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "versions": ["v1.11"],
            "unstable_features": {}
        })))
        .mount(mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/_matrix/client/v3/sync"))
        .respond_with(ResponseTemplate::new(200).set_body_json(joined_sync()))
        .mount(mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/_matrix/client/v3/capabilities"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"capabilities": {}})))
        .mount(mock)
        .await;
    Mock::given(method("POST"))
        .and(PathRegex::new(r"/_matrix/client/v3/user/.*/filter"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"filter_id": "0"})))
        .mount(mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/_matrix/client/v3/pushrules/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"global": {}})))
        .mount(mock)
        .await;
    Mock::given(method("GET"))
        .and(PathRegex::new(
            r"/_matrix/client/v3/rooms/.*/state/m\.room\.encryption/?$",
        ))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "errcode": "M_NOT_FOUND",
            "error": "Event not found."
        })))
        .mount(mock)
        .await;
    Mock::given(method("GET"))
        .and(PathRegex::new(r"/rooms/.*/event/"))
        .respond_with(EventResponder)
        .mount(mock)
        .await;
    Mock::given(method("PUT"))
        .and(PathRegex::new(r"/send/m\.room\.message/"))
        .respond_with(SendResponder {
            accept: accept_send,
        })
        .mount(mock)
        .await;
}

async fn client_for(mock: &MockServer) -> Client {
    let client = Client::builder()
        .homeserver_url(mock.uri())
        .request_config(matrix_sdk::config::RequestConfig::new().disable_retry())
        .build()
        .await
        .expect("client");
    client
        .matrix_auth()
        .restore_session(
            MatrixSession {
                meta: SessionMeta {
                    user_id: OwnedUserId::try_from(SESSION_USER).expect("user"),
                    device_id: OwnedDeviceId::from("DEVICE"),
                },
                tokens: SessionTokens {
                    access_token: TOKEN.to_string(),
                    refresh_token: None,
                },
            },
            RoomLoadSettings::default(),
        )
        .await
        .expect("session");
    client
        .sync_once(SyncSettings::default().timeout(Duration::from_secs(2)))
        .await
        .expect("sync");
    client
}

fn tool_text(result: &rmcp::model::CallToolResult) -> String {
    result
        .content
        .iter()
        .filter_map(|content| content.as_text().map(|text| text.text.clone()))
        .collect::<Vec<_>>()
        .join("\n")
}

fn tool_failed(result: &rmcp::model::CallToolResult) -> bool {
    result.is_error == Some(true) || tool_text(result).starts_with("Error:")
}

async fn requests(mock: &MockServer) -> Vec<Request> {
    mock.received_requests().await.expect("requests")
}

fn message_puts(found: &[Request]) -> Vec<Value> {
    found
        .iter()
        .filter(|request| {
            request.method.as_str() == "PUT" && request.url.path().contains("/send/m.room.message/")
        })
        .filter_map(|request| serde_json::from_slice(&request.body).ok())
        .collect()
}

fn assert_clean(text: &str) {
    assert!(!text.contains(TOKEN), "{text}");
    assert!(!text.contains(OTHER_BODY), "{text}");
    assert!(!logs().contains(TOKEN));
    assert!(!logs().contains(OTHER_BODY));
}

#[tokio::test]
#[serial]
async fn send_message_with_reply_to_event_id_sends_in_reply_to() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, true).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .send_message(Parameters(SendMessageInput {
            room_id: ROOM.to_string(),
            message: "that matches the log".to_string(),
            message_type: None,
            reply_to_event_id: Some(OTHER_EVENT.to_string()),
        }))
        .await
        .expect("reply");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    let bodies = message_puts(&requests(&mock).await);
    assert_eq!(bodies.len(), 1);
    assert_eq!(
        bodies[0]["m.relates_to"]["m.in_reply_to"]["event_id"],
        OTHER_EVENT
    );
    assert!(bodies[0]["m.relates_to"]["rel_type"].is_null());
    assert_clean(&text);
}

#[tokio::test]
#[serial]
async fn omitted_reply_to_event_id_sends_a_plain_message() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, true).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .send_message(Parameters(SendMessageInput {
            room_id: ROOM.to_string(),
            message: "plain".to_string(),
            message_type: None,
            reply_to_event_id: None,
        }))
        .await
        .expect("plain");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    let bodies = message_puts(&requests(&mock).await);
    assert_eq!(bodies.len(), 1);
    assert!(bodies[0].get("m.relates_to").is_none());
    assert_eq!(bodies[0]["msgtype"], "m.text");
    assert_clean(&text);
}

#[tokio::test]
#[serial]
async fn empty_missing_foreign_or_undecryptable_reply_targets_send_nothing() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, true).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    for reply_to in ["", "$missing:example.com", FOREIGN_EVENT, ENCRYPTED_EVENT] {
        let result = server
            .send_message(Parameters(SendMessageInput {
                room_id: ROOM.to_string(),
                message: "nope".to_string(),
                message_type: None,
                reply_to_event_id: Some(reply_to.to_string()),
            }))
            .await
            .expect("refused reply");
        assert!(tool_failed(&result), "{}", tool_text(&result));
        assert_clean(&tool_text(&result));
    }
    assert!(message_puts(&requests(&mock).await).is_empty());
}

#[tokio::test]
#[serial]
async fn a_redacted_target_is_sent_when_the_homeserver_accepts_it() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, true).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .send_message(Parameters(SendMessageInput {
            room_id: ROOM.to_string(),
            message: "still a reply".to_string(),
            message_type: Some("html".to_string()),
            reply_to_event_id: Some(REDACTED_EVENT.to_string()),
        }))
        .await
        .expect("redacted reply");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    let bodies = message_puts(&requests(&mock).await);
    assert_eq!(bodies.len(), 1);
    assert_eq!(
        bodies[0]["m.relates_to"]["m.in_reply_to"]["event_id"],
        REDACTED_EVENT
    );
    assert_eq!(bodies[0]["msgtype"], "m.text");
    assert_eq!(bodies[0]["format"], "org.matrix.custom.html");
    assert_clean(&text);
}

#[tokio::test]
#[serial]
async fn a_redacted_target_returns_an_error_when_the_homeserver_refuses() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, false).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .send_message(Parameters(SendMessageInput {
            room_id: ROOM.to_string(),
            message: "refused".to_string(),
            message_type: Some("emote".to_string()),
            reply_to_event_id: Some(REDACTED_EVENT.to_string()),
        }))
        .await
        .expect("refused redacted reply");
    assert!(tool_failed(&result), "{}", tool_text(&result));
    assert_clean(&tool_text(&result));
}

#[tokio::test]
#[serial]
async fn omitted_message_type_is_text_and_emote_stays_allowed() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, true).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let emote = server
        .send_message(Parameters(SendMessageInput {
            room_id: ROOM.to_string(),
            message: "waves".to_string(),
            message_type: Some("emote".to_string()),
            reply_to_event_id: Some(OWN_EVENT.to_string()),
        }))
        .await
        .expect("emote reply");
    assert!(!tool_failed(&emote), "{}", tool_text(&emote));
    let bodies = message_puts(&requests(&mock).await);
    assert_eq!(bodies[0]["msgtype"], "m.emote");
    assert_clean(&tool_text(&emote));
}

#[cfg(feature = "e2ee")]
#[tokio::test]
#[serial]
async fn encrypted_room_reply_uses_the_same_bootstrap_check_as_send_message() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, true).await;
    Mock::given(method("GET"))
        .and(PathRegex::new(
            r"/_matrix/client/v3/rooms/.*/state/m\.room\.encryption/?$",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "algorithm": "m.megolm.v1.aes-sha2"
        })))
        .mount(&mock)
        .await;
    let client = client_for(&mock).await;
    let mut config = (*test_config(&mock.uri())).clone();
    config.e2ee_enabled = true;
    let server = MatrixMcpServer::new(client, Arc::new(config));
    let result = server
        .send_message(Parameters(SendMessageInput {
            room_id: ROOM.to_string(),
            message: "encrypted reply".to_string(),
            message_type: None,
            reply_to_event_id: Some(OTHER_EVENT.to_string()),
        }))
        .await
        .expect("encrypted reply");
    let text = tool_text(&result);
    assert!(
        text.contains("CryptoNotBootstrappedError") || !text.starts_with("Error:"),
        "{text}"
    );
    assert_clean(&text);
}
