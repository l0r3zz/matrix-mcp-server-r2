# Specification Analysis Report: File Wake and Room Tools (r2)

**Feature**: `.specify/specs/007-file-wake-tools/`
**Date**: 2026-12-26
**Pass**: Re-run after the five HIGH remediations from `spec/Speckit-Analyze-007-File-Wake-Tools-20261226.md`
**Artifacts**: `spec.md`, `plan.md`, `tasks.md`, plus `research.md`, `data-model.md`, `contracts/file-wake.md`, `contracts/room-tools.md`, and `quickstart.md`
**Constitution**: `.specify/memory/constitution.md` v2.3.0

This analysis is read-only against the feature artifacts. The previous HIGH issues I1 through I5 are resolved. No CRITICAL constitution violation was found. One HIGH issue remains: FR-004 still says an oversized file must not start evaluation, while a downloaded oversize file starts the turn first.

## Resolved from the previous pass

| Previous ID | Status | Evidence |
|-------------|--------|----------|
| I1 | Resolved | FR-001, SC-001, and the spec assumption now require the saved path and one `{filename, base64}` attachment. T006 and T008 match. |
| I2 | Resolved | FR-005 now says do not call the evaluator, and a started turn sends the failure mark. T006, T009, R6, and the plan match. |
| I3 | Resolved | T004 adds a silent `FilePrompt` arm. The Phase 2 checkpoint expects `cargo test` to pass. |
| I4 | Resolved | T012, T013, T014, and T017 update the tool-list test to 26, 27, 28, and 29. |
| I5 | Resolved | T016 and R8 now decrypt encrypted room events on the wait observer, including when bot handlers are off. |

## Findings

| ID | Category | Severity | Location(s) | Summary | Recommendation |
|----|----------|----------|-------------|---------|----------------|
| I6 | Inconsistency | HIGH | spec.md FR-004 L93; spec.md edge case L71; tasks.md T009 L82; data-model.md FileStop L50; plan.md Performance Goals L27 | FR-004 says a file larger than 10 megabytes MUST NOT start evaluation. T009 starts the turn, then refuses a downloaded length over the limit and sends `❌`. The plan names only a declared oversize refusal before the turn. A missing `info.size` can still produce a downloaded oversize file after the turn starts. | Clarify FR-004 the same way as FR-005: a declared oversize file does not start a turn; a downloaded oversize file after the turn starts posts the too-large error, sends the failure mark, and does not call the evaluator. |
| C1 | Coverage | MEDIUM | spec.md FR-006, SC-002; tasks.md T006, T023; quickstart.md | Encrypted and unencrypted file prompts must produce the same kind of result. T006 is a plain wiremock check. T023 leaves the encrypted lab check unrun until deploy. | Keep the lab check and say FR-006 is lab-only until deploy, or add an `e2ee` wiremock case. |
| C2 | Coverage | MEDIUM | spec.md FR-015; tasks.md T011, T012, T013, T014, T015, T017 | FR-015 requires all four tools to work in encrypted and unencrypted rooms. T012 names the encrypted-room checks for `react_to_message`. Edit, redact, and wait tasks do not name that check. T016 now covers encrypted wait delivery. | Add the encrypted-room success path to T011 and T015, or record it as lab-only in T023. |
| C3 | Coverage | MEDIUM | spec.md edge case caption L74; tasks.md T006 | The spec says a caption on a two-member file is the prompt text. T006 covers an empty body and a filename-only body, not a real caption. | Add the caption case to T006. |
| C4 | Coverage | MEDIUM | spec.md edge case second file L76; tasks.md | The spec says a second file while the first is still being evaluated gets its own answer or error. No task tests that. | Add that case to T006. |
| C7 | Coverage | MEDIUM | tasks.md T006, T009; data-model.md FileStop L50 | T009 refuses a downloaded length over `10_485_760` after the turn starts. T006 tests a declared oversize file and a failed media GET, not a downloaded oversize file. | Add the downloaded-oversize case to T006. |
| A1 | Ambiguity | MEDIUM | spec.md FR-004, SC-001; plan.md Constraints; tasks.md header | The spec says 10 megabytes. The plan and tasks define that as `10_485_760` bytes. The image path uses `10_000_000`. | Put `10_485_760` in the spec assumptions so implementers do not reuse the image cap. |
| U2 | Underspecification | MEDIUM | spec.md FR-001; tasks.md T009 L82 | FR-001 requires the saved path and one Agent Zero attachment. T008 adds the attachment. T009's success path says call the evaluator with the caption and the saved path, and does not name the attachment. | Add the attachment to T009's success path, or say T009 uses the T008 evaluator POST. |
| C6 | Coverage | LOW | spec.md SC-001; tasks.md T006, T023 | SC-001 requires one room answer within 2 minutes. No automated task measures that bound. | Keep it as a lab timing check. |
| D1 | Duplication | LOW | spec.md FR-003, FR-016 | FR-016 restates that image-prompt rules stay unchanged, which FR-003 already requires. | Keep both. FR-016 is the broader freeze rule. |
| D2 | Duplication | LOW | tasks.md T017, T019 | T017 already updates the tool-list test to 29 names. T019 repeats that 29-name update in polish. | Keep T019 as a confirmation, or drop the duplicate update. |
| A2 | Ambiguity | LOW | tasks.md T003, T004, Parallel Opportunities | The parallel section says T003 with T004. Neither task is marked `[P]`. | Mark both `[P]`, or drop that parallel claim. |
| A3 | Ambiguity | LOW | research.md R8 L73 | R8 now states the plain and encrypted observer path, then repeats that the observer publishes decrypted `m.room.message` events. | Drop the repeated sentence. |
| U1 | Underspecification | LOW | tasks.md T003; src/bot/trigger.rs Incoming | T003 says copy raw file content the same way an image copies `image_content`. It does not name the new field. | Name the field, for example `file_content`, in T003. |
| C5 | Underspecification | LOW | spec.md FR-013; tasks.md L40; contracts/room-tools.md | Spec FR-013 says a qualifying reply is a later message. Tasks, the data model, and the room-tools contract say a later `m.room.message`. | Align FR-013 with the `m.room.message` wording. |

## Coverage Summary

| Requirement Key | Has Task? | Task IDs | Notes |
|-----------------|-----------|----------|-------|
| FR-001 | Yes | T004, T006, T007, T008, T009 | Path and attachment are in the spec. T009 success wording omits the attachment |
| FR-002 | Yes | T004, T005, T006, T009 | |
| FR-003 | Yes | T005, T006 | |
| FR-004 | Partial | T006, T007, T009 | Declared oversize matches. Downloaded oversize starts the turn first |
| FR-005 | Yes | T006, T009 | Spec now matches start-then-download |
| FR-006 | Partial | T007, T023 | Encrypted file wake is lab-only |
| FR-007 | Yes | T006, T009 | |
| FR-008 | Yes | T006, T024 | |
| FR-009 | Yes | T012, T013, T014, T017, T018, T019 | Tool-count test now updates as each tool lands |
| FR-010 | Yes | T011, T012 | |
| FR-011 | Yes | T011, T013 | |
| FR-012 | Yes | T011, T014 | |
| FR-013 | Yes | T015, T016, T017 | Tasks define a later `m.room.message` |
| FR-014 | Yes | T015, T017 | |
| FR-015 | Partial | T012, T016, T023 | Encrypted edit, redact, and wait success paths are unnamed in tests |
| FR-016 | Yes | T005, T006, T020 | |
| FR-017 | Yes | T006, T010, T011 | |
| SC-001 | Yes | T006, T007, T009, T023 | 2-minute bound is lab-only |
| SC-002 | Partial | T023 | Lab-only |
| SC-003 | Yes | T005, T006, T009 | |
| SC-004 | Yes | T006, T009 | Download-failure mark is now in the spec |
| SC-005 | Yes | T011, T012, T013, T014 | |
| SC-006 | Yes | T015, T016, T017 | Encrypted wait delivery is now in T016 |
| SC-007 | Yes | T012, T013, T014, T017, T018, T019 | |
| SC-008 | Yes | T006, T010, T011 | |

## Constitution Alignment Issues

No CRITICAL violation. Principle IX currently ends at `006-bot-turn-signals` and still records `21 + 2`. T002 adds `007-file-wake-tools`, records 29 tools, and bumps the constitution to `2.4.0`. That amendment is required before the feature is done. Principle I is satisfied if existing tool names stay stable. Principle X requires `spec/matrix-mcp-v1-v2.yml` to gain the four tools; T018 does that. Locked stack versions stay unchanged.

## Unmapped Tasks

None. T001, T021, and T022 are quality-gate tasks from the plan. T002 is the Principle IX amendment. T020 is the DOX update named in the plan.

## Metrics

- Total Requirements: 25 (17 FR + 8 SC)
- Total Tasks: 24
- Coverage %: 84% (21 of 25 fully covered; FR-004, FR-006, FR-015, and SC-002 are partial)
- Ambiguity Count: 3
- Duplication Count: 2
- Critical Issues Count: 0
- High Issues Count: 1

## Next Actions

Resolve I6 before `/speckit-implement`. The MEDIUM items can be fixed in the same pass.

Suggested commands:

- Manually edit `spec.md` for I6 and A1.
- Manually edit `tasks.md` for C2, C3, C4, C7, and U2.
- Re-run `/speckit-analyze` after those edits.

Would you like me to suggest concrete remediation edits for the top 1 issue?
