use std::sync::Arc;

use matrix_mcp_server_r2::config::Config;
use matrix_mcp_server_r2::mcp::server::MatrixMcpServer;
use rmcp::ServerHandler;

/// Verify the MCP server reports the expected tool count and names.
/// This does NOT require a live Matrix homeserver -- it only checks
/// the statically-registered tool metadata.
#[test]
fn server_info_returns_correct_metadata() {
    // We cannot construct MatrixMcpServer without a real Client, so
    // we just verify the ServerHandler trait is implemented by checking
    // the type compiles. A more thorough integration test would mock
    // the Matrix client.
    fn _assert_server_handler<T: ServerHandler>() {}
    _assert_server_handler::<MatrixMcpServer>();
}

fn test_config() -> Arc<Config> {
    Arc::new(Config {
        matrix_homeserver_url: "http://127.0.0.1:9".to_string(),
        matrix_access_token: String::new(),
        matrix_user_id: "@agent0-5:example.com".to_string(),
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
        skip_matrix_init: true,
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

async fn server() -> MatrixMcpServer {
    let client = matrix_sdk::Client::builder()
        .homeserver_url("http://127.0.0.1:9")
        .build()
        .await
        .expect("client");
    MatrixMcpServer::new(client, test_config())
}

#[tokio::test]
async fn the_tool_router_lists_32_tools_including_the_new_names() {
    let names = server().await.registered_tool_names();
    assert_eq!(names.len(), 32);
    for name in [
        "send_file",
        "download_file",
        "list_invitations",
        "bootstrap_e2ee",
        "get_encryption_status",
        "react_to_message",
        "edit_message",
        "redact_message",
        "send_and_wait",
        "get_reactions",
        "mark_read",
        "reject_invite",
    ] {
        assert!(names.iter().any(|listed| listed == name), "{name}");
    }
}

#[tokio::test]
async fn every_registered_tool_carries_the_three_hints() {
    let tools = server().await.registered_tools();
    assert_eq!(tools.len(), 32);
    for tool in &tools {
        let annotations = tool
            .annotations
            .as_ref()
            .unwrap_or_else(|| panic!("{} missing annotations", tool.name));
        assert!(
            annotations.read_only_hint.is_some(),
            "{} missing readOnlyHint",
            tool.name
        );
        assert!(
            annotations.destructive_hint.is_some(),
            "{} missing destructiveHint",
            tool.name
        );
        assert!(
            annotations.idempotent_hint.is_some(),
            "{} missing idempotentHint",
            tool.name
        );
    }

    let by_name = |name: &str| {
        tools
            .iter()
            .find(|tool| tool.name == name)
            .unwrap_or_else(|| panic!("missing {name}"))
            .annotations
            .as_ref()
            .expect("annotations")
    };

    for name in ["get_room_messages", "get_reactions"] {
        let hints = by_name(name);
        assert_eq!(hints.read_only_hint, Some(true), "{name}");
        assert_eq!(hints.idempotent_hint, Some(true), "{name}");
    }
    for name in ["redact_message", "leave_room", "reject_invite"] {
        let hints = by_name(name);
        assert_eq!(hints.destructive_hint, Some(true), "{name}");
        assert_eq!(hints.read_only_hint, Some(false), "{name}");
        assert_eq!(hints.idempotent_hint, Some(false), "{name}");
    }
    let send = by_name("send_message");
    assert_eq!(send.read_only_hint, Some(false));
    assert_eq!(send.idempotent_hint, Some(false));
    let mark = by_name("mark_read");
    assert_eq!(mark.read_only_hint, Some(false));
    assert_eq!(mark.idempotent_hint, Some(true));

    let safe = [
        "list_joined_rooms",
        "list_invitations",
        "get_room_info",
        "get_room_members",
        "get_room_messages",
        "get_messages_by_date",
        "identify_active_users",
        "get_user_profile",
        "get_my_profile",
        "get_all_users",
        "search_public_rooms",
        "get_notification_counts",
        "get_direct_messages",
        "download_file",
        "get_encryption_status",
        "get_reactions",
        "mark_read",
        "join_room",
        "set_room_name",
        "set_room_topic",
        "edit_message",
        "bootstrap_e2ee",
    ];
    let unsafe_repeat = [
        "send_message",
        "send_file",
        "send_direct_message",
        "send_and_wait",
        "create_room",
        "invite_user",
        "react_to_message",
        "redact_message",
        "leave_room",
        "reject_invite",
    ];
    for name in safe {
        assert_eq!(by_name(name).idempotent_hint, Some(true), "{name}");
    }
    for name in unsafe_repeat {
        assert_eq!(by_name(name).idempotent_hint, Some(false), "{name}");
    }
}
