# Fleet rollout -- matrix-mcp-server-r2 v0.5.0

Date: 2026-12-26

This file records the fleet upgrade from v0.4.1 to v0.5.0.
The release tag is `v0.5.0`.
The release commit is `100a339`.
The published image is `ghcr.io/l0r3zz/matrix-mcp-server-r2:0.5.0`.
The binary sha256 from that image is `cb56b67cd7c65232137d3658547d3d86319a0c3af17ebd53cb76007a570dc6d2`.
`--version` and `/health` report `0.5.0`.

Each agent kept its Matrix device id.
Only `run_mcp` was stopped and started.
No agent container was restarted.
`run_bot` stayed stopped.
The previous binary on each agent is `matrix-mcp-server-r2.bak-pre-050`.

## Agents

| Agent | Device id | `/health` | Status after |
|---|---|---|---|
| agent0-1 | `matrix-mcp-server-device` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | active |
| agent0-2 | `XkKM3pArkA` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | active |
| agent0-3 | `nBfSBxuXUe` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | active |
| agent0-4 | `4B6p3cc6QU` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | active |
| agent0-5 | `XgtvALA4RK` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | active |
| agent0-6 | `Qj4rYXxsbW` | healthy, `0.5.0`, e2ee true, crossSigned true, botEnabled true | active |

## Smoke check

A triggered text prompt to `@agent0-5` in Fleet HQ Clean, event `$7D5mS55131Le_SmPDP_-uANXxSJeNysRQbGyA-4oO_4`, showed `👀` at 2.18 s and `✅` at 11.05 s.

## Still true after the run

All six agents are `active`.
All six run the v0.5.0 image binary.
`main` is not updated by this rollout record.
