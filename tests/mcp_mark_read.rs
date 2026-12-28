//! `mark_read` against a wiremock homeserver.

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
const OLDER: &str = "$older:example.com";
const SAME_TS: &str = "$same:example.com";
const NEWER: &str = "$newer:example.com";
const MARKER: &str = "$marker:example.com";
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
        let event = if path.contains(OLDER) || path.contains("%24older") {
            (OLDER, 1000u64)
        } else if path.contains(SAME_TS) || path.contains("%24same") {
            (SAME_TS, 2000u64)
        } else if path.contains(NEWER) || path.contains("%24newer") {
            (NEWER, 3000u64)
        } else if path.contains(MARKER) || path.contains("%24marker") {
            (MARKER, 2000u64)
        } else if path.contains(ENCRYPTED_EVENT) || path.contains("%24secret") {
            return ResponseTemplate::new(200).set_body_json(json!({
                "type": "m.room.encrypted",
                "event_id": ENCRYPTED_EVENT,
                "room_id": ROOM,
                "sender": OTHER,
                "origin_server_ts": 2500u64,
                "content": {
                    "algorithm": "m.megolm.v1.aes-sha2",
                    "ciphertext": "cipher",
                    "sender_key": "key",
                    "session_id": "session",
                    "device_id": "DEVICE"
                }
            }));
        } else {
            return ResponseTemplate::new(404).set_body_json(json!({
                "errcode": "M_NOT_FOUND",
                "error": format!("Event not found at {path}")
            }));
        };
        ResponseTemplate::new(200).set_body_json(json!({
            "type": "m.room.message",
            "event_id": event.0,
            "room_id": ROOM,
            "sender": OTHER,
            "origin_server_ts": event.1,
            "content": { "msgtype": "m.text", "body": OTHER_BODY }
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

fn joined_sync(marker: Option<&str>) -> Value {
    let account_data = match marker {
        Some(event_id) => json!({
            "events": [{
                "type": "m.fully_read",
                "content": { "event_id": event_id }
            }]
        }),
        None => json!({ "events": [] }),
    };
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
                    },
                    "account_data": account_data
                }
            }
        }
    })
}

async fn mount_homeserver(mock: &MockServer, marker: Option<&str>) {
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
        .respond_with(ResponseTemplate::new(200).set_body_json(joined_sync(marker)))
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
    Mock::given(method("POST"))
        .and(PathRegex::new(r"/read_markers/?$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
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

fn marker_posts(found: &[Request]) -> Vec<Value> {
    found
        .iter()
        .filter(|request| {
            request.method.as_str() == "POST" && request.url.path().contains("/read_markers")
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
async fn mark_read_sends_a_fully_read_marker_and_a_public_receipt() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, None).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .mark_read(Parameters(MarkReadInput {
            room_id: ROOM.to_string(),
            event_id: NEWER.to_string(),
        }))
        .await
        .expect("mark read");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    let bodies = marker_posts(&requests(&mock).await);
    assert_eq!(bodies.len(), 1);
    assert_eq!(bodies[0]["m.fully_read"], NEWER);
    assert_eq!(bodies[0]["m.read"], NEWER);
    assert!(bodies[0].get("m.read.private").is_none());
    assert_clean(&text);

    let again = server
        .mark_read(Parameters(MarkReadInput {
            room_id: ROOM.to_string(),
            event_id: NEWER.to_string(),
        }))
        .await
        .expect("second mark read");
    assert!(!tool_failed(&again), "{}", tool_text(&again));
}

#[tokio::test]
#[serial]
async fn a_missing_room_event_or_undecryptable_target_sends_no_receipt() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, None).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let missing_room = server
        .mark_read(Parameters(MarkReadInput {
            room_id: "!missing:example.com".to_string(),
            event_id: NEWER.to_string(),
        }))
        .await
        .expect("missing room");
    assert!(tool_failed(&missing_room));
    let missing_event = server
        .mark_read(Parameters(MarkReadInput {
            room_id: ROOM.to_string(),
            event_id: "$missing:example.com".to_string(),
        }))
        .await
        .expect("missing event");
    assert!(tool_failed(&missing_event));
    let encrypted = server
        .mark_read(Parameters(MarkReadInput {
            room_id: ROOM.to_string(),
            event_id: ENCRYPTED_EVENT.to_string(),
        }))
        .await
        .expect("encrypted");
    assert!(tool_failed(&encrypted));
    assert!(marker_posts(&requests(&mock).await).is_empty());
    assert_clean(&tool_text(&encrypted));
}

#[tokio::test]
#[serial]
async fn an_older_event_or_same_timestamp_different_id_sends_no_new_receipt() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, Some(MARKER)).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let older = server
        .mark_read(Parameters(MarkReadInput {
            room_id: ROOM.to_string(),
            event_id: OLDER.to_string(),
        }))
        .await
        .expect("older");
    assert!(!tool_failed(&older), "{}", tool_text(&older));
    let same = server
        .mark_read(Parameters(MarkReadInput {
            room_id: ROOM.to_string(),
            event_id: SAME_TS.to_string(),
        }))
        .await
        .expect("same timestamp");
    assert!(!tool_failed(&same), "{}", tool_text(&same));
    assert!(marker_posts(&requests(&mock).await).is_empty());
    assert_clean(&tool_text(&older));
    assert_clean(&tool_text(&same));
}

#[cfg(feature = "e2ee")]
#[tokio::test]
#[serial]
async fn encrypted_room_mark_read_uses_the_same_readable_event_path() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, None).await;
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
        .mark_read(Parameters(MarkReadInput {
            room_id: ROOM.to_string(),
            event_id: NEWER.to_string(),
        }))
        .await
        .expect("encrypted mark read");
    let text = tool_text(&result);
    assert!(
        !tool_failed(&result) || text.contains("could not be decrypted"),
        "{text}"
    );
    assert_clean(&text);
}
