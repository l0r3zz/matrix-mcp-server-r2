# Data Model: Reply, Read, and Invite Tools

**Feature**: `008-reply-read-tools` | **Date**: 2026-12-27

No new durable state file. Read markers and visible reads live on the homeserver. Invite membership stays in the existing Matrix room state.

## Reply

One `send_message` that names an earlier event in the same room.

| Field | Rule |
|-------|------|
| `roomId` | A joined room. |
| `message` | The reply text. |
| `messageType` | `text`, `html`, or `emote`. Default `text`. |
| `replyToEventId` | Optional. Empty is rejected. When set, the target must exist in that room. An unable-to-decrypt target is an error and sends no message. A redacted target that the room still knows is sent if the homeserver accepts it. |
| `relation` | `m.in_reply_to` on the sent event. Omitted `replyToEventId` sends a plain message. |

A reply is unthreaded. This feature does not start or continue a thread.

## ReactionList

The reactions already on one named event.

| Field | Rule |
|-------|------|
| `roomId` | A joined room. |
| `eventId` | The target event. Must be readable. |
| `reactions` | Zero or more entries. Empty when the event has none. |
| `emoji` | The annotation key. |
| `sender` | The Matrix user id that placed that reaction. |

Two senders of the same emoji are two entries. The list does not include a reaction event id. A reaction that cannot be decrypted is omitted. The call still succeeds. The result does not invent a sender or emoji.

## ReadMarker

This account's watermark in one room, plus the visible read other members can see.

| Field | Rule |
|-------|------|
| `roomId` | A joined room. |
| `eventId` | The event the caller marks through. Must exist in that room. An unable-to-decrypt target is an error. |
| `fullyRead` | Private watermark. Moves forward only. |
| `publicRead` | Visible receipt other members can see. Moves with the watermark. |
| `unreadCount` | Later `get_notification_counts` for that room no longer treats messages up to that event as unread. |

A call that names an older event succeeds and leaves both the watermark and the visible read where they were. When the named event and the current marker have the same `origin_server_ts` and different event ids, the call succeeds and the marker stays where it was.

## PendingInvite

A room invitation this account has not joined or declined.

| Field | Rule |
|-------|------|
| `roomId` | An invited room. |
| `membership` | Invited before decline. Not joined after a successful decline. |

`reject_invite` declines only an invited room. A joined room is an error on that tool. `leave_room` on an invited room still declines it.

## ToolHint

The classification a client sees on one registered tool.

| Field | Rule |
|-------|------|
| `name` | The existing or new tool name. |
| `readOnlyHint` | True on read tools. |
| `destructiveHint` | True on `redact_message`, `leave_room`, and `reject_invite`. |
| `idempotentHint` | True when a repeated identical call is safe. |

Every registered tool carries these three hints. Hints do not change the Matrix result.

## Unchanged records

- `send_and_wait` still treats the next qualifying later room message as the reply.
- Image prompts, file wake, invite listing, and turn marks stay as they are.
