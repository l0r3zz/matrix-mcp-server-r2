# Specification Analysis Report: Reply, Read, and Invite Tools (r2)

**Feature**: `.specify/specs/008-reply-read-tools/`
**Date**: 2026-12-27
**Pass**: Re-run after the remediations from `spec/Speckit-Analyze-008-Reply-Read-Tools-20261227.md`
**Artifacts**: `spec.md`, `plan.md`, `tasks.md`, plus `research.md`, `data-model.md`, `contracts/reply-read-tools.md`, `contracts/invite-and-annotations.md`, and `quickstart.md`
**Constitution**: `.specify/memory/constitution.md` v2.4.0

This analysis is read-only against the feature artifacts. The nine findings from the first pass are resolved. One MEDIUM issue and one LOW issue remain.

## Resolved from the previous pass

| Previous ID | Status | Evidence |
|-------------|--------|----------|
| I1 | Resolved | `tasks.md` quotes a joined room for reply, `get_reactions`, and `mark_read`, and an invited room for `reject_invite`. |
| I2 | Resolved | T012 waits until T007, T009, and T011 have updated the tool count. T015 waits for T012 and T013. |
| C1 | Resolved | T008 states that the unread-count drop is not a wiremock assertion. T019 and the quickstart name a later `get_notification_counts`. |
| C2 | Resolved | T010 has an `e2ee`-gated encrypted invite case. The live encrypted invite check stays in the lab. |
| U1 | Resolved | T004 and T005 name the redacted-target case. |
| U2 | Resolved | Spec, T003, T004, T005, T008, and T009 treat an unable-to-decrypt reply or mark-read target as an error. |
| U3 | Resolved | Same `origin_server_ts` with a different event id succeeds and leaves the marker where it was. |
| I3 | Resolved | SC-008 now names access tokens, keys, and message text from other events. |
| C3 | Resolved | T010 asserts the FR-018 log check. |

## Findings

| ID | Category | Severity | Location(s) | Summary | Recommendation |
|----|----------|----------|-------------|---------|----------------|
| U4 | Underspecification | MEDIUM | spec.md:FR-004, spec.md:L116, tasks.md:T006, tasks.md:T007, research.md:R2 | FR-004 says the result lists each reaction. T007 and research omit a reaction that cannot be decrypted. The spec names an unable-to-decrypt error only for the target event. T006 does not assert the omit rule. | Add the omit rule to the spec, and add that case to T006. |
| C4 | Coverage | LOW | spec.md:FR-018, SC-008, tasks.md:T006 | T004, T008, and T010 forbid message text from other events in results and logs. T006 still names only a token or a key. | Add the FR-018 message-text check to T006. |

## Coverage Summary

| Requirement Key | Has Task? | Task IDs | Notes |
|-----------------|-----------|----------|-------|
| FR-001 | Yes | T004, T005 | |
| FR-002 | Yes | T004, T005 | |
| FR-003 | Yes | T004, T005 | Includes redacted and unable-to-decrypt targets |
| FR-004 | Yes | T006, T007 | Undecryptable reaction omit rule is U4 |
| FR-005 | Yes | T003, T006, T007 | |
| FR-006 | Yes | T008, T009 | |
| FR-007 | Yes | T008, T019 | Unread-count drop is lab-only until deploy |
| FR-008 | Yes | T008, T009 | Includes unable-to-decrypt target |
| FR-009 | Yes | T008, T009 | Includes same-timestamp rule |
| FR-010 | Yes | T010, T011 | |
| FR-011 | Yes | T010, T011 | |
| FR-012 | Yes | T010, T011 | |
| FR-013 | Yes | T012, T013 | Read-only set is derivable from the write and destructive lists |
| FR-014 | Yes | T013 | |
| FR-015 | Yes | T007, T009, T011, T015 | |
| FR-016 | Yes | T004, T006, T008, T010, T019 | Live encrypted-room checks stay lab-only |
| FR-017 | Yes | T005, T010, T017 | Existing tests must still pass |
| FR-018 | Yes | T004, T008, T010, T017 | T006 omits the message-text check (C4) |
| SC-001 | Yes | T004, T005 | |
| SC-002 | Yes | T006, T007 | |
| SC-003 | Yes | T008, T019 | Unread count is lab-only until deploy |
| SC-004 | Yes | T010, T011 | |
| SC-005 | Yes | T012, T013 | |
| SC-006 | Yes | T011, T015 | |
| SC-007 | Yes | T019 | Lab-only until deploy |
| SC-008 | Yes | T004, T008, T010 | T006 omits the message-text check (C4) |

## Constitution Alignment Issues

No CRITICAL violation. Principle I is covered: existing names stay, three names are added, and encrypted rooms use the same tool path. Principle VI is covered for an undecryptable target: the call returns an error. The remaining U4 item is whether an undecryptable reaction is omitted or fails the call. Principle VII is covered: story tests use wiremock, and encrypted success cases are `e2ee`-gated. Principle IX currently ends at `007-file-wake-tools` and still records 29 tools. T002 adds `008-reply-read-tools`, records 32 tools, and bumps the constitution to `2.5.0`. That amendment is required before the feature is done. Principle X is covered by T014. Locked stack versions stay unchanged. rmcp stays 1.2.

## Unmapped Tasks

None. T001, T017, and T018 are quality-gate tasks from the plan. T002 is the Principle IX amendment. T003 is the shared event fetch. T016 is the DOX update named in the plan. T020 is the bot-off registration check.

## Metrics

- Total Requirements: 26 (18 FR + 8 SC)
- Total Tasks: 20
- Coverage %: 100% (26 of 26 have at least one task; FR-007, SC-003 unread count, and SC-007 live encrypted-room checks are lab checks by current task wording)
- Ambiguity Count: 1
- Duplication Count: 0
- Critical Issues Count: 0
- High Issues Count: 0
- Medium Issues Count: 1
- Low Issues Count: 1

## Next Actions

No CRITICAL or HIGH issue blocks implementation. U4 is worth fixing in `spec.md` and T006 before `/speckit-implement`. C4 can wait.

Suggested command: manually edit `spec.md` and `tasks.md` for U4, then re-run `/speckit-analyze`. `/speckit-implement` can proceed if U4 is accepted as-is, because T007 already omits an undecryptable reaction.

Would you like me to suggest concrete remediation edits for the top 2 issues?
