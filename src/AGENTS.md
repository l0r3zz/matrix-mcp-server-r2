# AGENTS.md -- Matrix MCP Server R2 (Rust)

Unified Rust Matrix gateway for the Agent-Matrix fleet. Exposes 30 operational Matrix MCP tools via Streamable HTTP transport (`/mcp`) that transparently support Cross-Signed E2EE by default (including `send_file`, `download_file`, `react_to_message`, `edit_message`, `redact_message`, `send_and_wait`, `get_reactions`, `mark_read`, and `reject_invite` for plaintext and E2EE rooms, a real `send_message` reply relation, enriched message metadata with `[event_id: $...]`, `join_room` `serverNames` for Room v12, `get_room_info` join rules, history visibility, and power levels, and `get_notification_counts` unread messages when `roomFilter` is set), plus 2 E2EE management tools (`bootstrap_e2ee` and `get_encryption_status`) for 32 tools total, and serves as the single Matrix client and SQLite crypto store owner per agent container (with Stage 2 `003-integrated-matrix-bot` absorbing `matrix-bot` into `src/bot/`).

## Stack

- **Language**: Rust (edition 2021, MSRV 1.99)
- **Async**: Tokio
- **HTTP**: Axum 0.8, Tower, tower-http (CORS, tracing)
- **MCP**: rmcp 1.2 (StreamableHttpService + LocalSessionManager at `/mcp`)
- **Matrix**: matrix-sdk 0.19 (`rustls-aws-lc-rs`; `e2e-encryption` and `bundled-sqlite` only behind the `e2ee` feature), ruma 0.17
- **Schemas**: schemars, serde, serde_json
- **Errors**: thiserror, anyhow

## Key Commands

```bash
# Build
cargo build                              # Debug
cargo build --release                    # Release (LTO + strip enabled)
cargo build --features e2ee              # Store opens only when E2EE_ENABLED=true

# Run
cargo run                                # Default: HTTP on port 3000
cargo run -- --version                   # Show version

# Test
cargo test                               # All tests
cargo test --test integration_tests      # Integration only

# Lint and format (CI denies warnings and requires rustfmt)
cargo clippy --all-targets -- -D warnings
cargo clippy --all-targets --features e2ee -- -D warnings
cargo fmt --all --check

# Docker (release images build with e2ee; --build-arg CARGO_FEATURES= to drop it)
docker build -t matrix-mcp-server-r2 .
docker run --env-file .env -p 3000:3000 matrix-mcp-server-r2

# MCP Inspector (protocol testing without Matrix)
SKIP_MATRIX_INIT=true cargo run
# Then: npx @modelcontextprotocol/inspector -> http://localhost:3000/mcp
```

## Project Structure

```
src/
  main.rs              -- Axum app: /health, /mcp, graceful shutdown. Registers the wait observer on the shared client even when BOT_ENABLED is false.
  health.rs            -- GET /health JSON, including e2ee, crossSigned, and botEnabled
  lib.rs
  config.rs            -- Config from env vars (OAuth/HTTPS/E2EE fields present but partial)
  error.rs
  auth.rs              -- MatrixAuthContext (minimal; from_config helper)
  wait.rs              -- Process-wide room-message observer for send_and_wait. Independent of src/bot/ handlers.
  matrix/
    client.rs          -- create_matrix_client, background sync loop with backoff
    e2ee.rs            -- cross-signing bootstrap (e2ee feature)
    secrets.rs         -- recovery-secret resolution
    cache.rs           -- TTL client cache (15-min TTL, periodic cleanup)
  mcp/
    server.rs          -- MatrixMcpServer: #[tool_router], 32 #[tool] methods, including list_invitations, send_file, download_file, react_to_message, edit_message, redact_message, send_and_wait, get_reactions, mark_read, and reject_invite
  bot/
    mod.rs             -- Register the message handler on the shared client when BOT_ENABLED=true.
    trigger.rs         -- Prefixes from the session user id, and the decision order. An m.file in a two-member room is a FilePrompt. Any other room keeps m.file as DropNotText.
    dispatch.rs        -- Fast replies and one Agent Zero reply via room.send. A started turn keeps the typing notice and places one `👀` on the triggering event. A posted model answer places one `✅` and leaves `👀` in place. A started turn that posts no model answer places one `❌`. A two-member m.file downloads, saves under MATRIX_DOWNLOAD_DIR, and starts one turn with the saved path and one file attachment.
    agent_zero.rs      -- POST /api/api_message, key re-read on HTTP 401, one fresh-context retry on an exact `404 Context not found`, HTML chunks.
    trusted.rs         -- GET trusted-senders. The reconciler uses this set.
    invites.rs         -- 004 reconciler. After attach, joins trusted pending invites. Replaces the 003 invite event handler.
    state.rs           -- room_contexts.json and processed_event_ids.json. In-memory mark set of `(event_id, key)` pairs. No sync cursor.
tests/
  config_tests.rs, cache_tests.rs, integration_tests.rs, health_tests.rs,
  server_tool_list_tests.rs, e2ee_tests.rs (`e2ee` feature), bot_invites.rs,
  bot_image_prompt.rs, bot_turn_signals.rs, bot_file_wake.rs,
  mcp_room_tools.rs, mcp_send_and_wait.rs, mcp_reply.rs, mcp_get_reactions.rs,
  mcp_mark_read.rs, mcp_reject_invite.rs, mcp_unread_slice.rs
spec/
  matrix-mcp-v1-v2.yml              -- v1/v2 API spec
  E2EE-Prep-Checklist-for-Rust-MCP-Server.md
reference/
  ts-source/           -- Snapshot of TypeScript implementation for reference
  docs/                -- Plans, design, tools spec, ops manual
.a0proj/instructions/project-instructions.md  -- Agent Zero project constraints
.cursor/rules/rust-e2ee.mdc                   -- Cursor rule for E2EE feature gating
```

## Configuration

Copy `.env.example` to `.env`. Key variables:
- `MATRIX_HOMESERVER_URL` -- Matrix server URL
- `MATRIX_USERNAME` / `MATRIX_PASSWORD` -- Login credentials
- `RUST_LOG` -- Log level (e.g., `info`, `debug`)
- `SKIP_MATRIX_INIT` -- Set `true` for protocol-only testing without Matrix
- `E2EE_ENABLED` -- `true` requires `CRYPTO_STORE_PATH` and a build with `--features e2ee`
- `CRYPTO_STORE_PATH` -- SQLite store directory (mode `0700`). `.device-id` and `.store.lock` live here
- `MATRIX_RECOVERY_KEY_FILE` -- defaults to `$CRYPTO_STORE_PATH/recovery-key`. Contents are never logged
- `MATRIX_UIAA_PASSWORD_FILE` -- optional mode-0600 password file. Read only when `/keys/device_signing/upload` returns UIAA. Contents are never logged
- `BOT_ENABLED` -- `true` registers the message handler on the shared client. Any other value, including unset, leaves it off. `GET /health` reports `botEnabled: true` only after that registration
- `BOT_DISPLAY_NAME` -- empty by default. A non-empty value is set on the shared client at startup when the bot is on
- `AGENT_IDENTITY` -- fast-reply name. Defaults to `BOT_DISPLAY_NAME`, then `Agent Zero`
- `A0_API_URL` -- default `http://localhost:80/api/api_message`
- `AMCTL_URL` -- default `http://172.23.88.254:8077`
- `AMCTL_API_KEY` -- unset. Never logged
- `TRUSTED_SENDERS` -- comma-separated fallback ids. Unset
- `BOT_STATE_DIR` -- default `/a0/usr/workdir/matrix-bot`
- `MODEL_ACCEPTS_IMAGES` -- only the string `true` allows one image on a triggered prompt. Unset, empty, `false`, and `1` refuse before the evaluator call. A sent image whose call fails or returns no answer posts `The model did not answer.`
- `MATRIX_DOWNLOAD_DIR` -- optional. Default `/a0/usr/workdir/downloads`. A two-member file wake saves the readable copy here.

OAuth/HTTPS env vars exist in config.rs but are partially implemented. The crypto store opens only when the `e2ee` feature and `E2EE_ENABLED=true` are both set. Recovery secrets resolve in order: `backupPassphraseRef` (errors until a secret-manager backend exists), `backupPassphraseEnvVar` (variable name, not the secret), then `MATRIX_RECOVERY_KEY_FILE`. A missing file means no secret.

## Architecture Decisions

- **Streamable HTTP MCP**: Uses rmcp's StreamableHttpService (not raw SSE), mounted at `/mcp` on Axum
- **Shared Matrix client**: Single client with background sync, NOT per-tool ephemeral clients
- **TTL client cache**: 15-min TTL with cleanup task; primed for multi-identity scenarios
- **SKIP_MATRIX_INIT**: Stub client for MCP Inspector / protocol testing without live Matrix
- **Background sync**: Loops `sync_once` with backoff so room state stays fresh. With the `e2ee` feature, the same loop processes to-device events and key updates through the SQLite store
- **Crypto store lock**: One exclusive `.store.lock` per `CRYPTO_STORE_PATH`. A second process gets `KeyStoreUnavailableError`
- **Recipient trust**: With the `e2ee` feature, room keys use `CollectStrategy::IdentityBasedStrategy` and decryption requires `TrustRequirement::CrossSigned`. Unverified devices are withheld with `m.unverified`
- **Bootstrap**: Startup runs `bootstrap_e2ee` when the store is open. The `bootstrap_e2ee` tool calls the same path. A new identity writes `recovery-key` mode `0600`. An existing identity with no secret returns `IdentityExistsError`. `forceRecreate` does not call `reset_cross_signing`. Key-backup download of joined rooms runs after the call returns (`keyBackupRestore`: `running`, then `done` or `failed`)
- **Room encryption**: `create_room` and `send_direct_message` take optional `encryptionMode` (`auto`, `e2ee`, `none`). When E2EE is active, omitted means `auto`: `/keys/query` runs before the room is created. All invitees cross-signed, or no invitees, sets `m.room.encryption` and history visibility `invited`. Do not use `joined`: Continuwuity then refuses federation `/event` for messages sent before an invitee joins, and the invitee's Synapse join never completes. An invitee without keys falls back to an unencrypted room in `auto` (`Encrypted: No (fallback: @user:domain has no cross-signed E2EE keys)`) and returns `TrustPolicyNotSatisfiedError` in `e2ee`. A keys-query failure does not create the room. `none` stays unencrypted
- **Messages**: `send_message` reports `Encrypted: Yes` or `Encrypted: No`. Readers keep unable-to-decrypt events as `[Encrypted message - unable to decrypt (missing_key)]`. An encrypted send while E2EE is inactive returns `CryptoNotBootstrappedError`
- **Status**: `get_encryption_status` reports device, store, trust, and optional room encryption. `GET /health` always includes `e2ee`, `crossSigned`, and `botEnabled`. The crypto flags are false when the `e2ee` feature, `E2EE_ENABLED`, or `SKIP_MATRIX_INIT` keeps crypto off. `botEnabled` is true only when `BOT_ENABLED=true` and the dispatcher handlers were registered. A binary without the feature returns `E2EE support not enabled; rebuild with --features e2ee` from the two E2EE tools
- **Bot foundation**: `src/bot/` uses the client from `src/matrix/client.rs` only when `BOT_ENABLED=true`. It does not open `CRYPTO_STORE_PATH` or start a second sync. Startup order is `bot::attach`, then the reconciler in `src/bot/invites.rs`, then background sync. The 004 reconciler replaces the 003 invite event handler. `.specify/specs/003-integrated-matrix-bot/` stays the record of that handler. A temporary join failure retries at most 5 times. A 403 whose message says the user is not invited is temporary while the room stays invited. A ban, a missing room, an unsupported room version, and a 403 after the invite is gone stop after one attempt. The message text is not stored or logged. `list_invitations` reads the pending invites and does not join. Fast replies (`ping`, `hello`, `whoami`) go out as `m.room.message` and do not call Agent Zero. A room with exactly two joined members takes the other member's text or image with no prefix. A prefix still works there, and a room with any other joined count still requires one. Each message this process sends sets `com.agentmatrix.bot` to true. A message with that field and no prefix is not a prompt. A question is posted to `A0_API_URL` on its own task. The reply is HTML from `pulldown-cmark`, sent once from `src/bot/` in chunks of at most 4000 characters. An invite joins only when `GET {AMCTL_URL}/api/v1/trusted-senders` names the inviter, or when that lookup fails and `TRUSTED_SENDERS` fills an empty set. The greeting is sent once. Encrypted events are decrypted only in a build with `--features e2ee`. A triggered `m.image` is one image prompt. `MODEL_ACCEPTS_IMAGES` must be the string `true` or the room gets one error and the caption is not sent. One ready image is downloaded with `use_cache` false and posted once as an `attachments` entry. The caption is not sent alone when the image will not be included. A sent image whose call fails or returns no answer posts `The model did not answer.` A two-member `m.file` is one file prompt, including a bare drop. The file is downloaded with the shared client, saved under `MATRIX_DOWNLOAD_DIR`, and posted once as an `attachments` entry with the saved path in the prompt. `MODEL_ACCEPTS_IMAGES` does not gate a generic file. A declared size over `10_485_760` bytes posts `The file is too large. The prompt was not evaluated.` and sends no mark. A download or save failure posts `The file could not be read. The prompt was not evaluated.` and `❌` after the turn starts. A file in a larger room stays ignored. `m.audio` and `m.video` stay ignored. State files are `room_contexts.json` and `processed_event_ids.json` under `BOT_STATE_DIR`. The Agent Zero key is `{BOT_STATE_DIR}/.a0-api-key` and is never logged. `AMCTL_API_KEY` is never logged. `sync_cursor.json` is not used
- **Wait observer**: `src/wait.rs` registers on the shared client at startup, including when `BOT_ENABLED` is false. `send_and_wait` subscribes first, then sends, then waits for the next later `m.room.message` from another member. Default wait is 60 seconds. Minimum 1. Maximum 300.
- **Tool macros**: `#[tool_router]` + `#[tool]` on impl blocks; camelCase JSON via serde rename
- **No OAuth yet**: Config fields exist but auth.rs is minimal -- OAuth is planned, not implemented
- **Release profile**: LTO + strip + codegen-units=1 for small/fast binary

## Boundaries

### Always Do
- Run `cargo clippy` and `cargo fmt` before committing
- Run `cargo test` to verify nothing breaks
- Use camelCase for tool input JSON fields (serde rename, matches TS/agent expectations)
- Keep `reference/ts-source/` as-is for comparison -- don't modify it

### Ask First
- Before adding new Cargo dependencies
- Before modifying the MCP transport layer
- Before changing tool API signatures (callers depend on them)
- Before implementing E2EE (follow `spec/E2EE-Prep-Checklist-for-Rust-MCP-Server.md`)

### Never Do
- Commit `.env` files with real credentials
- Use `unwrap()` in tool implementations -- use proper error handling (thiserror/anyhow)
- Break camelCase tool input naming convention
- Modify `reference/` directory (it's a frozen snapshot)
- Hardcode `@agent0-1` as a default user, trigger, or lab target. Derive `@agent0-N` from the process Matrix user id. A concrete lab target is `@agent0-5`
