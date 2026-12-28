# DOX framework

- DOX is highly performant AGENTS.md hierarchy installed here
- Agent must follow DOX instructions across any edits

## Core Contract

- AGENTS.md files are binding work contracts for their subtrees
- Work products, source materials, instructions, records, assets, and durable docs must stay understandable from the nearest applicable AGENTS.md plus every parent AGENTS.md above it

## Read Before Editing

1. Read the root AGENTS.md
2. Identify every file or folder you expect to touch
3. Walk from the repository root to each target path
4. Read every AGENTS.md found along each route
5. If a parent AGENTS.md lists a child AGENTS.md whose scope contains the path, read that child and continue from there
6. Use the nearest AGENTS.md as the local contract and parent docs for repo-wide rules
7. If docs conflict, the closer doc controls local work details, but no child doc may weaken DOX

Do not rely on memory. Re-read the applicable DOX chain in the current session before editing.

## Update After Editing

Every meaningful change requires a DOX pass before the task is done.

Update the closest owning AGENTS.md when a change affects:

- purpose, scope, ownership, or responsibilities
- durable structure, contracts, workflows, or operating rules
- required inputs, outputs, permissions, constraints, side effects, or artifacts
- user preferences about behavior, communication, process, organization, or quality
- AGENTS.md creation, deletion, move, rename, or index contents

Update parent docs when parent-level structure, ownership, workflow, or child index changes. Update child docs when parent changes alter local rules. Remove stale or contradictory text immediately. Small edits that do not change behavior or contracts may leave docs unchanged, but the DOX pass still must happen.

## Hierarchy

- Root AGENTS.md is the DOX rail: project-wide instructions, global preferences, durable workflow rules, and the top-level Child DOX Index
- Child AGENTS.md files own domain-specific instructions and their own Child DOX Index
- Each parent explains what its direct children cover and what stays owned by the parent
- The closer a doc is to the work, the more specific and practical it must be

## Child Doc Shape

- Create a child AGENTS.md when a folder becomes a durable boundary with its own purpose, rules, responsibilities, workflow, materials, or quality standards
- Work Guidance must reflect the current standards of the project or user instructions; if there are no specific standards or instructions yet, leave it empty
- Verification must reflect an existing check; if no verification framework exists yet, leave it empty and update it when one exists

Default section order:
- Purpose
- Ownership
- Local Contracts
- Work Guidance
- Verification
- Child DOX Index

## Style

- Keep docs concise, current, and operational
- Document stable contracts, not diary entries
- Put broad rules in parent docs and concrete details in child docs
- Prefer direct bullets with explicit names
- Do not duplicate rules across many files unless each scope needs a local version
- Delete stale notes instead of explaining history
- Trim obvious statements, repeated rules, misplaced detail, and warnings for risks that no longer exist

## Closeout

1. Re-check changed paths against the DOX chain
2. Update nearest owning docs and any affected parents or children
3. Refresh every affected Child DOX Index
4. Remove stale or contradictory text
5. Run existing verification when relevant
6. Report any docs intentionally left unchanged and why

## User Preferences

When the user requests a durable behavior change, record it here or in the relevant child AGENTS.md

- Whenever the user asks for summarized or analyzed data, audits, or analytical results, always write the report to a Markdown file in `spec/` (for example, `spec/<Topic>-YYYYMMDD.md`) in addition to responding in chat.
- Do not hardcode `@agent0-1` as a default user, trigger, or lab target. Specs use `@agent0-N`, derived from that process's Matrix user id. A concrete lab target is `@agent0-5`.
- Keep `rmcp` at `1.2` through the v0.5 line. Revisit a bump after v0.5, maybe in v0.6.

## Verification

`.github/workflows/ci.yml` runs on push and pull request. A `rust:1.99-bookworm` job runs `cargo fmt --all --check`, then a matrix of the default build and `--features e2ee`. Each matrix entry runs `cargo clippy --all-targets -- -D warnings` and `cargo test`.

## Child DOX Index

- `src/AGENTS.md` -- Rust MCP gateway implementation (`src/`), unified 30+2 (32 total) E2EE-by-default tools (including `send_file`, `download_file`, `react_to_message`, `edit_message`, `redact_message`, `send_and_wait`, `get_reactions`, `mark_read`, and `reject_invite`), `src/bot/` fast commands, Agent Zero replies, one image on a triggered prompt, a two-member file wake, and trusted invites, build/test commands, runtime configuration, and coding boundaries.
- `docs/` -- Operator docs. `docs/upgrade-to-v0.2.0.md` upgrades Agent-Matrix v0.91 deployments to v0.2.0 with E2EE (requires Agent-Matrix v0.92). `docs/upgrade-to-v0.4.0.md` upgrades a v0.3.x agent to v0.4.0 by replacing the binary and restarting `run_mcp` only. `docs/upgrade-to-v0.5.0.md` upgrades a v0.4.1 agent to the v0.5 line by replacing the binary and restarting `run_mcp` only. The 32-tool surface is on `release/v0.5`. After that branch merges to `main`, the release is listed as `v0.5.0`. The currently published `v0.5.0` tag still points at the earlier 25-tool freeze until that tag is moved.
- `spec/` -- Unified API contract (`spec/matrix-mcp-v1-v2.yml`), E2EE architecture/key-management docs, and saved analysis/audit reports, including `spec/Get-Room-Info-Richer-State-20261227.md`, `spec/Encrypted-File-Wake-Proof-20261227.md`, `spec/Unread-Slice-Agent0-5-Lab-Result-20261227.md`, and `spec/Rmcp-Version-Advantage-20261227.md`.
- `.specify/` -- Spec Kit governance (`.specify/memory/constitution.md` v2.5.0), active feature pointer (`.specify/feature.json`, currently `008-reply-read-tools`; `feature.json` is gitignored per-checkout state), feature specifications (`.specify/specs/002-e2ee-cross-signing/` done, `.specify/specs/003-integrated-matrix-bot/` done and released as `v0.3.x`, `.specify/specs/004-invite-reconciliation/` spec, plan, and `tasks.md` (T001 to T028 written on 2026-11-09; T029 added on 2026-11-26) for startup and per-sync invite reconciliation plus `list_invitations` (plan, research, data model, `contracts/list-invitations.md`, and the `@agent0-2` canary `quickstart.md`), with the gap analysis in `spec/Invite-Reconciliation-Speckit-Approach-20261109.md` and the remediated `/speckit-analyze` report in `spec/Speckit-Analyze-004-Invite-Reconciliation-20261109.md`; T029 retries a not-invited 403 while the invite remains (`spec/Invite-Join-403-Race-20261126.md`); T028 passed on `@agent0-2` on 2026-11-26 (`spec/T028-Agent0-2-Invite-Result-20261126.md`); agent-matrix kebab-case tool-name docs stay a follow-up after 004; `.specify/specs/005-image-prompt/` spec, plan, research, data model, `contracts/image-prompt.md`, `quickstart.md`, and `tasks.md` (T001 to T017 implemented on 2026-11-25; T018 passed on `@agent0-5` on 2026-11-26 (`spec/T018-Agent0-5-Result-20261126.md`)) for one image on a triggered prompt, with a room error when the model cannot take images; `.specify/specs/006-bot-turn-signals/` spec, plan, research, data model, `contracts/bot-turn-signals.md`, `quickstart.md`, and `tasks.md` (T001 to T023 written on 2026-12-25; T022 passed on `@agent0-2` on 2026-12-26 (`spec/T022-Agent0-2-Turn-Signals-Result-20261226.md`); fleet rollout to v0.5.0 on 2026-12-26 (`spec/Fleet-v0.5.0-Rollout-20261226.md`)) for eyes, check, and failure marks on a triggered Agent Zero turn, keeping the existing typing notice; `.specify/specs/007-file-wake-tools/` spec, plan, research, data model, `contracts/file-wake.md`, `contracts/room-tools.md`, `quickstart.md`, and `tasks.md` (T001 to T024 written on 2026-12-26; `@agent0-5` lab passed on 2026-12-26 (`spec/007-Agent0-5-Lab-Result-20261226.md`); fleet rollout on 2026-12-27 (`spec/Fleet-007-Rollout-20261227.md`)) for a generic file in a two-member room and four new tools: `react_to_message`, `edit_message`, `redact_message`, and `send_and_wait`; `.specify/specs/008-reply-read-tools/` spec, plan, research, data model, `contracts/reply-read-tools.md`, `contracts/invite-and-annotations.md`, `quickstart.md`, and `tasks.md` (T001 to T020 written on 2026-12-27; `@agent0-5` lab passed on 2026-12-27 (`spec/008-Agent0-5-Lab-Result-20261227.md`); fleet rollout on 2026-12-27 (`spec/Fleet-008-Rollout-20261227.md`)) for a real `send_message` reply relation and three new tools: `get_reactions`, `mark_read`, and `reject_invite`), templates, and helper scripts.
- `reference/` -- Frozen TypeScript implementation snapshot (`reference/ts-source/`) and historical design docs (`reference/docs/`). Do not modify.
