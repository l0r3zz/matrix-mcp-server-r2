# Unread-slice read path -- requirements

Date: 2026-12-27

This file records what an unread-slice read path needs on `008-reply-read-tools`.
The user asked what is required to implement it.
No code was changed for this note.

## Current gap

`get_notification_counts` reports unread counts.
`get_room_messages` returns recent messages and ignores the read marker.
`mark_read` writes `m.fully_read` and a public read receipt.
No tool returns the messages after that marker.

## Recommended shape

Add `get_unread_messages`.
Keep `get_notification_counts` as the count tool.
Keep `mark_read` as the write that advances the watermark.
The new call is read-only and safe to repeat.
It does not send a receipt.

Inputs:

- `roomId` required
- `limit` optional, default 20

The watermark is this account's `m.fully_read` marker, the same marker `mark_read` writes.
The slice is later room messages after that marker.
This account's own messages stay out of the slice.
Unable-to-decrypt events stay in the slice with the existing decrypt marker.
The result reuses the `get_room_messages` line format, including `[event_id: $...]`.

## SDK reads already available

- `Room::account_data_static::<FullyReadEventContent>()` reads the marker. `mark_read` already uses this.
- `Room::messages()` paginates and decrypts. `get_room_messages` already uses this.
- `parse_message_events` already formats plaintext, decrypted, and unable-to-decrypt events.

The homeserver `/messages` `from` value is a pagination token, not an event id.
The practical path is to page backward from the latest event until the marker event id appears, then keep the later messages.

## Decisions to lock in the spec

1. New tool `get_unread_messages`, or extend `get_notification_counts`. A new tool keeps the count tool unchanged and makes the surface 33 tools.
2. No marker: return the latest messages up to `limit`, or return an empty slice. Latest messages are the useful default for a room this account has never marked.
3. Own messages: exclude them, matching unread-count practice.
4. Marker event missing from history: page back to a bound, then return what was found and say the marker was not reached.
5. Threads stay out. Use the unthreaded fully-read marker only.

## Implementation work

Constitution X requires Spec Kit: specify, clarify, plan, tasks, analyze, implement.

Code and contract:

- `src/mcp/server.rs` tool, input struct, and annotations
- `spec/matrix-mcp-v1-v2.yml`
- `tests/mcp_get_unread_messages.rs` with a mocked marker, later messages, own messages, empty slice, missing room, and encrypted decrypt
- `tests/server_tool_list_tests.rs` if the tool count changes
- `.specify/memory/constitution.md` if the surface becomes 33 tools
- `src/AGENTS.md`, root `AGENTS.md`, and `README.md`

Lab:

- `@agent0-5` in one unencrypted room and one encrypted room
- Confirm the slice, then `mark_read`, then an empty or shorter slice
- Do not start `run_bot`. Restart only `run_mcp` if a new binary is deployed.

## Out of scope

- Marking read as a side effect
- Listing other members' receipts
- Thread unread slices
- Changing `get_room_messages`
