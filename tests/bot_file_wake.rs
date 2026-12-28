//! One generic file in a two-member room, against wiremock.
//!
//! The homeserver is local. The evaluator is a second wiremock server.
//! Encrypted-file download is a lab check, not this file.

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
const FILE_BYTES: &[u8] = b"pdf-bytes";
const FILE_B64: &str = "cGRmLWJ5dGVz";
const MAX_FILE_BYTES: u64 = 10_485_760;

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
        "am-file-{}-{}",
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

fn download_dir() -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "am-file-dl-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    std::fs::create_dir_all(&path).expect("download dir");
    std::env::set_var("MATRIX_DOWNLOAD_DIR", &path);
    path
}

fn session(api_url: String, accepts_images: bool) -> Session {
    Session {
        user_id: SESSION_USER.to_string(),
        display_name: String::new(),
        identity: "Agent Zero".to_string(),
        state_dir: state_dir(),
        a0_api_url: api_url,
        amctl_url: "http://127.0.0.1:9".to_string(),
        amctl_api_key: None,
        trusted_senders: Vec::new(),
        accepts_images,
        chats_dir: std::env::temp_dir(),
        context_cap_bytes: 0,
    }
}

fn file_event(event_id: &str, content: Value) -> Value {
    json!({
        "type": "m.room.message",
        "event_id": event_id,
        "sender": OTHER,
        "origin_server_ts": now_ms(),
        "content": content
    })
}

fn text_event(body: &str) -> Value {
    json!({
        "type": "m.room.message",
        "event_id": "$text1",
        "sender": OTHER,
        "origin_server_ts": now_ms(),
        "content": { "msgtype": "m.text", "body": body }
    })
}

fn image_event() -> Value {
    json!({
        "type": "m.room.message",
        "event_id": "$img1",
        "sender": OTHER,
        "origin_server_ts": now_ms(),
        "content": {
            "msgtype": "m.image",
            "body": "photo.png",
            "url": "mxc://example.com/pic",
            "info": { "mimetype": "image/png", "size": 4 }
        }
    })
}

fn one_file(body: &str, size: u64) -> Value {
    json!({
        "msgtype": "m.file",
        "body": body,
        "filename": "notes.pdf",
        "url": "mxc://example.com/doc",
        "info": { "mimetype": "application/pdf", "size": size }
    })
}

fn joined_sync(events: Vec<Value>, members: u64) -> Value {
    let mut state = vec![
        json!({
            "type": "m.room.create",
            "state_key": "",
            "sender": OTHER,
            "content": { "room_version": "10" }
        }),
        json!({
            "type": "m.room.member",
            "state_key": SESSION_USER,
            "sender": SESSION_USER,
            "content": { "membership": "join" }
        }),
        json!({
            "type": "m.room.member",
            "state_key": OTHER,
            "sender": OTHER,
            "content": { "membership": "join" }
        }),
    ];
    if members > 2 {
        state.push(json!({
            "type": "m.room.member",
            "state_key": THIRD,
            "sender": THIRD,
            "content": { "membership": "join" }
        }));
    }
    json!({
        "next_batch": "s1",
        "rooms": {
            "join": {
                ROOM: {
                    "summary": {
                        "m.joined_member_count": members,
                        "m.invited_member_count": 0
                    },
                    "state": { "events": state },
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

async fn mount_media(mock: &MockServer, status: u16, bytes: Vec<u8>) {
    Mock::given(method("GET"))
        .and(PathRegex::new(r"/download/example\.com/doc"))
        .respond_with(ResponseTemplate::new(status).set_body_bytes(bytes))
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

fn is_typing(request: &Request) -> bool {
    request.method.as_str() == "PUT" && request.url.path().contains("/typing/")
}

fn is_download(request: &Request) -> bool {
    request.method.as_str() == "GET" && request.url.path().contains("/download/")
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

fn typing_true(found: &[Request]) -> bool {
    found
        .iter()
        .filter(|request| is_typing(request))
        .any(|request| {
            serde_json::from_slice::<Value>(&request.body)
                .ok()
                .is_some_and(|body| body["typing"] == true)
        })
}

fn check_on(found: &[Request], event_id: &str) -> usize {
    reaction_bodies(found)
        .iter()
        .filter(|body| {
            body["m.relates_to"]["rel_type"] == "m.annotation"
                && body["m.relates_to"]["event_id"] == event_id
                && body["m.relates_to"]["key"] == "✅"
        })
        .count()
}

fn fail_on(found: &[Request], event_id: &str) -> usize {
    reaction_bodies(found)
        .iter()
        .filter(|body| {
            body["m.relates_to"]["rel_type"] == "m.annotation"
                && body["m.relates_to"]["event_id"] == event_id
                && body["m.relates_to"]["key"] == "❌"
        })
        .count()
}

fn eyes_on(found: &[Request], event_id: &str) -> usize {
    reaction_bodies(found)
        .iter()
        .filter(|body| {
            body["m.relates_to"]["rel_type"] == "m.annotation"
                && body["m.relates_to"]["event_id"] == event_id
                && body["m.relates_to"]["key"] == "👀"
        })
        .count()
}

async fn wait_until(mock: &MockServer, ready: impl Fn(&[Request]) -> bool) {
    for _ in 0..40 {
        if ready(&requests(mock).await) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

fn evaluator_posts(found: &[Request]) -> Vec<Value> {
    found
        .iter()
        .filter(|request| is_evaluator(request))
        .filter_map(|request| serde_json::from_slice(&request.body).ok())
        .collect()
}

fn saved_files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .filter(|path| path.is_file())
                .collect()
        })
        .unwrap_or_default()
}

#[tokio::test]
#[serial]
async fn a_two_member_file_downloads_saves_and_posts_one_answer() {
    init_logs();
    let downloads = download_dir();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(vec![file_event("$file1", one_file("notes.pdf", 9))], 2),
    )
    .await;
    mount_media(&homeserver, 200, FILE_BYTES.to_vec()).await;
    Mock::given(method("POST"))
        .and(path("/api/api_message"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response": "read the notes",
            "context_id": "c1"
        })))
        .mount(&evaluator)
        .await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri()), false),
    )
    .await;
    wait_until(&homeserver, |found| {
        send_bodies(found)
            .iter()
            .any(|body| body["body"] == "read the notes")
    })
    .await;

    let posts = evaluator_posts(&requests(&evaluator).await);
    assert_eq!(posts.len(), 1);
    let message = posts[0]["message"].as_str().expect("message");
    let saved = saved_files(&downloads);
    assert_eq!(saved.len(), 1);
    assert_eq!(std::fs::read(&saved[0]).expect("saved"), FILE_BYTES);
    assert!(
        message.contains(saved[0].to_str().expect("path")),
        "saved path missing from prompt: {message}"
    );
    let attachments = posts[0]["attachments"].as_array().expect("attachments");
    assert_eq!(attachments.len(), 1);
    assert_eq!(attachments[0]["filename"], "notes.pdf");
    assert_eq!(attachments[0]["base64"], FILE_B64);

    let found = requests(&homeserver).await;
    assert!(typing_true(&found));
    assert_eq!(eyes_on(&found, "$file1"), 1);
    assert_eq!(check_on(&found, "$file1"), 1);
    assert!(send_bodies(&found)
        .iter()
        .any(|body| body["body"] == "read the notes"));
    let logged = logs();
    assert!(!logged.contains(TOKEN));
    assert!(!logged.contains("pdf-bytes"));
    assert!(!logged.contains(FILE_B64));
}

#[tokio::test]
#[serial]
async fn an_empty_body_or_a_file_name_still_starts_the_turn() {
    init_logs();
    let _ = download_dir();
    for body in ["", "notes.pdf"] {
        let homeserver = MockServer::start().await;
        let evaluator = MockServer::start().await;
        mount_homeserver(
            &homeserver,
            joined_sync(vec![file_event("$file1", one_file(body, 9))], 2),
        )
        .await;
        mount_media(&homeserver, 200, FILE_BYTES.to_vec()).await;
        Mock::given(method("POST"))
            .and(path("/api/api_message"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "response": "got the file",
                "context_id": "c1"
            })))
            .mount(&evaluator)
            .await;
        let client = client_for(&homeserver).await;
        sync_attached(
            &client,
            &session(format!("{}/api/api_message", evaluator.uri()), false),
        )
        .await;
        wait_until(&evaluator, |found| found.iter().any(is_evaluator)).await;
        assert_eq!(
            evaluator_posts(&requests(&evaluator).await).len(),
            1,
            "{body:?}"
        );
    }
}

#[tokio::test]
#[serial]
async fn a_caption_is_the_prompt_text() {
    init_logs();
    let _ = download_dir();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(
            vec![file_event("$file1", one_file("please summarize", 9))],
            2,
        ),
    )
    .await;
    mount_media(&homeserver, 200, FILE_BYTES.to_vec()).await;
    Mock::given(method("POST"))
        .and(path("/api/api_message"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response": "summary",
            "context_id": "c1"
        })))
        .mount(&evaluator)
        .await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri()), false),
    )
    .await;
    wait_until(&evaluator, |found| found.iter().any(is_evaluator)).await;
    let posts = evaluator_posts(&requests(&evaluator).await);
    assert_eq!(posts.len(), 1);
    let message = posts[0]["message"].as_str().expect("message");
    assert!(message.contains("please summarize"), "{message}");
}

#[tokio::test]
#[serial]
async fn a_declared_oversize_file_posts_too_large_and_sends_no_mark() {
    init_logs();
    let _ = download_dir();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(
            vec![file_event(
                "$file1",
                one_file("notes.pdf", MAX_FILE_BYTES + 1),
            )],
            2,
        ),
    )
    .await;
    mount_media(&homeserver, 200, FILE_BYTES.to_vec()).await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri()), false),
    )
    .await;
    wait_until(&homeserver, |found| found.iter().any(is_send)).await;
    assert_eq!(
        requests(&homeserver)
            .await
            .iter()
            .filter(|request| is_download(request))
            .count(),
        0
    );
    assert_eq!(evaluator_posts(&requests(&evaluator).await).len(), 0);
    assert!(send_bodies(&requests(&homeserver).await)
        .iter()
        .any(|body| { body["body"] == "The file is too large. The prompt was not evaluated." }));
    let found = requests(&homeserver).await;
    assert!(reaction_bodies(&found).is_empty());
    assert!(!typing_true(&found));
}

#[tokio::test]
#[serial]
async fn a_downloaded_oversize_file_posts_too_large_after_the_turn_starts() {
    init_logs();
    let _ = download_dir();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(vec![file_event("$file1", one_file("notes.pdf", 9))], 2),
    )
    .await;
    mount_media(
        &homeserver,
        200,
        vec![0_u8; usize::try_from(MAX_FILE_BYTES + 1).expect("size")],
    )
    .await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri()), false),
    )
    .await;
    wait_until(&homeserver, |found| found.iter().any(is_send)).await;
    assert_eq!(evaluator_posts(&requests(&evaluator).await).len(), 0);
    assert!(send_bodies(&requests(&homeserver).await)
        .iter()
        .any(|body| { body["body"] == "The file is too large. The prompt was not evaluated." }));
    let found = requests(&homeserver).await;
    assert!(typing_true(&found));
    assert_eq!(eyes_on(&found, "$file1"), 1);
    assert_eq!(fail_on(&found, "$file1"), 1);
}

#[tokio::test]
#[serial]
async fn a_failed_media_get_posts_unreadable_after_the_turn_starts() {
    init_logs();
    let _ = download_dir();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(vec![file_event("$file1", one_file("notes.pdf", 9))], 2),
    )
    .await;
    mount_media(&homeserver, 404, Vec::new()).await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri()), false),
    )
    .await;
    wait_until(&homeserver, |found| found.iter().any(is_send)).await;
    assert_eq!(evaluator_posts(&requests(&evaluator).await).len(), 0);
    assert!(send_bodies(&requests(&homeserver).await)
        .iter()
        .any(|body| {
            body["body"] == "The file could not be read. The prompt was not evaluated."
        }));
    let found = requests(&homeserver).await;
    assert!(typing_true(&found));
    assert_eq!(fail_on(&found, "$file1"), 1);
}

#[tokio::test]
#[serial]
async fn a_second_file_while_the_first_is_in_flight_gets_its_own_answer() {
    init_logs();
    let _ = download_dir();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(
            vec![
                file_event("$file1", one_file("notes.pdf", 9)),
                file_event("$file2", one_file("more.pdf", 9)),
            ],
            2,
        ),
    )
    .await;
    mount_media(&homeserver, 200, FILE_BYTES.to_vec()).await;
    Mock::given(method("POST"))
        .and(path("/api/api_message"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(200))
                .set_body_json(json!({
                    "response": "file answer",
                    "context_id": "c1"
                })),
        )
        .mount(&evaluator)
        .await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri()), false),
    )
    .await;
    wait_until(&evaluator, |found| {
        found.iter().filter(|request| is_evaluator(request)).count() >= 2
    })
    .await;
    wait_until(&homeserver, |found| {
        send_bodies(found)
            .iter()
            .filter(|body| body["body"] == "file answer")
            .count()
            >= 2
    })
    .await;
    assert_eq!(evaluator_posts(&requests(&evaluator).await).len(), 2);
}

#[tokio::test]
#[serial]
async fn a_file_in_a_three_member_room_stays_quiet() {
    init_logs();
    let _ = download_dir();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(vec![file_event("$file1", one_file("notes.pdf", 9))], 3),
    )
    .await;
    mount_media(&homeserver, 200, FILE_BYTES.to_vec()).await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri()), false),
    )
    .await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(send_bodies(&requests(&homeserver).await).is_empty());
    assert_eq!(evaluator_posts(&requests(&evaluator).await).len(), 0);
    assert_eq!(
        requests(&homeserver)
            .await
            .iter()
            .filter(|request| is_download(request))
            .count(),
        0
    );
}

#[tokio::test]
#[serial]
async fn an_image_stays_on_the_image_path_and_a_text_prompt_has_no_file_attachment() {
    init_logs();
    let _ = download_dir();
    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(&homeserver, joined_sync(vec![image_event()], 2)).await;
    Mock::given(method("GET"))
        .and(PathRegex::new(r"/download/example\.com/pic"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"png-bytes"))
        .mount(&homeserver)
        .await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri()), false),
    )
    .await;
    wait_until(&homeserver, |found| found.iter().any(is_send)).await;
    assert!(send_bodies(&requests(&homeserver).await)
        .iter()
        .any(|body| {
            body["body"] == "This agent cannot evaluate an image. The prompt was not evaluated."
        }));
    assert_eq!(evaluator_posts(&requests(&evaluator).await).len(), 0);

    let homeserver = MockServer::start().await;
    let evaluator = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(vec![text_event("what is the time")], 2),
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/api/api_message"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "response": "noon",
            "context_id": "c1"
        })))
        .mount(&evaluator)
        .await;
    let client = client_for(&homeserver).await;
    sync_attached(
        &client,
        &session(format!("{}/api/api_message", evaluator.uri()), false),
    )
    .await;
    wait_until(&evaluator, |found| found.iter().any(is_evaluator)).await;
    let posts = evaluator_posts(&requests(&evaluator).await);
    assert_eq!(posts.len(), 1);
    assert!(posts[0].get("attachments").is_none());
}

#[tokio::test]
#[serial]
async fn a_file_posts_no_error_when_the_bot_is_off() {
    init_logs();
    let _ = download_dir();
    let homeserver = MockServer::start().await;
    mount_homeserver(
        &homeserver,
        joined_sync(vec![file_event("$file1", one_file("notes.pdf", 9))], 2),
    )
    .await;
    let client = client_for(&homeserver).await;
    client
        .sync_once(SyncSettings::default().timeout(Duration::from_secs(2)))
        .await
        .expect("sync");
    tokio::time::sleep(Duration::from_millis(150)).await;
    assert!(send_bodies(&requests(&homeserver).await).is_empty());
}
