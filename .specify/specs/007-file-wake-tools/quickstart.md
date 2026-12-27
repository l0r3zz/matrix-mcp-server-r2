# Quickstart: File Wake and Room Tools

**Feature**: `007-file-wake-tools` | **Date**: 2026-12-26
**Lab target**: `@agent0-5`
**Release branch**: `release/v0.5`
**Contracts**: `contracts/file-wake.md`, `contracts/room-tools.md`

Do not deploy this until the user asks. Do not bump `Cargo.toml`. Do not use `@agent0-2` for this feature.

## Automated checks

From the repo root, both builds:

```bash
cargo test
cargo test --features e2ee
```

The tests that belong to this feature:

- Unit: an `m.file` in a room that is not two members stays dropped, including a caption that addresses the agent. An `m.file` in a two-member room is a file prompt, including an empty body. `m.audio` and `m.video` stay dropped. An `m.image` stays on the image path. Declared size above `10_485_760` bytes refuses before download.
- Wiremock: one two-member `m.file` at or under the limit downloads, saves a file, and posts one evaluator body with the saved path in `message` and one `attachments` entry. The room gets one answer. Typing and the `👀` / `✅` marks follow the 006 path. A caption on the file is the prompt text. A second file that arrives while the first is still being evaluated gets its own answer or its own error.
- Wiremock: a declared size over the limit posts `The file is too large. The prompt was not evaluated.` and does not POST to the evaluator. A downloaded length over the limit posts that same error after the turn starts and sends `❌`. A failed media GET posts `The file could not be read. The prompt was not evaluated.`
- Wiremock: a file in a three-member room posts no answer and no new error.
- Tool list: 29 names, including the previous 25 and the four new names.
- Wiremock: `react_to_message` sends one `m.reaction`. `edit_message` sends one replacement for a message this account sent and refuses a message it did not send. `redact_message` redacts the named event. Each tool succeeds in an unencrypted room. The encrypted-room success cases compile only with `--features e2ee`.
- Wiremock: `send_and_wait` returns the next qualifying reply, ignores a different sender when `targetUserId` is set, and returns a timeout error when no reply arrives. A timeout of 0 does not send. The tool succeeds in an unencrypted room. The encrypted-room success case compiles only with `--features e2ee`.
- When `BOT_ENABLED` is not `true`, a file posts no file error. The four tools still register.
- The logged lines do not contain the test token, file bytes, or the base64 payload.

Encrypted-file download is not required in the wiremock test. FR-006 and SC-002 stay lab-only until deploy. The lab checks below cover an encrypted Element room on a binary built with `--features e2ee`.

## Lab checks

Prerequisite: `/health` healthy. For file wake, `BOT_ENABLED=true` and the bot handlers registered. The evaluator is the Agent Zero already on that agent. No fleet image change. The file size limit stays 10 MB.

1. In a two-member room with `@agent0-5`, drop one small generic file with no extra text. The room shows typing and `👀`, then one answer within 2 minutes. A tester can confirm the saved file under the download directory.
2. Repeat step 1 in an unencrypted room and in an encrypted room. Each room gets one answer.
3. Drop one generic file in a room with three or more members. The agent stays quiet.
4. Send a text prompt. The answer path is unchanged.
5. Drop one generic file larger than 10 MB. The room shows `The file is too large. The prompt was not evaluated.`
6. Call `react_to_message`, `edit_message`, and `redact_message` against messages in one room. Each success is visible. A refused edit leaves the original message.
7. Call `send_and_wait` and post a reply before the timeout. The call returns that reply. Repeat with no reply and confirm the timeout error. The sent message stays in the room.
8. List tools and confirm 29 names.

Stop after a failed step. Do not upgrade any other agent.
