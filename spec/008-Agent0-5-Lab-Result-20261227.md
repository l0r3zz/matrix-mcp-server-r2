# 008 lab result -- Agent0-5

Date: 2026-12-27

This file records the `@agent0-5` canary for feature 008.
The checks come from `.specify/specs/008-reply-read-tools/quickstart.md`.
The user asked to canary `@agent0-5` and run the tests.
Every lab check passed.
No git tag was created.
No repo was pushed.
`Cargo.toml` stays at `0.5.0`.
No other agent was upgraded.

## Setup

The lab target is `@agent0-5:agent0-5-mhs.cybertribe.com`.
The hub sender is `@admin:v-site.net`.
The unencrypted reply and reaction checks used Fleet HQ Clean, `!gahcrWFWAUJQPPkuQy:v-site.net`.
The encrypted reply check used `!xl0MUITCBIqpS0L1ax10lKIkxF2CvTc_j_pb5PMK6qE`.
The earlier two-member rooms now list only `@agent0-5`.
The binary was built in `rust:1.99-bookworm` with `--features e2ee`.
`matrix-mcp-server-r2 --version` printed `0.5.0`.
Its SHA256 is `ca713eeb5ae5f5cc343d75e7447796ba1439718e1818f28866e6b20f3e396289`.
The previous binary is `matrix-mcp-server-r2.bak-pre-008`.
That backup hash is `e56675f27b7d73b6c5cf18b13ef4b7357f63eda2816dd1c0ced60689f73d237c`.
`bak-pre-007` was left in place.
`/health` stayed `healthy`, `version` `0.5.0`, `e2ee` true, `crossSigned` true, and `botEnabled` true.
The device id stayed `XgtvALA4RK`.
`run_bot` stayed stopped.
The container was not restarted.
Only `run_mcp` was stopped and started for the binary swap.
Agents 1, 2, 3, 4, and 6 still run SHA256 `e56675f27b7d73b6c5cf18b13ef4b7357f63eda2816dd1c0ced60689f73d237c`.

Invite checks used a temporary untrusted hub user so the pending invites stayed pending.
That user was deactivated after the run.

## Checks

| Check | Result |
|---|---|
| 1. Reply and plain send | Pass. Reply `$uLqUYywnl8tcTub0wNQFcZL0Os5kfL52FdkCdskDdl0` carried `m.in_reply_to` for `$uLE2oJgJO47mAan6z_MAeNUtzneF5PQcyWOB3D2YHF0`. Plain send `$qgFgWh3iOLaQLbS6N_QumAD7N6okECUB8dWPELQ3kvg` had no reply relation. |
| 2. Repeat reply in unencrypted and encrypted rooms | Pass. Unencrypted reply `$58xtlZePheWsTVMhWA433lS9fg2t4ClYVhZzzkQCdl4` targeted `$QQDL7wzg26szDlbEtBver2BBC9nv88WHjPu7ZNxgOwU`. Encrypted reply `$jE__u2zxb8mv2L91vZGzs9dXy_sMDLmLd-XoHZEbyBQ` targeted `$5lkDuVpDc3A3eJljxdHxmBb4pZdulk1a1Q5wJew9Fzk`. The encrypted timeline decrypted and quoted the target body. |
| 3. React, then `get_reactions` | Pass. A message with no reactions returned an empty list. After `👍`, `get_reactions` returned that emoji and `@agent0-5:agent0-5-mhs.cybertribe.com` on `$EMeQhXmnXgg3V4rDlpJZGx3TC4WnIaIE0vaTMORiV8g`. |
| 4. Unread count and `mark_read` | Pass. Unread in Fleet HQ Clean went from 1 to 0 after `mark_read` through `$r8ir8JBUdqh8i81y3h4MnCJ-5U7fyyIstXzoy2To_xg`. The agent homeserver showed the public `m.read` receipt on that event. |
| 5. `reject_invite` and `leave_room` on invites | Pass. `reject_invite` declined `!m6sAY--SYO_dHkEpDy-thW5zbnViferWCovWRS9YhGs` and left membership `leave`. `leave_room` declined `!KdGPUVFZjFk12q2iJIv5FPsuecKNbDSVsDNvMPC71rA`. `reject_invite` declined encrypted invite `!yydOcvIKijIKolyXNXSQXMXD79kR4Vsb8Cz54UURhgQ`. None of those rooms appeared in `list_joined_rooms`. |
| 6. Tool list and hints | Pass. The router listed 32 names. `get_reactions` was read-only. `mark_read` was safe to repeat. `send_message` was not safe to repeat. `reject_invite` was destructive. |

## Findings

FR-016 and SC-007 ask for the same kind of result in an unencrypted room and in an encrypted room. The reply path passed in Fleet HQ Clean and in the encrypted room. The encrypted reply was checked on the agent's decrypted timeline.

The unread count drop passed. The agent's Continuwuity homeserver stored the public read receipt. `@admin:v-site.net` `/sync` did not show that receipt. Other fleet agents also did not see it. Synapse `receipts_linearized` for Fleet HQ Clean listed only local `v-site.net` readers. Receipt federation from this Continuwuity homeserver to the hub did not appear in this run.

The two-member rooms from the 007 lab now have one joined member. They were still usable for the encrypted reply check.

## Still true after the run

`@agent0-5` is healthy on the 008 binary.
`run_bot` is still stopped.
The device id is still `XgtvALA4RK`.
No tag was created. No repo was pushed.
The other five agents still run the 007 binary.
