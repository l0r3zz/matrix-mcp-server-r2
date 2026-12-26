# Contract: Bot Turn Signals

**Date**: 2026-12-25
**Spec**: `.specify/specs/006-bot-turn-signals/spec.md`

This is the behavior of `src/bot/` for typing and reaction marks on a triggered Agent Zero turn. It is not an MCP tool. `spec/matrix-mcp-v1-v2.yml` does not change.

## Config

| Variable | Rule |
|----------|------|
| `BOT_ENABLED` | Unchanged. When it is not `true`, this contract does not run. No typing notice and no mark are posted. |

## Start

A turn starts only for `Decision::Dispatch` and for `Decision::ImagePrompt` after the pre-download refusals.

| Signal | Rule |
|--------|------|
| Typing | Existing notice. `typing: true` with a 60000 ms timeout. |
| Eyes mark | One `m.reaction` on the triggering event with key `👀`. |

These decisions send no mark and start no new typing notice: `FastReply`, `NoTrigger`, `DropSelf`, `DropDuplicate`, `DropStale`, `DropNotText`, `UnableToDecrypt`, and an image refusal before download.

## Finish

Typing is set false when the turn ends, including when the answer send fails.

| Outcome | Mark | Room text |
|---------|------|-----------|
| Model answer posted | `✅` on the triggering event | The existing model reply |
| Text turn that started and posted no model answer | `❌` on the triggering event, even if `👀` was not sent | No new room error |
| Image turn that started and posted no model answer | `❌` on the triggering event, even if `👀` was not sent | The existing 005 error, unchanged |
| Image refusal before the turn starts | none | The existing 005 error, unchanged |

The eyes mark stays. A failed reaction send or typing update does not cancel the room text.

## Reaction event

```json
{
  "m.relates_to": {
    "rel_type": "m.annotation",
    "event_id": "<triggering event id>",
    "key": "👀"
  }
}
```

The same shape is used for `✅` and `❌`. The event is sent with the shared room client. In an encrypted room it is encrypted the same way a room message is. The reaction contains no message text, token, or key.

## Redelivery

A second delivery of the same triggering event in the same process does not send a second `👀`, `✅`, or `❌` for that event.
