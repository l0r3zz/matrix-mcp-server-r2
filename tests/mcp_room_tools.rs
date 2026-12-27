//! React, edit, and redact against a wiremock homeserver.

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
const TOKEN: &str = "test_access_token";
const OWN_EVENT: &str = "$mine:example.com";
const OTHER_EVENT: &str = "$theirs:example.com";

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

struct RedactResponder;

impl wiremock::Respond for RedactResponder {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        if request.url.path().contains("missing") {
            ResponseTemplate::new(404).set_body_json(json!({
                "errcode": "M_NOT_FOUND",
                "error": "Event not found."
            }))
        } else {
            ResponseTemplate::new(200).set_body_json(json!({"event_id": "$redact:example.com"}))
        }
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
                "origin_server_ts": 1700000010000u64,
                "content": { "msgtype": "m.text", "body": "theirs" }
            }))
        } else {
            ResponseTemplate::new(404).set_body_json(json!({
                "errcode": "M_NOT_FOUND",
                "error": format!("Event not found at {path}")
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
                            room_event(OTHER_EVENT, OTHER, "theirs")
                        ],
                        "limited": false,
                        "prev_batch": "p"
                    }
                }
            }
        }
    })
}

async fn mount_homeserver(mock: &MockServer) {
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
        .and(PathRegex::new(r"/send/m\.reaction/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"event_id": "$react"})))
        .mount(mock)
        .await;
    Mock::given(method("PUT"))
        .and(PathRegex::new(r"/send/m\.room\.message/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"event_id": "$edit"})))
        .mount(mock)
        .await;
    Mock::given(method("PUT"))
        .and(PathRegex::new(r"/redact/"))
        .respond_with(RedactResponder)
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

fn reaction_puts(found: &[Request]) -> Vec<Value> {
    found
        .iter()
        .filter(|request| {
            request.method.as_str() == "PUT" && request.url.path().contains("/send/m.reaction/")
        })
        .filter_map(|request| serde_json::from_slice(&request.body).ok())
        .collect()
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

fn redact_puts(found: &[Request]) -> Vec<&Request> {
    found
        .iter()
        .filter(|request| {
            request.method.as_str() == "PUT" && request.url.path().contains("/redact/")
        })
        .collect()
}

#[tokio::test]
#[serial]
async fn react_to_message_sends_one_reaction_and_rejects_an_empty_emoji() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .react_to_message(Parameters(ReactToMessageInput {
            room_id: ROOM.to_string(),
            event_id: OTHER_EVENT.to_string(),
            emoji: "👀".to_string(),
        }))
        .await
        .expect("react");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    assert!(!text.contains(TOKEN), "{text}");
    let bodies = reaction_puts(&requests(&mock).await);
    assert_eq!(bodies.len(), 1);
    assert_eq!(bodies[0]["m.relates_to"]["event_id"], OTHER_EVENT);
    assert_eq!(bodies[0]["m.relates_to"]["key"], "👀");

    let empty = server
        .react_to_message(Parameters(ReactToMessageInput {
            room_id: ROOM.to_string(),
            event_id: OTHER_EVENT.to_string(),
            emoji: String::new(),
        }))
        .await
        .expect("empty emoji");
    assert!(tool_failed(&empty));
    assert_eq!(reaction_puts(&requests(&mock).await).len(), 1);
    assert!(!logs().contains(TOKEN));
}

#[tokio::test]
#[serial]
async fn edit_message_replaces_own_text_and_refuses_another_sender() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .edit_message(Parameters(EditMessageInput {
            room_id: ROOM.to_string(),
            event_id: OWN_EVENT.to_string(),
            new_message: "corrected text".to_string(),
            message_type: None,
        }))
        .await
        .expect("edit");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    let bodies = message_puts(&requests(&mock).await);
    assert_eq!(bodies.len(), 1);
    assert_eq!(bodies[0]["m.new_content"]["body"], "corrected text");
    assert_eq!(bodies[0]["m.relates_to"]["rel_type"], "m.replace");
    assert_eq!(bodies[0]["m.relates_to"]["event_id"], OWN_EVENT);

    let refused = server
        .edit_message(Parameters(EditMessageInput {
            room_id: ROOM.to_string(),
            event_id: OTHER_EVENT.to_string(),
            new_message: "nope".to_string(),
            message_type: None,
        }))
        .await
        .expect("refused edit");
    assert!(tool_failed(&refused));
    assert_eq!(message_puts(&requests(&mock).await).len(), 1);
}

#[tokio::test]
#[serial]
async fn redact_message_redacts_and_includes_an_optional_reason() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .redact_message(Parameters(RedactMessageInput {
            room_id: ROOM.to_string(),
            event_id: OWN_EVENT.to_string(),
            reason: Some("withdrawn".to_string()),
        }))
        .await
        .expect("redact");
    assert!(!tool_failed(&result), "{}", tool_text(&result));
    let found = requests(&mock).await;
    let redacts = redact_puts(&found);
    assert_eq!(redacts.len(), 1);
    let body: Value = serde_json::from_slice(&redacts[0].body).expect("redact body");
    assert_eq!(body["reason"], "withdrawn");
}

#[tokio::test]
#[serial]
async fn a_missing_room_or_event_returns_an_error() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let missing_room = server
        .react_to_message(Parameters(ReactToMessageInput {
            room_id: "!missing:example.com".to_string(),
            event_id: OWN_EVENT.to_string(),
            emoji: "👀".to_string(),
        }))
        .await
        .expect("missing room");
    assert!(tool_failed(&missing_room));
    assert!(reaction_puts(&requests(&mock).await).is_empty());

    let missing_event = server
        .redact_message(Parameters(RedactMessageInput {
            room_id: ROOM.to_string(),
            event_id: "$missing:example.com".to_string(),
            reason: None,
        }))
        .await
        .expect("missing event");
    assert!(tool_failed(&missing_event));
}

#[tokio::test]
#[serial]
async fn the_three_tools_succeed_in_an_unencrypted_room() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let react = server
        .react_to_message(Parameters(ReactToMessageInput {
            room_id: ROOM.to_string(),
            event_id: OTHER_EVENT.to_string(),
            emoji: "✅".to_string(),
        }))
        .await
        .expect("react");
    let edit = server
        .edit_message(Parameters(EditMessageInput {
            room_id: ROOM.to_string(),
            event_id: OWN_EVENT.to_string(),
            new_message: "again".to_string(),
            message_type: Some("text".to_string()),
        }))
        .await
        .expect("edit");
    let redact = server
        .redact_message(Parameters(RedactMessageInput {
            room_id: ROOM.to_string(),
            event_id: OWN_EVENT.to_string(),
            reason: None,
        }))
        .await
        .expect("redact");
    for result in [react, edit, redact] {
        let text = tool_text(&result);
        assert!(!text.starts_with("Error:"), "{text}");
        assert!(!text.contains(TOKEN), "{text}");
    }
    assert!(!logs().contains(TOKEN));
}

#[cfg(feature = "e2ee")]
#[tokio::test]
#[serial]
async fn encrypted_room_tools_use_the_same_bootstrap_check_as_send_message() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock).await;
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
        .react_to_message(Parameters(ReactToMessageInput {
            room_id: ROOM.to_string(),
            event_id: OTHER_EVENT.to_string(),
            emoji: "👀".to_string(),
        }))
        .await
        .expect("react");
    let text = tool_text(&result);
    assert!(
        text.contains("CryptoNotBootstrappedError") || !text.starts_with("Error:"),
        "{text}"
    );
    assert!(!text.contains(TOKEN), "{text}");
}
