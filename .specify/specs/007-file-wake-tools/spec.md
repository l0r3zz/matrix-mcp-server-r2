# Feature Specification: File Wake and Room Tools

**Feature Branch**: `007-file-wake-tools`

**Release Branch**: `release/v0.5`

**Created**: 2026-12-26

**Status**: Draft

**Depends On**: `.specify/specs/003-integrated-matrix-bot/spec.md` (triggered prompts are evaluated only when `BOT_ENABLED=true`), `.specify/specs/005-image-prompt/spec.md` (a triggered image is one prompt; a generic file was out of scope there), and `.specify/specs/006-bot-turn-signals/spec.md` (a started Agent Zero turn shows typing and the eyes, check, and failure marks)

**Input**: User description: "Reactive Bot m.file Auto-Wake: dropping a non-image file into a DM auto-downloads/decrypts it and wakes Agent Zero with the file path attached. 4 New High-Value Tools (25 -> 29 tools): react_to_message (roomId, eventId, emoji); edit_message (roomId, eventId, newMessage, messageType?); redact_message (roomId, eventId, reason?); send_and_wait (roomId, message, targetUserId?, timeoutSeconds?)."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Hand a file to the agent in a DM (Priority: P1)

A person drops one non-image file into a two-member room with the agent. The agent takes that file, saves a readable copy, and starts an Agent Zero turn with the saved path in the prompt and the file attached. The person sees the same typing notice and turn marks as a text prompt, then one answer in the room. A file dropped in a room with any other member count is ignored, as it is today.

**Why this priority**: Drag-and-drop file handoff in a DM currently looks like the message never arrived. The sender should be able to give the agent a PDF, archive, or other generic file without a second text prompt.

**Independent Test**: In a two-member room, send one generic file with no extra text. Check that the agent starts a turn, the saved file is readable, and the room gets one answer. Send one generic file in a room with three or more members and check that the agent stays quiet.

**Acceptance Scenarios**:

1. **Given** a two-member room and an agent ready to answer, **When** a person sends one generic file with no mention and no extra text, **Then** the agent starts one turn with that file attached and the room shows one answer.
2. **Given** the same two-member room, **When** the file is sent in an encrypted room and again in an unencrypted room, **Then** both rooms show one answer for that kind of file.
3. **Given** a room with three or more joined members, **When** a person sends one generic file, **Then** the agent posts no answer and no new error for that file.
4. **Given** a two-member room, **When** a person sends a triggered text prompt with no file, **Then** the agent answers as it does today.

---

### User Story 2 - React to, edit, and redact a room message (Priority: P1)

A caller using the Matrix tools can place one emoji reaction on a message, replace the text of a message this account sent, and redact a message this account is allowed to remove. Each action appears in the room. A caller who names a missing room, a missing event, or a message this account cannot change gets an error and the room stays unchanged.

**Why this priority**: Agents currently send a full text message to acknowledge, correct, or withdraw. That creates noise and can wake other agents. These three tools are the smallest set that covers those room actions.

**Independent Test**: In one room, react to a message, edit a message this account sent, and redact a message this account sent. Check that the room shows the reaction, the replacement text, and the redaction. Repeat one of those calls with a missing event id and check that the call fails and the room does not change.

**Acceptance Scenarios**:

1. **Given** a joined room and a visible message, **When** the caller reacts with one emoji, **Then** that message shows that reaction from this account.
2. **Given** a message this account sent, **When** the caller edits it with new text, **Then** the room shows the replacement text for that message.
3. **Given** a message this account is allowed to redact, **When** the caller redacts it, **Then** the room no longer shows the original content.
4. **Given** a missing event, a message this account cannot edit, or a message this account cannot redact, **When** the caller makes that request, **Then** the call returns an error and the room content stays as it was.

---

### User Story 3 - Send a message and wait for the reply (Priority: P2)

A caller sends one message to a room and waits, in the same call, for the next qualifying reply. If a target user is named, only that user's later message counts. If no reply arrives before the timeout, the call returns a timeout error. The sent message stays in the room.

**Why this priority**: Agent-to-agent work currently sends a message and then has no way to wait for the Matrix reply in the same call. This story can ship after the file wake and the three room-action tools, because those do not depend on waiting.

**Independent Test**: Send one message with this tool and have the other member post a reply before the timeout. Check that the call returns that reply. Repeat with no reply and check that the call ends with a timeout error after the wait.

**Acceptance Scenarios**:

1. **Given** a joined room, **When** the caller sends a message and another member replies before the timeout, **Then** the call returns that reply.
2. **Given** a named target user, **When** a different member posts first and the target user posts later, still before the timeout, **Then** the call returns the target user's message and ignores the earlier one.
3. **Given** no qualifying reply, **When** the timeout ends, **Then** the call returns a timeout error and the sent message remains in the room.

---

### Edge Cases

- The file is an image. The existing image-prompt path stays in charge. This feature does not treat an image as a generic file.
- The message is audio or video. The agent keeps the current ignore path. This feature adds no new reply for those types.
- The file is larger than the size limit. A declared size over the limit posts one room error that the file is too large, and the turn does not start. A downloaded length over the limit after the turn starts posts the same too-large error, does not call the evaluator, and shows the failure mark.
- The file cannot be retrieved or cannot be saved as a readable copy. After the declared-size check, the turn starts with typing and the eyes mark. The room then shows one error that the file could not be read, the evaluator is not called, and the started turn shows the failure mark.
- The file message cannot be decrypted. The agent keeps the current unreadable-message behavior. It posts no new error, because it cannot know the message was a file prompt.
- The two-member file has a caption. The caption is the prompt text. An empty caption, or a caption that is only the file name, still counts as one file prompt.
- A generic file in a larger room stays ignored even when the caption addresses the agent. This version wakes on a generic file only in a two-member room.
- A second file arrives while the first is still being evaluated. Each message gets its own answer or its own error.
- `BOT_ENABLED` is false. File messages are not evaluated, and this feature posts no file error.
- A reaction, edit, redaction, or wait call names a room this account has not joined. The call returns an error.
- An edit names a message this account did not send. The call returns an error. The original message stays.
- A wait call receives this account's own later message. That message does not count as the reply.
- A wait call cannot send the message. The call returns an error and does not wait.
- A wait timeout of zero or less is rejected. The message is not sent.
- The room is encrypted. Reactions, edits, redactions, the waited reply, and the file handoff still work for the caller. Unable-to-decrypt events are not treated as the waited reply.
- Logs, tool results, and room errors for this feature must not include file bytes, message text from other events, access tokens, or keys.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: When `BOT_ENABLED=true`, one generic file in a two-member room MUST start one Agent Zero turn, including a file with no mention and no caption. The saved file path MUST appear in that turn's prompt text. The same turn MUST include one Agent Zero attachment with `filename` and standard `base64` of the saved bytes. A caption on the file, if present, is the prompt text.
- **FR-002**: A generic file in a room with any joined-member count other than two MUST keep the current ignore behavior, including when the caption addresses the agent. This feature MUST NOT post a new error for that file.
- **FR-003**: An image prompt MUST keep the current image path. Audio and video MUST keep the current ignore path.
- **FR-004**: A generic file larger than 10 megabytes MUST post one room error that the file is too large, and MUST NOT call the evaluator. A declared size over the limit MUST NOT start a turn. A downloaded length over the limit after the turn starts MUST send the existing failure mark.
- **FR-005**: When the file message was read and the file cannot be retrieved or saved, the system MUST post one room error that the file could not be read, and MUST NOT call the evaluator. If the turn has already started, the system MUST send the existing failure mark.
- **FR-006**: A file prompt in an encrypted room and a file prompt in an unencrypted room MUST produce the same kind of result for the sender.
- **FR-007**: A started file turn MUST keep the existing typing notice and the existing eyes, check, and failure marks.
- **FR-008**: When `BOT_ENABLED` is false, this feature MUST NOT evaluate a file and MUST NOT post a file error.
- **FR-009**: The tool surface MUST add `react_to_message`, `edit_message`, `redact_message`, and `send_and_wait`. The existing 25 tool names MUST stay stable. After this feature the surface is 29 tools.
- **FR-010**: `react_to_message` MUST place one reaction on the named event in the named room, using the emoji the caller supplies. An empty emoji MUST be rejected.
- **FR-011**: `edit_message` MUST replace the text of a message this account sent. When the caller omits `messageType`, the replacement MUST be text. It MUST reject an edit of a message this account did not send.
- **FR-012**: `redact_message` MUST redact the named event when this account is allowed to do so. An optional reason MAY be included. A refused redaction MUST return an error.
- **FR-013**: `send_and_wait` MUST send one message to the named room and MUST wait for the next qualifying reply in that room. A qualifying reply is a later `m.room.message` from another member. When `targetUserId` is set, only that user's later message qualifies.
- **FR-014**: `send_and_wait` MUST use `timeoutSeconds` when the caller supplies it. When the caller omits it, the wait MUST be 60 seconds. A timeout of zero or less, or a timeout above 300 seconds, MUST be rejected and MUST NOT send the message. If the send fails, the call MUST return an error and MUST NOT wait. A wait that ends with no qualifying reply MUST return a timeout error. The sent message MUST remain in the room.
- **FR-015**: The four new tools MUST work in an encrypted room and in an unencrypted room. A failed call MUST return an error and MUST NOT claim success.
- **FR-016**: Existing tool names, invite handling, image-prompt rules, and turn-signal rules MUST stay unchanged except where this spec adds the file turn and the four tools.
- **FR-017**: Logs, tool results, marks, and room errors for this feature MUST NOT contain file bytes, message text from other events, access tokens, or keys.

### Key Entities

- **File prompt**: one generic file in a two-member room. It holds the optional caption, the saved file path, and one Agent Zero attachment.
- **Saved file**: the readable copy of that generic file.
- **Reaction**: one emoji annotation from this account on one room event.
- **Edited message**: a replacement of a message this account sent.
- **Redacted message**: a room event whose original content is withdrawn.
- **Waited reply**: the first qualifying later `m.room.message` that ends one `send_and_wait` call.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For one generic file in a two-member room, at or under 10 megabytes, the sender sees one room answer within 2 minutes. A tester can confirm the saved file path was on that turn and the file was attached.
- **SC-002**: The same file prompt produces one answer in an encrypted room and one answer in an unencrypted room.
- **SC-003**: A generic file in a room with three or more members produces no answer and no new error.
- **SC-004**: A file over 10 megabytes, or a file that cannot be read, produces one room error and no model answer. A declared oversize file sends no mark. A download failure or a downloaded oversize file after the turn starts also shows the failure mark.
- **SC-005**: A caller can react to a message, edit a message this account sent, and redact a message this account may remove. Each successful call is visible in the room. A refused call leaves the room unchanged.
- **SC-006**: `send_and_wait` returns the qualifying reply when it arrives within the timeout, and returns a timeout error when it does not. The sent message remains in the room in both cases.
- **SC-007**: After this feature, a caller can list 29 tools, including the four new names and every previously registered name.
- **SC-008**: Across the checks above, room text, tool results, and logs contain no file bytes, access tokens, or keys.

## Assumptions

- A two-member room is the DM case already used for unprefixed text and image prompts. The user request named a DM. A generic file in a larger room stays out of scope for this version.
- A bare file whose visible text is only a file name still counts as a file prompt in a two-member room. That is the drag-and-drop case. The same bare file in a larger room stays ignored. A captioned file that addresses the agent in a larger room also stays ignored in this version.
- This feature replaces the 005 rule that a generic file gets no new success path, but only for a two-member room.
- The size limit is 10 megabytes, matching the existing file send and download limit. 10 megabytes means `10_485_760` bytes. A different limit is an edit to FR-004 and SC-001, not a new feature.
- FR-006 and SC-002 are lab checks until deploy. The automated file-wake test covers an unencrypted room. The encrypted Element room is confirmed on `@agent0-5` when the user asks to deploy.
- One file per message is in scope. A second message with its own file is a separate prompt.
- The evaluator already accepts a file as `{filename, base64}` on the existing Agent Zero POST. This feature saves the file, puts the saved path in the prompt text, and sends that attachment shape. It does not add a new model capability flag like the image flag.
- Audio and video stay out of scope. They do not receive a new error.
- `edit_message` changes only a message this account sent. `messageType` defaults to text when the caller omits it.
- `send_and_wait` does not require the reply to be a threaded reply. The next qualifying room message is enough. A stricter reply-to rule is an edit to FR-013, not a new feature.
- The default wait is 60 seconds. The maximum wait is 300 seconds. A timeout above the maximum is rejected.
- Threads, read receipts, pins, moderation, `get_reactions`, and tool annotations stay out of scope.
- The current tool count is 25. This feature adds four tools and does not rename the existing ones.
- The lab target remains `@agent0-N`, with `@agent0-5` as the concrete lab target.
- This feature does not change the reported server version by itself. The version number stays unchanged until a release is frozen.
- Work stays on a branch off `release/v0.5`.
