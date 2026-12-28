# Tasks: Reply, Read, and Invite Tools

**Input**: `.specify/specs/008-reply-read-tools/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/reply-read-tools.md`, `contracts/invite-and-annotations.md`, `quickstart.md`

Stories come from `spec.md`:

- **US1 (P1)**: Reply to a named message
- **US2 (P1)**: Read the reactions on a message
- **US3 (P1)**: Mark a room as read
- **US4 (P2)**: Decline a pending invite
- **US5 (P2)**: Classify tools as read, write, destructive, or safe to repeat

Tests are included because Constitution Principle VII requires them, and `quickstart.md` names the automated checks. Write each story's tests so they fail before that story's implementation.

No task hardcodes an instance number. Fixtures use `@agent0-5:example.com` and `@other:example.com`. The lab target is `@agent0-5`. Do not use `@agent0-1`.

Work stays on `008-reply-read-tools`, based on `release/v0.5`. Do not bump `version` in `Cargo.toml`. Do not add a crate. Do not bump `rmcp`. Do not open a second crypto store or start a second sync loop. Do not log message text from other events, access tokens, recovery keys, or `AMCTL_API_KEY`.

Principle III applies to every task:

- Put a comment on each `.clone()`, including `Client`, `Room`, and `Arc` clones.
- Error types use `thiserror`.
- No `unwrap()` or `expect()` in production paths.
- Every public item has a doc comment.

Data-model constraints to keep verbatim:

- Reply, `get_reactions`, and `mark_read` `roomId`: A joined room.
- `reject_invite` `roomId`: An invited room.
- `messageType`: `text`, `html`, or `emote`. Default `text`.
- `replyToEventId`: Optional. Empty is rejected. When set, the target must exist in that room. An unable-to-decrypt target is an error and sends no message.
- `relation`: `m.in_reply_to` on the sent event. Omitted `replyToEventId` sends a plain message.
- A reply is unthreaded. This feature does not start or continue a thread.
- A reply to a redacted event that the room still knows is sent if the homeserver accepts it. If the homeserver refuses, the call returns an error and sends no message.
- `eventId`: The target event. Must be readable. An unable-to-decrypt target is an error.
- `reactions`: Zero or more entries. Empty when the event has none.
- A reaction that cannot be decrypted is omitted. The call still succeeds. The result does not invent a sender or emoji.
- Two senders of the same emoji are two entries. The list does not include a reaction event id.
- `fullyRead`: Private watermark. Moves forward only.
- `publicRead`: Visible receipt other members can see. Moves with the watermark.
- A call that names an older event succeeds and leaves both the watermark and the visible read where they were.
- When the named event and the current marker have the same `origin_server_ts` and different event ids, the call succeeds and the marker stays where it was.
- `reject_invite` declines only an invited room. A joined room is an error on that tool. `leave_room` on an invited room still declines it.
- Every registered tool carries these three hints. Hints do not change the Matrix result.
- `send_and_wait` still treats the next qualifying later room message as the reply.

## Phase 1: Setup

**Purpose**: Confirm the crate stays unchanged, and record the roadmap line.

- [X] T001 Confirm `Cargo.toml` has no new dependency, `rmcp` stays `1.2`, and `version` stays `0.5.0`. Do not refresh `Cargo.lock`.
- [X] T002 [P] In `.specify/memory/constitution.md`, add `008-reply-read-tools` to the Principle IX roadmap list. Record the tool surface as 32 tools. Bump the constitution version from `2.4.0` to `2.5.0`, set Last Amended to the date of the edit, and add this amendment note: `Amendment 2.5.0 (MINOR): 008-reply-read-tools is on the roadmap. The tool surface is 32 tools. The locked stack table did not change.` Keep existing tool names stable.

## Phase 2: Foundational

**Purpose**: Shared event fetch for reply, reactions, and mark-read. No new tool yet.

- [X] T003 In `src/mcp/server.rs`, add a helper that parses `eventId`, fetches the event with `Room::event`, and returns a tool error when the event is missing or unable to decrypt. Reply, `get_reactions`, and `mark_read` all treat an unable-to-decrypt target as an error. Reuse the existing `get_room` lookup and the existing encrypted-room send checks. Do not change `send_message` behavior yet. Do not register a new tool.

**Checkpoint**: `cargo test` passes. The 29-tool surface is unchanged. `send_message` still sends a plain message even when `replyToEventId` is set.

## Phase 3: User Story 1 - Reply to a named message (Priority: P1) 🎯 MVP

**Goal**: A caller who names an earlier event on `send_message` sees that new message as a reply. A caller who omits the earlier event still sees a plain message (FR-001, FR-002, FR-003, SC-001).

**Independent Test**: In one room, send one message with `replyToEventId` set to an earlier event. The room shows the new message as a reply to that event. Send one message with no reply target. It still appears as a plain message.

### Tests for User Story 1

- [X] T004 [P] [US1] Add `tests/mcp_reply.rs` with wiremock:
  - `send_message` with `replyToEventId` set to an earlier event in the same room sends `m.in_reply_to` for that event.
  - Omitted `replyToEventId` still sends a plain message with no reply relation.
  - Empty `replyToEventId`, a missing event, an event that is not in the named room, or an event that cannot be decrypted returns an error and sends no message.
  - A redacted event that the room still knows is sent as a reply if the homeserver accepts it. If the homeserver refuses, the call returns an error and sends no message.
  - `messageType` omitted is `text`. Allowed values stay `text`, `html`, and `emote`.
  - The reply succeeds in an unencrypted room. The encrypted-room success case is compiled only with `#[cfg(feature = "e2ee")]`.
  - Results and logged lines do not contain a token, a key, or message text from other events.

### Implementation for User Story 1

- [X] T005 [US1] In `src/mcp/server.rs`, keep `send_message` accepting optional `replyToEventId`. When it is omitted, send a plain message as today. When it is present, reject an empty value, fetch the named event with the T003 helper, refuse a missing event, an event that is not in that room, or an event that cannot be decrypted, then build the reply with `Room::make_reply_event` and `EnforceThread::Unthreaded`. Send that content with `Room::send`. When the named event is redacted and the room still knows it, send the reply if the homeserver accepts it. If the homeserver refuses, return an error and send no message. Use the same encrypted-room checks as today's `send_message`. Do not add a reply target to `send_file` or `send_direct_message`. Do not change `send_and_wait`.

**Checkpoint**: US1 tests pass. A named earlier event produces a reply. A plain send is unchanged. The tool-list test still lists 29 names.

## Phase 4: User Story 2 - Read the reactions on a message (Priority: P1)

**Goal**: A caller names one room event and receives the reactions already on that event, including the emoji and the sender (FR-004, FR-005, SC-002).

**Independent Test**: Place one reaction on a message, then ask for the reactions on that message. The list includes that emoji and sender. A message with no reactions returns an empty list.

### Tests for User Story 2

- [X] T006 [P] [US2] Add `tests/mcp_get_reactions.rs` with wiremock:
  - After one reaction, `get_reactions` returns that emoji and sender.
  - An event with no reactions returns `"reactions": []`.
  - Two senders of the same emoji both appear.
  - A missing room, a missing event, or an event that cannot be read returns an error.
  - A reaction that cannot be decrypted is omitted. The call still succeeds. The result does not invent a sender or emoji.
  - The tool succeeds in an unencrypted room. The encrypted-room success case is compiled only with `#[cfg(feature = "e2ee")]`.
  - Results and logged lines do not contain a token, a key, or message text from other events.

### Implementation for User Story 2

- [X] T007 [US2] In `src/mcp/server.rs`, add `get_reactions` with camelCase inputs `roomId` and `eventId`. Fetch the named event with the T003 helper. Call `Room::relations` with annotation reactions and follow `prev_batch_token` until the list ends. Return one JSON text item with `roomId`, `eventId`, and `reactions`, each entry holding `emoji` and `sender`. Omit a reaction that cannot be decrypted. Do not invent a sender or emoji. Update `tests/server_tool_list_tests.rs` so the router lists 30 tools, including `get_reactions`.

**Checkpoint**: US2 tests pass. The tool-list test lists 30 names. The US1 reply path is unchanged.

## Phase 5: User Story 3 - Mark a room as read (Priority: P1)

**Goal**: A caller names a room and an event. The read marker moves to that event, other members can see the read, and a later unread count no longer treats messages up to that event as unread (FR-006, FR-007, FR-008, FR-009, SC-003).

**Independent Test**: Note the unread count for a room that has unread messages. Mark read through a named event. A later unread count has dropped for messages up to that event, and another member can see that this account has read up to that event.

### Tests for User Story 3

- [X] T008 [P] [US3] Add `tests/mcp_mark_read.rs` with wiremock:
  - `mark_read` sends a fully-read marker and a public read receipt for the named event.
  - A missing room, a missing event, or an event that cannot be decrypted returns an error and sends no receipt.
  - A second call for the same event succeeds.
  - An older event succeeds and sends no new receipt.
  - An event with the same `origin_server_ts` as the current marker and a different event id succeeds and sends no new receipt.
  - The unread-count drop after `mark_read` is not asserted in this wiremock file. T019 names a later `get_notification_counts` for that check.
  - The tool succeeds in an unencrypted room. The encrypted-room success case is compiled only with `#[cfg(feature = "e2ee")]`.
  - Results and logged lines do not contain a token, a key, or message text from other events.

### Implementation for User Story 3

- [X] T009 [US3] In `src/mcp/server.rs`, add `mark_read` with camelCase inputs `roomId` and `eventId`. Fetch the named event with the T003 helper. An unable-to-decrypt target is an error and sends no receipt. Read the current `m.fully_read` marker from room account data. If the named event is older than that marker by `origin_server_ts`, succeed and send nothing. If the named event and the current marker have the same `origin_server_ts` and different event ids, succeed and send nothing. If the named event is the current marker, succeed. Otherwise call `Room::send_multiple_receipts` with both `fully_read_marker` and `public_read_receipt` set to that event. Do not send a private receipt. Update `tests/server_tool_list_tests.rs` so the router lists 31 tools, including `mark_read`.

**Checkpoint**: US3 tests pass. The tool-list test lists 31 names. US1 and US2 are unchanged.

## Phase 6: User Story 4 - Decline a pending invite (Priority: P2)

**Goal**: An operator or agent names a pending invite and declines it. The invite leaves the pending list. The account does not join that room (FR-010, FR-011, FR-012, SC-004).

**Independent Test**: With one pending invite, decline that invite. It is gone from the pending list and the account is not joined to that room.

### Tests for User Story 4

- [X] T010 [P] [US4] Add `tests/mcp_reject_invite.rs` with wiremock:
  - `reject_invite` leaves an invited room and does not join it. The invite is gone from `list_invitations`.
  - A joined room returns an error and membership stays joined.
  - A room with no pending invite returns an error.
  - `leave_room` on an invited room still declines that invite.
  - `leave_room` on a joined room still leaves that room.
  - `list_invitations` still lists pending invites and still does not join or decline.
  - The tool works when `BOT_ENABLED` is not `true`.
  - The tool succeeds in an unencrypted room. The encrypted-room success case is compiled only with `#[cfg(feature = "e2ee")]`.
  - Results and logged lines do not contain a token, a key, or message text from other events.

### Implementation for User Story 4

- [X] T011 [US4] In `src/mcp/server.rs`, add `reject_invite` with camelCase input `roomId`. Resolve the room with `Client::get_room`. If the room is missing, or `Room::state()` is not invited, return an error and leave membership unchanged. If the room is invited, call `Room::leave()`. Leave `leave_room` unchanged. Update `tests/server_tool_list_tests.rs` so the router lists 32 tools, including `reject_invite`.

**Checkpoint**: US4 tests pass. The tool-list test lists 32 names. US1 through US3 are unchanged.

## Phase 7: User Story 5 - Classify tools as read, write, destructive, or safe to repeat (Priority: P2)

**Goal**: An MCP client listing tools can tell read-only tools from destructive tools, and can tell whether repeating a call is safe. Matrix behavior stays the same (FR-013, FR-014, SC-005).

**Independent Test**: List the tools. A known read tool carries the read-only hint and the safe-to-repeat hint. `redact_message` and `leave_room` carry the destructive hint. `mark_read` is safe to repeat. `send_message` is not marked read-only and is not safe to repeat.

### Tests for User Story 5

- [X] T012 [US5] After T007, T009, and T011 have updated the tool count, extend `tests/server_tool_list_tests.rs`:
  - Every registered tool carries `readOnlyHint`, `destructiveHint`, and `idempotentHint`.
  - `get_room_messages` and `get_reactions` are read-only and safe to repeat.
  - `redact_message`, `leave_room`, and `reject_invite` are destructive.
  - `send_message` and `mark_read` are not read-only. `mark_read` is safe to repeat. `send_message` is not safe to repeat.
  - Safe to repeat: every read-only tool, plus `mark_read`, `join_room`, `set_room_name`, `set_room_topic`, `edit_message`, and `bootstrap_e2ee`.
  - Not safe to repeat: `send_message`, `send_file`, `send_direct_message`, `send_and_wait`, `create_room`, `invite_user`, `react_to_message`, `redact_message`, `leave_room`, and `reject_invite`.

### Implementation for User Story 5

- [X] T013 [US5] In `src/mcp/server.rs`, put `annotations(...)` on every registered `#[tool]` with `read_only_hint`, `destructive_hint`, and `idempotent_hint` from the T012 lists. Do not bump `rmcp`. Do not change any Matrix call. Confirm one existing successful tool call still produces the same room result.

**Checkpoint**: US5 tests pass. The tool-list test lists 32 names with hints. US1 through US4 are unchanged.

## Phase 8: Polish & Cross-Cutting Concerns

**Purpose**: Contract, docs, both Cargo builds, and the lab guide. Do not deploy unless the user asks.

- [X] T014 [P] Update `spec/matrix-mcp-v1-v2.yml` so `send_message` records the reply relation, and add `get_reactions`, `mark_read`, and `reject_invite`. Record the tool hints. Keep the existing 29 names unchanged. Record the surface as 32 tools.
- [X] T015 Confirm `tests/server_tool_list_tests.rs` lists 32 tools, including the previous 29 and the three new names. T011, T012, and T013 already update that count and the hints.
- [X] T016 [P] Update `src/AGENTS.md` so the tool count is 32 and the three new tools are named. Update the root `AGENTS.md` `.specify/` index to say `tasks.md` exists for `008-reply-read-tools`.
- [X] T017 Run `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo clippy --all-targets --features e2ee -- -D warnings`, `cargo test`, and `cargo test --features e2ee`.
- [X] T018 Confirm `Cargo.toml` `version` is still `0.5.0`.
- [X] T019 Leave the `@agent0-5` lab checks in `.specify/specs/008-reply-read-tools/quickstart.md` unrun until the user asks to deploy. FR-007 and SC-003 unread-count drop are lab-only until that deploy: after `mark_read`, a later `get_notification_counts` for that room no longer treats messages up to that event as unread. FR-016 and SC-007 live encrypted-room checks stay lab-only until that deploy: the same reply, reaction read, read marker, and invite decline must work in an unencrypted room and in an encrypted room. Do not upgrade any other agent. The user asked on 2026-12-27. The canary passed; see `spec/008-Agent0-5-Lab-Result-20261227.md`.
- [X] T020 Confirm that when `BOT_ENABLED` is not `true`, the three new tools still register in `tests/server_tool_list_tests.rs`. Reuse `tests/health_tests.rs` and `tests/config_tests.rs` for the bot-off check.

**Checkpoint**: Both builds pass. The feature is ready for a lab deploy only when asked.

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies.
- **Foundational (Phase 2)**: Depends on Setup. Blocks US1, US2, and US3. US4 and US5 wait until Phase 2 so the crate still builds.
- **User Story 1 (Phase 3)**: Depends on Foundational.
- **User Story 2 (Phase 4)**: Depends on Foundational. Shares `src/mcp/server.rs` with US1, so finish US1 before US2 when one person is implementing.
- **User Story 3 (Phase 5)**: Depends on Foundational. Shares `src/mcp/server.rs` with US1 and US2.
- **User Story 4 (Phase 6)**: Depends on Foundational. Shares `src/mcp/server.rs` with the earlier stories.
- **User Story 5 (Phase 7)**: Depends on US2, US3, and US4 so the three new tools exist before every tool is annotated. T012 waits until T007, T009, and T011 have finished editing `tests/server_tool_list_tests.rs`.
- **Polish (Phase 8)**: Depends on all stories.

### User Story Dependencies

- **US1**: After Phase 2. Independently testable with `send_message`.
- **US2**: After Phase 2. Independently testable with `get_reactions`. Shares `src/mcp/server.rs` with US1.
- **US3**: After Phase 2. Independently testable with `mark_read`. Shares `src/mcp/server.rs`.
- **US4**: After Phase 2. Independently testable with `reject_invite`. Shares `src/mcp/server.rs`.
- **US5**: After US2, US3, and US4. Independently testable from the tool list.

### Within Each User Story

- Tests are written and fail before that story's implementation.
- Shared event fetch before reply, reactions, and mark-read.
- The three new tools before annotations when one person is implementing.
- Story complete before the next priority.

### Parallel Opportunities

- T002 with T001.
- After Phase 2, the story test files can be written in parallel because they are different files: T004, T006, T008, and T010.
- T012 waits until T007, T009, and T011 have updated `tests/server_tool_list_tests.rs`.
- Implementation tasks T005, T007, T009, T011, and T013 share `src/mcp/server.rs` and stay sequential for one implementer.
- T014 and T016. T015 waits until T012 and T013 have finished editing `tests/server_tool_list_tests.rs`.

## Parallel Example: User Story 1

```bash
# After Phase 2, reply tests can be written while later story tests are written:
Task: "Add tests/mcp_reply.rs for send_message replyToEventId"
Task: "Add tests/mcp_get_reactions.rs for get_reactions"
```

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 and Phase 2.
2. Complete Phase 3.
3. Stop and validate US1: a named earlier event produces a reply, and a plain send is unchanged.
4. Do not deploy unless asked.

### Incremental Delivery

1. Setup + Foundational.
2. US1: real replies.
3. US2: `get_reactions`.
4. US3: `mark_read`.
5. US4: `reject_invite`.
6. US5: tool hints.
7. Polish. Lab checks stay unrun until asked.

## Notes

- [P] tasks use different files and have no incomplete dependency.
- [US1], [US2], [US3], [US4], and [US5] map to the spec stories.
- Do not commit unless asked.
