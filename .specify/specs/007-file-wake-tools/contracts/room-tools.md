# Contract: Room Tools

**Date**: 2026-12-26
**Spec**: `.specify/specs/007-file-wake-tools/spec.md`

These four tools are added to the existing `/mcp` surface. Existing tool names stay unchanged. After this feature the surface is 29 tools. `spec/matrix-mcp-v1-v2.yml` gains these four entries during tasks.

JSON inputs are camelCase. A failed call returns an error and does not claim success. The tools work in an encrypted room and in an unencrypted room. Results and logs contain no message text from other events, tokens, or keys.

## `react_to_message`

```json
{
  "roomId": "!abc:example.com",
  "eventId": "$event",
  "emoji": "👀"
}
```

Places one reaction on that event. An empty `emoji` is rejected. A missing room or event returns an error.

## `edit_message`

```json
{
  "roomId": "!abc:example.com",
  "eventId": "$event",
  "newMessage": "corrected text",
  "messageType": "text"
}
```

`messageType` is optional and defaults to `text`. Allowed values are `text`, `html`, and `emote`. The tool edits only a message this account sent. Any other target returns an error and leaves the original message.

## `redact_message`

```json
{
  "roomId": "!abc:example.com",
  "eventId": "$event",
  "reason": "optional"
}
```

`reason` is optional. A refused redaction returns an error. A successful redaction withdraws the original content.

## `send_and_wait`

```json
{
  "roomId": "!abc:example.com",
  "message": "question",
  "targetUserId": "@agent0-N:example.com",
  "timeoutSeconds": 60
}
```

`targetUserId` and `timeoutSeconds` are optional. The default wait is 60 seconds. A timeout of 0 or less, or above 300, is rejected and the message is not sent.

The call sends one text message, then waits for the next qualifying reply in that room. A qualifying reply is a later `m.room.message` from another member. When `targetUserId` is set, only that sender qualifies. The reply does not need to be a threaded reply.

Success returns the reply sender, event id, and body. A timeout returns an error. The sent message stays in the room. If the send fails, the call returns an error and does not wait.

## Tool list

The registered names include the previous 25 and these four:

- `react_to_message`
- `edit_message`
- `redact_message`
- `send_and_wait`
