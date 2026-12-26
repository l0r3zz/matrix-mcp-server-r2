# Quickstart: Bot Turn Signals

**Feature**: `006-bot-turn-signals` | **Date**: 2026-12-25
**Lab target**: `@agent0-5`
**Release branch**: `release/v0.5`
**Contract**: `contracts/bot-turn-signals.md`

Do not deploy this until the user asks. Do not bump `Cargo.toml`. Do not use `@agent0-2` for this feature.

## Automated checks

From the repo root, both builds:

```bash
cargo test
cargo test --features e2ee
```

The tests that belong to this feature:

- Wiremock: one triggered text prompt sends typing true, one `m.reaction` with key `👀` on that event, the model reply, typing false, and one `m.reaction` with key `✅`. The eyes reaction is not redacted.
- Wiremock: a failed evaluator call on a text prompt sends typing false and one `❌`, and no `✅`. No new room error is posted.
- Wiremock: a fast command still posts its reply and sends no `m.reaction`.
- Wiremock: an untriggered message sends no typing notice and no `m.reaction`.
- Wiremock: a triggered image that the model answers gets the same `👀` and `✅` path. An image refused before download posts the existing error and sends no mark.
- Wiremock: a triggered image that passes the pre-download refusals and sets typing true sends one `👀` on that event before the model answers.
- Wiremock: a second delivery of the same triggering event does not send a second `👀` or a second completion mark.
- Wiremock: two triggered text prompts in flight each get their own `👀` and their own `✅` on their own `event_id`.
- Wiremock: in a two-member room, an unprefixed text prompt from `@other:example.com` sends typing true and one `👀` on that event.
- Wiremock: if the `👀` send fails and the evaluator then fails, typing is set false, one `❌` is sent, and no `✅` is sent.
- When `BOT_ENABLED` is not `true`, `bot::attach` is not called, `/health` reports `botEnabled: false`, and this feature sends no typing notice and no mark.
- The logged lines do not contain the test token or the prompt text.

Encrypted-room reactions are not required in the wiremock test. The lab checks below cover an encrypted Element room on a binary built with `--features e2ee`.

## Lab checks

Prerequisite: `BOT_ENABLED=true`, the bot handlers registered, and `/health` healthy. The evaluator is the Agent Zero already on that agent. No fleet image change.

1. From Element, send one text prompt that addresses `@agent0-5`. Before the answer arrives, the room shows the agent typing and the message shows `👀`. The typing notice and `👀` appear within 10 seconds. After the answer, typing stops and the same message shows `✅`. `👀` is still present.
2. Repeat step 1 in an unencrypted room and in an encrypted room. Each room shows the same marks.
3. Send a message that does not address the agent. No typing notice and no mark appear.
4. In a two-member room, send an unprefixed text prompt. The marks match step 1.
5. Send a fast command such as a prefixed `ping`. The fast reply appears. No mark appears.
6. Send one triggered image with `MODEL_ACCEPTS_IMAGES=true`. The marks match step 1.
7. Leave `MODEL_ACCEPTS_IMAGES` unset and send one triggered image. The existing capability error appears. No mark appears.
8. Stop the evaluator and send one triggered text prompt. Typing stops. The message shows `❌` and no `✅`. `👀` is present when the `👀` send succeeded. Start the evaluator before any later step.

Stop after a failed step. Do not upgrade any other agent.
