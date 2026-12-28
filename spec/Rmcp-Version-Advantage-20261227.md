# rmcp version advantage -- 2026-12-27

Date: 2026-12-27

This file records whether a newer `rmcp` would help `matrix-mcp-server-r2`.
The user asked if there is an advantage to a more recent version than 1.4, and mentioned 1.7.
No crate was bumped.
No binary was deployed.

## Current pin

`Cargo.toml` pins `rmcp` at `1.2` with `server`, `macros`, and `transport-streamable-http-server`.
`Cargo.lock` resolves `rmcp` `1.2.0`.
The constitution locks `rmcp` at 1.2.
008 tasks said not to bump `rmcp`.
`README.md` says `rmcp 1.4`. That README line does not match the lockfile.

## Current upstream

crates.io currently publishes `rmcp` `3.17.0` (2026-12-22).
`1.7.0` shipped on 2026-05-13 and is no longer the latest 1.x or the latest crate.
The last 1.x release is `1.8.0` (2026-06-23).
`2.0.0` shipped on 2026-06-29.
`3.0.0` shipped on 2026-07-28 and adds MCP `2026-07-28`.

Sources: [crates.io rmcp](https://crates.io/crates/rmcp), [rust-sdk CHANGELOG](https://github.com/modelcontextprotocol/rust-sdk/blob/main/CHANGELOG.md), [rmcp 3.0 migration guide](https://github.com/modelcontextprotocol/rust-sdk/discussions/969).

## What this server actually uses

The process is a Streamable HTTP tools server at `/mcp`.
It uses `StreamableHttpService`, `LocalSessionManager`, `#[tool_router]`, `#[tool]`, tool annotations, and `ServerHandler::get_info`.
It does not use stdio, prompts, resources, elicitation, tasks, or rmcp OAuth.
Current clients still initialize with a session id. The lab helpers send `initialize`, then `notifications/initialized`, then `tools/call`.

## Advantage of leaving 1.2

Yes. Later 1.x releases contain Streamable HTTP fixes that this server can use.

| Release | Change that matters here |
|---|---|
| 1.3.0 | Surface JSON-RPC error bodies on HTTP 4xx. Default missing `CallToolResult` content to an empty list. |
| 1.4.0 | Remove the initialized-notification gate for Streamable HTTP. Default session keep-alive to 5 minutes. Add an HTTP Host check. |
| 1.5.0 | Add protocol `2025-11-25`. Drain the SSE stream for connection reuse. |
| 1.6.0 | Add Origin validation. Add Streamable HTTP session `init_timeout`. |
| 1.8.0 | Align protocol version negotiation. Return tool errors for invalid arguments. Accept HTTP 200 with an empty notification body as well as 202. Strip unused tool schema fields. |

`1.7.0` itself is a small release: stdio parse errors, prompt content flattening, and chrono default features. Those items do not change this HTTP tools server.

## Advantage of 2.x or 3.x

`2.0.0` aligns model types with MCP `2025-11-25` and fixes a Streamable HTTP session leak. That is a breaking Rust API change.

`3.x` is the current line. It speaks MCP `2026-07-28` for peers that negotiate that version, and it keeps a legacy session path for older clients. The migration is larger: handler return types, Streamable HTTP config names, and sessionless HTTP for `2026-07-28`. Later 3.x releases also fix session workers, duplicate session headers, and Origin checks.

A 3.x bump would be a stack change. The constitution currently locks `rmcp` at 1.2.

## Recommendation

A move from 1.2 to 1.4 or 1.8 has a real Streamable HTTP advantage.
A move only to 1.7 adds little beyond 1.4 through 1.6.
A move to 3.17 is the current crate, and it is a separate migration with a constitution amendment.
Leave the pin unchanged on `008-reply-read-tools` unless a later task asks for the bump.
Correct the README `rmcp 1.4` line to `1.2` if the pin stays.

## Decision

On 2026-12-27 the user postponed the `rmcp` bump until after v0.5, maybe v0.6.
The pin stays `1.2` for the v0.5 line.
