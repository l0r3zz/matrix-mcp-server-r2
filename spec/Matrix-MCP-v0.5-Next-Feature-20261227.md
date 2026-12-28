# Next v0.5 feature on 008 -- 2026-12-27

Date: 2026-12-27

The user asked what other feature should go into v0.5 via `008-reply-read-tools`.
Threads wait for v0.6.

## Recommendation

Add an unread-slice read path.
`mark_read` can advance the watermark.
`get_notification_counts` still reports counts only.
A digest or catch-up agent can see that a room has unread messages and cannot fetch that unread slice in one call.

Keep the tool surface small.
Either extend `get_notification_counts` with the unread events for one room, or add `get_unread_messages`.
The call stays read-only.
It does not mark the room read.
`mark_read` stays the write that advances the watermark.

## Why this one

008 already closed reply, reaction read, mark-read, and invite decline.
The remaining read hole in that same conversation loop is the unread slice.
Pinned event ids on `get_room_info` are smaller and can wait.
Invite reconciler `via` is a reliability fix from the file-wake lab.
Threads stay in v0.6.

## If v0.5 should close now

No further feature is required.
The remaining ship work is merge, docs, YAML, deploy of richer `get_room_info`, and the next tag.
