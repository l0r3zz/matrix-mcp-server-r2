# Implementation Plan: Bot Turn Signals

**Branch**: `006-bot-turn-signals` | **Date**: 2026-12-25 | **Spec**: `.specify/specs/006-bot-turn-signals/spec.md`

**Release Branch**: `release/v0.5`

**Input**: Feature specification from `.specify/specs/006-bot-turn-signals/spec.md`

## Summary

A triggered Agent Zero turn already shows typing and already clears that notice when the turn ends. This feature keeps that notice and adds three reaction marks on the triggering message: `👀` when the turn starts, `✅` when the model answer is posted, and `❌` when a started turn posts no model answer. The marks go through the shared room client, so an encrypted room encrypts them. Fast commands, untriggered messages, undecryptable events, and image refusals that happen before evaluation starts receive no mark. No MCP tool changes.

## Technical Context

**Language/Version**: Rust 1.99, edition 2021 (constitution pin)

**Primary Dependencies**: Existing `matrix-sdk` 0.19 and `ruma` 0.17. Reactions use `ruma::events::reaction::ReactionEventContent` and `ruma::events::relation::Annotation`, sent with `Room::send`. No new crate. No stack bump.

**Storage**: No new file. Mark memory is an in-process set of `(event_id, key)` pairs. `processed_event_ids.json` and `room_contexts.json` stay as they are.

**Testing**: `cargo test` and `cargo test --features e2ee`. Wiremock for typing and `PUT .../send/m.reaction/`. The encrypted Element room is a lab check in `quickstart.md`.

**Target Platform**: Agent-Matrix container, the same binary at `/a0/usr/workdir/matrix-mcp-server/`.

**Project Type**: The existing Axum process. This feature is the in-process `src/bot/` dispatcher. No new MCP tool.

**Performance Goals**: The sender sees typing and one eyes mark within 10 seconds of a triggered text prompt, before the answer (SC-001). The check mark appears after the answer is posted (SC-002).

**Constraints**:

- One Matrix client and one crypto store (Principle IV). Reactions go through `Room::send`.
- No message text, token, or key in logs, marks, or typing notices (Principle V).
- A failed mark or typing update does not drop the turn (FR-011).
- Both Cargo feature builds pass. A plain room works without `e2ee`. Encrypted reactions need the `e2ee` build, same as encrypted text today.
- `Cargo.toml` `version` stays `0.4.1` until the `release/v0.5` freeze.
- Work lands on `006-bot-turn-signals`, which is based on `release/v0.5`.

**Scale/Scope**: One mark set per triggering event. Two in-flight prompts mark two events. One agent process. The lab target is `@agent0-5`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **Principle I (Unified Tool Surface)**: No tool is added or renamed. `spec/matrix-mcp-v1-v2.yml` stays as it is. **Pass.**
- **Principle II (Feature-Gated E2EE)**: The mark path compiles in both builds. Encrypted send stays behind the existing `e2ee` client. **Pass.**
- **Principle III (Rust Idioms)**: No `unwrap` or `expect` on the new path. Clones of `Room` and `Arc` already have comments. New public items get doc comments. The state lock is not held across a reaction send. **Pass.**
- **Principle IV (Single Store Owner)**: `Room::send` uses the shared client. No second store. **Pass.**
- **Principle V (Security First)**: Logs are `room_id`, `event_id`, and the mark key. The reaction body has no message text or secrets. **Pass.**
- **Principle VI (Transparent Encryption)**: Plain and encrypted rooms use the same `Room::send` path. An undecryptable event keeps the current log-only path and gets no mark. **Pass.**
- **Principle VII (Test Everything)**: Unit coverage for the mark decision plus wiremock for typing and reactions. CI runs both feature builds. **Pass.**
- **Principle VIII (Container-Aware)**: No new environment variable. `/health` is unchanged. **Pass.**
- **Principle IX (Incremental Delivery)**: **Amendment required.** The roadmap list ends at `005-image-prompt`. Tasks add `006-bot-turn-signals` to that list, bump the constitution from `2.2.0` to `2.3.0`, and record the amendment. The feature stays off unless `BOT_ENABLED=true`. **Pass with that amendment.**
- **Principle X (Spec-Driven)**: This plan, `research.md`, `data-model.md`, `contracts/bot-turn-signals.md`, and `quickstart.md` are the design. The MCP YAML is unchanged because there is no tool change. **Pass.**

Gate result: PASS. The constitution edit is the Principle IX roadmap line plus the `2.3.0` amendment record, and it belongs to tasks, not to this plan.

Post-design re-check: PASS. The contract adds reaction events on the existing bot path. The data model adds no file and no tool. No locked stack version changes.

## Project Structure

### Documentation (this feature)

```text
.specify/specs/006-bot-turn-signals/
├── spec.md
├── plan.md                    # this file
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   └── bot-turn-signals.md
├── checklists/
│   └── requirements.md
└── tasks.md                   # created by /speckit-tasks
```

### Source Code

```text
src/bot/dispatch.rs          # keep typing; send eyes, check, and failure marks
src/bot/state.rs             # in-memory mark set, if the set lives on BotState
tests/bot_image_prompt.rs    # existing typing mock stays; image mark cases may extend this file
tests/                       # new or extended bot test for text-turn marks
.specify/memory/constitution.md  # tasks add 006 to the Principle IX list and bump to 2.3.0
src/AGENTS.md                # tasks record the mark path
AGENTS.md                    # feature index
```

**Structure Decision**: One crate. The marks stay inside `src/bot/` next to the existing typing calls. No new module unless `dispatch.rs` becomes unwieldy during tasks. The MCP server and `spec/matrix-mcp-v1-v2.yml` stay untouched.

## Complexity Tracking

| Decision | Why Needed | Simpler Alternative Rejected Because |
|----------|------------|-------------------------------------|
| Keep the existing typing calls | The spec requires the notice that already exists | A second typing path can clear or refresh out of order |
| In-memory mark set | A retried failed turn must not add a second eyes mark | Reading room history on every turn adds a fetch the sender does not need |
| Failure mark on a started turn with no posted answer | A check mark would claim success | Leaving only the eyes mark never shows that the turn ended |
| Constitution IX line deferred to tasks | The roadmap list is the delivery record | Editing the constitution inside the plan hides the amendment from the task list |
