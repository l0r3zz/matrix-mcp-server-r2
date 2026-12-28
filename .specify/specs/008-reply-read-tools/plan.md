# Implementation Plan: Reply, Read, and Invite Tools

**Branch**: `008-reply-read-tools` | **Date**: 2026-12-27 | **Spec**: `.specify/specs/008-reply-read-tools/spec.md`

**Release Branch**: `release/v0.5`

**Input**: Feature specification from `.specify/specs/008-reply-read-tools/spec.md`

## Summary

`send_message` already accepts `replyToEventId` and still sends a plain message. This feature attaches the reply relation so the room shows that message as a reply. Three tools take the surface from 29 to 32: `get_reactions`, `mark_read`, and `reject_invite`. `mark_read` moves this account's watermark and makes a visible read other members can see. `reject_invite` is the named decline path. `leave_room` on a pending invite still declines it. Every registered tool carries read-only, destructive, and safe-to-repeat hints. Those hints do not change Matrix behavior.

## Technical Context

**Language/Version**: Rust 1.99, edition 2021 (constitution pin)

**Primary Dependencies**: Existing `matrix-sdk` 0.19, `ruma` 0.17, and `rmcp` 1.2. Replies use `Room::make_reply_event`. Reactions use `Room::relations`. Mark-read uses `Room::send_multiple_receipts`. Invite decline uses `Room::leave`. Tool hints use the existing rmcp `annotations(...)` macro fields. No new crate. No stack bump.

**Storage**: No new state file. Read markers and visible reads live on the homeserver. Invite membership stays in Matrix room state.

**Testing**: `cargo test` and `cargo test --features e2ee`. Wiremock for replies, reactions, receipts, invite decline, and tool hints. Encrypted-room success cases compile only with `--features e2ee`. Live encrypted-room checks and the unread-count drop after `mark_read` stay lab checks in `quickstart.md`.

**Target Platform**: Agent-Matrix container, the same binary at `/a0/usr/workdir/matrix-mcp-server/`.

**Project Type**: The existing Axum process. The reply path and the three tools live on the existing `/mcp` surface.

**Performance Goals**: A reply, a reaction read, a mark-read, and an invite decline each finish in one tool call. `get_reactions` follows relation pages until the list ends. No new background loop.

**Constraints**:

- One Matrix client and one crypto store (Principle IV). Replies, reaction reads, receipts, and invite decline all use that client.
- No message text from other events, token, or key in logs or tool results (Principle V).
- Both Cargo feature builds pass. A plain room works without `e2ee`. Encrypted sends and encrypted event reads need the `e2ee` build.
- The three tools work when `BOT_ENABLED` is false.
- `send_and_wait` keeps the 007 wait rule.
- `Cargo.toml` `version` stays `0.5.0` until a release freeze.
- Work lands on `008-reply-read-tools`, which is based on `release/v0.5`.

**Scale/Scope**: One reply target per `send_message`. One event per `get_reactions` or `mark_read`. One invited room per `reject_invite`. One agent process. The lab target is `@agent0-5`.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

- **Principle I (Unified Tool Surface)**: Existing tool names stay stable. Three names are added. Encrypted and unencrypted rooms use the same tool path. **Pass.**
- **Principle II (Feature-Gated E2EE)**: The reply path and the new tools compile in both builds. Encrypted send and decrypt stay behind the existing `e2ee` client. **Pass.**
- **Principle III (Rust Idioms)**: No `unwrap` or `expect` on the new path. New public items get doc comments. **Pass.**
- **Principle IV (Single Store Owner)**: Reply, reaction read, receipt, and leave use the shared client. No second store. **Pass.**
- **Principle V (Security First)**: Logs are `room_id`, `event_id`, and a short class. Message text from other events stays out of logs. **Pass.**
- **Principle VI (Transparent Encryption)**: Plain and encrypted rooms use the same send, relations, and receipt paths. An undecryptable target keeps an explicit error. **Pass.**
- **Principle VII (Test Everything)**: Wiremock coverage for the reply path, the three tools, and the hints. CI runs both feature builds. **Pass.**
- **Principle VIII (Container-Aware)**: No new volume or env var. `/health` is unchanged. **Pass.**
- **Principle IX (Incremental Delivery)**: **Amendment required.** The roadmap list ends at `007-file-wake-tools`. Tasks add `008-reply-read-tools`, record the 32-tool surface, bump the constitution from `2.4.0` to `2.5.0`, and record the amendment. **Pass with that amendment.**
- **Principle X (Spec-Driven)**: This plan, `research.md`, `data-model.md`, the contracts, and `quickstart.md` are the design. Tasks update `spec/matrix-mcp-v1-v2.yml` for the reply path, the three tools, and the hints. **Pass.**

Gate result: PASS. The constitution edit is the Principle IX roadmap line, the tool-count record, and the `2.5.0` amendment, and it belongs to tasks, not to this plan.

Post-design re-check: PASS. The contracts add a reply relation, three tools, and tool hints. The data model adds a reply, a reaction list, a read marker, a pending invite, and a tool hint, and no new durable state file. No locked stack version changes. rmcp stays 1.2 because that crate already supports tool annotations.

## Project Structure

### Documentation (this feature)

```text
.specify/specs/008-reply-read-tools/
├── spec.md
├── plan.md                    # this file
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── reply-read-tools.md
│   └── invite-and-annotations.md
├── checklists/
│   └── requirements.md
└── tasks.md                   # created by /speckit-tasks
```

### Source Code

```text
src/mcp/server.rs            # reply path, three new tools, annotations on every tool
tests/server_tool_list_tests.rs
tests/                       # reply, reaction, receipt, invite, and hint tests
spec/matrix-mcp-v1-v2.yml    # tasks add the reply note, three tools, and hints
.specify/memory/constitution.md  # tasks add 008 and bump to 2.5.0
src/AGENTS.md                # tasks record the 32-tool surface
AGENTS.md                    # feature index
```

**Structure Decision**: One crate. The reply path stays inside `send_message`. The three tools stay on `MatrixMcpServer`. Hints are attributes on the existing `#[tool]` methods. No new module is required unless a later task finds the server file too large to extend safely.

## Complexity Tracking

| Decision | Why Needed | Simpler Alternative Rejected Because |
|----------|------------|-------------------------------------|
| Public receipt plus fully-read marker | The spec requires a visible read and a watermark, and unread counts follow receipts | A private marker alone would hide the read from other members |
| Named `reject_invite` while `leave_room` still declines an invite | Operators need an obvious decline path, and the clarified leave path must keep working | Documenting leave alone leaves the decline unnamed. Breaking leave would surprise current callers |
| JSON result for `get_reactions` | Each reaction has an emoji and a sender, and two senders can share an emoji | A single text line would blur those two fields |
| Constitution amendment deferred to tasks | The roadmap list and tool count are the delivery record | Editing the constitution inside the plan hides the amendment from the task list |
