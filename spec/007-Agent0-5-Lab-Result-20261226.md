# 007 lab result -- Agent0-5

Date: 2026-12-26

This file records the `@agent0-5` canary for feature 007.
The checks come from `.specify/specs/007-file-wake-tools/quickstart.md`.
The user asked to deploy only to `@agent0-5` and run the tests.
Every lab check passed.
No git tag was created.
No repo was pushed.
`Cargo.toml` stays at `0.5.0`.
No other agent was upgraded.

## Setup

The lab target is `@agent0-5:agent0-5-mhs.cybertribe.com`.
The sender is `@admin:v-site.net`.
The unencrypted two-member room is `!LYoSk_aI7y0WoRGMUC524jf3fbgm6nlYgG-_JTgKYww`.
The encrypted two-member room is `!xl0MUITCBIqpS0L1ax10lKIkxF2CvTc_j_pb5PMK6qE`.
The larger unencrypted room is Fleet HQ Clean, `!gahcrWFWAUJQPPkuQy:v-site.net`.
The binary was built in `rust:1.99-bookworm` with `--features e2ee`.
`matrix-mcp-server-r2 --version` printed `0.5.0`.
Its SHA256 is `e56675f27b7d73b6c5cf18b13ef4b7357f63eda2816dd1c0ced60689f73d237c`.
The previous binary is `matrix-mcp-server-r2.bak-pre-007`.
That backup hash is `cb56b67cd7c65232137d3658547d3d86319a0c3af17ebd53cb76007a570dc6d2`.
`/health` stayed `healthy`, `version` `0.5.0`, `e2ee` true, `crossSigned` true, and `botEnabled` true.
The device id stayed `XgtvALA4RK`.
`run_bot` stayed stopped.
The container was not restarted.
Only `run_mcp` was stopped and started for the binary swap.
Agents 1, 2, 3, 4, and 6 still run SHA256 `cb56b67cd7c65232137d3658547d3d86319a0c3af17ebd53cb76007a570dc6d2`.

`@agent0-5` had no two-member room before this lab.
The lab created the two rooms above and joined `@admin:v-site.net` to each.

## Checks

| Check | Result |
|---|---|
| 1. Two-member unencrypted file | Pass. The file `$W7aAzpeUqD_pw9rai10rXGMSa5vslz61w-xLJg3Hy5A` got one answer `$urZb-cdp5BYpmSesmA5NS3xvSI23Fu4hz7VQ0YqABb0` in 28.5 s. Marks were `👀` and `✅`. The saved file `/a0/usr/workdir/downloads/W7aAzpeUqD_pw9rai10rXGMSa5vslz61w-xLJg3Hy5A.txt` is 18 bytes and readable. |
| 2. Same file prompt in an encrypted room | Pass. The file `$LeAtUq0nuR2MVbDv-J2ycMBjmj-i0_jJgOvfxi3vH6Y` got one encrypted answer `$RoE39LNd65Ry8igyvO4gRDKHbUI0Dt01vZaP76v-UHA` in 24.9 s. Marks were `👀` and `✅`. The saved file `/a0/usr/workdir/downloads/LeAtUq0nuR2MVbDv-J2ycMBjmj-i0_jJgOvfxi3vH6Y.txt` is 24 bytes and readable. |
| 3. Larger-room file stays quiet | Pass. The file `$hwv-s3Cmdk-MnGfy7b9XPim6QytNoBtkP5B6oTYtjm8` in Fleet HQ Clean produced no agent reply. |
| 4. Text prompt | Pass. The text prompt `$myJm2fT7KC0tE9jk4KBTzezGhdPJNsUv_C1tOpEm53o` got one answer `$LMmZu1e8xSZFm0M5IKXd9OjnIZ8jiQNm2KDkRaLB-50`. |
| 5. File larger than 10 MB | Pass. The file `$C1U8zHZM-Vm0BVcdgKWtz7STzyQlYG35_fZlOgfbDtk` got `The file is too large. The prompt was not evaluated.` and no mark. |
| 6. React, edit, and redact | Pass. `react_to_message` and `edit_message` succeeded on `$GP87_7-sy6WlZ2mUsSYHTGPpEMFb7wYh28XbKIK3kyI`. An edit of another sender's message returned an error. `redact_message` withdrew the named event. |
| 7. `send_and_wait` | Pass. The call returned the admin reply `007 lab wait reply`. A later call with no reply returned a timeout error. The sent timeout message stayed in the room. |
| 8. Tool list | Pass. The router listed 29 names, including the four new tools. |

## Findings

FR-006 and SC-002 ask for the same kind of result in an unencrypted room and in an encrypted room. Both two-member rooms produced one answer, a saved file, and the 006 marks. The encrypted-room answer was `m.room.encrypted`.

The lab sender posted the encrypted-room file through the Client-Server API. That inbound event was plaintext `m.room.message` with `msgtype` `m.file`. The lab did not send a Megolm-encrypted `m.file`. Encrypted media download of a generic file remains unexercised in this run.

SC-001's 2-minute bound passed on both file turns.

## Still true after the run

`@agent0-5` is healthy on the 007 binary.
`run_bot` is still stopped.
The device id is still `XgtvALA4RK`.
No tag was created. No repo was pushed.
The other five agents still run the published v0.5.0 binary.
