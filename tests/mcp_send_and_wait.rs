//! `send_and_wait` against a wiremock homeserver.

use matrix_mcp_server_r2::config::Config;
use matrix_mcp_server_r2::mcp::server::*;
use matrix_mcp_server_r2::wait;
use matrix_sdk::{
    authentication::matrix::MatrixSession, config::SyncSettings, store::RoomLoadSettings, Client,
    SessionMeta, SessionTokens,
};
use rmcp::handler::server::wrapper::Parameters;
use ruma::{OwnedDeviceId, OwnedUserId};
use serde_json::{json, Value};
use serial_test::serial;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use wiremock::matchers::{method, path};
use wiremock::{Match, Mock, MockServer, Request, Respond, ResponseTemplate};

const SESSION_USER: &str = "@agent0-5:example.com";
const OTHER: &str = "@other:example.com";
const THIRD: &str = "@third:example.com";
const ROOM: &str = "!ops:example.com";
const TOKEN: &str = "test_access_token";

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

fn now_ms() -> u64 {
    u64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_millis(),
    )
    .unwrap_or(0)
}

fn text_event(event_id: &str, sender: &str, body: &str) -> Value {
    json!({
        "type": "m.room.message",
        "event_id": event_id,
        "sender": sender,
        "origin_server_ts": now_ms(),
        "content": { "msgtype": "m.text", "body": body }
    })
}

fn reaction_event() -> Value {
    json!({
        "type": "m.reaction",
        "event_id": "$react:example.com",
        "sender": OTHER,
        "origin_server_ts": now_ms(),
        "content": {
            "m.relates_to": {
                "rel_type": "m.annotation",
                "event_id": "$sent:example.com",
                "key": "👀"
            }
        }
    })
}

fn encrypted_event() -> Value {
    json!({
        "type": "m.room.encrypted",
        "event_id": "$utd:example.com",
        "sender": OTHER,
        "origin_server_ts": now_ms(),
        "content": {
            "algorithm": "m.megolm.v1.aes-sha2",
            "sender_key": "sender-key",
            "ciphertext": "not-a-real-ciphertext",
            "session_id": "session",
            "device_id": "DEVICE"
        }
    })
}

fn joined_sync(batch: &str, events: Vec<Value>) -> Value {
    json!({
        "next_batch": batch,
        "rooms": {
            "join": {
                ROOM: {
                    "summary": {
                        "m.joined_member_count": 3,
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
                            },
                            {
                                "type": "m.room.member",
                                "state_key": THIRD,
                                "event_id": "$join-third:example.com",
                                "sender": THIRD,
                                "origin_server_ts": 4,
                                "content": { "membership": "join" }
                            }
                        ]
                    },
                    "timeline": {
                        "events": events,
                        "limited": false,
                        "prev_batch": "p"
                    }
                }
            }
        }
    })
}

struct SyncSwitch {
    step: AtomicUsize,
    later: Mutex<Value>,
}

impl SyncSwitch {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            step: AtomicUsize::new(0),
            later: Mutex::new(joined_sync("s1", Vec::new())),
        })
    }

    fn set_later(&self, body: Value) {
        *self.later.lock().expect("later") = body;
        self.step.store(1, Ordering::SeqCst);
    }
}

impl Respond for SyncSwitch {
    fn respond(&self, _request: &Request) -> ResponseTemplate {
        if self.step.load(Ordering::SeqCst) == 0 {
            ResponseTemplate::new(200).set_body_json(joined_sync("s1", Vec::new()))
        } else {
            ResponseTemplate::new(200).set_body_json(self.later.lock().expect("later").clone())
        }
    }
}

#[derive(Clone)]
struct SyncResponder(Arc<SyncSwitch>);

impl Respond for SyncResponder {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        self.0.respond(request)
    }
}

async fn mount_homeserver(mock: &MockServer, sync: SyncResponder) {
    mount_homeserver_with_send(mock, sync, true).await;
}

async fn mount_homeserver_with_send(mock: &MockServer, sync: SyncResponder, send_ok: bool) {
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
        .respond_with(sync)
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
    let send_response = if send_ok {
        ResponseTemplate::new(200).set_body_json(json!({"event_id": "$sent:example.com"}))
    } else {
        ResponseTemplate::new(500).set_body_json(json!({
            "errcode": "M_UNKNOWN",
            "error": "no"
        }))
    };
    Mock::given(method("PUT"))
        .and(PathRegex::new(r"/send/m\.room\.message/"))
        .respond_with(send_response)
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
    wait::register(&client);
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

async fn send_count(mock: &MockServer) -> usize {
    mock.received_requests()
        .await
        .expect("requests")
        .iter()
        .filter(|request| {
            request.method.as_str() == "PUT" && request.url.path().contains("/send/m.room.message/")
        })
        .count()
}

async fn wait_for_send(mock: &MockServer) {
    for _ in 0..40 {
        if send_count(mock).await > 0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
}

#[tokio::test]
#[serial]
async fn send_and_wait_returns_the_next_qualifying_reply() {
    let mock = MockServer::start().await;
    let sync = SyncSwitch::new();
    mount_homeserver(&mock, SyncResponder(Arc::clone(&sync))).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client.clone(), test_config(&mock.uri()));
    let handle = tokio::spawn(async move {
        server
            .send_and_wait(Parameters(SendAndWaitInput {
                room_id: ROOM.to_string(),
                message: "question".to_string(),
                target_user_id: None,
                timeout_seconds: Some(5),
            }))
            .await
    });
    wait_for_send(&mock).await;
    sync.set_later(joined_sync(
        "s2",
        vec![text_event("$reply:example.com", OTHER, "answer")],
    ));
    client
        .sync_once(SyncSettings::default().timeout(Duration::from_secs(2)))
        .await
        .expect("reply sync");
    let result = handle.await.expect("join").expect("tool");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    assert!(text.contains(OTHER), "{text}");
    assert!(text.contains("$reply:example.com"), "{text}");
    assert!(text.contains("answer"), "{text}");
    assert_eq!(send_count(&mock).await, 1);
}

#[tokio::test]
#[serial]
async fn send_and_wait_honors_target_user_and_ignores_own_and_reactions() {
    let mock = MockServer::start().await;
    let sync = SyncSwitch::new();
    mount_homeserver(&mock, SyncResponder(Arc::clone(&sync))).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client.clone(), test_config(&mock.uri()));
    let handle = tokio::spawn(async move {
        server
            .send_and_wait(Parameters(SendAndWaitInput {
                room_id: ROOM.to_string(),
                message: "question".to_string(),
                target_user_id: Some(THIRD.to_string()),
                timeout_seconds: Some(5),
            }))
            .await
    });
    wait_for_send(&mock).await;
    sync.set_later(joined_sync(
        "s2",
        vec![
            text_event("$own:example.com", SESSION_USER, "own later"),
            reaction_event(),
            encrypted_event(),
            text_event("$other:example.com", OTHER, "not the target"),
            text_event("$third:example.com", THIRD, "target reply"),
        ],
    ));
    client
        .sync_once(SyncSettings::default().timeout(Duration::from_secs(2)))
        .await
        .expect("reply sync");
    let result = handle.await.expect("join").expect("tool");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    assert!(text.contains(THIRD), "{text}");
    assert!(text.contains("target reply"), "{text}");
    assert!(!text.contains("not the target"), "{text}");
}

#[tokio::test]
#[serial]
async fn send_and_wait_times_out_and_leaves_the_sent_message() {
    let mock = MockServer::start().await;
    let sync = SyncSwitch::new();
    mount_homeserver(&mock, SyncResponder(sync)).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .send_and_wait(Parameters(SendAndWaitInput {
            room_id: ROOM.to_string(),
            message: "question".to_string(),
            target_user_id: None,
            timeout_seconds: Some(1),
        }))
        .await
        .expect("tool");
    assert!(tool_failed(&result), "{}", tool_text(&result));
    assert_eq!(send_count(&mock).await, 1);
}

#[tokio::test]
#[serial]
async fn omitted_timeout_seconds_waits_and_can_return_a_reply() {
    let mock = MockServer::start().await;
    let sync = SyncSwitch::new();
    mount_homeserver(&mock, SyncResponder(Arc::clone(&sync))).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client.clone(), test_config(&mock.uri()));
    let handle = tokio::spawn(async move {
        server
            .send_and_wait(Parameters(SendAndWaitInput {
                room_id: ROOM.to_string(),
                message: "question".to_string(),
                target_user_id: None,
                timeout_seconds: None,
            }))
            .await
    });
    wait_for_send(&mock).await;
    sync.set_later(joined_sync(
        "s2",
        vec![text_event(
            "$reply:example.com",
            OTHER,
            "default wait reply",
        )],
    ));
    client
        .sync_once(SyncSettings::default().timeout(Duration::from_secs(2)))
        .await
        .expect("reply sync");
    let result = handle.await.expect("join").expect("tool");
    let text = tool_text(&result);
    assert!(!tool_failed(&result), "{text}");
    assert!(text.contains("default wait reply"), "{text}");
}

#[tokio::test]
#[serial]
async fn a_timeout_above_300_is_rejected_and_does_not_send() {
    let mock = MockServer::start().await;
    let sync = SyncSwitch::new();
    mount_homeserver(&mock, SyncResponder(sync)).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .send_and_wait(Parameters(SendAndWaitInput {
            room_id: ROOM.to_string(),
            message: "question".to_string(),
            target_user_id: None,
            timeout_seconds: Some(301),
        }))
        .await
        .expect("tool");
    assert!(tool_failed(&result), "{}", tool_text(&result));
    assert_eq!(send_count(&mock).await, 0);
}

#[tokio::test]
#[serial]
async fn a_zero_timeout_is_rejected_and_does_not_send() {
    let mock = MockServer::start().await;
    let sync = SyncSwitch::new();
    mount_homeserver(&mock, SyncResponder(sync)).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let result = server
        .send_and_wait(Parameters(SendAndWaitInput {
            room_id: ROOM.to_string(),
            message: "question".to_string(),
            target_user_id: None,
            timeout_seconds: Some(0),
        }))
        .await
        .expect("tool");
    assert!(tool_failed(&result), "{}", tool_text(&result));
    assert_eq!(send_count(&mock).await, 0);
}

#[tokio::test]
#[serial]
async fn a_failed_send_returns_an_error_and_does_not_wait() {
    let mock = MockServer::start().await;
    let sync = SyncSwitch::new();
    mount_homeserver_with_send(&mock, SyncResponder(sync), false).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client, test_config(&mock.uri()));
    let started = std::time::Instant::now();
    let result = server
        .send_and_wait(Parameters(SendAndWaitInput {
            room_id: ROOM.to_string(),
            message: "question".to_string(),
            target_user_id: None,
            timeout_seconds: Some(5),
        }))
        .await
        .expect("tool");
    assert!(tool_failed(&result), "{}", tool_text(&result));
    assert!(started.elapsed() < Duration::from_secs(3));
}

#[tokio::test]
#[serial]
async fn send_and_wait_works_when_the_bot_is_off() {
    let mock = MockServer::start().await;
    let sync = SyncSwitch::new();
    mount_homeserver(&mock, SyncResponder(Arc::clone(&sync))).await;
    let client = client_for(&mock).await;
    let server = MatrixMcpServer::new(client.clone(), test_config(&mock.uri()));
    let handle = tokio::spawn(async move {
        server
            .send_and_wait(Parameters(SendAndWaitInput {
                room_id: ROOM.to_string(),
                message: "question".to_string(),
                target_user_id: None,
                timeout_seconds: Some(5),
            }))
            .await
    });
    wait_for_send(&mock).await;
    sync.set_later(joined_sync(
        "s2",
        vec![text_event("$reply:example.com", OTHER, "bot off reply")],
    ));
    client
        .sync_once(SyncSettings::default().timeout(Duration::from_secs(2)))
        .await
        .expect("reply sync");
    let result = handle.await.expect("join").expect("tool");
    assert!(!tool_failed(&result), "{}", tool_text(&result));
}

#[cfg(feature = "e2ee")]
#[tokio::test]
#[serial]
async fn encrypted_send_and_wait_uses_the_same_bootstrap_check() {
    let mock = MockServer::start().await;
    let sync = SyncSwitch::new();
    mount_homeserver(&mock, SyncResponder(sync)).await;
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
        .send_and_wait(Parameters(SendAndWaitInput {
            room_id: ROOM.to_string(),
            message: "question".to_string(),
            target_user_id: None,
            timeout_seconds: Some(1),
        }))
        .await
        .expect("tool");
    let text = tool_text(&result);
    assert!(
        text.contains("CryptoNotBootstrappedError") || text.contains("Timed out"),
        "{text}"
    );
}
