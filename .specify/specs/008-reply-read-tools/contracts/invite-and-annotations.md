# Contract: Invite Decline and Tool Hints

**Date**: 2026-12-27
**Spec**: `.specify/specs/008-reply-read-tools/spec.md`

This contract covers the named invite decline and the MCP hints on every registered tool. Existing tool names stay unchanged. After this feature the surface is 32 tools. `spec/matrix-mcp-v1-v2.yml` gains the three new entries and the hint record during tasks.

## `reject_invite`

```json
{
  "roomId": "!abc:example.com"
}
```

Declines a pending invite for that room. The account does not join. The invite leaves the pending list. A room this account has already joined, a room with no pending invite, or a room this account has left returns an error. Membership stays unchanged.

`list_invitations` still lists pending invites and still does not join or decline. `join_room` still joins. `leave_room` on a joined room still leaves. `leave_room` on a pending invite still declines that invite. `reject_invite` is the named decline path.

## Tool hints

Every registered tool carries MCP hints:

| Hint | Rule |
|------|------|
| `readOnlyHint` | True on read tools, including `get_reactions`, `list_invitations`, `get_notification_counts`, `get_encryption_status`, and `download_file`. |
| `destructiveHint` | True on `redact_message`, `leave_room`, and `reject_invite`. |
| `idempotentHint` | True when a repeated identical call is safe. |

Safe to repeat: every read-only tool, plus `mark_read`, `join_room`, `set_room_name`, `set_room_topic`, `edit_message`, and `bootstrap_e2ee`.

Not safe to repeat: `send_message`, `send_file`, `send_direct_message`, `send_and_wait`, `create_room`, `invite_user`, `react_to_message`, `redact_message`, `leave_room`, and `reject_invite`.

Write tools that are not destructive are not marked read-only. Hints do not change Matrix behavior.

## Tool list

The registered names include the previous 29 and these three:

- `get_reactions`
- `mark_read`
- `reject_invite`
