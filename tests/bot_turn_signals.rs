//! Typing and reaction marks on a triggered Agent Zero turn, against wiremock.
//!
//! The homeserver is local. The evaluator is a second wiremock server.

use matrix_mcp_server_r2::bot::{self, Session};
use matrix_sdk::{
    authentication::matrix::MatrixSession, config::SyncSettings, store::RoomLoadSettings, Client,
    SessionMeta, SessionTokens,
};
use ruma::{OwnedDeviceId, OwnedUserId};
use serde_json::{json, Value};
use serial_test::serial;
use std::sync::Mutex;
use std::time::Duration;
use wiremock::matchers::{method, path};
use wiremock::{Match, Mock, MockServer, Request, ResponseTemplate};

const SESSION_USER: &str = "@agent0-5:example.com";
const OTHER: &str = "@other:example.com";
const THIRD: &str = "@third:example.com";
const ROOM: &str = "!ops:example.com";
const TOKEN: &str = "test_access_token";
const PROMPT: &str = "agent0-5: secret-turn-prompt";
const EVENT: &str = "$prompt1";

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

fn now_ms() -> u64 {
    u64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_millis(),
    )
    .unwrap_or(0)
}

fn state_dir() -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "am-turn-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    std::fs::create_dir_all(&path).expect("state dir");
    std::fs::write(path.join(".a0-api-key"), "lab-test-key").expect("key");
    path
}

fn session(api_url: String) -> Session {
    Session {
        user_id: SESSION_USER.to_string(),
        display_name: String::new(),
        identity: "Agent Zero".to_string(),
        state_dir: state_dir(),
        a0_api_url: api_url,
        amctl_url: "http://127.0.0.1:9".to_string(),
        amctl_api_key: None,
        trusted_senders: Vec::new(),
        accepts_images: false,
        chats_dir: std::env::temp_dir(),
        context_cap_bytes: 0,
    }
}

fn text_event(event_id: &str, body: &str, extra: Option<Value>) -> Value {
    let mut content = json!({ "msgtype": "m.text", "body": body });
    if let Some(Value::Object(fields)) = extra {
        if let Some(object) = content.as_object_mut() {
            object.extend(fields);
        }
    }
    json!({
        "type": "m.room.message",
        "event_id": event_id,
        "sender": OTHER,
        "origin_server_ts": now_ms(),
        "content": content
    })
}

fn member(user: &str) -> Value {
    json!({
        "type": "m.room.member",
        "state_key": user,
        "sender": user,
        "content": { "membership": "join" }
    })
}

fn joined_sync(event: Value, extra_members: &[&str]) -> Value {
    joined_sync_events(vec![event], extra_members)
}

fn joined_sync_events(timeline: Vec<Value>, extra_members: &[&str]) -> Value {
    let mut events = vec![
        json!({
            "type": "m.room.create",
            "state_key": "",
            "sender": OTHER,
            "content": { "room_version": "10" }
        }),
        member(SESSION_USER),
        member(OTHER),
    ];
    for user in extra_members {
        events.push(member(user));
    }
    json!({
        "next_batch": "s1",
        "rooms": {
            "join": {
                ROOM: {
                    "summary": {
                        "m.joined_member_count": 2 + extra_members.len(),
                        "m.invited_member_count": 0
                    },
                    "state": { "events": events },
                    "timeline": {
                        "events": timeline,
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
    Mock::given(method("PUT"))
        .and(PathRegex::new(r"/send/m\.room\.message/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"event_id": "$sent"})))
        .mount(mock)
        .await;
    Mock::given(method("PUT"))
        .and(PathRegex::new(r"/send/m\.reaction/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"event_id": "$react"})))
        .mount(mock)
        .await;
    Mock::given(method("PUT"))
        .and(PathRegex::new(r"/typing/"))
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
}

async fn sync_attached(client: &Client, session: &Session) {
    bot::attach(client, session).await.expect("handlers");
    client
        .sync_once(SyncSettings::default().timeout(Duration::from_secs(2)))
        .await
        .expect("sync");
}

async fn requests(mock: &MockServer) -> Vec<Request> {
    mock.received_requests().await.expect("requests")
}

fn is_send(request: &Request) -> bool {
    request.method.as_str() == "PUT" && request.url.path().contains("/send/m.room.message/")
}

fn is_reaction(request: &Request) -> bool {
    request.method.as_str() == "PUT" && request.url.path().contains("/send/m.reaction/")
}

fn is_redact(request: &Request) -> bool {
    request.method.as_str() == "PUT" && request.url.path().contains("/redact/")
}

fn is_typing(request: &Request) -> bool {
    request.method.as_str() == "PUT" && request.url.path().contains("/typing/")
}

fn is_evaluator(request: &Request) -> bool {
    request.method.as_str() == "POST" && request.url.path().contains("/api/api_message")
}

fn send_bodies(found: &[Request]) -> Vec<Value> {
    found
        .iter()
        .filter(|request| is_send(request))
        .filter_map(|request| serde_json::from_slice(&request.body).ok())
        .collect()
}

fn reaction_bodies(found: &[Request]) -> Vec<Value> {
    found
        .iter()
        .filter(|request| is_reaction(request))
        .filter_map(|request| serde_json::from_slice(&request.body).ok())
        .collect()
}

fn typing_bodies(found: &[Request]) -> Vec<Value> {
    found
        .iter()
        .filter(|request| is_typing(request))
        .filter_map(|request| serde_json::from_slice(&request.body).ok())
        .collect()
}

fn mark_on(found: &[Request], event_id: &str, key: &str) -> usize {
    reaction_bodies(found)
        .iter()
        .filter(|body| {
            body["m.relates_to"]["rel_type"] == "m.annotation"
                && body["m.relates_to"]["event_id"] == event_id
                && body["m.relates_to"]["key"] == key
        })
        .count()
}

fn eyes_on(found: &[Request], event_id: &str) -> usize {
    mark_on(found, event_id, "👀")
}

fn check_on(found: &[Request], event_id: &str) -> usize {
    mark_on(found, event_id, "✅")
}

fn fail_on(found: &[Request], event_id: &str) -> usize {
    mark_on(found, event_id, "❌")
}

fn typing_true(found: &[Request]) -> bool {
    typing_bodies(found)
        .iter()
        .any(|body| body["typing"] == true)
}

fn typing_false(found: &[Request]) -> bool {
    typing_bodies(found)
        .iter()
        .any(|body| body["typing"] == false)
}

async fn wait_until(mock: &MockServer, ready: impl Fn(&[Request]) -> bool) {
    for _ in 0..40 {
        if ready(&requests(mock).await) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

async fn delayed_evaluator(evaluator: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/api/api_message"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(400))
                .set_body_json(json!({
                    "response": "hello back",
                    "context_id": "c1"
                })),
        )
        .mount(evaluator)
        .await;
}

#[tokio::test]
#[serial]
async fn a_triggered_text_prompt_types_and_marks_eyes_before_the_answer() {
    init_logs();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(text_event(EVENT, PROMPT, None), &[]),
    )
    .await;
    delayed_evaluator(&evaluator).await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri())),
    )
    .await;
    wait_until(&homeserver, |found| eyes_on(found, EVENT) == 1).await;

    let found = requests(&homeserver).await;
    assert!(typing_true(&found), "typing true missing: {found:?}");
    assert_eq!(eyes_on(&found, EVENT), 1);
    assert!(
        send_bodies(&found)
            .iter()
            .all(|body| body["body"] != "hello back"),
        "answer arrived before the eyes mark check"
    );
    let logged = logs();
    assert!(!logged.contains(TOKEN));
    assert!(!logged.contains("secret-turn-prompt"));
}

#[tokio::test]
#[serial]
async fn an_untriggered_message_sends_no_typing_and_no_reaction() {
    init_logs();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(text_event("$plain1", "secret-turn-prompt", None), &[THIRD]),
    )
    .await;
    delayed_evaluator(&evaluator).await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri())),
    )
    .await;
    tokio::time::sleep(Duration::from_millis(200)).await;

    let found = requests(&homeserver).await;
    assert!(!typing_true(&found));
    assert!(reaction_bodies(&found).is_empty());
    assert_eq!(
        requests(&evaluator)
            .await
            .iter()
            .filter(|request| is_evaluator(request))
            .count(),
        0
    );
}

#[tokio::test]
#[serial]
async fn a_fast_command_replies_and_sends_no_reaction() {
    init_logs();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(text_event("$ping1", "agent0-5: ping", None), &[]),
    )
    .await;
    delayed_evaluator(&evaluator).await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri())),
    )
    .await;
    wait_until(&homeserver, |found| found.iter().any(is_send)).await;

    let found = requests(&homeserver).await;
    assert!(send_bodies(&found)
        .iter()
        .any(|body| body["body"] == "PONG"));
    assert!(reaction_bodies(&found).is_empty());
    assert!(!typing_true(&found));
}

#[tokio::test]
#[serial]
async fn an_agent_marked_event_sends_no_mark() {
    init_logs();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(
            text_event(
                "$agent1",
                "secret-turn-prompt",
                Some(json!({ "com.agentmatrix.bot": true })),
            ),
            &[],
        ),
    )
    .await;
    delayed_evaluator(&evaluator).await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri())),
    )
    .await;
    tokio::time::sleep(Duration::from_millis(200)).await;

    let found = requests(&homeserver).await;
    assert!(reaction_bodies(&found).is_empty());
    assert!(!typing_true(&found));
}

#[tokio::test]
#[serial]
async fn a_two_member_unprefixed_prompt_types_and_marks_eyes() {
    init_logs();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(text_event("$direct1", "secret-turn-prompt", None), &[]),
    )
    .await;
    delayed_evaluator(&evaluator).await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri())),
    )
    .await;
    wait_until(&homeserver, |found| eyes_on(found, "$direct1") == 1).await;

    let found = requests(&homeserver).await;
    assert!(typing_true(&found));
    assert_eq!(eyes_on(&found, "$direct1"), 1);
}

async fn ready_evaluator(evaluator: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/api/api_message"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response": "hello back",
            "context_id": "c1"
        })))
        .mount(evaluator)
        .await;
}

#[tokio::test]
#[serial]
async fn a_posted_text_answer_stops_typing_and_marks_check() {
    init_logs();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(text_event(EVENT, PROMPT, None), &[]),
    )
    .await;
    ready_evaluator(&evaluator).await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri())),
    )
    .await;
    wait_until(&homeserver, |found| {
        send_bodies(found)
            .iter()
            .any(|body| body["body"] == "hello back")
            && check_on(found, EVENT) == 1
            && typing_false(found)
    })
    .await;

    let found = requests(&homeserver).await;
    assert!(send_bodies(&found)
        .iter()
        .any(|body| body["body"] == "hello back"));
    assert!(typing_false(&found));
    assert_eq!(eyes_on(&found, EVENT), 1);
    assert_eq!(check_on(&found, EVENT), 1);
    assert!(
        found.iter().all(|request| !is_redact(request)),
        "eyes reaction was redacted"
    );
    let logged = logs();
    assert!(!logged.contains(TOKEN));
    assert!(!logged.contains("secret-turn-prompt"));
}

#[tokio::test]
#[serial]
async fn a_second_delivery_does_not_send_a_second_eyes_or_check() {
    init_logs();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    let event = text_event(EVENT, PROMPT, None);
    mount_homeserver(
        &homeserver,
        joined_sync_events(vec![event.clone(), event], &[]),
    )
    .await;
    ready_evaluator(&evaluator).await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri())),
    )
    .await;
    wait_until(&homeserver, |found| check_on(found, EVENT) == 1).await;
    tokio::time::sleep(Duration::from_millis(200)).await;

    let found = requests(&homeserver).await;
    assert_eq!(eyes_on(&found, EVENT), 1);
    assert_eq!(check_on(&found, EVENT), 1);
}

#[tokio::test]
#[serial]
async fn two_in_flight_prompts_mark_their_own_events() {
    init_logs();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync_events(
            vec![
                text_event("$prompt-a", "agent0-5: secret-turn-prompt-a", None),
                text_event("$prompt-b", "agent0-5: secret-turn-prompt-b", None),
            ],
            &[],
        ),
    )
    .await;
    delayed_evaluator(&evaluator).await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri())),
    )
    .await;
    wait_until(&homeserver, |found| {
        check_on(found, "$prompt-a") == 1 && check_on(found, "$prompt-b") == 1
    })
    .await;

    let found = requests(&homeserver).await;
    assert_eq!(eyes_on(&found, "$prompt-a"), 1);
    assert_eq!(check_on(&found, "$prompt-a"), 1);
    assert_eq!(eyes_on(&found, "$prompt-b"), 1);
    assert_eq!(check_on(&found, "$prompt-b"), 1);
    assert_eq!(eyes_on(&found, EVENT), 0);
    assert_eq!(check_on(&found, EVENT), 0);
}

struct ReactionKey(&'static str);

impl Match for ReactionKey {
    fn matches(&self, request: &Request) -> bool {
        request.method.as_str() == "PUT"
            && request.url.path().contains("/send/m.reaction/")
            && String::from_utf8_lossy(&request.body).contains(self.0)
    }
}

#[tokio::test]
#[serial]
async fn a_failed_text_turn_stops_typing_and_marks_fail() {
    init_logs();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(text_event(EVENT, PROMPT, None), &[]),
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/api/api_message"))
        .respond_with(ResponseTemplate::new(500).set_body_string("no"))
        .mount(&evaluator)
        .await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri())),
    )
    .await;
    wait_until(&homeserver, |found| {
        fail_on(found, EVENT) == 1 && typing_false(found)
    })
    .await;

    let found = requests(&homeserver).await;
    assert!(typing_false(&found));
    assert_eq!(eyes_on(&found, EVENT), 1);
    assert_eq!(fail_on(&found, EVENT), 1);
    assert_eq!(check_on(&found, EVENT), 0);
    assert!(send_bodies(&found)
        .iter()
        .all(|body| body["body"] != "The model did not answer." && body["body"] != "hello back"));
    let logged = logs();
    assert!(!logged.contains(TOKEN));
    assert!(!logged.contains("secret-turn-prompt"));
}

#[tokio::test]
#[serial]
async fn a_failed_eyes_send_still_marks_fail_when_the_evaluator_fails() {
    init_logs();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(text_event(EVENT, PROMPT, None), &[]),
    )
    .await;
    Mock::given(ReactionKey("👀"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "errcode": "M_UNKNOWN",
            "error": "reaction failed"
        })))
        .mount(&homeserver)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/api_message"))
        .respond_with(ResponseTemplate::new(500).set_body_string("no"))
        .mount(&evaluator)
        .await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri())),
    )
    .await;
    wait_until(&homeserver, |found| {
        fail_on(found, EVENT) == 1 && typing_false(found)
    })
    .await;

    let found = requests(&homeserver).await;
    assert!(typing_false(&found));
    assert_eq!(fail_on(&found, EVENT), 1);
    assert_eq!(check_on(&found, EVENT), 0);
    assert!(send_bodies(&found)
        .iter()
        .all(|body| body["body"] != "hello back"));
}
