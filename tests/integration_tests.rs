//! Integration tests using wiremock to mock a Matrix homeserver.
//!
//! These tests exercise the tool methods on MatrixMcpServer directly,
//! verifying that matrix-sdk calls are translated into the correct
//! MCP tool results.

use matrix_mcp_server_r2::config::Config;
use matrix_mcp_server_r2::mcp::server::*;
use matrix_sdk::{
    authentication::matrix::MatrixSession, config::SyncSettings, store::RoomLoadSettings, Client,
    SessionMeta, SessionTokens,
};
use rmcp::handler::server::wrapper::Parameters;
use ruma::{OwnedDeviceId, OwnedUserId};
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const TEST_USER: &str = "@bot:localhost";
const TEST_TOKEN: &str = "test_access_token";

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn test_config(homeserver_url: &str) -> Arc<Config> {
    Arc::new(Config {
        matrix_homeserver_url: homeserver_url.to_string(),
        matrix_access_token: TEST_TOKEN.to_string(),
        matrix_user_id: TEST_USER.to_string(),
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
        a0_api_url: "http://localhost:80/api/api_message".to_string(),
        amctl_url: "http://172.23.88.254:8077".to_string(),
        amctl_api_key: None,
        trusted_senders: Vec::new(),
        bot_state_dir: "/a0/usr/workdir/matrix-bot".to_string(),
        a0_chats_dir: "/tmp".to_string(),
        context_cap_bytes: 0,
    })
}

/// Minimal /sync response with one joined room.
fn sync_response_one_room() -> serde_json::Value {
    json!({
        "next_batch": "s1_batch",
        "rooms": {
            "join": {
                "!testroom:localhost": {
                    "timeline": {
                        "events": [
                            {
                                "type": "m.room.message",
                                "event_id": "$msg1",
                                "sender": "@alice:localhost",
                                "origin_server_ts": 1700000000000u64,
                                "content": {
                                    "msgtype": "m.text",
                                    "body": "Hello from Alice"
                                }
                            },
                            {
                                "type": "m.room.message",
                                "event_id": "$msg2",
                                "sender": "@bob:localhost",
                                "origin_server_ts": 1700000060000u64,
                                "content": {
                                    "msgtype": "m.text",
                                    "body": "Hi Alice!"
                                }
                            }
                        ],
                        "prev_batch": "p1",
                        "limited": false
                    },
                    "state": {
                        "events": [
                            {
                                "type": "m.room.create",
                                "state_key": "",
                                "event_id": "$create",
                                "sender": "@alice:localhost",
                                "origin_server_ts": 1699999000000u64,
                                "content": { "creator": "@alice:localhost", "room_version": "10" }
                            },
                            {
                                "type": "m.room.name",
                                "state_key": "",
                                "event_id": "$name",
                                "sender": "@alice:localhost",
                                "origin_server_ts": 1699999001000u64,
                                "content": { "name": "Test Room" }
                            },
                            {
                                "type": "m.room.topic",
                                "state_key": "",
                                "event_id": "$topic",
                                "sender": "@alice:localhost",
                                "origin_server_ts": 1699999002000u64,
                                "content": { "topic": "A test room for integration tests" }
                            },
                            {
                                "type": "m.room.join_rules",
                                "state_key": "",
                                "event_id": "$join_rules",
                                "sender": "@alice:localhost",
                                "origin_server_ts": 1699999002100u64,
                                "content": { "join_rule": "invite" }
                            },
                            {
                                "type": "m.room.history_visibility",
                                "state_key": "",
                                "event_id": "$history",
                                "sender": "@alice:localhost",
                                "origin_server_ts": 1699999002200u64,
                                "content": { "history_visibility": "invited" }
                            },
                            {
                                "type": "m.room.power_levels",
                                "state_key": "",
                                "event_id": "$power",
                                "sender": "@alice:localhost",
                                "origin_server_ts": 1699999002300u64,
                                "content": {
                                    "users": { "@bot:localhost": 100, "@alice:localhost": 50 },
                                    "users_default": 0,
                                    "events_default": 0,
                                    "state_default": 50,
                                    "invite": 0,
                                    "kick": 50,
                                    "ban": 50,
                                    "redact": 50
                                }
                            },
                            {
                                "type": "m.room.member",
                                "state_key": "@bot:localhost",
                                "event_id": "$join_bot",
                                "sender": "@bot:localhost",
                                "origin_server_ts": 1699999003000u64,
                                "content": { "membership": "join", "displayname": "MCP Bot" }
                            },
                            {
                                "type": "m.room.member",
                                "state_key": "@alice:localhost",
                                "event_id": "$join_alice",
                                "sender": "@alice:localhost",
                                "origin_server_ts": 1699999004000u64,
                                "content": { "membership": "join", "displayname": "Alice" }
                            },
                            {
                                "type": "m.room.member",
                                "state_key": "@bob:localhost",
                                "event_id": "$join_bob",
                                "sender": "@bob:localhost",
                                "origin_server_ts": 1699999005000u64,
                                "content": { "membership": "join", "displayname": "Bob" }
                            }
                        ]
                    },
                    "account_data": { "events": [] },
                    "ephemeral": { "events": [] },
                    "unread_notifications": {
                        "notification_count": 2,
                        "highlight_count": 1
                    }
                }
            },
            "invite": {},
            "leave": {}
        },
        "presence": { "events": [] },
        "account_data": { "events": [] },
        "to_device": { "events": [] },
        "device_lists": { "changed": [], "left": [] }
    })
}

/// Empty /sync response (no rooms).
fn sync_response_empty() -> serde_json::Value {
    json!({
        "next_batch": "s_empty",
        "rooms": { "join": {}, "invite": {}, "leave": {} },
        "presence": { "events": [] },
        "account_data": { "events": [] },
        "to_device": { "events": [] },
        "device_lists": { "changed": [], "left": [] }
    })
}

/// Mount all the standard Matrix API mocks needed before sync_once works.
async fn mount_base_mocks(mock: &MockServer, sync_body: serde_json::Value) {
    // Versions endpoint -- matrix-sdk may probe this
    Mock::given(method("GET"))
        .and(path("/_matrix/client/versions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "versions": ["v1.1", "v1.2", "v1.3"],
            "unstable_features": {}
        })))
        .mount(mock)
        .await;

    // Sync endpoint
    Mock::given(method("GET"))
        .and(path("/_matrix/client/v3/sync"))
        .respond_with(ResponseTemplate::new(200).set_body_json(sync_body))
        .mount(mock)
        .await;

    // Filter endpoint (matrix-sdk may try to upload a filter)
    Mock::given(method("POST"))
        .and(path_regex::PathRegexMatcher::new(
            r"/_matrix/client/v3/user/.*/filter",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "filter_id": "0" })))
        .mount(mock)
        .await;

    // Capabilities (sometimes probed during build)
    Mock::given(method("GET"))
        .and(path("/_matrix/client/v3/capabilities"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "capabilities": {} })))
        .mount(mock)
        .await;

    // Pushrules (probed during sync setup)
    Mock::given(method("GET"))
        .and(path("/_matrix/client/v3/pushrules/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "global": {} })))
        .mount(mock)
        .await;

    // With the e2ee feature, room.send asks whether m.room.encryption is set.
    // A Matrix M_NOT_FOUND means the room is not encrypted. A bare 404 body is
    // not that answer and fails the send.
    Mock::given(method("GET"))
        .and(path_regex::PathRegexMatcher::new(
            r"/_matrix/client/v3/rooms/.*/state/m\.room\.encryption/?$",
        ))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "errcode": "M_NOT_FOUND",
            "error": "Event not found."
        })))
        .mount(mock)
        .await;
}

/// Create a matrix-sdk Client connected to the given wiremock server,
/// with session restored and one sync completed.
async fn create_test_client(mock_server: &MockServer) -> Client {
    let url = mock_server.uri();

    let client = Client::builder()
        .homeserver_url(&url)
        .build()
        .await
        .expect("Failed to build test client");

    let session = MatrixSession {
        meta: SessionMeta {
            user_id: OwnedUserId::try_from(TEST_USER).unwrap(),
            device_id: OwnedDeviceId::from("TEST_DEVICE"),
        },
        tokens: SessionTokens {
            access_token: TEST_TOKEN.to_string(),
            refresh_token: None,
        },
    };
    client
        .matrix_auth()
        .restore_session(session, RoomLoadSettings::default())
        .await
        .expect("Failed to restore test session");

    client
        .sync_once(SyncSettings::default().timeout(Duration::from_secs(3)))
        .await
        .expect("Test sync_once failed");

    client
}

fn build_server(client: Client, homeserver_url: &str) -> MatrixMcpServer {
    MatrixMcpServer::new(client, test_config(homeserver_url))
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[tokio::test]
async fn test_list_joined_rooms_with_one_room() {
    let mock = MockServer::start().await;
    mount_base_mocks(&mock, sync_response_one_room()).await;

    let client = create_test_client(&mock).await;
    let server = build_server(client, &mock.uri());

    let result = server.list_joined_rooms().await.expect("tool call failed");
    let text = format!("{:?}", result);
    assert!(
        text.contains("Test Room"),
        "Expected room name in output: {}",
        text
    );
    assert!(
        text.contains("!testroom:localhost"),
        "Expected room ID in output: {}",
        text
    );
}

#[tokio::test]
async fn test_list_joined_rooms_empty() {
    let mock = MockServer::start().await;
    mount_base_mocks(&mock, sync_response_empty()).await;

    let client = create_test_client(&mock).await;
    let server = build_server(client, &mock.uri());

    let result = server.list_joined_rooms().await.expect("tool call failed");
    let text = format!("{:?}", result);
    assert!(
        text.contains("No joined rooms"),
        "Expected empty message: {}",
        text
    );
}

#[tokio::test]
async fn test_get_room_info() {
    let mock = MockServer::start().await;
    mount_base_mocks(&mock, sync_response_one_room()).await;

    let client = create_test_client(&mock).await;
    let server = build_server(client, &mock.uri());

    let input = Parameters(RoomIdInput {
        room_id: "!testroom:localhost".into(),
    });
    let result = server.get_room_info(input).await.expect("tool call failed");
    let text = format!("{:?}", result);
    assert!(text.contains("Test Room"), "Expected room name: {}", text);
    assert!(
        text.contains("A test room for integration tests"),
        "Expected topic: {}",
        text
    );
    assert!(
        text.contains("Join rule: invite"),
        "Expected join rule: {}",
        text
    );
    assert!(
        text.contains("History visibility: invited"),
        "Expected history visibility: {}",
        text
    );
    assert!(
        text.contains("This account: 100"),
        "Expected this account power: {}",
        text
    );
    assert!(
        text.contains("Users default: 0"),
        "Expected users default: {}",
        text
    );
    assert!(
        text.contains("Invite: 0"),
        "Expected invite power: {}",
        text
    );
    assert!(text.contains("Kick: 50"), "Expected kick power: {}", text);
}

#[tokio::test]
async fn test_get_room_info_not_found() {
    let mock = MockServer::start().await;
    mount_base_mocks(&mock, sync_response_one_room()).await;

    let client = create_test_client(&mock).await;
    let server = build_server(client, &mock.uri());

    let input = Parameters(RoomIdInput {
        room_id: "!nonexistent:localhost".into(),
    });
    let result = server.get_room_info(input).await.expect("tool call failed");
    assert!(
        result.is_error == Some(true),
        "Expected is_error=true for missing room"
    );
}

#[tokio::test]
async fn test_get_room_members() {
    let mock = MockServer::start().await;
    mount_base_mocks(&mock, sync_response_one_room()).await;
    // get_room_members calls GET /rooms/{roomId}/members
    Mock::given(method("GET"))
        .and(path("/_matrix/client/v3/rooms/!testroom:localhost/members"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "chunk": [
                {
                    "type": "m.room.member",
                    "state_key": "@alice:localhost",
                    "sender": "@alice:localhost",
                    "content": { "membership": "join", "displayname": "Alice" },
                    "event_id": "$m1",
                    "origin_server_ts": 1699999004000u64,
                    "room_id": "!testroom:localhost"
                },
                {
                    "type": "m.room.member",
                    "state_key": "@bob:localhost",
                    "sender": "@bob:localhost",
                    "content": { "membership": "join", "displayname": "Bob" },
                    "event_id": "$m2",
                    "origin_server_ts": 1699999005000u64,
                    "room_id": "!testroom:localhost"
                }
            ]
        })))
        .mount(&mock)
        .await;

    let client = create_test_client(&mock).await;
    let server = build_server(client, &mock.uri());

    let input = Parameters(RoomIdInput {
        room_id: "!testroom:localhost".into(),
    });
    let result = server
        .get_room_members(input)
        .await
        .expect("tool call failed");
    let text = format!("{:?}", result);
    assert!(
        text.contains("Alice"),
        "Expected Alice in members: {}",
        text
    );
    assert!(text.contains("Bob"), "Expected Bob in members: {}", text);
}

#[tokio::test]
async fn test_get_my_profile() {
    let mock = MockServer::start().await;
    mount_base_mocks(&mock, sync_response_one_room()).await;
    Mock::given(method("GET"))
        .and(path(
            "/_matrix/client/v3/profile/@bot:localhost/displayname",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "displayname": "MCP Bot" })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/_matrix/client/v3/profile/@bot:localhost/avatar_url"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .mount(&mock)
        .await;

    let client = create_test_client(&mock).await;
    let server = build_server(client, &mock.uri());

    let result = server.get_my_profile().await.expect("tool call failed");
    let text = format!("{:?}", result);
    assert!(
        text.contains("MCP Bot") || text.contains("@bot:localhost"),
        "Expected profile info: {}",
        text
    );
    assert!(
        text.contains("Joined Rooms"),
        "Expected room count: {}",
        text
    );
}

#[tokio::test]
async fn test_get_notification_counts() {
    let mock = MockServer::start().await;
    mount_base_mocks(&mock, sync_response_one_room()).await;

    let client = create_test_client(&mock).await;
    let server = build_server(client, &mock.uri());

    let input = Parameters(GetNotificationCountsInput {
        room_filter: None,
        limit: None,
    });
    let result = server
        .get_notification_counts(input)
        .await
        .expect("tool call failed");
    let text = format!("{:?}", result);
    assert!(
        text.contains("Notification Summary") || text.contains("Unread"),
        "Expected notification info: {}",
        text
    );
}

#[tokio::test]
async fn test_send_message() {
    let mock = MockServer::start().await;
    mount_base_mocks(&mock, sync_response_one_room()).await;
    // Mock the send-event endpoint
    Mock::given(method("PUT"))
        .and(path_regex::PathRegexMatcher::new(
            r"/_matrix/client/v3/rooms/.*/send/m.room.message/.*",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "event_id": "$sent1" })))
        .mount(&mock)
        .await;

    let client = create_test_client(&mock).await;
    let server = build_server(client, &mock.uri());

    let input = Parameters(SendMessageInput {
        room_id: "!testroom:localhost".into(),
        message: "Hello world".into(),
        message_type: None,
        reply_to_event_id: None,
    });
    let result = server.send_message(input).await.expect("tool call failed");
    let text = format!("{:?}", result);
    assert!(
        text.contains("sent successfully"),
        "Expected success message: {}",
        text
    );
    assert!(text.contains("$sent1"), "Expected event ID: {}", text);
    assert!(
        text.contains("Encrypted: No"),
        "Expected plaintext label: {}",
        text
    );
}

#[cfg(not(feature = "e2ee"))]
#[tokio::test]
async fn e2ee_tools_report_the_rebuild_stub() {
    let mock = MockServer::start().await;
    mount_base_mocks(&mock, sync_response_empty()).await;
    let client = create_test_client(&mock).await;
    let server = build_server(client, &mock.uri());

    let bootstrap = server
        .bootstrap_e2ee(Parameters(BootstrapE2eeInput {
            force_recreate: false,
            trust_policy: None,
            backup_passphrase_env_var: None,
            backup_passphrase_ref: None,
        }))
        .await
        .expect("bootstrap tool");
    let bootstrap_text = format!("{bootstrap:?}");
    assert!(
        bootstrap_text.contains("E2EE support not enabled; rebuild with --features e2ee"),
        "stub missing: {bootstrap_text}"
    );

    let status = server
        .get_encryption_status(Parameters(GetEncryptionStatusInput { room_id: None }))
        .await
        .expect("status tool");
    let status_text = format!("{status:?}");
    assert!(
        status_text.contains("E2EE support not enabled; rebuild with --features e2ee"),
        "stub missing: {status_text}"
    );
}

#[tokio::test]
async fn test_get_room_messages_enriched_with_event_id_and_attachment() {
    let mock = MockServer::start().await;
    mount_base_mocks(&mock, sync_response_one_room()).await;
    Mock::given(method("GET"))
        .and(path(
            "/_matrix/client/v3/rooms/!testroom:localhost/messages",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "start": "s1",
            "end": "s2",
            "chunk": [
                {
                    "type": "m.room.message",
                    "event_id": "$file_evt_1",
                    "sender": "@alice:localhost",
                    "origin_server_ts": 1700000010000u64,
                    "content": {
                        "msgtype": "m.file",
                        "body": "Quarterly report",
                        "filename": "q4-report.pdf",
                        "url": "mxc://localhost/media123",
                        "info": {
                            "mimetype": "application/pdf",
                            "size": 42
                        }
                    }
                },
                {
                    "type": "m.room.message",
                    "event_id": "$text_evt_2",
                    "sender": "@bob:localhost",
                    "origin_server_ts": 1700000020000u64,
                    "content": {
                        "msgtype": "m.text",
                        "body": "Thanks Alice!"
                    }
                }
            ]
        })))
        .mount(&mock)
        .await;

    let client = create_test_client(&mock).await;
    let server = build_server(client, &mock.uri());

    let result = server
        .get_room_messages(Parameters(GetRoomMessagesInput {
            room_id: "!testroom:localhost".into(),
            limit: Some(10),
        }))
        .await
        .expect("get_room_messages");
    let text = format!("{:?}", result);
    assert!(
        text.contains("@alice:localhost [event_id: $file_evt_1, attachment: q4-report.pdf (application/pdf, m.file)]: Quarterly report"),
        "Expected enriched attachment line: {}",
        text
    );
    assert!(
        text.contains("@bob:localhost [event_id: $text_evt_2]: Thanks Alice!"),
        "Expected enriched text line: {}",
        text
    );
}

#[tokio::test]
async fn test_download_file_saves_to_disk_and_returns_base64() {
    let mock = MockServer::start().await;
    mount_base_mocks(&mock, sync_response_one_room()).await;
    Mock::given(method("GET"))
        .and(path(
            "/_matrix/client/v3/rooms/!testroom:localhost/event/$file_evt_1",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "type": "m.room.message",
            "event_id": "$file_evt_1",
            "room_id": "!testroom:localhost",
            "sender": "@alice:localhost",
            "origin_server_ts": 1700000010000u64,
            "content": {
                "msgtype": "m.file",
                "body": "hello.txt",
                "filename": "hello.txt",
                "url": "mxc://localhost/media123",
                "info": {
                    "mimetype": "text/plain",
                    "size": 12
                }
            }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path_regex::PathRegexMatcher::new(
            r"/download/localhost/media123",
        ))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/plain")
                .set_body_bytes(b"hello matrix".to_vec()),
        )
        .mount(&mock)
        .await;

    let tmp_dir = std::env::temp_dir().join(format!("mms-dl-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let out_file = tmp_dir.join("custom-hello.txt");
    std::env::set_var("MATRIX_ALLOWED_WORKDIR", tmp_dir.to_str().unwrap());

    let client = create_test_client(&mock).await;
    let server = build_server(client, &mock.uri());

    let result = server
        .download_file(Parameters(DownloadFileInput {
            room_id: "!testroom:localhost".into(),
            event_id: "$file_evt_1".into(),
            output_path: Some(out_file.to_string_lossy().into_owned()),
            return_base64: Some(true),
        }))
        .await
        .expect("download_file");
    let text = format!("{:?}", result);
    assert!(
        text.contains("File downloaded successfully"),
        "Unexpected result: {text}"
    );
    assert!(text.contains("Size bytes: 12"), "Missing size: {text}");
    assert!(
        text.contains("aGVsbG8gbWF0cml4"),
        "Missing base64 content: {text}"
    );
    assert_eq!(std::fs::read_to_string(&out_file).unwrap(), "hello matrix");

    // Also verify path traversal is rejected
    let bad = server
        .download_file(Parameters(DownloadFileInput {
            room_id: "!testroom:localhost".into(),
            event_id: "$file_evt_1".into(),
            output_path: Some(format!("{}/../escape.txt", tmp_dir.display())),
            return_base64: Some(false),
        }))
        .await
        .expect("traversal check");
    assert_eq!(bad.is_error, Some(true));
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[tokio::test]
async fn test_join_room_v12_uses_via_servers() {
    std::env::set_var("MATRIX_DEFAULT_VIA_SERVERS", "hub.example.org");
    let mock = MockServer::start().await;
    mount_base_mocks(&mock, sync_response_one_room()).await;
    Mock::given(method("POST"))
        .and(path(
            "/_matrix/client/v3/join/!tA6-a-sw1In0yUieNqmz0QwzXpWC7VGfvM-sP74wP5Q",
        ))
        .and(wiremock::matchers::query_param(
            "server_name",
            "hub.example.org",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "room_id": "!tA6-a-sw1In0yUieNqmz0QwzXpWC7VGfvM-sP74wP5Q"
        })))
        .mount(&mock)
        .await;

    let client = create_test_client(&mock).await;
    let server = build_server(client, &mock.uri());

    let result = server
        .join_room(Parameters(JoinRoomInput {
            room_id_or_alias: "!tA6-a-sw1In0yUieNqmz0QwzXpWC7VGfvM-sP74wP5Q".into(),
            server_names: None,
        }))
        .await
        .expect("join_room v12");
    let text = format!("{:?}", result);
    assert!(
        text.contains("Successfully joined room"),
        "Expected join success: {text}"
    );
}

// Helper: wiremock path_regex matcher (not in wiremock::matchers by default)
mod path_regex {
    use wiremock::{Match, Request};

    pub struct PathRegexMatcher {
        re: regex::Regex,
    }

    impl PathRegexMatcher {
        pub fn new(pattern: &str) -> Self {
            Self {
                re: regex::Regex::new(pattern).unwrap(),
            }
        }
    }

    impl Match for PathRegexMatcher {
        fn matches(&self, request: &Request) -> bool {
            self.re.is_match(request.url.path())
        }
    }
}
