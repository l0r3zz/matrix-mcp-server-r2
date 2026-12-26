# Research: Bot Turn Signals

**Feature**: `006-bot-turn-signals` | **Date**: 2026-12-25

## R1. Typing is already on the Agent Zero path

**Decision**: Keep the existing typing notice. Do not add a second typing implementation. Place the eyes mark on the same turns that already call `set_typing(..., true)`.

**Rationale**: `answer_with_agent_zero` sets typing true before `agent_zero::ask` and false after the send or the failure. `answer_image_inner` does the same after the early image refusals. The 003 data model already requires typing true with a 60000 ms timeout, then typing false. The spec says this feature keeps that notice.

**Alternatives considered**: Moving typing into a new helper that also owns reactions. The current calls already match the spec. A rewrite adds risk with no sender-visible gain.

## R2. How a mark is sent

**Decision**: Send one `m.reaction` through the shared `Room::send`, using `ReactionEventContent::new(Annotation::new(event_id, key))`. The keys are `👀`, `✅`, and `❌`.

**Rationale**: `matrix-sdk` 0.19 already sends that content in its own tests with `room.send(reaction)`. The shared client encrypts the reaction in an encrypted room, which satisfies Principle IV and FR-012. No new crate is required.

**Alternatives considered**: `room.send_raw("m.reaction", ...)`. That bypasses the typed content and is easier to get wrong in an encrypted room. A new MCP reaction tool is out of scope.

## R3. When evaluation starts

**Decision**: A text `Dispatch` starts the turn when `answer_with_agent_zero` begins. An image prompt starts the turn when `answer_image_inner` has passed the refusals that happen before download and then sets typing true. Capability, count, declared size, and unreadable content that stop before that point post the existing room error and receive no mark.

**Rationale**: Those early image stops already return before `set_typing(..., true)`. FR-008 says a refusal before evaluation starts gets no mark. Download failure and a post-download size or type stop happen after typing has started, so those turns have begun and end with a failure mark if no model answer is posted.

**Alternatives considered**: Marking every `ImagePrompt` as soon as it is classified. That would mark images the agent refuses before it starts work.

## R4. Success and failure marks

**Decision**: Place `✅` only when `send_reply` posted the model answer. Otherwise, if the turn started, place `❌`, even when the `👀` send failed. Leave `👀` in place when it was sent. A text turn that produces no answer still posts no new room error. An image turn keeps its existing room error text. The turn ends when the existing Agent Zero call returns, fails, or reaches its timeout.

**Rationale**: FR-004 ties the check mark to the posted model answer. FR-006 ties the failure mark to a started turn that posted no model answer, even if the eyes send failed. A failed `send_reply` is not a posted answer. The turn ends when the existing Agent Zero call returns, fails, or reaches its timeout.

**Alternatives considered**: Treating any room message, including `The model did not answer.`, as a reply that earns `✅`. The spec says the check mark means the model answer was posted.

## R5. Duplicate marks

**Decision**: Keep an in-memory set of `(event_id, key)` pairs already sent by this process. Do not send the same key again for the same event. Do not persist that set. A process restart may send a mark again if the same event is handled again.

**Rationale**: FR-010 and SC-009 require that a second delivery of the same event does not add a second eyes mark or a second completion mark. `begin_logical_reply` already drops a second in-flight delivery. A failed text turn is not claimed, so a later sync can retry it. The in-memory set stops that retry from adding a second `👀`. The existing processed-id file stays the claim record. A new file is unnecessary for this feature.

**Alternatives considered**: Reading the room timeline for existing reactions before each send. That adds a history fetch on every turn. Persisting the mark set. The spec asks for no second mark on redelivery, not for a new durable store.

## R6. Signal failure does not drop the turn

**Decision**: A failed reaction send logs `room_id`, `event_id`, and the mark key class, then continues. Typing failure already logs and continues. The answer or the existing room error is still posted.

**Rationale**: FR-011. The mark is a signal, not the reply.

**Alternatives considered**: Aborting the turn when the eyes mark fails. The sender would lose the answer because a reaction failed.

## R7. What stays unchanged

**Decision**: No MCP tool, no YAML change, no invite change, no fast-command marks, no mark on `DropSelf`, `NoTrigger`, `DropDuplicate`, `DropStale`, `DropNotText`, or `UnableToDecrypt`. `Cargo.toml` `version` stays `0.4.1` until the `release/v0.5` freeze. The lab target is `@agent0-5`.

**Rationale**: FR-003, FR-007, FR-009, FR-013, FR-014, and FR-016. The constitution locks the tool surface. Principle IX needs a roadmap line for this feature; that amendment belongs to tasks, as it did for 005.

**Alternatives considered**: Marking fast commands. The spec excludes them because the reply is already immediate.
