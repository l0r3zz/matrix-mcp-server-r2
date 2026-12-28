# Upgrade guide: matrix-mcp-server-r2 to v0.5

This guide moves an agent that already runs matrix-mcp-server-r2 v0.4.1 to the v0.5 line. The previous release is v0.4.1. v0.5 keeps the same Matrix device and the same crypto store. It adds eyes, check, and failure marks on a triggered Agent Zero turn, a generic file wake in a two-member room, and seven tools: `react_to_message`, `edit_message`, `redact_message`, `send_and_wait`, `get_reactions`, `mark_read`, and `reject_invite`. `send_message` can reply. `get_room_info` reports join rule, history visibility, and power levels. `get_notification_counts` can return the unread slice for one room.

`Cargo.toml` reports `0.5.0`. This upgrade installs the 32-tool `v0.5.0` binary. Confirm the surface with `tools/list`.

## Which guide

| You are on | Do this first |
|------------|----------------|
| v0.4.1 with `BOT_ENABLED=true` and `run_bot` stopped | This guide |
| earlier 25-tool `v0.5.0` binary | This guide, using the 32-tool `v0.5.0` binary |
| v0.4.0 | Replace the binary with v0.4.1, then this guide |
| v0.3.x | [`docs/upgrade-to-v0.4.0.md`](upgrade-to-v0.4.0.md), then this guide |

## What changes

- The MCP tool surface is 32 tools. `spec/matrix-mcp-v1-v2.yml` adds `react_to_message`, `edit_message`, `redact_message`, `send_and_wait`, `get_reactions`, `mark_read`, and `reject_invite`. The previous 25 names stay unchanged.
- With `BOT_ENABLED=true`, a triggered text or image turn still shows typing. The triggering message also gets one `👀`.
- After the model answer is posted, typing stops and the same message gets one `✅`. `👀` stays.
- A started turn that posts no model answer gets one `❌` and no `✅`.
- Fast commands, untriggered messages, own messages, undecryptable events, and image refusals before evaluation get no mark.
- With `BOT_ENABLED=true`, one generic `m.file` in a room with exactly two joined members wakes Agent Zero. The file is saved under `MATRIX_DOWNLOAD_DIR` (default `/a0/usr/workdir/downloads`). The prompt carries the saved path and one `{filename, base64}` attachment. A larger room stays quiet. The size limit stays 10 MB (`10_485_760` bytes).
- `send_and_wait` works with `BOT_ENABLED` false or true. Default wait is 60 seconds. Minimum 1. Maximum 300.

`GET /health` still reports `version`, `e2ee`, `crossSigned`, and `botEnabled`. After this upgrade, `version` is `0.5.0`. Confirm the 32-tool surface with `tools/list`.

In an encrypted room, `matrix-sdk` 0.19.1 sends `m.reaction` as plaintext. The model reply in that room stays encrypted.

## Do not

- Do not run `switch-mcp-server.sh rust-restart`. A second opener of the crypto store fails with `KeyStoreUnavailableError`.
- Do not restart the agent container. Restart only `run_mcp`.
- Do not start `run_bot`. The integrated bot stays on while `run_bot` stays stopped.
- Do not change `CRYPTO_STORE_PATH`, the recovery key, or the Matrix access token as part of this upgrade.
- Confirm `tools/list` returns 32 names. `--version` and `/health` report `0.5.0` for both the earlier 25-tool binary and this 32-tool binary.

## Upgrade one agent

Do one agent at a time. `N` is the instance number. Run the commands on the Docker host.

### 1. Pause automation

```bash
curl -s -X PUT -H "X-API-Key: $AMCTL_API_KEY" -H "Content-Type: application/json" \
  -d '{"status":"maintenance"}' http://127.0.0.1:8077/api/v1/agents/agent0-N
```

Record the device id before the swap:

```bash
docker exec agent0-N cat /a0/usr/workdir/matrix-mcp-server/crypto-store/.device-id
```

### 2. Install the 32-tool binary

Build `main` with `--features e2ee`, or use the published `v0.5.0` binary. `--version` prints `matrix-mcp-server-r2 0.5.0`.

```bash
cargo build --release --features e2ee
./target/release/matrix-mcp-server-r2 --version
sha256sum ./target/release/matrix-mcp-server-r2
```

Keep the previous binary. Do not overwrite an older backup such as `bak-pre-050`.

```bash
docker exec agent0-N cp -a \
  /a0/usr/workdir/matrix-mcp-server/matrix-mcp-server-r2 \
  /a0/usr/workdir/matrix-mcp-server/matrix-mcp-server-r2.bak-pre-007
docker exec agent0-N supervisorctl stop run_mcp
docker cp ./target/release/matrix-mcp-server-r2 \
  agent0-N:/a0/usr/workdir/matrix-mcp-server/matrix-mcp-server-r2
docker exec agent0-N chmod 755 /a0/usr/workdir/matrix-mcp-server/matrix-mcp-server-r2
docker exec agent0-N /a0/usr/workdir/matrix-mcp-server/matrix-mcp-server-r2 --version
docker exec agent0-N supervisorctl start run_mcp
```

`deploy-mms-r2-to-agent.sh` still defaults to tag `0.4.0.2`. If you use it, set `MMS_R2_TAG` to `0.5.0`. Then stop and start `run_mcp` yourself. Do not follow that script's hint to run `switch-mcp-server.sh rust`. The script's `all` target covers agents 1 through 5. Deploy agent 6 by instance number.

### 3. Check health

`/health` can take about 30 seconds.

```bash
docker exec agent0-N curl -sf http://127.0.0.1:3000/health
docker exec agent0-N cat /a0/usr/workdir/matrix-mcp-server/crypto-store/.device-id
docker exec agent0-N supervisorctl status run_mcp run_bot
```

Pass when all of these are true:

- `version` is `0.5.0`
- `status` is `healthy`
- `botEnabled`, `e2ee`, and `crossSigned` are true
- the device id is the same string you recorded in step 1
- `run_mcp` is `RUNNING`
- `run_bot` is still `EXITED` or `STOPPED`
- `tools/list` returns 32 names, including `react_to_message`, `edit_message`, `redact_message`, `send_and_wait`, `get_reactions`, `mark_read`, and `reject_invite`

`supervisorctl status` returns exit code 3 when `run_bot` is `EXITED`. That is the expected state.

### 4. Resume automation

```bash
curl -s -X PUT -H "X-API-Key: $AMCTL_API_KEY" -H "Content-Type: application/json" \
  -d '{"status":"active"}' http://127.0.0.1:8077/api/v1/agents/agent0-N
```

Confirm `run_bot` is still stopped after the status change.

## Rollback

Stop `run_mcp`, copy `matrix-mcp-server-r2.bak-pre-007` back to `matrix-mcp-server-r2`, and start `run_mcp`. The device id must still match. A backup taken from the earlier 25-tool `v0.5.0` binary restores that 25-tool surface. A backup taken from v0.4.1 reports `0.4.1` on `/health`.
