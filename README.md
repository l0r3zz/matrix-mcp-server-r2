# Matrix-MCP-SVR-R2 (`matrix-mcp-server-r2`)

> Production Rust Matrix MCP Server (`matrix-sdk 0.19` + `rmcp 1.2` Streamable HTTP) with **32 tools** and **strict cross-signed E2EE** (`vodozemac` + SQLite + Secret Storage SSSS). Drop-in replacement and superset of [matrix-mcp-server](https://github.com/mjknowles/matrix-mcp-server).

## Two Operating Modes in One Binary

1. **Standalone MCP Server Mode (`BOT_ENABLED=false`, default)** — Use with **Claude Code, Claude Desktop, Cursor, Windsurf, Zed, OpenCode, Goose**, or any MCP client supporting Streamable HTTP (`http://localhost:3000/mcp`). Exposes **32 Matrix + E2EE tools** (rooms, messages, replies, reactions, edits, redactions, read markers, encrypted file upload/download, invites, profiles, search, and `send_and_wait`) against **any standard Matrix homeserver** (Continuwuity, Conduit, Synapse, Dendrite) without requiring MAS/MSC3861 OAuth.
2. **Agent Zero Integrated Fleet Mode (`BOT_ENABLED=true`, optional)** — Battle-tested autonomous multi-agent architecture powering the **Agent-Matrix** sovereign fleet. Shares a single `matrix-sdk::Client`, device ID, and SQLite E2EE crypto store between the proactive `/mcp` tool server and a reactive `/sync` bot that dispatches `@agent` mentions, DMs, image attachments, and a generic file in a two-member room directly to Agent Zero.

---

## 10-Second Quick Start (Prebuilt Docker Image or Binary)

No Rust toolchain required — pull the prebuilt E2EE image from GHCR (or download the `x86_64-unknown-linux-gnu` binary from [GitHub Releases](https://github.com/l0r3zz/matrix-mcp-server-r2/releases)). The published `v0.5.0` image is the 25-tool freeze. Build this branch to run the 32-tool surface.

```bash
docker run --rm -p 3000:3000 \
  -e MATRIX_HOMESERVER_URL=https://matrix.example.com \
  -e MATRIX_USER_ID=@your-agent:example.com \
  -e MATRIX_ACCESS_TOKEN=syt_your_token_here \
  -e E2EE_ENABLED=true \
  -v $(pwd)/matrix-data:/data \
  -e E2EE_STORE_PATH=/data/e2ee-store \
  ghcr.io/l0r3zz/matrix-mcp-server-r2:v0.5.0
```

Connect any MCP client (Claude Code, Cursor, Windsurf, Zed, etc.) to `http://localhost:3000/mcp`:

```json
{
  "mcpServers": {
    "matrix": {
      "type": "streamable-http",
      "url": "http://localhost:3000/mcp"
    }
  }
}
```

---

## Current v0.5 line

`Cargo.toml` version is `0.5.0`. This line registers **32 tools**.
The published tag `v0.5.0` and image `ghcr.io/l0r3zz/matrix-mcp-server-r2:v0.5.0` are the earlier 25-tool freeze. Pull the published image only when you want that freeze. Build this branch, or wait for the next published tag, to run the 32-tool surface.

### What is New on `008-reply-read-tools`
- **Real replies**: `send_message` accepts optional `replyToEventId`. When it is set, the sent message carries `m.in_reply_to` for that event. An omitted value still sends a plain message. An empty value, a missing event, an event from another room, or an unable-to-decrypt target returns an error and sends no message.
- **Three new tools (`29` to `32`)**:
  - `get_reactions` (`roomId`, `eventId`) reads the reactions already on one event, including emoji and sender. An event with no reactions returns an empty list.
  - `mark_read` (`roomId`, `eventId`) moves this account's read marker and visible read to that event. A later unread count for the room drops through that event.
  - `reject_invite` (`roomId`) declines a pending invitation. The invite leaves the pending list. The account does not join. `leave_room` on a pending invite still declines that invite.
- **Richer `get_room_info`**: The same tool still returns name, room id, alias, topic, member count, and encryption. It now also returns join rule, history visibility, this account's power level, the room defaults, and the invite, kick, ban, and redact thresholds. Missing state prints `unknown`.
- **MCP tool annotations**: Every tool carries `readOnlyHint`, `destructiveHint`, and `idempotentHint`. `get_reactions` is read-only and safe to repeat. `mark_read` is safe to repeat. `send_message` is not safe to repeat. `redact_message`, `leave_room`, and `reject_invite` are destructive.
- **Unread slice on `get_notification_counts`**: A call with `roomFilter` still returns the unread count. It also returns the messages after this account's `m.fully_read` marker. If there is no marker, it returns the latest messages up to `limit` (default 20). This account's own messages stay out of the slice. The call does not mark the room read. A call with no `roomFilter` still returns counts only.

### What is New on the v0.5 line
- **Two-member file wake (`BOT_ENABLED=true`)**: One generic `m.file` in a room with exactly two joined members wakes Agent Zero, including a bare drop with no caption. The file is downloaded, saved under `MATRIX_DOWNLOAD_DIR` (default `/a0/usr/workdir/downloads`), and attached as `{filename, base64}`. The saved path is in the prompt. A caption is the prompt text. `MODEL_ACCEPTS_IMAGES` does not gate a generic file. The size limit stays 10 MB (`10_485_760` bytes). A larger room stays quiet. `m.audio` and `m.video` stay ignored. An image keeps the existing image path.
- **Four tools from 007**:
  - `react_to_message` (`roomId`, `eventId`, `emoji`) places one reaction.
  - `edit_message` (`roomId`, `eventId`, `newMessage`, `messageType?`) replaces the text of a message this account sent.
  - `redact_message` (`roomId`, `eventId`, `reason?`) redacts an event this account is allowed to remove.
  - `send_and_wait` (`roomId`, `message`, `targetUserId?`, `timeoutSeconds?`) sends one message and waits for the next qualifying reply. Default wait is 60 seconds. Minimum 1. Maximum 300.
- **Bot turn signals (`BOT_ENABLED=true`)**: A triggered Agent Zero turn keeps the existing typing notice and places one `👀` on the triggering message. A posted model answer places one `✅` and leaves `👀` in place. A started turn that posts no model answer places one `❌`. Fast commands, untriggered messages, and image refusals before evaluation get no mark.

### What is New in tagged `v0.5.0`
- Bot turn signals, as above.
- The tagged tool surface is 25 tools.

### File wake refusals (`BOT_ENABLED=true`)

A declared size over 10 MB posts `The file is too large. The prompt was not evaluated.` and sends no mark. A download or save failure posts `The file could not be read. The prompt was not evaluated.` and `❌` after the turn starts. A downloaded length over the limit posts the too-large error and `❌`.

### What is New in `v0.4.1`
- **Outbound & Inbound E2EE File Transfers (`send_file` & `download_file`)**: Upload (`m.file`, `m.image`, `m.audio`, `m.video`) and download/decrypt attachments (both plaintext `mxc://` and E2EE AES-256-CTR `EncryptedFile`) directly to disk or base64.
- **Enriched Message Metadata**: `get_room_messages` and `get_messages_by_date` include `[event_id: $..., attachment: filename (mime, msgtype)]` on returned messages.
- **Room v12 Federation Routing**: `join_room` accepts optional `serverNames` (`via` servers) with automatic domain fallback for suffixless Room v12 IDs.
- **Room Context Capping**: Automatically rotates a room to a fresh Agent Zero context when `<chats>/<context_id>/chat.json` exceeds `A0_CONTEXT_CAP_MB`.

### Image attachments (`BOT_ENABLED=true`)

When `BOT_ENABLED=true`, a triggered prompt can carry one image file from a Matrix client. The server sends that image to the backend model that evaluates the prompt. Set `MODEL_ACCEPTS_IMAGES=true` only when that Agent Zero model accepts images. If the variable is unset or has any other value, the server posts one room error and does not evaluate the prompt. One image per message is supported. A generic file in a two-member room uses the file-wake path above.

### Invite retry (`BOT_ENABLED=true`)

A trusted invite whose first join returns HTTP 403 because the user is not invited yet is retried while the invite remains, for at most 5 attempts. A ban, a missing room, an unsupported room version, and a 403 after the invite is gone stop after one attempt.

## Status

| Phase | Description | Status |
|-------|-------------|--------|
| 0 | Project scaffolding | Done |
| 1 | Spec writing | Done |
| 2 | v1 Implementation -- API parity | Done |
| 3 | v2 Implementation -- E2EE | Done (v0.2.0; gates T014 and T016 passed on agent0-5) |
| 4 | Integration testing & deployment | Done (v0.4.0) |
| 5 | E2EE file upload/download (`send_file`, `download_file`) & Room v12 routing | Done (v0.4.1) |
| 6 | Bot turn signals (`👀`, `✅`, `❌`) on a triggered Agent Zero turn | Done (tagged v0.5.0) |
| 7 | Two-member file wake and four room tools (`react_to_message`, `edit_message`, `redact_message`, `send_and_wait`) | Done on the v0.5 line (29 tools) |
| 8 | Real replies, `get_reactions`, `mark_read`, `reject_invite`, tool annotations, richer `get_room_info`, and an unread slice on `get_notification_counts` | Done on the v0.5 line (32 tools) |

## Upgrading

| From | Guide |
|------|--------|
| v0.4.1 | [`docs/upgrade-to-v0.5.0.md`](docs/upgrade-to-v0.5.0.md) |
| v0.4.0 | Replace binary with `v0.4.1` and restart `run_mcp`, then follow the v0.5.0 guide |
| v0.3.0 or v0.3.1 | [`docs/upgrade-to-v0.4.0.md`](docs/upgrade-to-v0.4.0.md) |
| v0.2.x with the separate Matrix bot still running | Agent-Matrix v0.93 integrated-bot upgrade, then [`docs/upgrade-to-v0.4.0.md`](docs/upgrade-to-v0.4.0.md) |
| v0.1.x on Agent-Matrix v0.91 | [`docs/upgrade-to-v0.2.0.md`](docs/upgrade-to-v0.2.0.md), then the v0.93 upgrade, then the v0.4.0 guide |

v0.5 keeps the existing Matrix device and crypto store. Restart only `run_mcp`. Leave `run_bot` stopped. This README describes the 32-tool surface. The published `v0.5.0` image is still the 25-tool freeze.

## Why Rust?

- **Performance**: Single binary, sub-millisecond tool dispatch
- **Safety**: Memory safety without GC; ideal for long-running server processes
- **E2EE**: Native access to `matrix-sdk-crypto` (`vodozemac` Olm/Megolm) -- no FFI needed
- **Homeserver Freedom**: Works with Continuwuity, Conduit, Synapse, and Dendrite via standard Matrix access tokens and UIAA password bootstrap
- **Deployment**: Self-contained binary, no Node.js runtime, no `node_modules/`

## Architecture

```
  MCP Client        POST /mcp        Axum HTTP         rmcp
  (Claude / Cursor -------------->  (CORS, trace) --> StreamableHttpService
   / Agent Zero)                                           |
                                                    ServerHandler
                                                    (30 + 2 MCP tools, 32 total)
                                                         |
                                                    matrix-sdk Client
                                                    (Shared SQLite E2EE Store)
                                                         |
                                                    Matrix Homeserver
```

## Tools: 30 + 2 (32 total)

The router registers 32 tools. Thirty operate on Matrix rooms, messages, files/attachments, members, profiles, and discovery. Two manage E2EE. The E2EE pair is not a second set of 32.

| Category | Tools |
|----------|-------|
| Rooms | list_joined_rooms, get_room_info, create_room, join_room, leave_room, list_invitations, reject_invite |
| Messages & Files | get_room_messages, get_messages_by_date, send_message, send_direct_message, send_file, download_file, send_and_wait |
| Room actions | react_to_message, get_reactions, edit_message, redact_message, mark_read |
| Members | get_room_members, invite_user, identify_active_users |
| Profiles | get_user_profile, get_my_profile, get_all_users |
| Admin | set_room_name, set_room_topic |
| Discovery | search_public_rooms, get_notification_counts, get_direct_messages |
| E2EE | bootstrap_e2ee, get_encryption_status |

`list_invitations` lists pending invites. It does not join or decline a room. `reject_invite` declines a pending invite. With `BOT_ENABLED` unset both tools still work, and `list_invitations` reports trust as unknown.

`get_notification_counts` reports unread counts. When `roomFilter` names one room, the same call also returns the unread messages after this account's read marker. If that room has no marker, the call returns the latest messages.

When `BOT_ENABLED=true`, startup registers the message handler, starts the invite reconciler, then starts background sync. The reconciler joins a pending invite from a trusted sender and posts one greeting. A temporary join failure retries at most 5 times. A 403 that says the user is not invited yet is temporary while the invite remains. A ban, a missing room, an unsupported room version, and any other permanent failure stop after one attempt. The crate version in `Cargo.toml` is `0.5.0`.

## Tech Stack

| Component | Choice |
|-----------|--------|
| Language | Rust (MSRV 1.99) |
| MCP SDK | rmcp 1.2 (official Rust MCP SDK, Streamable HTTP) |
| HTTP | axum + tower-http |
| Matrix SDK | matrix-sdk 0.19. A local build leaves `e2ee` off unless you pass `--features e2ee` |
| Serialization | serde + schemars |
| Error Handling | thiserror |
| Logging | tracing |
| E2EE | matrix-sdk-crypto (`vodozemac`). Release images/binaries are built with `--features e2ee`. The store opens only when `E2EE_ENABLED=true` |

## Building from Source

```bash
# Clone and configure
cp .env.example .env
# Edit .env with your Matrix homeserver URL, user ID, and access token

# Build and run with E2EE support (requires Rust 1.99+)
cargo build --release --features e2ee
cargo run --release --features e2ee

# The MCP endpoint is at http://localhost:3000/mcp
# Health check at http://localhost:3000/health
```

## Prebuilt Binaries & GHCR Docker Images

Official Docker images and prebuilt Linux `x86_64-unknown-linux-gnu` binaries (with `--features e2ee` compiled in) are built automatically by GitHub Actions whenever a `v*` tag is pushed:

1. **Docker Image (GitHub Container Registry)**:
   ```bash
   docker pull ghcr.io/l0r3zz/matrix-mcp-server-r2:v0.5.0
   docker pull ghcr.io/l0r3zz/matrix-mcp-server-r2:0.5.0
   docker pull ghcr.io/l0r3zz/matrix-mcp-server-r2:latest
   ```
2. **Prebuilt Standalone Binary (GitHub Releases)**:
   ```bash
   curl -fLO https://github.com/l0r3zz/matrix-mcp-server-r2/releases/download/v0.5.0/matrix-mcp-server-r2-x86_64-unknown-linux-gnu
   chmod +x matrix-mcp-server-r2-x86_64-unknown-linux-gnu
   ./matrix-mcp-server-r2-x86_64-unknown-linux-gnu --version
   ```

### Cutting a New Release

1. Commit your changes and merge to the default/release branch.
2. Create an annotated tag with a `v` prefix matching `Cargo.toml` `version` (e.g. `0.5.0`):
   - `git tag -a v0.5.0 -m "matrix-mcp-server-r2 0.5.0"`
   - `git push origin v0.5.0`
3. GitHub Actions automatically runs **Publish Docker image** (pushing `:v0.5.0`, `:0.5.0`, and `:latest` to `ghcr.io/l0r3zz/matrix-mcp-server-r2`) and **Release Binary** (attaching `matrix-mcp-server-r2`, `matrix-mcp-server-r2-x86_64-unknown-linux-gnu`, and `.sha256` checksums to the GitHub Release).

A four-part tag such as `v0.4.1.1` is a patch on the `0.4.1` release: the workflow publishes only that image tag without moving `:0.4.1` or `:latest`.

## Configuration

All configuration is via environment variables (or a `.env` file).
See `.env.example` for the full list.

| Variable | Description |
|----------|-------------|
| `MATRIX_HOMESERVER_URL` | Matrix homeserver URL (e.g., `https://matrix.example.com`) |
| `MATRIX_USER_ID` | Matrix user ID (e.g., `@bot:example.com`) |
| `MATRIX_ACCESS_TOKEN` | Matrix access token |
| `PORT` | Server port (default: 3000) |
| `E2EE_ENABLED` | Set to `true` to open the SQLite crypto store. The binary must be built with `--features e2ee` |
| `BOT_ENABLED` | Default `false` (standalone MCP mode). Set to `true` to enable the reactive Agent Zero Matrix bot and invite reconciler |
| `MODEL_ACCEPTS_IMAGES` | Set to `true` only when the Agent Zero model accepts images. Any other value refuses an image prompt. A generic file wake does not use this flag |
| `MATRIX_DOWNLOAD_DIR` | Directory for downloaded files. Default `/a0/usr/workdir/downloads` |
| `A0_CONTEXT_CAP_MB` | Rotate a room to a fresh Agent Zero context past this many megabytes. Default `1`. `0` disables the cap |
| `A0_CHATS_DIR` | Root of the Agent Zero chats tree, `<chats>/<context_id>/chat.json`. Default `/a0/usr/chats` |

## Testing

```bash
# Run all tests (unit + integration with wiremock mock homeserver)
cargo test --features e2ee

# Run only integration tests
cargo test --test integration_tests
```

### MCP Inspector Validation

The MCP Inspector lets you interactively explore the server's protocol
compliance -- `initialize`, `tools/list`, session management, and tool calls.

**Option A -- Protocol-only (no Matrix homeserver needed):**

```bash
# Terminal 1: start with SKIP_MATRIX_INIT (no real Matrix connection)
SKIP_MATRIX_INIT=true cargo run

# Terminal 2: launch the inspector
npx @modelcontextprotocol/inspector
# connect to http://localhost:3000/mcp
```

In this mode the server starts instantly, `initialize` and `tools/list` work
fully, but tool calls return Matrix connection errors. Good for verifying the
MCP framing.

**Option B -- Full stack (requires a Matrix homeserver):**

```bash
# Terminal 1: start with real credentials
MATRIX_HOMESERVER_URL=https://matrix.example.com \
MATRIX_USER_ID=@bot:example.com \
MATRIX_ACCESS_TOKEN=syt_... \
cargo run --features e2ee

# Terminal 2:
npx @modelcontextprotocol/inspector
# connect to http://localhost:3000/mcp
```

In this mode tool calls execute against the real homeserver.

## Project Structure

```
src/
  main.rs              # Entry point, axum/rmcp wiring, graceful shutdown
  health.rs            # GET /health, including e2ee, crossSigned, and botEnabled
  lib.rs               # Library re-exports
  config.rs            # Configuration from environment variables
  error.rs             # Error types
  auth.rs              # Matrix auth context
  matrix/
    client.rs          # matrix-sdk client creation and background sync
    e2ee.rs            # Cross-signing bootstrap
    cache.rs           # TTL-based client cache
  mcp/
    server.rs          # MatrixMcpServer: 30 + 2 tools (32 total)
  wait.rs              # Process-wide send_and_wait observer
  bot/
    mod.rs             # Handler registration when BOT_ENABLED=true
    trigger.rs         # Prompt prefix, image decision, and two-member file wake
    dispatch.rs        # Fast replies, text prompts, one image, and one generic file
    agent_zero.rs      # POST to the Agent Zero model
    invites.rs         # Trusted-invite reconciler
    trusted.rs         # Trusted-sender lookup
reference/
  ts-source/           # Original TypeScript implementation (reference)
  docs/                # Plans, specs, operational docs
spec/
  matrix-mcp-v1-v2.yml # v1/v2 API specification
tests/
  config_tests.rs      # Configuration validation tests
  cache_tests.rs       # Client cache tests
  server_tool_list_tests.rs  # Tool registration tests
```

## Parent Project

This server works both as a standalone Matrix MCP server for any MCP client and as the core communication gateway of the **[Agent-Matrix](https://github.com/l0r3zz/agent-matrix)** sovereign agent fleet.

---

*Started: 2026-03-11 | Human-AI Collaboration Project*
