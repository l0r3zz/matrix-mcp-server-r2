# Specification Analysis Report: Reply, Read, and Invite Tools

**Feature**: `.specify/specs/008-reply-read-tools/`
**Date**: 2026-12-27
**Pass**: First analyze after `/speckit-tasks`
**Artifacts**: `spec.md`, `plan.md`, `tasks.md`, plus `research.md`, `data-model.md`, `contracts/reply-read-tools.md`, `contracts/invite-and-annotations.md`, and `quickstart.md`
**Constitution**: `.specify/memory/constitution.md` v2.4.0

This analysis is read-only against the feature artifacts. No CRITICAL or HIGH issue was found. Five MEDIUM issues and four LOW issues remain.

## Findings

| ID | Category | Severity | Location(s) | Summary | Recommendation |
|----|----------|----------|-------------|---------|----------------|
| I1 | Inconsistency | MEDIUM | tasks.md:L29, data-model.md:L13, data-model.md:L55 | Tasks quote `roomId`: A joined room as a global constraint. `reject_invite` requires an invited room. | In `tasks.md`, quote the joined-room rule only for reply, reactions, and mark-read. Quote the invited-room rule for `reject_invite`. |
| I2 | Inconsistency | MEDIUM | tasks.md:T012, T007, T009, T011, T015 | T012 is marked `[P]`, but T007, T009, T011, and T015 also edit `tests/server_tool_list_tests.rs`. | Drop `[P]` from T012, or keep T012 after those tool-count edits. |
| C1 | Coverage | MEDIUM | spec.md:FR-007, SC-003, tasks.md:T008, T019, quickstart.md:L23 | FR-007 and SC-003 require a later unread count to drop. T008 asserts receipts only. The unread-count check is lab-only in T019. | Add a T008 or lab note that names `get_notification_counts` after `mark_read`, or state in tasks that FR-007 is lab-only until deploy. |
| C2 | Coverage | MEDIUM | spec.md:FR-016, tasks.md:T010, T019 | FR-016 requires every new tool, including `reject_invite`, to work in an encrypted room. T010 has no encrypted-room case. T019 covers it only as a lab check. | Add an `e2ee`-gated encrypted invite case to T010, or state that encrypted `reject_invite` is lab-only. |
| U1 | Underspecification | MEDIUM | spec.md:L112, tasks.md:T004, T005 | The spec says a reply to a redacted event is sent if the homeserver accepts it, and errors if the homeserver refuses. T004 and T005 do not name that case. | Add the redacted-target case to T004 and T005. |
| U2 | Underspecification | LOW | spec.md:FR-005, tasks.md:T003, research.md:R2 | T003 refuses an unable-to-decrypt event for reply, reactions, and mark-read. The spec names that error only for `get_reactions`. Research also omits an undecryptable reaction instead of failing the call. | State in tasks whether a UTD reply target or mark-read target is an error, and keep the omit-undecryptable-reaction rule in the spec or research only. |
| U3 | Underspecification | LOW | tasks.md:T009, research.md:R3 | Older-event detection uses `origin_server_ts`. Two events with the same timestamp are not ordered. | Name a same-timestamp rule, or say same timestamp is treated as not older. |
| I3 | Inconsistency | LOW | spec.md:FR-018, SC-008 | FR-018 forbids message text from other events in logs and results. SC-008 names only tokens and keys. | Align SC-008 with FR-018. |
| C3 | Coverage | LOW | spec.md:FR-018, tasks.md:T010 | T004, T006, and T008 assert log redaction. T010 does not. | Add the FR-018 log check to T010. |

## Coverage Summary

| Requirement Key | Has Task? | Task IDs | Notes |
|-----------------|-----------|----------|-------|
| FR-001 | Yes | T004, T005 | |
| FR-002 | Yes | T004, T005 | |
| FR-003 | Yes | T004, T005 | Redacted-target edge is U1 |
| FR-004 | Yes | T006, T007 | |
| FR-005 | Yes | T003, T006, T007 | |
| FR-006 | Yes | T008, T009 | |
| FR-007 | Yes | T019 | Lab-only until deploy (C1) |
| FR-008 | Yes | T008, T009 | |
| FR-009 | Yes | T008, T009 | Same-timestamp order is U3 |
| FR-010 | Yes | T010, T011 | |
| FR-011 | Yes | T010, T011 | |
| FR-012 | Yes | T010, T011 | |
| FR-013 | Yes | T012, T013 | Read-only set is derivable from the write and destructive lists |
| FR-014 | Yes | T013 | |
| FR-015 | Yes | T007, T009, T011, T015 | |
| FR-016 | Yes | T004, T006, T008, T019 | Encrypted `reject_invite` is lab-only (C2) |
| FR-017 | Yes | T005, T010, T017 | Existing tests must still pass |
| FR-018 | Yes | T004, T006, T008, T017 | T010 omits the log check (C3) |
| SC-001 | Yes | T004, T005 | |
| SC-002 | Yes | T006, T007 | |
| SC-003 | Yes | T008, T019 | Unread count is lab-only (C1) |
| SC-004 | Yes | T010, T011 | |
| SC-005 | Yes | T012, T013 | |
| SC-006 | Yes | T011, T015 | |
| SC-007 | Yes | T019 | Lab-only until deploy |
| SC-008 | Yes | T004, T006, T008 | |

## Constitution Alignment Issues

No CRITICAL violation. Principle I is covered: existing names stay, three names are added, and encrypted rooms use the same tool path. Principle VII is covered: story tests use wiremock, and encrypted success cases are `e2ee`-gated. Principle IX currently ends at `007-file-wake-tools` and still records 29 tools. T002 adds `008-reply-read-tools`, records 32 tools, and bumps the constitution to `2.5.0`. That amendment is required before the feature is done. Principle X is covered by T014. Locked stack versions stay unchanged. rmcp stays 1.2.

## Unmapped Tasks

None. T001, T017, and T018 are quality-gate tasks from the plan. T002 is the Principle IX amendment. T003 is the shared event fetch. T016 is the DOX update named in the plan. T020 is the bot-off registration check.

## Metrics

- Total Requirements: 26 (18 FR + 8 SC)
- Total Tasks: 20
- Coverage %: 100% (26 of 26 have at least one task; FR-007, SC-003 unread count, SC-007, and encrypted `reject_invite` are lab checks by current task wording)
- Ambiguity Count: 3
- Duplication Count: 0
- Critical Issues Count: 0
- High Issues Count: 0
- Medium Issues Count: 5
- Low Issues Count: 4

## Next Actions

No CRITICAL or HIGH issue blocks implementation. The MEDIUM items are worth fixing in `tasks.md` before `/speckit-implement`, especially I1, I2, C1, C2, and U1. The LOW items can wait.

Suggested command: manually edit `tasks.md` for the MEDIUM items, then re-run `/speckit-analyze`. `/speckit-implement` can proceed if those MEDIUM items are accepted as-is.

Would you like me to suggest concrete remediation edits for the top 5 issues?
