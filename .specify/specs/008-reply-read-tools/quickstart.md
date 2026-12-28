# Quickstart: Reply, Read, and Invite Tools

**Feature**: `008-reply-read-tools` | **Date**: 2026-12-27
**Lab target**: `@agent0-5`
**Release branch**: `release/v0.5`
**Contracts**: `contracts/reply-read-tools.md`, `contracts/invite-and-annotations.md`

Do not deploy this until the user asks. Do not bump `Cargo.toml`. Do not use `@agent0-1` for this feature.

## Automated checks

From the repo root, both builds:

```bash
cargo test
cargo test --features e2ee
```

The tests that belong to this feature:

- Wiremock: `send_message` with `replyToEventId` sends a reply relation to that event. The same call with no reply target still sends a plain message. An empty, missing, other-room, or unable-to-decrypt target returns an error and sends no message. A redacted target that the room still knows is sent if the homeserver accepts it, and returns an error if the homeserver refuses.
- Wiremock: `get_reactions` returns the emoji and sender after one reaction, returns an empty list when there are none, and returns an error for a missing room or event. A reaction that cannot be decrypted is omitted. The call still succeeds. The result does not invent a sender or emoji.
- Wiremock: `mark_read` sends a fully-read marker and a public read receipt. A later `get_notification_counts` path is covered in the lab. A missing room, missing event, or unable-to-decrypt event returns an error and sends no receipt. A second call for the same event succeeds. An older event succeeds and sends no new receipt. A same-timestamp different event id succeeds and sends no new receipt.
- Wiremock: `reject_invite` leaves an invited room and does not join it. A joined room returns an error. `leave_room` on an invited room still declines that invite. The encrypted-room success case compiles only with `--features e2ee`.
- Tool list: 32 names, including the previous 29 and the three new names.
- Tool list: `get_reactions` is read-only and safe to repeat. `mark_read` is safe to repeat and not read-only. `send_message` is not safe to repeat. `redact_message`, `leave_room`, and `reject_invite` are destructive.
- Each new tool and the reply path succeed in an unencrypted room. The encrypted-room success cases compile only with `--features e2ee`.
- The logged lines do not contain the test token, a key, or message text from other events.

## Lab checks

Prerequisite: `/health` healthy. `BOT_ENABLED` may stay false. The tools do not need the bot. No fleet image change.

1. In one room with `@agent0-5`, send one message with `replyToEventId` set to an earlier event. The room shows that new message as a reply. Send one message with no reply target. It still appears as a plain message.
2. Repeat the reply in an unencrypted room and in an encrypted room.
3. Place one reaction, then call `get_reactions` on that event. The result includes that emoji and sender. Call it on a message with no reactions. The list is empty.
4. Note the unread count from `get_notification_counts` for a room that has unread messages. Call `mark_read` through a named event. A later `get_notification_counts` no longer includes messages up to that event. Another member can see that this account has read up to that event.
5. With one pending invite, call `reject_invite`. The invite is gone from `list_invitations`, and the account is not joined. Repeat with a second invite and `leave_room`. That invite also leaves the pending list. Repeat `reject_invite` on an encrypted-room invite.
6. List tools and confirm 32 names. Confirm `get_reactions` is read-only, `mark_read` is safe to repeat, `send_message` is not safe to repeat, and `reject_invite` is destructive.

Stop after a failed step. Do not upgrade any other agent.
