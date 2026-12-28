# Unread slice lab result -- Agent0-5

Date: 2026-12-27

This file records the `@agent0-5` canary for the unread slice on `get_notification_counts`.
The user asked for no new tool, latest messages when there is no read marker, implementation on `008-reply-read-tools`, and a canary on `@agent0-5`.
The tool surface stays at 32 names.
`Cargo.toml` stays at `0.5.0`.
Every lab check passed.
No git tag was created.
No repo was pushed.
No other agent was upgraded.

## Setup

The lab target is `@agent0-5:agent0-5-mhs.cybertribe.com`.
The peer sender is `@agent0-4:agent0-4-mhs.cybertribe.com`.
The binary was built in `rust:1.99-bookworm` with `--features e2ee`.
`matrix-mcp-server-r2 --version` printed `0.5.0`.
Its SHA256 is `e1f2d5101555de6607191f0b640bff1ef37096bcf64bba7a6058be6ffdd3f4f8`.
The previous binary is `matrix-mcp-server-r2.bak-pre-unread-slice`.
That backup hash is `ca713eeb5ae5f5cc343d75e7447796ba1439718e1818f28866e6b20f3e396289`.
`/health` stayed `healthy`, `version` `0.5.0`, `e2ee` true, `crossSigned` true, and `botEnabled` true.
The device id stayed `XgtvALA4RK`.
Only `run_mcp` was stopped and started for the binary swap.
The container was not restarted.
Supervisor started `run_bot` after `run_mcp` came back. `run_bot` was stopped again. It stayed stopped for the lab.
Agents 1, 2, 3, 4, and 6 still run SHA256 `ca713eeb5ae5f5cc343d75e7447796ba1439718e1818f28866e6b20f3e396289`.

## Behavior under test

A `get_notification_counts` call with no `roomFilter` still returns counts only.
A call with `roomFilter` still returns the unread count.
It also returns the messages after this account's `m.fully_read` marker.
If there is no marker, it returns the latest messages up to `limit` (default 20).
This account's own messages stay out of the slice.
The call does not mark the room read.

## Checks

| Check | Result |
|---|---|
| Tool list | Pass. The router listed 32 names, including `get_notification_counts`. |
| No `roomFilter` | Pass. The result had counts only. It had no `Read marker:` line and no `Unread messages:` line. |
| Unencrypted room, no marker | Pass. Room `!k4NewxBjepRowkFpi6jUCIXZ809Mqfqq_l0GH8IelUc` returned `Read marker: none` and `plain-payload-b3598d8b` from `@agent0-4`. Unread was 1. The agent's own later message stayed out of the slice. |
| Unencrypted `mark_read` | Pass. After `mark_read` through `$R48iMs3G1BFmMjstAKIkF4MqhdHovGjXdriF8bGJGZI`, the slice returned that marker and `Unread messages: none`. Unread went from 1 to 0. |
| Encrypted room, no marker | Pass. Room `!EqiDRc4sMb2jlqazUv8aG0XapnQgsS5N0kh5jzVtEZA` returned `Read marker: none` and decrypted `cipher-payload-b3598d8b` from `@agent0-4`. |
| Encrypted `mark_read` | Pass. After `mark_read` through `$aqMpd6q_IIy6N-ELFfaxiXh0Fe6jEMpXy6_n1o_7W7I`, the slice returned that marker and `Unread messages: none`. |

## Findings

The unencrypted room reported unread 1 before `mark_read`. The encrypted room reported unread 0 while the decrypted payload was still in the slice. The no-marker path still returned the latest other-member message, which is the locked default for a room this account has never marked.

`BOT_ENABLED=true` inside `run_mcp` still posted a two-member reply in the lab rooms. Those replies are this account's own messages, so they stayed out of the unread slice. `run_bot` stayed stopped.

## Still true after the run

`@agent0-5` is healthy on the unread-slice binary.
`run_bot` is still stopped.
The device id is still `XgtvALA4RK`.
No tag was created. No repo was pushed.
The other five agents still run the previous 008 binary.
