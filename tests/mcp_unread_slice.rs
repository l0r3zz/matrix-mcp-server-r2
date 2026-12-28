//! Unread slice on `get_notification_counts` against a wiremock homeserver.

use matrix_mcp_server_r2::config::Config;
use matrix_mcp_server_r2::mcp::server::*;
use matrix_sdk::{
    authentication::matrix::MatrixSession, config::SyncSettings, store::RoomLoadSettings, Client,
    SessionMeta, SessionTokens,
};
use rmcp::handler::server::wrapper::Parameters;
use ruma::{OwnedDeviceId, OwnedUserId};
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use wiremock::matchers::{method, path};
use wiremock::{Match, Mock, MockServer, Request, ResponseTemplate};

const SESSION_USER: &str = "@agent0-5:example.com";
const OTHER: &str = "@other:example.com";
const ROOM: &str = "!ops:example.com";
const TOKEN: &str = "test_access_token";
const MARKER: &str = "$marker:example.com";
const NEWER: &str = "$newer:example.com";
const OWN: &str = "$own:example.com";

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
                    "account_data": account_data,
                    "unread_notifications": {
                        "notification_count": 1,
                        "highlight_count": 0
                    }
                }
            }
        }
    })
}

fn message(event_id: &str, sender: &str, body: &str, ts: u64) -> Value {
    json!({
        "type": "m.room.message",
        "event_id": event_id,
        "sender": sender,
        "origin_server_ts": ts,
        "content": { "msgtype": "m.text", "body": body }
    })
}

async fn mount_homeserver(mock: &MockServer, marker: Option<&str>, chunk: Vec<Value>) {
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
        .and(PathRegex::new(r"/rooms/.*/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "start": "s1",
            "chunk": chunk
        })))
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

#[tokio::test]
async fn room_filter_without_a_marker_returns_the_latest_messages() {
    let mock = MockServer::start().await;
    mount_homeserver(
        &mock,
        None,
        vec![
            message(NEWER, OTHER, "latest unread", 3000),
            message(OWN, SESSION_USER, "own message", 2500),
            message(MARKER, OTHER, "older message", 2000),
        ],
    )
    .await;
    let server = MatrixMcpServer::new(client_for(&mock).await, test_config(&mock.uri()));
    let result = server
        .get_notification_counts(Parameters(GetNotificationCountsInput {
            room_filter: Some(ROOM.into()),
            limit: None,
        }))
        .await
        .expect("tool");
    let text = tool_text(&result);
    assert!(text.contains("Read marker: none"), "{text}");
    assert!(text.contains("latest unread"), "{text}");
    assert!(text.contains("older message"), "{text}");
    assert!(!text.contains("own message"), "{text}");
}

#[tokio::test]
async fn room_filter_stops_at_the_read_marker() {
    let mock = MockServer::start().await;
    mount_homeserver(
        &mock,
        Some(MARKER),
        vec![
            message(NEWER, OTHER, "after marker", 3000),
            message(OWN, SESSION_USER, "own after marker", 2500),
            message(MARKER, OTHER, "marker body", 2000),
            message("$older:example.com", OTHER, "before marker", 1000),
        ],
    )
    .await;
    let server = MatrixMcpServer::new(client_for(&mock).await, test_config(&mock.uri()));
    let result = server
        .get_notification_counts(Parameters(GetNotificationCountsInput {
            room_filter: Some(ROOM.into()),
            limit: None,
        }))
        .await
        .expect("tool");
    let text = tool_text(&result);
    assert!(text.contains(&format!("Read marker: {MARKER}")), "{text}");
    assert!(text.contains("after marker"), "{text}");
    assert!(!text.contains("own after marker"), "{text}");
    assert!(!text.contains("before marker"), "{text}");
    assert!(!text.contains("marker body"), "{text}");
}

#[tokio::test]
async fn counts_without_a_room_filter_stay_count_only() {
    let mock = MockServer::start().await;
    mount_homeserver(&mock, None, vec![message(NEWER, OTHER, "hidden", 3000)]).await;
    let server = MatrixMcpServer::new(client_for(&mock).await, test_config(&mock.uri()));
    let result = server
        .get_notification_counts(Parameters(GetNotificationCountsInput {
            room_filter: None,
            limit: None,
        }))
        .await
        .expect("tool");
    let text = tool_text(&result);
    assert!(text.contains("Unread: 1 messages"), "{text}");
    assert!(!text.contains("Unread messages"), "{text}");
    assert!(!text.contains("hidden"), "{text}");
}
