# Matrix MCP v0.5 outstanding items -- 2026-12-27

Date: 2026-12-27

This file re-reads the v0.5 roadmap after 008, richer `get_room_info`, and the Megolm file-wake proof.
The user asked what can still go into release 0.5.
Threads wait for v0.6.

## Summary

The high-attractiveness 008 bundle is on `008-reply-read-tools` at `7791e5d`.
The fleet already runs the 008 binary with 32 tools.
Richer `get_room_info` is committed and not deployed.
The encrypted file-wake proof passed.
`release/v0.5` is still the 29-tool branch.
Tagged `v0.5.0` is still the 25-tool freeze.
`main` is still the license commit.

The remaining v0.5 work is mostly ship-and-document work.
A few small items can still join if the release stays open.
Threads, moderation, pin writes, search, Spaces, and audio or video wake stay later.

## Already in the 008 line

| Item | Status |
|---|---|
| Real `send_message` reply | Done in 008. Fleet runs it. |
| `get_reactions`, `mark_read`, `reject_invite` | Done in 008. Fleet runs it. |
| MCP tool annotations | Done in 008. Fleet runs it. |
| Richer `get_room_info` | Done in `7791e5d`. Fleet still returns the earlier six fields. |
| Encrypted file-wake proof | Done. `@agent0-4` sent a Megolm `m.file`. `@agent0-5` decrypted, saved, and answered. |

## Must do before the next v0.5 tag

1. Merge `008-reply-read-tools` into `release/v0.5`.
2. Rewrite `README.md`, `docs/upgrade-to-v0.5.0.md`, and the GitHub description for 32 tools, replies, reactions read, mark-read, reject-invite, and richer room info.
3. Add `get_room_info` to `spec/matrix-mcp-v1-v2.yml`. The YAML currently documents the newer tools and omits this one.
4. Deploy the richer `get_room_info` binary if the fleet should match the tag.
5. Tag and publish the next v0.5 build. `v0.5.0` stays the 25-tool freeze, so the next tag is `v0.5.1` or similar.
6. Point `main` at the release when the default GitHub view should show v0.5.

## Small items that can still join v0.5

1. **Pinned event ids on `get_room_info`.** Read-only. Pin and unpin writes stay later.
2. **Invite reconciler `via` for Room v12.** The file-wake lab saw a trusted Continuwuity invite sit pending after `permanent 403 M_FORBIDDEN`. A later `join_room` with the sender homeserver as `via` joined it. The next room auto-joined. This is a small reliability fix if the release stays open.
3. **Unread slice.** 008 added `mark_read` and left an unread-slice tool out of scope. `get_notification_counts` still reports counts only.

Receipt federation from Continuwuity to Synapse did not appear in the 008 lab. That is a lab finding. It may sit outside this crate.

## Leave for v0.6 or later

- Threads: `threadRootId`, `read_thread`, `list_threads`.
- Kick, ban, unban, and set power level.
- Pin and unpin writes.
- E2EE-aware search.
- Spaces hierarchy.
- Audio and video wake.
- A Claude Code `/channel` push mount.
- An `rmcp` bump. The pin stays `1.2` through v0.5. Revisit after v0.5, maybe in v0.6. See `spec/Rmcp-Version-Advantage-20261227.md`.

## Sources

- `spec/Matrix-MCP-v0.5-Roadmap-Reevaluation-20261227.md`
- `spec/Fleet-008-Rollout-20261227.md`
- `spec/Get-Room-Info-Richer-State-20261227.md`
- `spec/Encrypted-File-Wake-Proof-20261227.md`
- `README.md` on `008-reply-read-tools` and `release/v0.5`
- GitHub description, tag `v0.5.0`, and default branch `main`
