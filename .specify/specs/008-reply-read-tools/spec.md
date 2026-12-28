# Feature Specification: Reply, Read, and Invite Tools

**Feature Branch**: `008-reply-read-tools`

**Release Branch**: `release/v0.5`

**Created**: 2026-12-27

**Status**: Draft

**Depends On**: `.specify/specs/004-invite-reconciliation/spec.md` (`list_invitations` lists pending invites and does not join or decline), `.specify/specs/007-file-wake-tools/spec.md` (`react_to_message` places one reaction; the tool surface is 29 names)

**Input**: User description: "High attractiveness, small scope. 1. Make replyToEventId actually reply. The parameter is already on send_message. The event is sent as a plain message. Wiring m.in_reply_to is a correctness fix and a visible conversation feature. 2. Add get_reactions. react_to_message without a read path leaves an agent unable to see acknowledgements already on a message. 3. Add mark_read. Digest and catch-up agents can count unread messages and cannot advance a watermark. 4. Add MCP tool annotations. Read tools, write tools, and redact_message / leave_room should carry the standard hints. This helps Cursor, Claude, and other MCP clients classify calls. It does not change Matrix behavior. 5. Name invite rejection. Either document that leave_room clears an invite, or add reject_invite. Operators currently have list_invitations and join_room and no obvious decline path."

## Clarifications

### Session 2026-12-27

- Q: Should declining a pending invite be a new named tool, or should we only document that leaving the room already declines it? → A: Add `reject_invite`. A caller names the invited room and declines it. The invite leaves the pending list. The account does not join.
- Q: After a successful mark-read call, should other people in the room be able to see that this account has read up to that event? → A: Yes. Other members can see that this account has read up to that event. This account's unread count for messages up to that event also drops.
- Q: Besides marking tools as read-only or destructive, should the tool list also say whether repeating the same call is safe? → A: Yes. Every tool also says whether a repeated identical call is safe. Read tools and `mark_read` are safe to repeat. `send_message` is not.
- Q: If a caller uses leave-room on a pending invite instead of reject-invite, should that still decline the invite? → A: Yes. Leave-room on a pending invite still declines it. Reject-invite is the named path. Leave-room on a joined room still leaves that room.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Reply to a named message (Priority: P1)

A caller sends a message and names the earlier event it answers. The room shows that new message as a reply to the named event. A caller who omits the earlier event still sends a plain message, as today. A caller who names a missing room or a missing event gets an error, and no new message appears.

**Why this priority**: `send_message` already accepts `replyToEventId` and reports it, but the room still shows a plain message. Agents and people cannot see the reply relation the caller asked for.

**Independent Test**: In one room, send one message with `replyToEventId` set to an earlier event. Check that the room shows the new message as a reply to that event. Send one message with no reply target and check that it still appears as a plain message.

**Acceptance Scenarios**:

1. **Given** a joined room and a visible earlier message, **When** the caller sends a message that names that earlier event, **Then** the room shows the new message as a reply to that event.
2. **Given** a joined room, **When** the caller sends a message with no reply target, **Then** the room shows a plain message, as it does today.
3. **Given** a missing room or a missing earlier event, **When** the caller sends a message that names that event, **Then** the call returns an error and the room gains no new message.
4. **Given** an encrypted room and an unencrypted room, **When** the caller sends a reply in each room, **Then** both rooms show the reply relation for that kind of room.

---

### User Story 2 - Read the reactions on a message (Priority: P1)

A caller names one room event and receives the reactions already on that event. Each reaction shows the emoji and the sender. An event with no reactions returns an empty list. A missing room or a missing event returns an error.

**Why this priority**: `react_to_message` can place a reaction. Without a read path, an agent cannot see acknowledgements already on a message.

**Independent Test**: Place one reaction on a message, then ask for the reactions on that message. Check that the list includes that emoji and sender. Ask for reactions on a message with none and check that the list is empty.

**Acceptance Scenarios**:

1. **Given** a message that already has one reaction, **When** the caller asks for the reactions on that event, **Then** the result lists that emoji and the sender.
2. **Given** a message with no reactions, **When** the caller asks for the reactions on that event, **Then** the result is an empty list.
3. **Given** a missing room or a missing event, **When** the caller asks for reactions, **Then** the call returns an error.
4. **Given** an encrypted room, **When** the caller asks for reactions on a readable event, **Then** the result lists the reactions the same way as in an unencrypted room.

---

### User Story 3 - Mark a room as read (Priority: P1)

A caller names a room and an event in that room. The account's read marker moves to that event. Other members of the room can see that this account has read up to that event. A later unread count for that room no longer treats messages up to that event as unread. A missing room or a missing event returns an error, and the marker stays where it was.

**Why this priority**: Digest and catch-up agents can count unread messages. They cannot advance a watermark, so the same messages stay unread after the work is done.

**Independent Test**: Note the unread count for a room that has unread messages. Mark read through a named event. Check that a later unread count for that room has dropped for messages up to that event, and that another member can see that this account has read up to that event.

**Acceptance Scenarios**:

1. **Given** a joined room with unread messages, **When** the caller marks read through a named event, **Then** a later unread count for that room no longer includes messages up to that event.
2. **Given** a joined room, **When** the caller marks read through a named event, **Then** another member of that room can see that this account has read up to that event.
3. **Given** a missing room or a missing event, **When** the caller marks read, **Then** the call returns an error and the read marker stays where it was.
4. **Given** an encrypted room, **When** the caller marks read through a named event, **Then** the marker advances, and another member can see the read, the same way as in an unencrypted room.

---

### User Story 4 - Decline a pending invite (Priority: P2)

An operator or agent names a pending invite and declines it. The invite leaves the pending list. The account does not join that room. A room that is already joined is not declined by this path. A missing invite returns an error.

**Why this priority**: Operators can list invites and join rooms. They have no named decline path. This story can ship after the reply, reaction, and read-marker work.

**Independent Test**: With one pending invite, decline that invite. Check that it is gone from the pending list and that the account is not joined to that room.

**Acceptance Scenarios**:

1. **Given** a pending invite, **When** the caller declines that invite, **Then** the invite leaves the pending list and the account is not joined to that room.
2. **Given** a room this account has already joined, **When** the caller tries to decline it as an invite, **Then** the call returns an error and the membership stays joined.
3. **Given** a room with no pending invite, **When** the caller tries to decline it, **Then** the call returns an error.

---

### User Story 5 - Classify tools as read, write, destructive, or safe to repeat (Priority: P2)

An MCP client lists the tools and can tell which calls only read, which calls change room state, which calls are destructive, and which calls are safe to repeat. The Matrix behavior of each tool stays the same. `redact_message`, `leave_room`, and `reject_invite` are marked destructive. Read tools such as `get_room_messages` and `get_reactions` are marked read-only and safe to repeat. `mark_read` is safe to repeat. `send_message` is not safe to repeat.

**Why this priority**: Cursor, Claude, and other MCP clients use these hints to classify calls. This story does not change what a Matrix room does.

**Independent Test**: List the tools. Check that a known read tool carries the read-only hint and the safe-to-repeat hint, that `redact_message` and `leave_room` carry the destructive hint, that `mark_read` is safe to repeat, and that `send_message` is not marked read-only and is not safe to repeat.

**Acceptance Scenarios**:

1. **Given** the tool list, **When** a client inspects `get_room_messages` and `get_reactions`, **Then** both carry the read-only hint and the safe-to-repeat hint.
2. **Given** the tool list, **When** a client inspects `redact_message`, `leave_room`, and `reject_invite`, **Then** each carries the destructive hint.
3. **Given** the tool list, **When** a client inspects `send_message` and `mark_read`, **Then** neither is marked read-only, `mark_read` is safe to repeat, and `send_message` is not safe to repeat.
4. **Given** a successful annotated call, **When** the room is inspected, **Then** the Matrix result is the same as it would be without the hints.

---

### Edge Cases

- `replyToEventId` names an event in a different room. The call returns an error and sends no message.
- `replyToEventId` names a redacted event that the room still knows. The reply is sent if the homeserver accepts it. If the homeserver refuses, the call returns an error and sends no message.
- `send_message` is called with an empty `replyToEventId`. The call returns an error and sends no message.
- `replyToEventId` names an event that cannot be decrypted. The call returns an error and sends no message.
- `get_reactions` is asked for an event that cannot be decrypted. The call returns an error and does not invent reactions.
- A reaction on a readable event cannot be decrypted. `get_reactions` omits that reaction. The call still succeeds. The result does not invent a sender or emoji.
- `mark_read` names an event that cannot be decrypted. The call returns an error. The marker stays where it was.
- Two senders used the same emoji. The reaction list shows both senders.
- `mark_read` names an event older than the current marker. The call succeeds. The marker does not move backward. Other members do not see the visible read move backward.
- `mark_read` names an event with the same `origin_server_ts` as the current marker and a different event id. The call succeeds. The marker stays where it was. Other members do not see the visible read move.
- `mark_read` is called twice for the same event. The second call succeeds. The marker stays on that event. Other members still see that this account has read up to that event.
- `reject_invite` names a room this account has left. The call returns an error.
- `leave_room` on a pending invite still declines that invite. The invite leaves the pending list. The account does not join.
- `leave_room` on a joined room still leaves that room. This feature does not change that path.
- `list_invitations` still lists pending invites and still does not join or decline.
- Existing tool names stay unchanged. This feature adds names. It does not rename the current 29.
- The room is encrypted. Replies, reaction reads, read markers, and invite decline still work for the caller when the room or invite is readable.
- Logs and tool results for this feature must not include access tokens, keys, or message text from other events.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `send_message` MUST keep accepting optional `replyToEventId`. When that value names an earlier event in the same room, the sent message MUST appear in the room as a reply to that event.
- **FR-002**: When `replyToEventId` is omitted, `send_message` MUST keep sending a plain message, as it does today.
- **FR-003**: When `replyToEventId` is empty, names a missing event, names an event that is not in the named room, or names an event that cannot be decrypted, `send_message` MUST return an error and MUST NOT send a message. When `replyToEventId` names a redacted event that the room still knows, `send_message` MUST send the reply if the homeserver accepts it, and MUST return an error and MUST NOT send a message if the homeserver refuses.
- **FR-004**: The tool surface MUST add `get_reactions`. The caller MUST supply `roomId` and `eventId`. The result MUST list each reaction on that event, including the emoji and the sender. An event with no reactions MUST return an empty list. A reaction that cannot be decrypted MUST be omitted. The call MUST still succeed. The result MUST NOT invent a sender or emoji.
- **FR-005**: `get_reactions` MUST return an error when the room or event is missing, or when the event cannot be read.
- **FR-006**: The tool surface MUST add `mark_read`. The caller MUST supply `roomId` and `eventId`. A successful call MUST move this account's read marker for that room to that event. Other members of that room MUST be able to see that this account has read up to that event.
- **FR-007**: After a successful `mark_read`, a later unread count for that room MUST NOT treat messages up to that event as unread.
- **FR-008**: `mark_read` MUST return an error when the room or event is missing, or when the event cannot be decrypted. The marker MUST stay where it was. Other members MUST NOT see a new visible read for that failed call.
- **FR-009**: `mark_read` MUST NOT move the read marker backward. A call that names an older event MUST succeed and MUST leave the marker where it was. Other members MUST NOT see the visible read move backward. When the named event and the current marker have the same `origin_server_ts` and different event ids, the call MUST succeed and MUST leave the marker where it was.
- **FR-010**: The tool surface MUST add `reject_invite`. The caller MUST supply `roomId`. A successful call MUST decline a pending invite for that room. The account MUST NOT join that room. The invite MUST leave the pending list.
- **FR-011**: `reject_invite` MUST return an error when there is no pending invite for that room, including when the account has already joined. Membership MUST stay unchanged.
- **FR-012**: `list_invitations` MUST keep listing pending invites and MUST keep not joining or declining. `join_room` MUST keep joining. `leave_room` MUST keep leaving a joined room. `leave_room` on a pending invite MUST still decline that invite. The named decline path for this feature is `reject_invite`.
- **FR-013**: Every registered tool MUST carry MCP hints that classify the call. Read tools MUST carry the read-only hint and MUST be marked safe to repeat. `redact_message`, `leave_room`, and `reject_invite` MUST carry the destructive hint. Write tools that are not destructive MUST NOT carry the read-only hint. `mark_read` MUST be marked safe to repeat. `send_message` MUST NOT be marked safe to repeat. Every other registered tool MUST also say whether a repeated identical call is safe.
- **FR-014**: Tool hints MUST NOT change Matrix behavior. A call that succeeded before this feature MUST still produce the same room result after the hints are added.
- **FR-015**: The existing 29 tool names MUST stay stable. After this feature the surface is 32 tools: the previous 29 plus `get_reactions`, `mark_read`, and `reject_invite`.
- **FR-016**: The new tools and the reply path MUST work in an encrypted room and in an unencrypted room. A failed call MUST return an error and MUST NOT claim success.
- **FR-017**: Existing tool names, invite listing, image-prompt rules, file-wake rules, and turn-signal rules MUST stay unchanged except where this spec adds the reply relation, the three tools, and the hints.
- **FR-018**: Logs and tool results for this feature MUST NOT contain access tokens, keys, or message text from other events.

### Key Entities

- **Reply**: one sent message that names an earlier event in the same room.
- **Reaction list**: the reactions already on one named event, each with an emoji and a sender.
- **Read marker**: this account's watermark in one room, advanced by `mark_read`. A successful mark-read also makes a visible read that other members of the room can see.
- **Pending invite**: a room invitation this account has not joined or declined.
- **Tool hint**: the read-only, destructive, or safe-to-repeat classification a client sees on one tool.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A caller who names an earlier event on `send_message` sees that new message as a reply in the room. A caller who omits the earlier event still sees a plain message.
- **SC-002**: After one reaction is placed on a message, a caller can read that reaction, including the emoji and the sender, in one request.
- **SC-003**: After `mark_read` through a named event, a later unread count for that room no longer includes messages up to that event, and another member of that room can see that this account has read up to that event.
- **SC-004**: After `reject_invite` on a pending invite, that invite is gone from the pending list and the account is not joined to that room. `leave_room` on a pending invite still declines that invite.
- **SC-005**: A client listing tools can tell read-only tools from destructive tools, and can tell whether repeating a call is safe. `get_reactions` is read-only and safe to repeat. `mark_read` is safe to repeat. `send_message` is not safe to repeat. `redact_message`, `leave_room`, and `reject_invite` are destructive.
- **SC-006**: After this feature, a caller can list 32 tools, including the three new names and every previously registered name.
- **SC-007**: The same reply, reaction read, read marker, and invite decline produce the same kind of result in an encrypted room and in an unencrypted room.
- **SC-008**: Across the checks above, tool results and logs contain no access tokens, keys, or message text from other events.

## Assumptions

- The request named `replyToEventId` on `send_message`. This feature does not add a reply target to `send_file` or `send_direct_message`.
- A reply is the Matrix reply relation on the sent message. This feature does not add threads, `read_thread`, or `threadRootId`.
- `send_and_wait` keeps the 007 wait rule. The next qualifying later room message from another member is enough. This feature does not require that waited message to name the sent event as a reply.
- `get_reactions` reads one named event. It does not scan a whole room.
- `mark_read` advances the watermark and makes a visible read that other members of the room can see. This feature does not add `get_unread_messages`, a separate unread-slice tool, or a tool that lists other members' reads. `get_notification_counts` stays the unread-count tool.
- Invite rejection is a named tool, `reject_invite`. Documenting `leave_room` alone is not the named decline path. A caller names the invited room, the invite leaves the pending list, and the account does not join. `leave_room` on a pending invite still declines that invite.
- `reject_invite` works with `BOT_ENABLED` false or true. It does not require the invite reconciler.
- Read-only tools include the current read tools, including `list_invitations`, `get_notification_counts`, `get_encryption_status`, `download_file`, and the new `get_reactions`. Write tools include `send_message`, `send_file`, `send_direct_message`, `send_and_wait`, `react_to_message`, `edit_message`, `mark_read`, `join_room`, `create_room`, `invite_user`, `set_room_name`, `set_room_topic`, and `bootstrap_e2ee`. Destructive tools are `redact_message`, `leave_room`, and `reject_invite`.
- `edit_message` is a write, not a destructive hint, because it replaces text this account sent and does not withdraw the event.
- Safe to repeat: every read-only tool, plus `mark_read`, `join_room`, `set_room_name`, `set_room_topic`, `edit_message`, and `bootstrap_e2ee`. Not safe to repeat: `send_message`, `send_file`, `send_direct_message`, `send_and_wait`, `create_room`, `invite_user`, `react_to_message`, `redact_message`, `leave_room`, and `reject_invite`.
- Threads, pins, moderation, Spaces, E2EE search, and audio or video wake stay out of scope.
- The current tool count is 29. This feature adds three tools and does not rename the existing ones.
- The lab target remains `@agent0-N`, with `@agent0-5` as the concrete lab target.
- This feature does not change the reported server version by itself. The version number stays unchanged until a release is frozen.
- Work stays on a branch off `release/v0.5`.
- `Cargo.toml` stays at `0.5.0`.
