# Tasks: Bot Turn Signals

**Input**: `.specify/specs/006-bot-turn-signals/`
**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md`, `contracts/bot-turn-signals.md`, `quickstart.md`

Stories come from `spec.md`:

- **US1 (P1)**: See that a triggered prompt was received
- **US2 (P1)**: See that the prompt was answered
- **US3 (P2)**: See that the turn ended without an answer

Tests are included because Constitution Principle VII requires them, and `quickstart.md` names the automated checks. Write each story's tests so they fail before that story's implementation.

No task hardcodes an instance number. Fixtures use `@agent0-5:example.com` and `@other:example.com`. The lab target is `@agent0-5`. Do not use `@agent0-2`.

Work stays on `006-bot-turn-signals`, based on `release/v0.5`. Do not bump `version` in `Cargo.toml`. Do not add a crate. Do not open a second crypto store or start a second sync loop. Do not change `spec/matrix-mcp-v1-v2.yml`. Do not log message text, access tokens, recovery keys, or `AMCTL_API_KEY`.

Principle III applies to every task:

- Put a comment on each `.clone()`, including `Client`, `Room`, and `Arc` clones.
- Error types use `thiserror`.
- No `unwrap()` or `expect()` in production paths.
- Every public item has a doc comment.
- Do not hold the bot state lock across a reaction send, a typing update, or an evaluator POST.

Data-model constraints to keep verbatim:

- `👀` Once, when the turn starts.
- `✅` Once, when `answer_posted` is true.
- `❌` Once, when the turn started and `answer_posted` is false, even if `👀` was not sent.
- The eyes mark is not removed when a completion mark is added. The same key is not sent twice for the same `event_id` in one process.
- MarkMemory is an in-memory set of `(event_id, key)` pairs already sent. It is not written to disk. It is not consulted for typing.

## Phase 1: Setup

**Purpose**: Confirm the crate stays unchanged, and record the roadmap line.

- [X] T001 Confirm `Cargo.toml` has no new dependency and `version` stays `0.4.1`. Do not refresh `Cargo.lock`.
- [X] T002 [P] In `.specify/memory/constitution.md`, add `006-bot-turn-signals` to the Principle IX roadmap list. Bump the constitution version from `2.2.0` to `2.3.0`, set Last Amended to the date of the edit, and add this amendment note: `Amendment 2.3.0 (MINOR): 006-bot-turn-signals is on the roadmap. The tool count and the locked stack table did not change.` Do not change any principle text other than that roadmap line.

## Phase 2: Foundational

**Purpose**: The mark sender and the in-memory mark set every story uses. No story behavior yet.

- [X] T003 Add MarkMemory to `src/bot/state.rs` as an in-memory set of `(event_id, key)` pairs already sent. It is not written to disk. It is not consulted for typing. A second insert of the same pair returns false. Do not change `room_contexts.json` or `processed_event_ids.json`.
- [X] T004 Add a reaction sender in `src/bot/dispatch.rs` that builds `ruma::events::reaction::ReactionEventContent` with `ruma::events::relation::Annotation` and sends it with `Room::send` on the shared client. Allowed keys are `👀`, `✅`, and `❌`. A failed send logs `room_id`, `event_id`, and the key, then returns. It does not abort the turn. Do not call this sender from a story path yet.
- [X] T005 Add unit tests in `src/bot/state.rs` that the same `(event_id, key)` is accepted once and rejected the second time, and that a different key for the same `event_id` is accepted.

**Checkpoint**: `cargo test` passes. A text prompt still types and answers. No reaction is sent yet.

## Phase 3: User Story 1 - See that a triggered prompt was received (Priority: P1) 🎯 MVP

**Goal**: A triggered Agent Zero turn shows typing and one `👀` on the triggering message (FR-001, FR-002, SC-001). A message that does not start a turn gets neither signal (FR-003, SC-003).

**Independent Test**: Send one triggered text prompt. Before the answer arrives, the room shows typing and that message has one `👀`. An untriggered message gets no mark and no new typing notice.

### Tests for User Story 1

- [X] T006 [P] [US1] Add `tests/bot_turn_signals.rs` with wiremock. One triggered `m.text` prompt:
  - Typing is set true.
  - One `PUT` to `/send/m.reaction/` carries `rel_type` `m.annotation`, the triggering `event_id`, and key `👀`.
  - An untriggered message sends no typing notice and no `m.reaction`.
  - A fast command posts its reply and sends no `m.reaction`.
  - An event with `com.agentmatrix.bot` true sends no mark.
  - In a two-member room, an unprefixed text prompt from `@other:example.com` sends typing true and one `👀` on that event.
  - Logged lines do not contain the test access token or the prompt text.
- [X] T007 [P] [US1] Extend `tests/bot_image_prompt.rs` with wiremock:
  - A triggered image refused before download, including `MODEL_ACCEPTS_IMAGES` unset, posts the existing error and sends no `m.reaction`.
  - An undecryptable event keeps the current log-only path and sends no `m.reaction`.
  - A triggered image that passes the pre-download refusals and sets typing true sends one `👀` on that event before the model answers.

### Implementation for User Story 1

- [X] T008 [US1] In `src/bot/dispatch.rs`, when `answer_with_agent_zero` sets typing true, send one `👀` on that `event_id` unless MarkMemory already has that pair. Keep the existing typing notice.
- [X] T009 [US1] In `src/bot/dispatch.rs`, when `answer_image_inner` sets typing true after the pre-download refusals, send one `👀` on that `event_id` unless MarkMemory already has that pair. Capability, count, declared size, and unreadable content that stop before typing send no mark.
- [X] T010 [US1] In `src/bot/dispatch.rs`, leave `FastReply`, `NoTrigger`, `DropSelf`, `DropDuplicate`, `DropStale`, `DropNotText`, and `UnableToDecrypt` with no mark and no new typing notice.

**Checkpoint**: US1 tests pass. A triggered text prompt shows typing and `👀`. Fast commands and early image refusals stay unmarked.

## Phase 4: User Story 2 - See that the prompt was answered (Priority: P1)

**Goal**: After the model answer is posted, typing stops and the triggering message shows `✅`. `👀` remains (FR-004, FR-005, SC-002, SC-004).

**Independent Test**: Send one triggered text prompt and wait for the answer. Typing is off. The triggering message shows `👀` and `✅`.

### Tests for User Story 2

- [X] T011 [P] [US2] Extend `tests/bot_turn_signals.rs`:
  - After the model reply is posted, typing is set false and one `m.reaction` carries key `✅` on the same triggering `event_id`.
  - The earlier `👀` reaction is not redacted.
  - A second delivery of the same triggering event in the same process does not send a second `👀` or a second `✅`.
  - Two triggered text prompts in flight each get their own `👀` and their own `✅` on their own `event_id`. One turn does not mark the other event.
- [X] T012 [P] [US2] Extend `tests/bot_image_prompt.rs`: a triggered image that the model answers gets the same `👀` then `✅` path, and typing ends false.

### Implementation for User Story 2

- [X] T013 [US2] In `src/bot/dispatch.rs`, after `send_reply` posts the model answer, send one `✅` on the triggering `event_id` unless MarkMemory already has that pair. Do not remove `👀`. Do this for both the text turn and the image turn.
- [X] T014 [US2] In `src/bot/dispatch.rs`, if `send_reply` does not post the model answer, do not send `✅`.

**Checkpoint**: US2 tests pass. A successful text or image turn ends with typing off and `👀` plus `✅` on the triggering message.

## Phase 5: User Story 3 - See that the turn ended without an answer (Priority: P2)

**Goal**: A started turn that posts no model answer clears typing, adds `❌`, and does not add `✅` (FR-006, SC-005). `👀` stays when the `👀` send succeeded. Existing room error text stays unchanged (FR-016).

**Independent Test**: Cause one triggered text turn to end with no model answer, and one triggered image turn that already posts a room error after evaluation started. Each triggering message shows `❌` and no `✅`. Typing is off. `👀` is present when the `👀` send succeeded.

### Tests for User Story 3

- [X] T015 [P] [US3] Extend `tests/bot_turn_signals.rs`:
  - A failed evaluator call on a text prompt sets typing false, sends `❌`, sends no `✅`, and posts no new room error.
  - If the `👀` send fails and the evaluator then fails, typing is set false, one `❌` is sent, no `✅` is sent, and the model answer is not posted.
- [X] T016 [P] [US3] Extend `tests/bot_image_prompt.rs`:
  - A download failure after typing started posts `The image could not be read. The prompt was not evaluated.`, sends `❌`, and sends no `✅`.
  - A sent image whose evaluator call fails posts `The model did not answer.`, sends `❌`, and sends no `✅`.

### Implementation for User Story 3

- [X] T017 [US3] In `src/bot/dispatch.rs`, when a started turn ends with `answer_posted` false, send one `❌` on the triggering `event_id` unless MarkMemory already has that pair. Do this even if the `👀` send failed. Do not send `✅`. Do not change the existing room error text. The turn ends when the existing Agent Zero call returns, fails, or reaches its timeout.
- [X] T018 [US3] In `src/bot/dispatch.rs`, a failed reaction send still posts the model answer or the existing room error when the turn has one. A failed typing update keeps the current log-and-continue path and does not drop the turn.

**Checkpoint**: US3 tests pass. A failed started turn shows `❌` and no `✅`.

## Phase 6: Polish & Cross-Cutting Concerns

**Purpose**: Docs, both Cargo builds, and the lab guide. Do not deploy unless the user asks.

- [X] T019 [P] Update `src/AGENTS.md` so the `src/bot/dispatch.rs` line records the typing notice and the `👀`, `✅`, and `❌` marks. Update the root `AGENTS.md` `.specify/` index to say `tasks.md` exists for `006-bot-turn-signals`.
- [X] T020 Run `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo clippy --all-targets --features e2ee -- -D warnings`, `cargo test`, and `cargo test --features e2ee`.
- [X] T021 Confirm `spec/matrix-mcp-v1-v2.yml` is unchanged and `Cargo.toml` `version` is still `0.4.1`.
- [X] T022 Leave the `@agent0-5` lab checks in `.specify/specs/006-bot-turn-signals/quickstart.md` unrun until the user asks to deploy. FR-012 and SC-007 are lab checks: the same triggered prompt must show the same marks in an unencrypted room and in an encrypted room. Do not upgrade any other agent. The user asked to deploy this canary to `@agent0-2`. The lab result is `spec/T022-Agent0-2-Turn-Signals-Result-20261226.md`.
- [X] T023 Confirm that when `BOT_ENABLED` is not `true`, `bot::attach` is not called, `/health` reports `botEnabled: false`, and this feature sends no typing notice and no mark. Reuse the existing health and config tests. Do not start the bot handlers for this check.

**Checkpoint**: Both builds pass. The feature is ready for a lab deploy only when asked.

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies.
- **Foundational (Phase 2)**: Depends on Setup. Blocks all user stories.
- **User Story 1 (Phase 3)**: Depends on Foundational.
- **User Story 2 (Phase 4)**: Depends on US1, because `✅` is placed only after the start mark path exists, and both edit `src/bot/dispatch.rs`.
- **User Story 3 (Phase 5)**: Depends on US1, because `❌` is placed only after a turn has started. It can follow US2.
- **Polish (Phase 6)**: Depends on all stories.

### User Story Dependencies

- **US1**: After Phase 2. No dependency on US2 or US3.
- **US2**: After US1. Independently testable once a successful turn can start.
- **US3**: After US1. Independently testable with a failed turn.

### Within Each User Story

- Tests are written and fail before that story's implementation.
- MarkMemory and the reaction sender before any story mark.
- Story complete before the next priority.

### Parallel Opportunities

- T002 with T001.
- T003 with T004. T005 runs after T003, because both edit `src/bot/state.rs`.
- T006 and T007.
- T011 and T012.
- T015 and T016.
- T019 with T021.

## Parallel Example: User Story 1

```bash
# Tests for User Story 1, different files:
Task: "Add tests/bot_turn_signals.rs for a triggered text prompt"
Task: "Extend tests/bot_image_prompt.rs for early image refusals"
```

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1 and Phase 2.
2. Complete Phase 3.
3. Stop and validate US1: a triggered prompt shows typing and `👀`.
4. Do not deploy unless asked.

### Incremental Delivery

1. Setup + Foundational.
2. US1: start marks.
3. US2: check mark on a posted answer.
4. US3: failure mark when no model answer is posted.
5. Polish. Lab checks stay unrun until asked.

## Notes

- [P] tasks use different files and have no incomplete dependency.
- [US1], [US2], and [US3] map to the spec stories.
- Do not commit unless asked.
