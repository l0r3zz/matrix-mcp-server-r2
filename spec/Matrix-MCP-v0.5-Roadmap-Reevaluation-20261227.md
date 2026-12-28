# Matrix MCP v0.5 roadmap reevaluation

Date: 2026-12-27

This file re-reads `spec/matrix-mcp-comparative-analysis-and-roadmap-20261216.md` after the v0.5 work.
The December 16 note is historical. This file is the current reading.
The user asked what else can go into release v0.5 to increase its attractiveness.

## Summary

Section 4 of the December 16 note is implemented.
Typing plus eyes, check, and failure marks shipped in `006-bot-turn-signals` and tagged `v0.5.0`.
File wake and the four tools shipped in `007-file-wake-tools`.
PR 11 merged that work into `release/v0.5` at `8ce3e29`.
The live fleet already runs the 007 binary.
The published tag and image are still `v0.5.0` with 25 tools.

The largest remaining attractiveness gap is the public face of the release.
`README.md` on `release/v0.5` still says 25 tools.
The GitHub description still says 25 tools.
`main` is still the MIT license commit, so a visitor who lands on the default branch does not see v0.5.

A small follow-on bundle would make the next v0.5 tag more attractive without opening moderation, search, or Spaces.

## What section 4 delivered

| Section 4 item | Status | Where |
|---|---|---|
| Bot typing plus auto-reaction lifecycle | Done | `006`, tagged `v0.5.0` |
| Reactive bot `m.file` auto-wake in a two-member room | Done | `007`, merged to `release/v0.5` |
| `react_to_message` | Done | `007` |
| `edit_message` | Done | `007` |
| `redact_message` | Done | `007` |
| `send_and_wait` | Done | `007` |

The tool surface is 29 names.
The December 16 comparison row that said reactions, edit, and redact were "Not yet" is stale.

## December 16 gaps that remain

| Item | December 16 claim | Current state |
|---|---|---|
| `get_reactions` | Paired with reactions | Not present. An agent can place a reaction and cannot read the reactions already on an event. |
| Threads (`read_thread`, `list_threads`, `threadRootId`) | Partial via `replyToEventId` | Weaker than the December 16 note said. `send_message` accepts `replyToEventId` and prints it. The send path does not attach `m.in_reply_to`. |
| Read receipts (`mark_read`, unread slice) | Unread counts only | Still unread counts only. |
| Pins and `get_room_state` | Not yet | `get_room_info` returns name, alias, topic, member count, and encryption. Join rules, history visibility, power levels, and pins are absent. |
| Kick, ban, power levels, `reject_invite` | Not yet | `leave_room` exists. There is no named reject-invite tool. `get_room` looks up any room the client knows, including an invited room, so leave may already clear an invite. That path is undocumented. |
| MCP tool annotations | Not yet | No `read_only_hint`, `destructive_hint`, or `idempotent_hint`. |
| E2EE-aware message search | Not yet | Homeserver search still cannot see encrypted events. |
| Audio and video wake | Out of 007 scope | `m.audio` and `m.video` still do not wake Agent Zero. |
| Spaces | Not yet | Not present. |

Two findings from the 007 lab still stand.
The encrypted-room file arrived as a plaintext Client-Server `m.file`.
Megolm-encrypted generic file download on the bot path was not independently proven.
The file size limit stays 10 MB.

## Release state versus the code

| Surface | What a visitor sees | What the fleet runs |
|---|---|---|
| Tag `v0.5.0` | 25 tools, turn signals | Older published binary |
| `release/v0.5` after PR 11 | Code has 29 tools. README still says 25. | Source of the 007 binary |
| Fleet on g2s | 29 tools, file wake | Binary `e56675f27b7d73b6c5cf18b13ef4b7357f63eda2816dd1c0ced60689f73d237c` |
| `main` | License commit | Not the release branch |
| GitHub description | 25 tools | Stale |

`Cargo.toml` is still `0.5.0`.
A new tag is needed before GHCR and GitHub Releases show 007.
That tag can be `v0.5.1` if `v0.5.0` stays frozen.

## What would make the next v0.5 tag more attractive

Ship the public face first.
Then add a short, high-signal bundle.
Do not open kick, ban, or power-level tools in this release.

### Must do before the next tag

1. Rewrite `README.md` for 29 tools, file wake, and the four new tools.
2. Update the GitHub description, upgrade guide, and release notes to match.
3. Tag and publish the image that the fleet already runs, or a follow-on build of that same surface.
4. Point `main` at the release when you want the default GitHub view to show v0.5.

Without those steps, 007 is live in the lab and invisible to anyone evaluating the repo.

### High attractiveness, small scope

These close holes that 007 opened or that the current API already advertises.

1. **Make `replyToEventId` actually reply.** The parameter is already on `send_message`. The event is sent as a plain message. Wiring `m.in_reply_to` is a correctness fix and a visible conversation feature.
2. **Add `get_reactions`.** `react_to_message` without a read path leaves an agent unable to see acknowledgements already on a message.
3. **Add `mark_read`.** Digest and catch-up agents can count unread messages and cannot advance a watermark.
4. **Add MCP tool annotations.** Read tools, write tools, and `redact_message` / `leave_room` should carry the standard hints. This helps Cursor, Claude, and other MCP clients classify calls. It does not change Matrix behavior.
5. **Name invite rejection.** Either document that `leave_room` clears an invite, or add `reject_invite`. Operators currently have `list_invitations` and `join_room` and no obvious decline path.

### Worth considering if v0.5 stays open a bit longer

1. **Threads.** Optional `threadRootId` on `send_message` and `send_file`, plus `read_thread`. This is the remaining Tier 1 item from December 16. It is larger than the five items above. It pays off in Fleet HQ rooms where several tasks share one timeline.
2. **Richer room state.** Extend `get_room_info`, or add `get_room_state`, with join rules, history visibility, and power levels. SRE agents currently cannot see those without a raw state dump.
3. **Encrypted file-wake proof.** Send a Megolm-encrypted `m.file` into a two-member room and confirm the bot decrypts and saves it. The 007 lab did not prove that path.

### Leave for a later release

- Kick, ban, unban, and set power level. These are destructive and need a clear permission story.
- Pin and unpin. Useful as a room bulletin board, less urgent than reply, reactions, and receipts.
- E2EE-aware search. Correctness depends on the decrypted cache and retention.
- Spaces hierarchy.
- Audio and video wake. 007 kept those on the drop path on purpose.
- A Claude Code `/channel` push mount. That is a different product shape from the Agent Zero dispatcher.

## Recommended next v0.5 cut

If the goal is a more attractive v0.5 without turning it into v0.6:

1. Refresh docs and metadata.
2. Fix `replyToEventId`.
3. Add `get_reactions`, `mark_read`, and tool annotations.
4. Document or add invite rejection.
5. Tag and publish.

Threads can join that cut if you want one more protocol feature.
Moderation, search, pins, and Spaces should wait.

## Sources

- `spec/matrix-mcp-comparative-analysis-and-roadmap-20261216.md`
- `.specify/specs/006-bot-turn-signals/`
- `.specify/specs/007-file-wake-tools/`
- `spec/007-Agent0-5-Lab-Result-20261226.md`
- `spec/Fleet-007-Rollout-20261227.md`
- `src/mcp/server.rs` tool router and `send_message`
- `README.md` on `origin/release/v0.5` at `8ce3e29`
- GitHub release `v0.5.0` and PR 11
