# Fleet rollout -- 007 file wake and room tools

Date: 2026-12-27

This file records the fleet deploy of the 007 canary binary.
The user asked to deploy this version to the entire fleet.
`Cargo.toml` stays at `0.5.0`.
`--version` and `/health` still report `0.5.0`.
The running binary sha256 is `e56675f27b7d73b6c5cf18b13ef4b7357f63eda2816dd1c0ced60689f73d237c`.
The previous published v0.5.0 binary sha256 is `cb56b67cd7c65232137d3658547d3d86319a0c3af17ebd53cb76007a570dc6d2`.
No git tag was created.
No image was published.

Each agent kept its Matrix device id.
Only `run_mcp` was stopped and started.
No agent container was restarted.
`run_bot` stayed stopped.
The previous binary on each agent is `matrix-mcp-server-r2.bak-pre-007`.
`@agent0-5` already ran the 007 binary from the canary.
Agents 1, 2, 3, 4, and 6 were swapped in this run.

## Agents

| Agent | Device id | `/health` | Tools | Status after |
|---|---|---|---|---|
| agent0-1 | `matrix-mcp-server-device` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | 29 | active |
| agent0-2 | `XkKM3pArkA` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | 29 | active |
| agent0-3 | `nBfSBxuXUe` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | 29 | active |
| agent0-4 | `4B6p3cc6QU` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | 29 | active |
| agent0-5 | `XgtvALA4RK` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | 29 | active |
| agent0-6 | `Qj4rYXxsbW` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | 29 | active |

## Smoke check

Each agent listed 29 MCP tools, including `react_to_message`, `edit_message`, `redact_message`, and `send_and_wait`.
The earlier `@agent0-5` lab remains in `spec/007-Agent0-5-Lab-Result-20261226.md`.

## Still true after the run

All six agents are `active`.
All six run the 007 binary.
`run_bot` is still stopped on every agent.
