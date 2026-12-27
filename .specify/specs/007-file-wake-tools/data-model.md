# Data Model: File Wake and Room Tools

**Feature**: `007-file-wake-tools` | **Date**: 2026-12-26

No new durable state file. `room_contexts.json` and `processed_event_ids.json` stay as they are. Saved files are ordinary files in the download directory.

## FilePrompt

One `m.file` in a two-member room.

| Field | Rule |
|-------|------|
| `event_id` | The file event. Marks target this id. |
| `caption` | The body after the two-member rule. May be empty or the file name. |
| `source` | `FileMessageEventContent::source()`. Plain or encrypted. |
| `size` | `info.size` when present, else unknown until download. |
| `filename` | The event file name, sanitized for disk. |
| `saved_path` | Absolute path of the readable copy after a successful save. |

## SavedFile

The readable copy of one file prompt.

| Field | Rule |
|-------|------|
| `bytes` | Length 1 through `10_485_760`. Not logged. |
| `path` | Under `MATRIX_DOWNLOAD_DIR`, default `/a0/usr/workdir/downloads`. Unique per event. |
| `attachment` | One evaluator attachment: `filename` plus standard base64 of `bytes`. Not logged. |

## Decision

`trigger::classify` gains one outcome and keeps the rest.

| Outcome | When |
|---------|------|
| Existing text and image outcomes | Unchanged. |
| `FilePrompt` | `m.file` in a room with exactly two joined members, from someone other than this account. |
| `DropNotText` | `m.file` in any other room. `m.audio` and `m.video` stay here. |

A file prompt is never a fast reply.

## FileStop

A file prompt that will not be evaluated.

| Stop | Room text | Mark |
|------|-----------|------|
| Declared size over the limit | `The file is too large. The prompt was not evaluated.` | none |
| Download or save fails, or bytes are empty | `The file could not be read. The prompt was not evaluated.` | `❌` if the turn started |
| Downloaded length over the limit | `The file is too large. The prompt was not evaluated.` | `❌` if the turn started |

## Reaction

One `m.reaction` from this account.

| Field | Rule |
|-------|------|
| `roomId` | A joined room. |
| `eventId` | The target event. |
| `emoji` | Non-empty reaction key. |

## EditedMessage

A replacement of a message this account sent.

| Field | Rule |
|-------|------|
| `roomId` | A joined room. |
| `eventId` | A message this account sent. |
| `newMessage` | Replacement text. |
| `messageType` | `text`, `html`, or `emote`. Default `text`. |

## RedactedMessage

One withdrawn event.

| Field | Rule |
|-------|------|
| `roomId` | A joined room. |
| `eventId` | The target event. |
| `reason` | Optional. |

## WaitedReply

The first qualifying later message that ends one `send_and_wait` call.

| Field | Rule |
|-------|------|
| `roomId` | The room of the sent message. |
| `sent_event_id` | The message this call sent. |
| `targetUserId` | Optional. When set, only that sender qualifies. |
| `timeoutSeconds` | Default 60. Minimum 1. Maximum 300. |
| `reply` | Sender, event id, and body of the qualifying message. |

A qualifying reply is a later `m.room.message` from another member. Own messages, reactions, typing, and unable-to-decrypt events do not qualify.

## Unchanged records

- Image prompts keep the 005 attachment path and the `MODEL_ACCEPTS_IMAGES` switch.
- Turn marks stay the 006 keys.
- Invite handling stays.
