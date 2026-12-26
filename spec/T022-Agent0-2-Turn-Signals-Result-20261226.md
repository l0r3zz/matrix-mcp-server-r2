# T022 lab result -- Agent0-2

Date: 2026-12-26

This file records the `@agent0-2` canary for feature 006.
The checks come from `.specify/specs/006-bot-turn-signals/quickstart.md`.
The user asked to deploy this canary to `@agent0-2` (Galadriel).
The spec, tasks, and quickstart still name `@agent0-5` as the lab target.
That exception applies to this canary only.
The mark checks passed.
No git tag was created.
No repo was pushed.
`Cargo.toml` stays at `0.4.1`.
No other agent was upgraded.

## Setup

The lab target is `@agent0-2:agent0-2-mhs.cybertribe.com`.
The sender is `@admin:v-site.net`.
The unencrypted room is Fleet HQ Clean, `!gahcrWFWAUJQPPkuQy:v-site.net`.
The encrypted room is Research Requests, `!tA6-a-sw1In0yUieNqmz0QwzXpWC7VGfvM-sP74wP5Q`.
The two-member room is the admin DM, `!oXPLgrPpxONGcJxL2Kg05-uQF-5U_TPIFySQ5A0V2zY`.
The binary was built in `rust:1.99-bookworm` with `--features e2ee`.
`matrix-mcp-server-r2 --version` printed `0.4.1`.
Its SHA256 is `bb539faec61ddc0a0ecfbda1c8de97db92dd9ef0980c27f9422baa81820b3c1d`.
The previous binary is `matrix-mcp-server-r2.bak-pre-006`.
That backup hash is `f248c2f2610e48c4b1f77da16069dc80f959c3695cc344c05897858daaacac79`.
`/health` stayed `healthy`, `version` `0.4.1`, `e2ee` true, `crossSigned` true, and `botEnabled` true.
The device id stayed `XkKM3pArkA`.
`run_bot` stayed stopped.
The container was not restarted.
Only `run_mcp` was stopped and started for the binary swap.
The agent stayed in maintenance for the lab.
`MODEL_ACCEPTS_IMAGES` was `true` except during check 7.
Agents 1, 3, 4, 5, and 6 still run SHA256 `f248c2f2610e48c4b1f77da16069dc80f959c3695cc344c05897858daaacac79`.

Typing was observed on the agent's local Continuwuity homeserver.
Synapse admin `/sync` often missed the federated typing notice, including after a turn that local sync showed as typing on, then off.
Marks federated to Synapse and were read from the relations API.

## Checks

| Check | Result |
|---|---|
| 1. Unencrypted text prompt | Pass. The prompt at 23:09:11 UTC, `$_BJLFMacE2Ad4SSxkADAUJIEKusmQ_-9I4bzs2g1aag`, shows `👀` and `✅`. Local Continuwuity showed typing on, then off. A later recovery prompt at 23:19:47 UTC showed `👀` at 4.11 s and `✅` at 7.30 s. Local typing started at 2.95 s and stopped at 6.75 s. |
| 2. Same marks in both room types | Pass. The encrypted prompt at 23:08:24 UTC, `$bNomdlqYlCld9pfy0Xg2xngtwMhhnRg6eCpB-vCzg1Y`, shows `👀` and `✅`. A later encrypted-room prompt at 23:20 UTC showed `👀` at 5.17 s and `✅` at 8.87 s. Local typing started at 3.90 s and stopped at 6.92 s. |
| 3. Untriggered message | Pass. The message at 23:13:34 UTC, `$0XtxMSlC9eYtMS-Uw62Q1eHWrbDGzUB3ZpVJSJJbXl0`, has no mark. |
| 4. Two-member unprefixed prompt | Pass. The DM prompt at 23:13:51 UTC, `$Fw_dO1lfss4muEnwoHtGOMPQZhvZb4PB4AURYplagyQ`, shows `👀` and `✅`. |
| 5. Prefixed `ping` | Pass. The fast command at 23:13:44 UTC, `$JrrSnb5LpMGjb_Y_Uo7gqSa7TGuGbUT2DPF4XNaoXjc`, got `PONG` and no mark. |
| 6. Image with `MODEL_ACCEPTS_IMAGES=true` | Pass. The image at 23:14:14 UTC, `$2b68ubSHGM-3dQCJxZ1Eg5wuToPf3vzCPnbpQZcSsrw`, shows `👀` and `✅`. The model reply length was 4. |
| 7. Image with the flag unset | Pass. The image at 23:14:59 UTC, `$Apme4XuMc9HBzNOcnlIBYUK8xpaA7sWOoacT55U9D2s`, got the capability error of length 66 and no mark. The flag was set back to `true` after this check. |
| 8. Evaluator stopped | Pass. `run_ui` was stopped. The prompt at 23:15:45 UTC, `$LlFzESBcUP_uslNcFdopXkZZ_FmQ2GlCDmX6-UPGi8w`, shows `👀` and `❌`, and no `✅`. No new model answer was posted. Local typing was empty after the turn. `run_ui` was started again. The first recovery prompt, sent while the UI was still starting, got `👀` and `❌`. After `/` returned HTTP 200, the prompt at 23:19:47 UTC got `👀` and `✅`, and the model reply length was 4. |

## Findings

FR-012 and SC-007 ask for the same marks, and for the typing notice, in both room types. Both rooms showed `👀` then `✅`, and local Continuwuity showed typing on then off in both rooms.

The contract and `research.md` say an encrypted room encrypts the reaction. `matrix-sdk` 0.19.1 documents that `Room::send` encrypts except for `m.reaction`, which is never encrypted. In Research Requests the agent reply was `m.room.encrypted`. The agent marks were plaintext `m.reaction`. The `send_mark` comment in `src/bot/dispatch.rs` still says the shared room client encrypts the reaction.

One Research Requests prompt from the Synapse admin Client-Server API was plaintext `m.room.message`. Earlier prompts in that room were `m.room.encrypted`. Both paths produced the same marks.

## Still true after the run

`@agent0-2` is still in maintenance.
`MODEL_ACCEPTS_IMAGES=true` remains in its MCP env file.
`run_ui` is running.
`run_bot` is still stopped.
The 006 binary is still the running `run_mcp` binary.
No tag was created. No repo was pushed.
