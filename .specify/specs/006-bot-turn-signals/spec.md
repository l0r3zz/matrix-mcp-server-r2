# Feature Specification: Bot Turn Signals

**Feature Branch**: `006-bot-turn-signals`

**Release Branch**: `release/v0.5`

**Created**: 2026-12-25

**Status**: Approved

**Depends On**: `.specify/specs/003-integrated-matrix-bot/spec.md` (triggered prompts are evaluated only when `BOT_ENABLED=true`) and `.specify/specs/005-image-prompt/spec.md` (a triggered image is one prompt)

**Input**: User description: "Bot Typing Indicator + Auto-Reaction Lifecycle: Send a typing notice and an eyes reaction when an @agent0-N message is received; clear typing and react with a check mark on reply."

## Clarifications

### Session 2026-12-25

- Q: Does this feature add the typing notice, or is that already present? → A: A triggered Agent Zero turn already shows that the agent is typing, and already clears that notice when the turn ends. This feature keeps that behavior and adds the reaction marks on the triggering message.
- Q: Which messages get the eyes mark? → A: The same messages that already start an Agent Zero turn: a triggered text prompt, including an unprefixed message in a two-member room, and a triggered image prompt that the agent begins to evaluate.
- Q: What happens when the turn ends without a model answer? → A: Typing is cleared. The eyes mark stays. A failure mark is added. The check mark is not added.
- Q: Does a fast command get these marks? → A: No. A fast command already posts its reply at once. It does not start a model turn.
- Q: Does this feature add a reaction tool for other clients? → A: No. The agent places these marks itself. A general reaction tool is out of scope.
- Q: Does the no-duplicate mark rule survive a process restart? → A: No. For now the rule holds for the life of one process. A restart may mark a retried event again if that event is handled again.
- Q: Does a started turn get a failure mark if the eyes send failed? → A: Yes. The failure mark follows a started turn that posts no model answer. It does not depend on the eyes mark being visible. The turn ends when the Agent Zero call returns, fails, or reaches its timeout.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See that a triggered prompt was received (Priority: P1)

A person addresses the agent in a Matrix room. The agent starts evaluating that prompt. The person sees that the agent is typing, and the triggering message shows an eyes mark. A message that does not address the agent gets neither signal.

**Why this priority**: A long model turn currently looks idle except for the typing notice. The eyes mark stays on the message after typing fades, so the sender can tell which prompt the agent took.

**Independent Test**: Send one triggered text prompt. Before the answer arrives, check that the room shows the agent typing and that the triggering message has one eyes mark. Send one untriggered message and check that it gets no mark and no new typing notice.

**Acceptance Scenarios**:

1. **Given** the agent is ready to answer, **When** a person sends one triggered text prompt, **Then** the room shows the agent typing and the triggering message shows one eyes mark before the answer appears.
2. **Given** the same agent, **When** a person sends a message that does not address the agent, **Then** that message gets no eyes mark and the agent does not start typing for it.
3. **Given** a two-member room, **When** a person sends an unprefixed text message that the agent already treats as a prompt, **Then** that message gets the same typing notice and eyes mark as a prefixed prompt.

---

### User Story 2 - See that the prompt was answered (Priority: P1)

The agent finishes the turn and posts its answer in the room. Typing stops. The triggering message shows a check mark. The eyes mark remains.

**Why this priority**: The sender needs a completion mark on the same message they sent, including when the answer is long or arrives after the typing notice has ended.

**Independent Test**: Send one triggered text prompt and wait for the answer. Check that typing has stopped, the answer is in the room, and the triggering message shows both the eyes mark and the check mark.

**Acceptance Scenarios**:

1. **Given** a triggered text prompt that the agent has marked with eyes, **When** the agent posts its answer, **Then** typing stops and that same message shows one check mark.
2. **Given** a triggered image prompt that the model can evaluate, **When** the agent posts its answer, **Then** the result is the same: typing stops and the triggering message shows one check mark.
3. **Given** the answer was posted, **When** the sender looks at the triggering message, **Then** the eyes mark is still present with the check mark.

---

### User Story 3 - See that the turn ended without an answer (Priority: P2)

The agent starts a turn and then cannot post a model answer. Typing stops. The triggering message gains a failure mark and does not gain a check mark. If the eyes mark was sent, it stays. The failure mark is still added if the eyes send failed. Any room error this agent already posts for that failure still appears.

**Why this priority**: A check mark on a failed turn would tell the sender the prompt was answered. The failure mark keeps the completion signal honest.

**Independent Test**: Cause one triggered text turn to end with no model answer, and one triggered image turn that already posts a room error after evaluation started. Each triggering message shows eyes and the failure mark, and no check mark. Typing is off.

**Acceptance Scenarios**:

1. **Given** a triggered text prompt that the agent has marked with eyes, **When** the model service fails or returns no answer, **Then** typing stops, the message shows one failure mark, and the message shows no check mark.
2. **Given** a triggered image prompt that the agent began to evaluate, **When** the room receives the existing error that the model did not answer, **Then** typing stops, the triggering message shows one failure mark, and the message shows no check mark.
3. **Given** a turn that ended with a failure mark, **When** the sender looks at the room, **Then** the agent has not posted a model answer for that message.

---

### Edge Cases

- The message is a fast command. The agent posts the fast reply and does not add an eyes mark, a check mark, or a failure mark.
- The image is refused before evaluation starts, and the room already receives that refusal error. The triggering message gets no eyes mark and no completion mark.
- The message cannot be decrypted. The agent keeps the current unreadable-message behavior. It adds no mark, because it cannot know the message was a prompt.
- The same event is delivered again while this process is still running. The agent does not add a second eyes mark, check mark, or failure mark for that event. After a restart, a retried event may be marked again.
- Two triggered prompts are in flight. Each triggering message gets its own eyes mark and its own completion mark. One turn does not mark the other message.
- Placing a mark or updating typing fails. The agent still posts the answer or the existing room error when it has one. The turn is not dropped because a signal failed.
- The room is encrypted, and again unencrypted. The sender sees the same marks and the same typing behavior in both rooms.
- `BOT_ENABLED` is false. This feature posts no typing notice and no mark.
- The agent must not mark its own messages.
- A mark or a typing notice must not include the message text, an access token, or a key.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: When `BOT_ENABLED=true` and a message starts an Agent Zero turn, the system MUST show that the agent is typing and MUST place one eyes mark on that triggering message.
- **FR-002**: The typing notice and the eyes mark MUST apply to a triggered text prompt and to a triggered image prompt that the agent begins to evaluate, including an unprefixed prompt in a two-member room.
- **FR-003**: A message that does not start an Agent Zero turn MUST NOT receive an eyes mark, a check mark, or a failure mark from this feature.
- **FR-004**: When the agent posts the model answer for that turn, the system MUST stop the typing notice and MUST place one check mark on the same triggering message.
- **FR-005**: The eyes mark MUST remain on the triggering message after the check mark is added.
- **FR-006**: When a started Agent Zero turn ends without a posted model answer, the system MUST stop the typing notice, MUST place one failure mark on that triggering message, and MUST NOT place a check mark. The failure mark MUST still be placed if the eyes mark was not sent.
- **FR-007**: A fast command MUST keep its current reply behavior and MUST NOT receive the eyes, check, or failure marks.
- **FR-008**: An image prompt refused before evaluation starts MUST keep its current room error and MUST NOT receive these marks.
- **FR-009**: A message that cannot be decrypted MUST keep the current unreadable-message behavior and MUST NOT receive these marks.
- **FR-010**: While this process is running, a repeated delivery of the same triggering event MUST NOT add a second eyes mark, check mark, or failure mark for that event. After a restart, a retried event MAY be marked again.
- **FR-011**: A failure to place a mark or to update typing MUST NOT prevent the agent from posting the model answer or the existing room error.
- **FR-012**: The marks and the typing notice MUST appear for the sender in an encrypted room and in an unencrypted room.
- **FR-013**: When `BOT_ENABLED` is false, this feature MUST post no typing notice and no mark.
- **FR-014**: The system MUST NOT place these marks on a message the agent itself sent.
- **FR-015**: Logs, marks, and typing notices for this feature MUST NOT contain message text, access tokens, or keys.
- **FR-016**: This feature MUST NOT add or change an MCP tool, and MUST NOT change invite handling or the text of existing room errors.

### Key Entities

- **Triggering message**: the room message that starts one Agent Zero turn.
- **Eyes mark**: one reaction on the triggering message, shown as eyes, meaning the agent took that prompt.
- **Check mark**: one reaction on the same message, shown as a check mark, meaning the model answer was posted.
- **Failure mark**: one reaction on the same message, shown as a cross mark, meaning the turn ended without a posted model answer.
- **Typing notice**: the existing room signal that the agent is typing while the turn is in progress.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: For one triggered text prompt, the sender sees the agent typing and one eyes mark on that message within 10 seconds, before the answer appears.
- **SC-002**: For that same prompt, after the answer is posted, typing is off and the triggering message shows one check mark. The eyes mark is still present.
- **SC-003**: A message that does not address the agent produces no new typing notice and no mark.
- **SC-004**: One triggered image prompt that the model answers produces the same eyes mark, stopped typing, and check mark as a text prompt.
- **SC-005**: A started triggered turn that ends with no model answer leaves typing off, shows one failure mark on the triggering message, and shows no check mark.
- **SC-006**: A fast command still receives its current reply, with no eyes mark, check mark, or failure mark.
- **SC-007**: The same triggered prompt produces the same marks in an encrypted room and in an unencrypted room.
- **SC-008**: Across the checks above, the room signals and the logs contain no message text from other events, access tokens, or keys.
- **SC-009**: While this process is running, a second delivery of the same triggering event does not add a second eyes mark or a second completion mark.

## Assumptions

- The typing notice for an Agent Zero turn already exists, including the clear at the end of the turn. This feature does not replace that notice. It adds the reaction marks and requires the existing notice to stay in place for the same turns.
- The eyes mark is the single character eyes symbol. The check mark is the single character check symbol. The failure mark is the single character cross symbol. A different symbol is an edit to this spec, not a new feature.
- The failure mark is included even though the short request named only the eyes mark and the check mark. Without it, a failed turn would keep the eyes mark and never show that the turn ended.
- Fast commands, invite handling, and messages that do not start a model turn stay out of scope.
- A general reaction tool, message edit, redaction, threads, and non-image file wake-up stay out of scope. Those are separate roadmap items.
- The agent does not remove the eyes mark when it adds the check mark or the failure mark.
- A started turn ends when the existing Agent Zero call returns, fails, or reaches its client timeout. This feature does not add a separate mark timeout.
- The no-duplicate mark rule is per process for now. Mark memory is not written to disk.
- The lab target remains `@agent0-N`, with `@agent0-5` as the concrete lab target.
- This feature does not change the reported server version by itself. The version number stays unchanged until a release is frozen.
