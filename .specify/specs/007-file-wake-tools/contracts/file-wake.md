# Contract: File Wake

**Date**: 2026-12-26
**Spec**: `.specify/specs/007-file-wake-tools/spec.md`

This is the behavior of `src/bot/` for one generic file in a two-member room. It is not an MCP tool. `spec/matrix-mcp-v1-v2.yml` does not change for this contract.

## Config

| Variable | Rule |
|----------|------|
| `BOT_ENABLED` | Unchanged. When it is not `true`, this contract does not run and posts no file error. |
| `MATRIX_DOWNLOAD_DIR` | Optional. Default `/a0/usr/workdir/downloads`. |
| `MODEL_ACCEPTS_IMAGES` | Unchanged. It does not gate a generic file. |

## Event

| Field | Rule |
|-------|------|
| Type | One `m.room.message` |
| `msgtype` | `m.file` |
| Room | Exactly two joined members. Any other count stays ignored, including a caption that addresses the agent. |
| Body | In a two-member room the file wakes the agent with no mention. An empty body, or a body that is only the file name, still counts. |
| Image | `m.image` stays on the 005 path. |
| Audio and video | Stay ignored. |
| Undecryptable event | Unchanged. Log only. No new room error. |

A file prompt is not a fast reply. This version is one file per message.

## Room errors

One plain-text message. The file is not sent for evaluation.

| Condition | Text |
|-----------|------|
| Declared or downloaded size greater than `10_485_760` bytes | `The file is too large. The prompt was not evaluated.` |
| The file cannot be downloaded, is empty, or cannot be saved | `The file could not be read. The prompt was not evaluated.` |
| The file was sent to the evaluator, and the call fails or returns no answer | The existing text-turn failure path. No new file error. |

The error is not the HTML model reply. It contains no file bytes, tokens, or keys.

## Saved file

The decrypted bytes are written under the download directory. The path is unique per event.

## Evaluator request

`POST` to the existing `A0_API_URL` with the existing `X-API-KEY` header.

```json
{
  "message": "<message_body with the caption and the saved path>",
  "context_id": "<context id or empty>",
  "attachments": [
    {
      "filename": "<safe file name>",
      "base64": "<standard base64>"
    }
  ]
}
```

One attachment. One POST. The path line is in `message` so the turn carries the saved path. The attachment is the existing Agent Zero file shape. A successful reply uses the current HTML send path.

## Turn signals

A file turn that starts uses the 006 typing notice and marks. A size refusal before download posts the too-large error and sends no mark. A download or save failure, or a downloaded length over the limit, after the turn starts posts the matching error and `❌`.

## Logs

A handled file logs `room_id`, `event_id`, and one of `refuse_size`, `refuse_unreadable`, `sent`, `evaluator_failed`. Nothing else from the file or the caption.
