# Fleet rollout -- 008 reply, read, and invite tools

Date: 2026-12-27

This file records the fleet deploy of the 008 canary binary.
The user asked to commit and push, then roll out to all of the fleet.
`Cargo.toml` stays at `0.5.0`.
`--version` and `/health` still report `0.5.0`.
The running binary sha256 is `ca713eeb5ae5f5cc343d75e7447796ba1439718e1818f28866e6b20f3e396289`.
The previous 007 binary sha256 is `e56675f27b7d73b6c5cf18b13ef4b7357f63eda2816dd1c0ced60689f73d237c`.
The commit is `2736fd4` on `008-reply-read-tools`.
No git tag was created.
No image was published.
`main` was not pushed.

Each agent kept its Matrix device id.
Only `run_mcp` was stopped and started.
No agent container was restarted.
`run_bot` stayed stopped.
The previous binary on each agent is `matrix-mcp-server-r2.bak-pre-008`.
`@agent0-5` already ran the 008 binary from the canary.
Agents 1, 2, 3, 4, and 6 were swapped in this run.

## Agents

| Agent | Device id | `/health` | Tools | Status after |
|---|---|---|---|---|
| agent0-1 | `matrix-mcp-server-device` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | 32 | healthy |
| agent0-2 | `XkKM3pArkA` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | 32 | healthy |
| agent0-3 | `nBfSBxuXUe` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | 32 | healthy |
| agent0-4 | `4B6p3cc6QU` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | 32 | healthy |
| agent0-5 | `XgtvALA4RK` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | 32 | healthy |
| agent0-6 | `Qj4rYXxsbW` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | 32 | healthy |

## Smoke check

Each agent listed 32 MCP tools, including `get_reactions`, `mark_read`, and `reject_invite`.
The earlier `@agent0-5` lab remains in `spec/008-Agent0-5-Lab-Result-20261227.md`.

## Still true after the run

All six agents are healthy.
All six run the 008 binary.
`run_bot` is still stopped on every agent.
