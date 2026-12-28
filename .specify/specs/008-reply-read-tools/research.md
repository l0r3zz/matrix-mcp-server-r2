# Research: Reply, Read, and Invite Tools

**Feature**: `008-reply-read-tools` | **Date**: 2026-12-27

## R1. Make `replyToEventId` a real reply

**Decision**: Keep the existing `replyToEventId` input on `send_message`. When it is omitted, send a plain message as today. When it is present, reject an empty value, fetch the named event with `Room::event`, refuse a missing event, an event that is not in that room, or an event that cannot be decrypted, then build the reply with `Room::make_reply_event` and `EnforceThread::Unthreaded`. Send that content with `Room::send`. A redacted target that the room still knows is sent if the homeserver accepts it. If the homeserver refuses, return an error and send no message. Do not add threads.

**Rationale**: FR-001, FR-002, and FR-003. `send_message` already accepts `replyToEventId` and prints it, then sends `RoomMessageEventContent` with no relation. `make_reply_event` fetches the target, refuses a state event, and attaches `m.in_reply_to`. `EnforceThread::Unthreaded` keeps this feature off the thread path the spec leaves out. The same encrypted-room checks as today's `send_message` stay in front of the send.

**Alternatives considered**: Setting `m.in_reply_to` by hand on the content. That skips the SDK reply helper and the target fetch. Adding `threadRootId`. The spec leaves threads out.

## R2. Read reactions on one event

**Decision**: Add `get_reactions`. The caller supplies `roomId` and `eventId`. Fetch the named event with `Room::event`. A missing room, a missing event, or an unable-to-decrypt target returns an error. Then call `Room::relations` with `IncludeRelations::RelationsOfTypeAndEventType(RelationType::Annotation, TimelineEventType::Reaction)` and follow `prev_batch_token` until the list ends. Each kept reaction contributes the emoji key and the sender. Two senders of the same emoji both appear. An event with no reactions returns an empty list. The tool result is one JSON text item, the same shape family as `list_invitations`.

**Rationale**: FR-004 and FR-005. The relations API is the homeserver list of annotations on one event. The default relations page size is 10, so one page is not enough. `Room::relations` already decrypts relation events through the shared client. A reaction that cannot be decrypted is omitted. The tool does not invent a sender or emoji.

**Alternatives considered**: Scanning `get_room_messages` for `m.reaction`. That can miss older reactions and mixes message reads with reaction reads. Returning plain text lines. JSON keeps emoji and sender as separate fields.

## R3. Mark a room as read

**Decision**: Add `mark_read`. The caller supplies `roomId` and `eventId`. Fetch the named event. A missing room, a missing event, or an event that cannot be decrypted returns an error and sends no receipt. Read the current `m.fully_read` marker from room account data. If the named event is older than that marker by `origin_server_ts`, succeed and send nothing. If the named event and the current marker have the same `origin_server_ts` and different event ids, succeed and send nothing. If the named event is the current marker, succeed. Otherwise call `Room::send_multiple_receipts` with both `fully_read_marker` and `public_read_receipt` set to that event. Do not send a private receipt. The unread-count drop is a later `get_notification_counts` check in the lab.

**Rationale**: FR-006 through FR-009, and the clarification that other members can see the read. `Receipts::public_read_receipt` is the visible receipt and the path that resets unread notification counts. `fully_read_marker` is this account's private watermark. Sending both matches ordinary Matrix clients and the earlier roadmap. `get_notification_counts` still reads `unread_notification_counts()`. After a public receipt and the next sync, that count drops for messages up to the named event.

**Alternatives considered**: A private receipt only. Other members could not see the read, which the clarification rejected. A public receipt with no fully-read marker. The spec still names a read marker. Moving the marker backward. FR-009 forbids that.

## R4. Decline a pending invite

**Decision**: Add `reject_invite`. The caller supplies `roomId`. Resolve the room with `Client::get_room`. If the room is missing, or `Room::state()` is not invited, return an error and leave membership unchanged. If the room is invited, call `Room::leave()`. That is the same leave call `leave_room` already uses. `leave_room` stays unchanged: on a pending invite it still declines, and on a joined room it still leaves. `list_invitations` still lists and still does not join or decline.

**Rationale**: FR-010, FR-011, and FR-012. `Client::get_room` returns invited rooms from the state store. `Room::leave` documents that invited and joined rooms can be left. The named tool exists so an operator does not have to discover that leave path. Keeping `leave_room` as it is preserves the clarified compatibility path.

**Alternatives considered**: Making `leave_room` refuse a pending invite. The clarification kept that path. Documenting `leave_room` with no new tool. The first clarification chose `reject_invite`.

## R5. MCP tool hints

**Decision**: Put `annotations(...)` on every registered `#[tool]`. Use the rmcp 1.2 macro fields `read_only_hint`, `destructive_hint`, and `idempotent_hint`. Do not bump rmcp. Read-only tools set `read_only_hint = true` and `idempotent_hint = true`. Destructive tools set `destructive_hint = true` and `idempotent_hint = false`. Other writes set `read_only_hint = false` and `destructive_hint = false`. `mark_read` is idempotent. `send_message` is not. The remaining tools follow the spec assumption lists. Hints do not change Matrix calls.

**Rationale**: FR-013 and FR-014. The 2026-12-16 note said rmcp 1.4 was required. The locked crate is rmcp 1.2, and `rmcp-macros` 1.2 already accepts `annotations(read_only_hint = ..., destructive_hint = ..., idempotent_hint = ...)`. A stack bump is not needed and would violate the constitution lock.

**Alternatives considered**: Annotating only the new tools. The spec requires every registered tool. Setting hints in a post-pass after registration. The macro already writes the annotations onto the tool.

## R6. Tool contract and constitution

**Decision**: The three new names are `get_reactions`, `mark_read`, and `reject_invite`. JSON inputs stay camelCase. The existing 29 names stay unchanged. After this feature the surface is 32 tools. Tasks update `spec/matrix-mcp-v1-v2.yml`, the tool-count test from 29 to 32, `src/AGENTS.md`, and the constitution. Principle IX needs a `008-reply-read-tools` roadmap line, and the recorded tool surface needs to move from 29 to 32. That amendment belongs to tasks, as it did for 007. `Cargo.toml` `version` stays `0.5.0`.

**Rationale**: Principle I keeps existing names stable. Principle X requires the YAML to stay consistent with a tool-contract change.

**Alternatives considered**: Editing the constitution inside this plan. The 007 plan left that amendment to tasks so the task list owns it.

## R7. What stays unchanged

**Decision**: `send_file` and `send_direct_message` gain no reply target. `send_and_wait` keeps the 007 wait rule and does not require `m.in_reply_to`. Threads, pins, moderation, Spaces, search, and audio or video wake stay out of scope. Image-prompt, file-wake, invite-reconciler, and turn-signal rules stay. The lab target is `@agent0-5`. Logs for this feature carry `room_id` and `event_id` only.

**Rationale**: FR-017 and the spec assumptions.

**Alternatives considered**: Making `send_and_wait` wait only for a reply to the sent event. The spec keeps the 007 rule.
