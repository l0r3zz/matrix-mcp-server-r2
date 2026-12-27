# Research: File Wake and Room Tools

**Feature**: `007-file-wake-tools` | **Date**: 2026-12-26

## R1. Where an Element file is dropped today

**Decision**: Teach the existing message handler to keep an `m.file` event. Do not add a second handler.

**Rationale**: `register_message_handler` in `src/bot/mod.rs` keeps `m.text` and `m.image` and sets every other type to `msgtype: None`. `trigger::classify` then returns `DropNotText`. The unit test `a_file_video_or_audio_message_stays_dropped` records that path. The encrypted path in `owned_from_raw` already copies the decrypted `msgtype`, so an encrypted `m.file` also dies in `classify`. One parse change covers both rooms. `m.audio` and `m.video` stay dropped.

**Alternatives considered**: A new event handler beside the text handler. It would race the existing handler on the same event and could answer twice.

## R2. When a file wakes the agent

**Decision**: An `m.file` event is a file prompt only when the room has exactly two joined members. In that room the file wakes the agent even when the body is empty, is only the file name, or has no mention. In a room with any other joined-member count the event stays `DropNotText`, including when the caption addresses the agent.

**Rationale**: FR-001 and FR-002. The current two-member rule already treats unprefixed text and images as prompts. A drag-and-drop file in a DM is the case the spec names. `prompt_body` currently returns `None` for an empty body, so a file prompt cannot reuse that empty-body rejection.

**Alternatives considered**: Waking on a captioned file in a larger room. The spec keeps that out of this version.

## R3. Size limit

**Decision**: 10 megabytes means `10_485_760` bytes, the same cap `send_file` and `download_file` already use. A declared `info.size` above that refuses before download. A downloaded length above that refuses after download. The image cap stays `10_000_000` bytes.

**Rationale**: The spec says the file limit matches the existing file send and download limit. The user left that 10 MB limit unchanged. Continuwuity on every agent is `CONTINUWUITY_MAX_REQUEST_SIZE=20000000`, so a 10 MB file still fits the homeserver.

**Alternatives considered**: Reusing the image cap of `10_000_000`. That would make the file path disagree with `download_file`. Raising the cap to 50 MB. The user left 10 MB in place, and the live homeserver cap is 20 MB.

## R4. Download, decrypt, and save

**Decision**: Download with the shared client's `media().get_media_content(&MediaRequestParameters { source, format: MediaFormat::File }, false)`. `source` is `FileMessageEventContent::source()`. Save the bytes under the existing download directory: `MATRIX_DOWNLOAD_DIR`, or `/a0/usr/workdir/downloads` when that variable is unset. The saved name is unique per event, using a safe form of the event id plus the original extension when one is present.

**Rationale**: matrix-sdk 0.19 decrypts an encrypted file inside `get_media_content`. Plain and encrypted sources use the same call, which is FR-006. The shared client owns the crypto store (Principle IV). `download_file` already writes to that directory, and Agent Zero in the same container can read it. A unique name stops two prompts from overwriting one path.

**Alternatives considered**: A manual `GET` of the `mxc://` URL plus a local decrypt. That is custom cryptography and violates Principle IV. Saving only in memory. The spec requires a saved file path.

## R5. How the saved file reaches Agent Zero

**Decision**: After the file is saved, start one existing Agent Zero turn. Put the saved path in the prompt text. Also send one `attachments` entry with `filename` and standard `base64` of the same bytes, the shape `api_message` already accepts. Do not add a model-capability flag.

**Rationale**: FR-001 requires the saved path on the turn. The local Agent Zero `api/api_message.py` accepts attachments only as `{filename, base64}`. It skips any other attachment object. It then writes the bytes to `/a0/usr/uploads` and passes those paths to the model. A path in the prompt alone would not attach the file. The base64 entry is what makes Agent Zero attach the file. The saved path is what a tester can confirm on disk. An empty caption still produces a non-empty `message` because of the existing `message_body` framing plus the path line. `MODEL_ACCEPTS_IMAGES` stays the image switch only.

**Alternatives considered**: Path in the prompt only. Agent Zero would not attach the file. Base64 only, with no saved path. That would miss FR-001 and SC-001. A new Agent Zero API that accepts a path. The spec says the fleet evaluator does not need a change.

## R6. File refusals and turn signals

**Decision**: Run the file checks in this order. Stop at the first failure. Post one plain-text room message. Do not call `agent_zero::ask`.

1. Room is not a two-member room. Stay silent.
2. Declared size greater than `10_485_760`. Post `The file is too large. The prompt was not evaluated.`
3. Start the turn: typing true and `👀`.
4. Download or save fails, the bytes are empty, or the downloaded length is greater than `10_485_760`. Post the matching too-large or unreadable error. Then `❌`.
5. On a posted model answer, `✅`. On a started turn with no posted answer, `❌`.

**Rationale**: FR-004, FR-005, and FR-007. Image refusals before download get no mark. A file size refusal before download follows that same rule. A download failure after the turn starts follows the 006 failure-mark rule. Room texts follow the 005 wording, with `file` in place of `image`.

**Alternatives considered**: Starting the turn before the size check. That would mark a file the agent never evaluates. Silent drop of an oversized DM file. The spec requires one room error.

## R7. Reaction, edit, and redact

**Decision**: Add three MCP tools on the shared client.

- `react_to_message` sends one `m.reaction` with `ReactionEventContent::new(Annotation::new(event_id, emoji))` through `Room::send`. An empty emoji is rejected.
- `edit_message` builds the replacement with `Room::make_edit_event` and `EditedContent::RoomMessage`, then sends it with `Room::send`. `messageType` defaults to `text` and accepts the same `text`, `html`, and `emote` values as `send_message`. `make_edit_event` already refuses a message this account did not send.
- `redact_message` calls `Room::redact(&event_id, reason, None)`. A homeserver refusal becomes a tool error.

**Rationale**: These are the matrix-sdk 0.19 APIs already on the shared room. No new crate. Encrypted rooms use the same send path as `send_message`. The 006 lab already showed that `m.reaction` is sent as a plaintext reaction event; the tool uses that same SDK path.

**Alternatives considered**: `room.send_raw`. That bypasses typed content. Editing by sending a second full message. The spec asks for an in-place replacement.

## R8. `send_and_wait`

**Decision**: Register one process-wide observer on the shared client at startup, including when `BOT_ENABLED` is false. The observer publishes plain `m.room.message` events to an in-process broadcast. When the `e2ee` feature is on, it also decrypts `m.room.encrypted` events with the shared client and publishes the decrypted `m.room.message` the same way. An event that cannot be decrypted is not published. The observer runs when `BOT_ENABLED` is false and the bot handlers are not registered. `send_and_wait` subscribes first, then sends the message with the same path as `send_message`, then waits for the first later message in that room from another member. When `targetUserId` is set, only that sender qualifies. The wait does not require `m.in_reply_to`. Own messages, reactions, typing, and unable-to-decrypt events do not qualify. Default wait is 60 seconds. A timeout of 0 or less, or above 300, is rejected before send.

**Rationale**: FR-013 and FR-014. The MCP tools must work when the bot is off, so the wait cannot depend on `src/bot/` handlers. Background sync already runs for the shared client. Subscribing before send closes the race where a fast reply arrives before the wait starts. Polling `room.messages` would also work, but it adds delay the caller does not need.

**Alternatives considered**: Requiring a threaded reply. The spec says the next qualifying room message is enough. Starting a second sync loop. That would violate the single-client rule.

## R9. Tool contract and constitution

**Decision**: The four new names are `react_to_message`, `edit_message`, `redact_message`, and `send_and_wait`. JSON inputs stay camelCase. The existing 25 names stay unchanged. Tasks update `spec/matrix-mcp-v1-v2.yml`, the tool-count test from 25 to 29, `src/AGENTS.md`, and the constitution. Principle IX needs a `007-file-wake-tools` roadmap line, and the recorded tool surface needs to move from the stale `21 + 2` text to 29 tools. That amendment belongs to tasks, as it did for 005 and 006. `Cargo.toml` `version` stays `0.5.0` until a release freeze.

**Rationale**: Principle I keeps existing names stable. Principle X requires the YAML to stay consistent with a tool-contract change. The constitution currently records an older count than the live 25-tool binary.

**Alternatives considered**: Editing the constitution inside this plan. The 006 plan left that amendment to tasks so the task list owns it.

## R10. What stays unchanged

**Decision**: Image prompts keep the 005 path. Audio and video stay dropped. Invite handling stays. Turn-signal keys stay `👀`, `✅`, and `❌`. `get_reactions`, threads, receipts, pins, and moderation stay out of scope. The lab target is `@agent0-5`. Logs for this feature carry `room_id` and `event_id` only.

**Rationale**: FR-003, FR-016, and FR-017.

**Alternatives considered**: Treating a PDF sent as `m.image` as a file. Element sends a generic file as `m.file`. An image stays on the image path.
