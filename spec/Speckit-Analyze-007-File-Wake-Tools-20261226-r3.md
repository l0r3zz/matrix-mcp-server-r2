# Specification Analysis Report: File Wake and Room Tools (r3)

**Feature**: `.specify/specs/007-file-wake-tools/`
**Date**: 2026-12-26
**Pass**: Re-run after I6 and the MEDIUM remediations from `spec/Speckit-Analyze-007-File-Wake-Tools-20261226-r2.md`
**Artifacts**: `spec.md`, `plan.md`, `tasks.md`, plus `research.md`, `data-model.md`, `contracts/file-wake.md`, `contracts/room-tools.md`, and `quickstart.md`
**Constitution**: `.specify/memory/constitution.md` v2.3.0

This analysis is read-only against the feature artifacts. I6 and the previous MEDIUM issues are resolved. No CRITICAL constitution violation was found. One HIGH issue remains: T011 and T015 now require encrypted-room success tests and do not say those cases are gated for the `e2ee` build.

## Resolved from the previous pass

| Previous ID | Status | Evidence |
|-------------|--------|----------|
| I6 | Resolved | FR-004, the oversize edge case, SC-004, and the plan now distinguish a declared oversize refusal from a downloaded oversize refusal after the turn starts. T006 and T009 match. |
| C1 | Resolved | The spec assumption, T023, and `quickstart.md` record FR-006 and SC-002 as lab-only until deploy. |
| C2 | Resolved | T011 and T015 name encrypted and unencrypted success paths. T013, T014, and T017 use the same encrypted-room checks as `send_message`. |
| C3 | Resolved | T006 covers a caption as the prompt text. |
| C4 | Resolved | T006 covers a second in-flight file. |
| C7 | Resolved | T006 covers a downloaded length over `10_485_760`. |
| A1 | Resolved | The spec assumptions say 10 megabytes means `10_485_760` bytes. |
| U2 | Resolved | T009's success path names the T008 attachment. |

## Findings

| ID | Category | Severity | Location(s) | Summary | Recommendation |
|----|----------|----------|-------------|---------|----------------|
| C8 | Coverage | HIGH | tasks.md T011 L103, T015 L130; constitution Principle VII | T011 and T015 require encrypted-room success tests. They do not say those cases are gated with `#[cfg(feature = "e2ee")]`. Principle VII requires E2EE tests to be gated, and T021 runs the default build. An ungated encrypted test would fail `cargo test` without `e2ee`. | Add to T011 and T015 that the encrypted-room cases are compiled only with `--features e2ee`. |
| C6 | Coverage | LOW | spec.md SC-001; tasks.md T006, T023 | SC-001 requires one room answer within 2 minutes. No automated task measures that bound. | Keep it as a lab timing check. |
| D1 | Duplication | LOW | spec.md FR-003, FR-016 | FR-016 restates that image-prompt rules stay unchanged, which FR-003 already requires. | Keep both. FR-016 is the broader freeze rule. |
| D2 | Duplication | LOW | tasks.md T017, T019 | T017 already updates the tool-list test to 29 names. T019 repeats that 29-name update in polish. | Keep T019 as a confirmation, or drop the duplicate update. |
| A2 | Ambiguity | LOW | tasks.md T003, T004, Parallel Opportunities | The parallel section says T003 with T004. Neither task is marked `[P]`. | Mark both `[P]`, or drop that parallel claim. |
| A3 | Ambiguity | LOW | research.md R8 L73 | R8 states the plain and encrypted observer path, then repeats that the observer publishes decrypted `m.room.message` events. | Drop the repeated sentence. |
| U1 | Underspecification | LOW | tasks.md T003; src/bot/trigger.rs Incoming | T003 says copy raw file content the same way an image copies `image_content`. It does not name the new field. | Name the field, for example `file_content`, in T003. |
| C5 | Underspecification | LOW | spec.md FR-013; tasks.md L40; contracts/room-tools.md | Spec FR-013 says a qualifying reply is a later message. Tasks, the data model, and the room-tools contract say a later `m.room.message`. | Align FR-013 with the `m.room.message` wording. |
| U3 | Underspecification | LOW | contracts/file-wake.md Turn signals L67 | The file-wake contract says a download or save failure after the turn starts sends `❌`. It does not name the downloaded-oversize mark that FR-004 and the data model require. | Add the downloaded-oversize mark to the contract turn-signal paragraph. |

## Coverage Summary

| Requirement Key | Has Task? | Task IDs | Notes |
|-----------------|-----------|----------|-------|
| FR-001 | Yes | T004, T006, T007, T008, T009 | |
| FR-002 | Yes | T004, T005, T006, T009 | |
| FR-003 | Yes | T005, T006 | |
| FR-004 | Yes | T006, T007, T009 | Declared and downloaded oversize paths now match |
| FR-005 | Yes | T006, T009 | |
| FR-006 | Yes | T007, T023 | Lab-only until deploy, as the spec now records |
| FR-007 | Yes | T006, T009 | |
| FR-008 | Yes | T006, T024 | |
| FR-009 | Yes | T012, T013, T014, T017, T018, T019 | |
| FR-010 | Yes | T011, T012 | Encrypted success path needs the `e2ee` gate |
| FR-011 | Yes | T011, T013 | Encrypted success path needs the `e2ee` gate |
| FR-012 | Yes | T011, T014 | Encrypted success path needs the `e2ee` gate |
| FR-013 | Yes | T015, T016, T017 | |
| FR-014 | Yes | T015, T017 | |
| FR-015 | Yes | T011, T012, T013, T014, T015, T016, T017 | Encrypted tool tests need the `e2ee` gate |
| FR-016 | Yes | T005, T006, T020 | |
| FR-017 | Yes | T006, T010, T011 | |
| SC-001 | Yes | T006, T007, T009, T023 | 2-minute bound is lab-only |
| SC-002 | Yes | T023 | Lab-only until deploy |
| SC-003 | Yes | T005, T006, T009 | |
| SC-004 | Yes | T006, T009 | |
| SC-005 | Yes | T011, T012, T013, T014 | |
| SC-006 | Yes | T015, T016, T017 | |
| SC-007 | Yes | T012, T013, T014, T017, T018, T019 | |
| SC-008 | Yes | T006, T010, T011 | |

## Constitution Alignment Issues

No CRITICAL violation. Principle VII requires E2EE tests to be gated behind `#[cfg(feature = "e2ee")]`. C8 is the remaining HIGH gap against that rule. Principle IX currently ends at `006-bot-turn-signals` and still records `21 + 2`. T002 adds `007-file-wake-tools`, records 29 tools, and bumps the constitution to `2.4.0`. That amendment is required before the feature is done. Principle X is covered by T018. Locked stack versions stay unchanged.

## Unmapped Tasks

None. T001, T021, and T022 are quality-gate tasks from the plan. T002 is the Principle IX amendment. T020 is the DOX update named in the plan.

## Metrics

- Total Requirements: 25 (17 FR + 8 SC)
- Total Tasks: 24
- Coverage %: 100% (25 of 25 have at least one task; FR-006 and SC-002 are lab-only by design)
- Ambiguity Count: 2
- Duplication Count: 2
- Critical Issues Count: 0
- High Issues Count: 1

## Next Actions

Resolve C8 before `/speckit-implement`. The remaining items are LOW.

Suggested commands:

- Manually edit `tasks.md` so T011 and T015 gate the encrypted-room cases with `#[cfg(feature = "e2ee")]`.
- Re-run `/speckit-analyze` after that edit.

Would you like me to suggest concrete remediation edits for the remaining HIGH issue?
