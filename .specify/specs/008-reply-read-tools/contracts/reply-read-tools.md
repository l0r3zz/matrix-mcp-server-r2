# Contract: Reply and Read Tools

**Date**: 2026-12-27
**Spec**: `.specify/specs/008-reply-read-tools/spec.md`

This contract covers the `send_message` reply path and the two new read tools. Existing tool names stay unchanged. JSON inputs are camelCase. A failed call returns an error and does not claim success. The tools work in an encrypted room and in an unencrypted room. Results and logs contain no message text from other events, tokens, or keys.

## `send_message` reply

```json
{
  "roomId": "!abc:example.com",
  "message": "that matches the log",
  "messageType": "text",
  "replyToEventId": "$event"
}
```

`replyToEventId` stays optional. When it is omitted, the room shows a plain message. When it names an earlier event in the same room, the sent message appears as a reply to that event. An empty value, a missing event, an event from another room, or an event that cannot be decrypted returns an error and sends no message. A redacted event that the room still knows is sent as a reply if the homeserver accepts it. If the homeserver refuses, the call returns an error and sends no message.

## `get_reactions`

```json
{
  "roomId": "!abc:example.com",
  "eventId": "$event"
}
```

Reads the reactions already on that one event. The result is one JSON text item:

```json
{
  "roomId": "!abc:example.com",
  "eventId": "$event",
  "reactions": [
    { "emoji": "👀", "sender": "@agent0-N:example.com" }
  ]
}
```

An event with no reactions returns `"reactions": []`. A missing room, a missing event, or an event that cannot be read returns an error. Two senders of the same emoji both appear. A reaction that cannot be decrypted is omitted. The call still succeeds. The result does not invent a sender or emoji.

## `mark_read`

```json
{
  "roomId": "!abc:example.com",
  "eventId": "$event"
}
```

Moves this account's read marker to that event and makes a visible read that other members of the room can see. A later unread count for that room no longer treats messages up to that event as unread. A missing room, a missing event, or an event that cannot be decrypted returns an error. The marker and the visible read stay where they were. A call that names an older event succeeds and does not move the marker or the visible read backward. When the named event and the current marker have the same `origin_server_ts` and different event ids, the call succeeds and the marker stays where it was. A second call for the same event succeeds.

This feature does not add a tool that lists other members' reads.
