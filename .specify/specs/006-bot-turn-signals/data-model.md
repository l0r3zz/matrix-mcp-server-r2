# Data Model: Bot Turn Signals

**Feature**: `006-bot-turn-signals` | **Date**: 2026-12-25

No new file. No new MCP tool. No change to `room_contexts.json` or `processed_event_ids.json`. The mark memory lives only for the life of the process.

## TurnSignal

One Agent Zero turn and the marks that belong to its triggering event.

| Field | Rule |
|-------|------|
| `event_id` | The triggering room event. Marks target this id. |
| `started` | True after the turn sets typing true. A text `Dispatch` starts here. An image prompt starts here only after the pre-download refusals have passed. |
| `answer_posted` | True only when the model answer was posted in the room. |

## Mark

One `m.reaction` sent by this process.

| Key | When |
|-----|------|
| `👀` | Once, when the turn starts. |
| `✅` | Once, when `answer_posted` is true. |
| `❌` | Once, when the turn started and `answer_posted` is false, even if `👀` was not sent. |

The eyes mark is not removed when a completion mark is added. The same key is not sent twice for the same `event_id` in one process.

## MarkMemory

In-memory set of `(event_id, key)` pairs already sent. It is not written to disk. It is not consulted for typing.

## Unchanged records

- `processed_event_ids.json` still claims a successful Agent Zero reply after the answer is posted.
- A failed text turn still leaves the event unclaimed.
- Fast replies still record the event id and send no mark.
- Image refusal text stays the 005 strings.
