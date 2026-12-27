# Tasks: File Wake and Room Tools

**Input**: `.specify/specs/007-file-wake-tools/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/file-wake.md`, `contracts/room-tools.md`, `quickstart.md`

Stories come from `spec.md`:

- **US1 (P1)**: Hand a file to the agent in a DM
- **US2 (P1)**: React to, edit, and redact a room message
- **US3 (P2)**: Send a message and wait for the reply

Tests are included because Constitution Principle VII requires them, and `quickstart.md` names the automated checks. Write each story's tests so they fail before that story's implementation.

No task hardcodes an instance number. Fixtures use `@agent0-5:example.com` and `@other:example.com`. The lab target is `@agent0-5`. Do not use `@agent0-2`.

Work stays on `007-file-wake-tools`, based on `release/v0.5`. Do not bump `version` in `Cargo.toml`. Do not add a crate. Do not open a second crypto store or start a second sync loop. Do not log file bytes, message text from other events, access tokens, recovery keys, or `AMCTL_API_KEY`. The file size limit stays 10 MB, which means `10_485_760` bytes.

Principle III applies to every task:

- Put a comment on each `.clone()`, including `Client`, `Room`, and `Arc` clones.
- Error types use `thiserror`.
- No `unwrap()` or `expect()` in production paths.
- Every public item has a doc comment.
- Do not hold the bot state lock across a download, a send, a reaction, or an evaluator POST.

Data-model constraints to keep verbatim:

- `bytes`: Length 1 through `10_485_760`. Not logged.
- `path`: Under `MATRIX_DOWNLOAD_DIR`, default `/a0/usr/workdir/downloads`. Unique per event.
- `attachment`: One evaluator attachment: `filename` plus standard base64 of `bytes`. Not logged.
- `FilePrompt`: `m.file` in a room with exactly two joined members, from someone other than this account.
- `DropNotText`: `m.file` in any other room. `m.audio` and `m.video` stay here.
- A file prompt is never a fast reply.
- Declared size over the limit: `The file is too large. The prompt was not evaluated.` Mark: none.
- Download or save fails, or bytes are empty: `The file could not be read. The prompt was not evaluated.` Mark: `❌` if the turn started.
- Downloaded length over the limit: `The file is too large. The prompt was not evaluated.` Mark: `❌` if the turn started.
- `emoji`: Non-empty reaction key.
- `messageType`: `text`, `html`, or `emote`. Default `text`.
- `timeoutSeconds`: Default 60. Minimum 1. Maximum 300.
- A qualifying reply is a later `m.room.message` from another member. Own messages, reactions, typing, and unable-to-decrypt events do not qualify.

## Phase 1: Setup

**Purpose**: Confirm the crate stays unchanged, and record the roadmap line.

- [X] T001 Confirm `Cargo.toml` has no new dependency and `version` stays `0.5.0`. Do not refresh `Cargo.lock`.
- [X] T002 [P] In `.specify/memory/constitution.md`, add `007-file-wake-tools` to the Principle IX roadmap list. Record the tool surface as 29 tools. Bump the constitution version from `2.3.0` to `2.4.0`, set Last Amended to the date of the edit, and add this amendment note: `Amendment 2.4.0 (MINOR): 007-file-wake-tools is on the roadmap. The tool surface is 29 tools. The locked stack table did not change.` Keep existing tool names stable.

## Phase 2: Foundational

**Purpose**: The handler and classifier can see an `m.file` event. No wake, download, or new tool yet.

- [X] T003 In `src/bot/mod.rs`, keep `m.file` on the existing message handler and on the encrypted `owned_from_raw` path. Copy `msgtype` `m.file`, the body, and the raw file content into `file_content`, the same way an image copies `image_content`. Do not add a second handler. Leave `m.audio` and `m.video` unset.
- [X] T004 In `src/bot/trigger.rs`, add `Decision::FilePrompt { caption }`. Classify `m.file` as `FilePrompt` only when the room has exactly two joined members and the sender is not this account. The caption may be empty or the file name. In any other room, `m.file` stays `DropNotText`, including when the caption addresses the agent. A file prompt is never a fast reply. `reply_body` treats `FilePrompt` as no fast reply. `claim_after_reply` includes `FilePrompt`. In `src/bot/dispatch.rs`, `FilePrompt` is a silent arm until US1: no download, no room error, and no evaluator POST. Update the existing `claim_after_reply` unit test so `FilePrompt` claims after reply.
- [X] T005 Add unit tests in `src/bot/trigger.rs`: an `m.file` in a two-member room is `FilePrompt`, including an empty body; an `m.file` in a room that is not two members stays `DropNotText`, including a caption that addresses the agent; `m.audio` and `m.video` stay `DropNotText`; an `m.image` stays on the image path.

**Checkpoint**: `cargo test` passes. A text prompt and an image prompt still behave as they do today. A two-member file is classified as `FilePrompt` and then ignored until US1.

## Phase 3: User Story 1 - Hand a file to the agent in a DM (Priority: P1) 🎯 MVP

**Goal**: One generic file in a two-member room is downloaded, saved, and evaluated with the saved path attached (FR-001, FR-006, FR-007, SC-001, SC-002). A file in a larger room stays quiet (FR-002, SC-003). An oversized or unreadable file posts one room error (FR-004, FR-005, SC-004).

**Independent Test**: In a two-member room, send one generic file with no extra text. The agent starts a turn, the saved file is readable, and the room gets one answer. A generic file in a room with three or more members leaves the agent quiet.

### Tests for User Story 1

- [X] T006 [P] [US1] Add `tests/bot_file_wake.rs` with wiremock:
  - One two-member `m.file` at or under `10_485_760` bytes downloads, saves a file under the download directory, and posts one evaluator body with the saved path in `message` and one `attachments` entry whose `filename` and `base64` match the contract in `contracts/file-wake.md`.
  - The room gets one answer. Typing and the `👀` / `✅` marks follow the 006 path.
  - An empty body, or a body that is only the file name, still starts that turn.
  - A caption on the file is the prompt text on that turn.
  - A declared size above `10_485_760` bytes posts `The file is too large. The prompt was not evaluated.`, sends no mark, and does not POST to the evaluator.
  - A downloaded length above `10_485_760` bytes posts `The file is too large. The prompt was not evaluated.` after the turn starts, sends `❌`, and does not POST to the evaluator.
  - A failed media GET posts `The file could not be read. The prompt was not evaluated.` after the turn starts, sends `❌`, and does not POST to the evaluator.
  - A second file that arrives while the first is still being evaluated gets its own answer or its own error.
  - A file in a three-member room posts no answer and no new error.
  - An `m.image` stays on the existing image path. A text prompt still answers with no file attachment.
  - When `BOT_ENABLED` is not `true`, a file posts no file error.
  - Logged lines do not contain the test access token, file bytes, or the base64 payload.

### Implementation for User Story 1

- [X] T007 [US1] In `src/bot/dispatch.rs`, download a `FilePrompt` with the shared client's `media().get_media_content(&MediaRequestParameters { source, format: MediaFormat::File }, false)`. `source` is `FileMessageEventContent::source()`. Save the bytes under `MATRIX_DOWNLOAD_DIR`, or `/a0/usr/workdir/downloads` when that variable is unset. The saved name is unique per event. `bytes` length is 1 through `10_485_760`. Do not log the bytes.
- [X] T008 [US1] In `src/bot/agent_zero.rs`, allow one file attachment on the existing evaluator POST. Keep `message` and `context_id`. Add `attachments` only when one file is ready: `filename` plus standard base64 of `bytes`. Put the saved path in the prompt text. A text prompt and an image prompt keep their current JSON. Do not add a model-capability flag. `MODEL_ACCEPTS_IMAGES` does not gate a generic file.
- [X] T009 [US1] In `src/bot/dispatch.rs`, handle `FilePrompt` in this order: if declared size is greater than `10_485_760`, post `The file is too large. The prompt was not evaluated.` and send no mark; otherwise start the turn with typing true and `👀`; download and save; on download or save failure or empty bytes, post `The file could not be read. The prompt was not evaluated.` and `❌`; on downloaded length over the limit, post `The file is too large. The prompt was not evaluated.` and `❌`; on success, call the evaluator once with the caption, the saved path, and the T008 attachment. A posted model answer sends `✅`. A started turn with no posted answer sends `❌`. A file in a room that is not two members stays silent.
- [X] T010 [US1] In `src/bot/dispatch.rs`, log a handled file as `room_id`, `event_id`, and one of `refuse_size`, `refuse_unreadable`, `sent`, `evaluator_failed`. Do not log the caption, file bytes, token, or key.

**Checkpoint**: US1 tests pass. A two-member file wakes the agent. A larger-room file stays quiet.

## Phase 4: User Story 2 - React to, edit, and redact a room message (Priority: P1)

**Goal**: A caller can react, edit a message this account sent, and redact a message this account may remove (FR-009, FR-010, FR-011, FR-012, FR-015, SC-005).

**Independent Test**: In one room, react to a message, edit a message this account sent, and redact a message this account sent. The room shows the reaction, the replacement text, and the redaction. A missing event id fails and the room does not change.

### Tests for User Story 2

- [X] T011 [P] [US2] Add `tests/mcp_room_tools.rs` with wiremock:
  - `react_to_message` sends one `PUT` to `/send/m.reaction/` with the named `eventId` and `emoji`. An empty `emoji` is rejected.
  - `edit_message` sends one replacement for a message this account sent. Omitted `messageType` is `text`. An edit of a message this account did not send returns an error and sends no replacement.
  - `redact_message` redacts the named event. An optional `reason` is included when supplied. A refused redaction returns an error.
  - A missing room or event returns an error.
  - `react_to_message`, `edit_message`, and `redact_message` each succeed in an unencrypted room. The encrypted-room success cases are compiled only with `#[cfg(feature = "e2ee")]`.
  - Results and logged lines do not contain a token or a key.

### Implementation for User Story 2

- [X] T012 [US2] In `src/mcp/server.rs`, add `react_to_message` with camelCase inputs `roomId`, `eventId`, and `emoji`. Send one `m.reaction` with `ReactionEventContent::new(Annotation::new(event_id, emoji))` through `Room::send` on the shared client. Reject an empty `emoji`. Use the same encrypted-room checks as `send_message`. Update `tests/server_tool_list_tests.rs` so the router lists 26 tools, including the previous 25 and `react_to_message`.
- [X] T013 [US2] In `src/mcp/server.rs`, add `edit_message` with camelCase inputs `roomId`, `eventId`, `newMessage`, and optional `messageType`. Default `messageType` is `text`. Allowed values are `text`, `html`, and `emote`. Build the replacement with `Room::make_edit_event` and `EditedContent::RoomMessage`, then send it with `Room::send`. Reject an edit of a message this account did not send. Use the same encrypted-room checks as `send_message`. Update `tests/server_tool_list_tests.rs` so the router lists 27 tools, including `edit_message`.
- [X] T014 [US2] In `src/mcp/server.rs`, add `redact_message` with camelCase inputs `roomId`, `eventId`, and optional `reason`. Call `Room::redact(&event_id, reason, None)`. A homeserver refusal returns a tool error. Use the same encrypted-room checks as `send_message`. Update `tests/server_tool_list_tests.rs` so the router lists 28 tools, including `redact_message`.

**Checkpoint**: US2 tests pass. The three tools register. The tool-list test lists 28 names. File wake from US1 is unchanged.

## Phase 5: User Story 3 - Send a message and wait for the reply (Priority: P2)

**Goal**: A caller sends one message and waits in the same call for the next qualifying reply (FR-013, FR-014, SC-006).

**Independent Test**: Send one message with `send_and_wait` and have the other member post a reply before the timeout. The call returns that reply. With no reply, the call ends with a timeout error after the wait. The sent message stays in the room.

### Tests for User Story 3

- [X] T015 [P] [US3] Add `tests/mcp_send_and_wait.rs` with wiremock:
  - `send_and_wait` returns the next qualifying reply: sender, event id, and body.
  - When `targetUserId` is set, a different member's earlier message is ignored and the target user's later message is returned.
  - Own later messages, reactions, and unable-to-decrypt events do not qualify.
  - No qualifying reply returns a timeout error. The sent message stays in the room.
  - Omitted `timeoutSeconds` waits 60 seconds. A timeout of 0 or less, or above 300, is rejected and the message is not sent.
  - A failed send returns an error and does not wait.
  - The tool works when `BOT_ENABLED` is not `true`.
  - `send_and_wait` returns the qualifying reply in an unencrypted room. The encrypted-room success case is compiled only with `#[cfg(feature = "e2ee")]`.

### Implementation for User Story 3

- [X] T016 [US3] Register one process-wide observer on the shared client in `src/main.rs`, including when `BOT_ENABLED` is false. Publish plain `m.room.message` events to an in-process broadcast. When the `e2ee` feature is on, also decrypt `m.room.encrypted` events with the shared client and publish the decrypted `m.room.message` the same way. An event that cannot be decrypted is not published. Do not start a second sync loop. Do not depend on `src/bot/` handlers. The observer must run when the bot handlers are not registered.
- [X] T017 [US3] In `src/mcp/server.rs`, add `send_and_wait` with camelCase inputs `roomId`, `message`, optional `targetUserId`, and optional `timeoutSeconds`. Default `timeoutSeconds` is 60. Minimum 1. Maximum 300. Subscribe to the broadcast first, then send the message with the same path as `send_message`, then wait for the first later `m.room.message` in that room from another member. When `targetUserId` is set, only that sender qualifies. Do not require `m.in_reply_to`. Own messages, reactions, typing, and unable-to-decrypt events do not qualify. A timeout returns an error. The sent message remains in the room. Use the same encrypted-room checks as `send_message`. Update `tests/server_tool_list_tests.rs` so the router lists 29 tools, including `send_and_wait`.

**Checkpoint**: US3 tests pass. `send_and_wait` returns a reply or a timeout. The tool-list test lists 29 names.

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Contract, docs, both Cargo builds, and the lab guide. Do not deploy unless the user asks.

- [X] T018 [P] Update `spec/matrix-mcp-v1-v2.yml` with `react_to_message`, `edit_message`, `redact_message`, and `send_and_wait`. Keep the existing 25 names unchanged. Record the surface as 29 tools.
- [X] T019 [P] Confirm `tests/server_tool_list_tests.rs` lists 29 tools, including the previous 25 and the four new names. T017 already updates that count.
- [X] T020 [P] Update `src/AGENTS.md` so the tool count is 29, `src/bot/` records the two-member file wake, and the four new tools are named. Update the root `AGENTS.md` `.specify/` index to say `tasks.md` exists for `007-file-wake-tools`.
- [X] T021 Run `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo clippy --all-targets --features e2ee -- -D warnings`, `cargo test`, and `cargo test --features e2ee`.
- [X] T022 Confirm `Cargo.toml` `version` is still `0.5.0`.
- [X] T023 Leave the `@agent0-5` lab checks in `.specify/specs/007-file-wake-tools/quickstart.md` unrun until the user asks to deploy. FR-006 and SC-002 are lab-only until that deploy: the same file prompt must produce one answer in an unencrypted room and in an encrypted room. SC-001's 2-minute bound is a lab timing check. Do not upgrade any other agent.
- [X] T024 Confirm that when `BOT_ENABLED` is not `true`, a file posts no file error, and the four tools still register. Reuse the existing health and config tests for the bot-off check.

**Checkpoint**: Both builds pass. The feature is ready for a lab deploy only when asked.

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies.
- **Foundational (Phase 2)**: Depends on Setup. Blocks US1. US2 and US3 do not need the file classifier, but they wait until Phase 2 is done so the crate still builds.
- **User Story 1 (Phase 3)**: Depends on Foundational.
- **User Story 2 (Phase 4)**: Depends on Foundational. Independent of US1. Both can proceed after Phase 2. US2 edits `src/mcp/server.rs`. US1 edits `src/bot/`.
- **User Story 3 (Phase 5)**: Depends on Foundational. Independent of US1. It shares `src/mcp/server.rs` with US2, so finish US2 before US3 when one person is implementing.
- **Polish (Phase 6)**: Depends on all stories.

### User Story Dependencies

- **US1**: After Phase 2. No dependency on US2 or US3.
- **US2**: After Phase 2. Independently testable with the three room-action tools.
- **US3**: After Phase 2. Independently testable with `send_and_wait`. Shares `src/mcp/server.rs` with US2.

### Within Each User Story

- Tests are written and fail before that story's implementation.
- Handler and classifier before file wake.
- Download and save before the evaluator POST.
- The three room-action tools before `send_and_wait` when one person is implementing.
- Story complete before the next priority.

### Parallel Opportunities

- T002 with T001.
- T005 runs after T004.
- After Phase 2, US1 and US2 can proceed in parallel because they edit different trees.
- T018, T019, and T020.

## Parallel Example: User Story 1

```bash
# After Phase 2, file-wake tests can be written while US2 tool tests are written:
Task: "Add tests/bot_file_wake.rs for a two-member m.file"
Task: "Add tests/mcp_room_tools.rs for react, edit, and redact"
```

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 and Phase 2.
2. Complete Phase 3.
3. Stop and validate US1: a two-member file wakes the agent and the saved file is readable.
4. Do not deploy unless asked.

### Incremental Delivery

1. Setup + Foundational.
2. US1: two-member file wake.
3. US2: react, edit, and redact.
4. US3: send and wait.
5. Polish. Lab checks stay unrun until asked.

## Notes

- [P] tasks use different files and have no incomplete dependency.
- [US1], [US2], and [US3] map to the spec stories.
- Do not commit unless asked.
