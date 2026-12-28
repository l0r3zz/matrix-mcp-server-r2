//! `reject_invite` against a wiremock homeserver.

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
const OTHER_BODY: &str = "invite-secret-body";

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

fn member_event(state_key: &str, sender: &str, membership: &str) -> Value {
    json!({
        "type": "m.room.member",
        "state_key": state_key,
        "sender": sender,
        "content": { "membership": membership }
    })
}

fn invite_sync(encrypted: bool) -> Value {
    let mut events = vec![
        member_event(OTHER, OTHER, "join"),
        member_event(SESSION_USER, OTHER, "invite"),
        json!({
            "type": "m.room.create",
            "state_key": "",
            "sender": OTHER,
            "content": { "creator": OTHER, "room_version": "10" }
        }),
        json!({
            "type": "m.room.name",
            "state_key": "",
            "sender": OTHER,
            "content": { "name": "Ops" }
        }),
        json!({
            "type": "m.room.topic",
            "state_key": "",
            "sender": OTHER,
            "content": { "topic": OTHER_BODY }
        }),
    ];
    if encrypted {
        events.push(json!({
            "type": "m.room.encryption",
            "state_key": "",
            "sender": OTHER,
            "content": { "algorithm": "m.megolm.v1.aes-sha2" }
        }));
    }
    json!({
        "next_batch": "s1",
        "rooms": {
            "invite": {
                ROOM: {
                    "invite_state": { "events": events }
                }
            }
        }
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

async fn mount_homeserver(mock: &MockServer, sync_body: Value) {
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
        .respond_with(ResponseTemplate::new(200).set_body_json(sync_body))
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
    Mock::given(method("POST"))
        .and(PathRegex::new(r"/join/?$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"room_id": ROOM})))
        .mount(mock)
        .await;
    Mock::given(method("POST"))
        .and(PathRegex::new(r"/leave/?$"))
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

fn count_path(found: &[Request], verb: &str, fragment: &str) -> usize {
    found
        .iter()
        .filter(|request| request.method.as_str() == verb && request.url.path().contains(fragment))
        .count()
}

fn assert_clean(text: &str) {
    assert!(!text.contains(TOKEN), "{text}");
    assert!(!text.contains(OTHER_BODY), "{text}");
    assert!(!logs().contains(TOKEN));
    assert!(!logs().contains(OTHER_BODY));
}

#[tokio::test]
#[serial]
async fn reject_invite_leaves_an_invited_room_and_does_not_join() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, invite_sync(false)).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let listed = server.list_invitations().await.expect("list");
    assert!(tool_text(&listed).contains(ROOM), "{}", tool_text(&listed));
    let result = server
        .reject_invite(Parameters(RoomIdInput {
            room_id: ROOM.to_string(),
        }))
        .await
        .expect("reject");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    let found = requests(&mock).await;
    assert_eq!(count_path(&found, "POST", "/leave"), 1);
    assert_eq!(count_path(&found, "POST", "/join"), 0);
    let after = server.list_invitations().await.expect("list after");
    assert!(!tool_text(&after).contains(ROOM), "{}", tool_text(&after));
    assert_clean(&text);
}

#[tokio::test]
#[serial]
async fn reject_invite_on_a_joined_room_or_missing_invite_returns_an_error() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, joined_sync()).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let joined = server
        .reject_invite(Parameters(RoomIdInput {
            room_id: ROOM.to_string(),
        }))
        .await
        .expect("joined reject");
    assert!(tool_failed(&joined), "{}", tool_text(&joined));
    assert_eq!(count_path(&requests(&mock).await, "POST", "/leave"), 0);

    let missing = server
        .reject_invite(Parameters(RoomIdInput {
            room_id: "!missing:example.com".to_string(),
        }))
        .await
        .expect("missing reject");
    assert!(tool_failed(&missing));
    assert_clean(&tool_text(&joined));
}

#[tokio::test]
#[serial]
async fn leave_room_still_declines_an_invite_and_still_leaves_a_joined_room() {
    init_logs();
    let invite_mock = MockServer::start().await;
    mount_homeserver(&invite_mock, invite_sync(false)).await;
    let invite_client = client_for(&invite_mock).await;
    let invite_server = MatrixMcpServer::new(invite_client, test_config(&invite_mock.uri()));
    let declined = invite_server
        .leave_room(Parameters(LeaveRoomInput {
            room_id: ROOM.to_string(),
            reason: None,
        }))
        .await
        .expect("leave invite");
    assert!(!tool_failed(&declined), "{}", tool_text(&declined));
    assert_eq!(
        count_path(&requests(&invite_mock).await, "POST", "/leave"),
        1
    );
    let after = invite_server
        .list_invitations()
        .await
        .expect("list after leave");
    assert!(!tool_text(&after).contains(ROOM), "{}", tool_text(&after));

    let joined_mock = MockServer::start().await;
    mount_homeserver(&joined_mock, joined_sync()).await;
    let joined_client = client_for(&joined_mock).await;
    let joined_server = MatrixMcpServer::new(joined_client, test_config(&joined_mock.uri()));
    let left = joined_server
        .leave_room(Parameters(LeaveRoomInput {
            room_id: ROOM.to_string(),
            reason: None,
        }))
        .await
        .expect("leave joined");
    assert!(!tool_failed(&left), "{}", tool_text(&left));
    assert_eq!(
        count_path(&requests(&joined_mock).await, "POST", "/leave"),
        1
    );
    assert_clean(&tool_text(&left));
}

#[cfg(feature = "e2ee")]
#[tokio::test]
#[serial]
async fn encrypted_invite_can_be_declined() {
    init_logs();
    let mock = MockServer::start().await;
    mount_homeserver(&mock, invite_sync(true)).await;
    let client = client_for(&mock).await;
    let mut config = (*test_config(&mock.uri())).clone();
    config.e2ee_enabled = true;
    let server = MatrixMcpServer::new(client, Arc::new(config));
    let result = server
        .reject_invite(Parameters(RoomIdInput {
            room_id: ROOM.to_string(),
        }))
        .await
        .expect("encrypted reject");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    assert_eq!(count_path(&requests(&mock).await, "POST", "/leave"), 1);
    assert_eq!(count_path(&requests(&mock).await, "POST", "/join"), 0);
    assert_clean(&text);
}
