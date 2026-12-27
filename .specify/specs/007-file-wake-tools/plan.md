# Implementation Plan: File Wake and Room Tools

**Branch**: `007-file-wake-tools` | **Date**: 2026-12-26 | **Spec**: `.specify/specs/007-file-wake-tools/spec.md`

**Release Branch**: `release/v0.5`

**Input**: Feature specification from `.specify/specs/007-file-wake-tools/spec.md`

## Summary

A generic file dropped in a two-member room currently looks ignored. This feature downloads and decrypts that `m.file`, saves a readable copy, and starts one Agent Zero turn with the saved path in the prompt and the file attached on the existing evaluator POST. The same turn keeps typing and the eyes, check, and failure marks. A file in a larger room stays ignored. Four MCP tools take the surface from 25 to 29: `react_to_message`, `edit_message`, `redact_message`, and `send_and_wait`. The file size limit stays 10 MB.

## Technical Context

**Language/Version**: Rust 1.99, edition 2021 (constitution pin)

**Primary Dependencies**: Existing `matrix-sdk` 0.19 and `ruma` 0.17. File download uses `media().get_media_content`. Reactions use `ReactionEventContent`. Edits use `Room::make_edit_event`. Redaction uses `Room::redact`. No new crate. No stack bump.

**Storage**: Saved files go under `MATRIX_DOWNLOAD_DIR`, default `/a0/usr/workdir/downloads`. No new state file. `processed_event_ids.json` and `room_contexts.json` stay as they are.

**Testing**: `cargo test` and `cargo test --features e2ee`. Wiremock for file download, evaluator POST, reactions, edits, redaction, and wait. The encrypted Element room is a lab check in `quickstart.md`.

**Target Platform**: Agent-Matrix container, the same binary at `/a0/usr/workdir/matrix-mcp-server/`.

**Project Type**: The existing Axum process. File wake is the in-process `src/bot/` dispatcher. The four tools live on the existing `/mcp` surface.

**Performance Goals**: A two-member file at or under 10 MB produces one room answer within 2 minutes (SC-001). A declared oversize file posts its room error without starting a turn. A download failure or a downloaded oversize file after the turn starts posts its room error and the failure mark, and does not call the evaluator. `send_and_wait` returns when the qualifying reply arrives or when the timeout ends.

**Constraints**:

- One Matrix client and one crypto store (Principle IV). File download, reactions, edits, redaction, and wait all use that client.
- No file bytes, message text from other events, token, or key in logs, tool results, or room errors (Principle V).
- Both Cargo feature builds pass. A plain room works without `e2ee`. Encrypted file download and encrypted tool sends need the `e2ee` build.
- File wake runs only when `BOT_ENABLED=true`. The four tools work when the bot is off.
- 10 megabytes means `10_485_760` bytes. The user left that limit unchanged.
- `Cargo.toml` `version` stays `0.5.0` until a release freeze.
- Work lands on `007-file-wake-tools`, which is based on `release/v0.5`.

**Scale/Scope**: One file per message. One wait per `send_and_wait` call. One agent process. The lab target is `@agent0-5`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **Principle I (Unified Tool Surface)**: Existing tool names stay stable. Four names are added. Encrypted and unencrypted rooms use the same tool path. **Pass.**
- **Principle II (Feature-Gated E2EE)**: File download and the new tools compile in both builds. Encrypted media and encrypted send stay behind the existing `e2ee` client. **Pass.**
- **Principle III (Rust Idioms)**: No `unwrap` or `expect` on the new path. New public items get doc comments. The wait lock is not held across a send. **Pass.**
- **Principle IV (Single Store Owner)**: Download, send, edit, redact, and wait use the shared client. No second store. **Pass.**
- **Principle V (Security First)**: Logs are `room_id`, `event_id`, and a short class. File bytes and reply text stay out of logs. **Pass.**
- **Principle VI (Transparent Encryption)**: Plain and encrypted rooms use the same download and send paths. An undecryptable event keeps the current log-only path. **Pass.**
- **Principle VII (Test Everything)**: Unit coverage for the file decision plus wiremock for download, tools, and wait. CI runs both feature builds. **Pass.**
- **Principle VIII (Container-Aware)**: Saved files use the existing download directory. `/health` is unchanged. **Pass.**
- **Principle IX (Incremental Delivery)**: **Amendment required.** The roadmap list ends at `006-bot-turn-signals`. Tasks add `007-file-wake-tools`, record the 29-tool surface, bump the constitution from `2.3.0` to `2.4.0`, and record the amendment. File wake stays off unless `BOT_ENABLED=true`. **Pass with that amendment.**
- **Principle X (Spec-Driven)**: This plan, `research.md`, `data-model.md`, the contracts, and `quickstart.md` are the design. Tasks update `spec/matrix-mcp-v1-v2.yml` for the four tools. **Pass.**

Gate result: PASS. The constitution edit is the Principle IX roadmap line, the tool-count record, and the `2.4.0` amendment, and it belongs to tasks, not to this plan.

Post-design re-check: PASS. The contracts add one bot file path and four tools. The data model adds a saved file and a wait, and no new durable state file. No locked stack version changes.

## Project Structure

### Documentation (this feature)

```text
.specify/specs/007-file-wake-tools/
├── spec.md
├── plan.md                    # this file
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── file-wake.md
│   └── room-tools.md
├── checklists/
│   └── requirements.md
└── tasks.md                   # created by /speckit-tasks
```

### Source Code

```text
src/bot/mod.rs               # keep m.file on the existing handler
src/bot/trigger.rs           # FilePrompt in a two-member room
src/bot/dispatch.rs          # download, save, refuse, wake, marks
src/bot/agent_zero.rs        # path in the prompt; one file attachment
src/mcp/server.rs            # four new tools
src/main.rs                  # wait observer on the shared client
tests/server_tool_list_tests.rs
tests/                       # file-wake and room-tool tests
spec/matrix-mcp-v1-v2.yml    # tasks add the four tools
.specify/memory/constitution.md  # tasks add 007 and bump to 2.4.0
src/AGENTS.md                # tasks record the file path and 29 tools
AGENTS.md                    # feature index
```

**Structure Decision**: One crate. File wake stays inside `src/bot/` next to the image path. The four tools stay on `MatrixMcpServer`. The wait observer is registered on the shared client even when the bot is off.

## Complexity Tracking

| Decision | Why Needed | Simpler Alternative Rejected Because |
|----------|------------|-------------------------------------|
| Save the file and also send a base64 attachment | Agent Zero attaches a file only from `{filename, base64}`. The spec also requires a saved path. | A path in the prompt alone does not attach the file. Base64 alone leaves no saved path for the tester. |
| Two-member room only | The spec names a DM and keeps larger rooms on the current ignore path | Waking on every captioned file would change group-room behavior the spec leaves out |
| Wait observer independent of the bot | `send_and_wait` must work when `BOT_ENABLED` is false | Reusing the bot handler would make the tool depend on the bot being on |
| Constitution amendment deferred to tasks | The roadmap list and tool count are the delivery record | Editing the constitution inside the plan hides the amendment from the task list |
