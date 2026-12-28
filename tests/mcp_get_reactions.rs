//! `get_reactions` against a wiremock homeserver.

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
const THIRD: &str = "@third:example.com";
const ROOM: &str = "!ops:example.com";
const TOKEN: &str = "test_access_token";
const TARGET: &str = "$theirs:example.com";
const EMPTY_TARGET: &str = "$empty:example.com";
const ENCRYPTED_EVENT: &str = "$secret:example.com";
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
        if path.contains(TARGET) || path.contains("%24theirs") {
            ResponseTemplate::new(200).set_body_json(json!({
                "type": "m.room.message",
                "event_id": TARGET,
                "room_id": ROOM,
                "sender": OTHER,
                "origin_server_ts": 1700000011000u64,
                "content": { "msgtype": "m.text", "body": OTHER_BODY }
            }))
        } else if path.contains(EMPTY_TARGET) || path.contains("%24empty") {
            ResponseTemplate::new(200).set_body_json(json!({
                "type": "m.room.message",
                "event_id": EMPTY_TARGET,
                "room_id": ROOM,
                "sender": OTHER,
                "origin_server_ts": 1700000012000u64,
                "content": { "msgtype": "m.text", "body": "quiet" }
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
        } else {
            ResponseTemplate::new(404).set_body_json(json!({
                "errcode": "M_NOT_FOUND",
                "error": format!("Event not found at {path}")
            }))
        }
    }
}

fn reaction(event_id: &str, sender: &str, emoji: &str) -> Value {
    json!({
        "type": "m.reaction",
        "event_id": event_id,
        "room_id": ROOM,
        "sender": sender,
        "origin_server_ts": 1700000020000u64,
        "content": {
            "m.relates_to": {
                "rel_type": "m.annotation",
                "event_id": TARGET,
                "key": emoji
            }
        }
    })
}

struct RelationsResponder;

impl wiremock::Respond for RelationsResponder {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let path = request.url.path();
        if path.contains(EMPTY_TARGET) || path.contains("%24empty") {
            return ResponseTemplate::new(200).set_body_json(json!({
                "chunk": [],
                "prev_batch": null,
                "next_batch": null
            }));
        }
        let from = request
            .url
            .query_pairs()
            .find(|(key, _)| key == "from")
            .map(|(_, value)| value.into_owned());
        if from.as_deref() == Some("page2") {
            return ResponseTemplate::new(200).set_body_json(json!({
                "chunk": [reaction("$react-2:example.com", THIRD, "👀")],
                "prev_batch": null,
                "next_batch": null
            }));
        }
        ResponseTemplate::new(200).set_body_json(json!({
            "chunk": [
                reaction("$react-1:example.com", SESSION_USER, "👀"),
                {
                    "type": "m.room.encrypted",
                    "event_id": "$react-utd:example.com",
                    "room_id": ROOM,
                    "sender": OTHER,
                    "origin_server_ts": 1700000021000u64,
                    "content": {
                        "algorithm": "m.megolm.v1.aes-sha2",
                        "ciphertext": "cipher",
                        "sender_key": "key",
                        "session_id": "session",
                        "device_id": "DEVICE"
                    }
                }
            ],
            "prev_batch": "page2",
            "next_batch": null
        }))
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
                        "events": [],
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
    Mock::given(method("GET"))
        .and(PathRegex::new(r"/relations/"))
        .respond_with(RelationsResponder)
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

fn assert_clean(text: &str) {
    assert!(!text.contains(TOKEN), "{text}");
    assert!(!text.contains(OTHER_BODY), "{text}");
    assert!(!logs().contains(TOKEN));
    assert!(!logs().contains(OTHER_BODY));
}

#[tokio::test]
#[serial]
async fn get_reactions_returns_emoji_and_sender_and_follows_pages() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .get_reactions(Parameters(GetReactionsInput {
            room_id: ROOM.to_string(),
            event_id: TARGET.to_string(),
        }))
        .await
        .expect("reactions");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    let body: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(body["roomId"], ROOM);
    assert_eq!(body["eventId"], TARGET);
    let reactions = body["reactions"].as_array().expect("reactions");
    assert_eq!(reactions.len(), 2);
    assert!(reactions
        .iter()
        .any(|entry| entry["emoji"] == "👀" && entry["sender"] == SESSION_USER));
    assert!(reactions
        .iter()
        .any(|entry| entry["emoji"] == "👀" && entry["sender"] == THIRD));
    assert!(!text.contains("$react-utd"));
    assert_clean(&text);
}

#[tokio::test]
#[serial]
async fn an_event_with_no_reactions_returns_an_empty_list() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .get_reactions(Parameters(GetReactionsInput {
            room_id: ROOM.to_string(),
            event_id: EMPTY_TARGET.to_string(),
        }))
        .await
        .expect("empty reactions");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    let body: Value = serde_json::from_str(&text).expect("json");
    assert_eq!(body["reactions"], json!([]));
    assert_clean(&text);
}

#[tokio::test]
#[serial]
async fn a_missing_room_event_or_unreadable_target_returns_an_error() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let missing_room = server
        .get_reactions(Parameters(GetReactionsInput {
            room_id: "!missing:example.com".to_string(),
            event_id: TARGET.to_string(),
        }))
        .await
        .expect("missing room");
    assert!(tool_failed(&missing_room));
    let missing_event = server
        .get_reactions(Parameters(GetReactionsInput {
            room_id: ROOM.to_string(),
            event_id: "$missing:example.com".to_string(),
        }))
        .await
        .expect("missing event");
    assert!(tool_failed(&missing_event));
    let encrypted = server
        .get_reactions(Parameters(GetReactionsInput {
            room_id: ROOM.to_string(),
            event_id: ENCRYPTED_EVENT.to_string(),
        }))
        .await
        .expect("encrypted target");
    assert!(tool_failed(&encrypted));
    assert_clean(&tool_text(&encrypted));
}

#[cfg(feature = "e2ee")]
#[tokio::test]
#[serial]
async fn encrypted_room_reactions_use_the_same_readable_event_path() {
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
        .get_reactions(Parameters(GetReactionsInput {
            room_id: ROOM.to_string(),
            event_id: TARGET.to_string(),
        }))
        .await
        .expect("encrypted reactions");
    let text = tool_text(&result);
    assert!(
        !tool_failed(&result) || text.contains("could not be decrypted"),
        "{text}"
    );
    assert_clean(&text);
}
