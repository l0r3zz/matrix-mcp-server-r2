# Specification Analysis Report: File Wake and Room Tools

**Feature**: `.specify/specs/007-file-wake-tools/`
**Date**: 2026-12-26
**Artifacts**: `spec.md`, `plan.md`, `tasks.md`, plus `research.md`, `data-model.md`, `contracts/file-wake.md`, `contracts/room-tools.md`, and `quickstart.md`
**Constitution**: `.specify/memory/constitution.md` v2.3.0

This analysis is read-only against the feature artifacts. No CRITICAL constitution violation was found. Five HIGH issues should be resolved before `/speckit-implement`.

## Findings

| ID | Category | Severity | Location(s) | Summary | Recommendation |
|----|----------|----------|-------------|---------|----------------|
| I1 | Inconsistency | HIGH | spec.md Assumptions L137, FR-001; research.md R5; plan.md Summary; tasks.md T008; contracts/file-wake.md | The spec says the evaluator already accepts a prompt with an attached file path, and FR-001 requires only that saved path. Research, plan, contract, and T008 also send a base64 `attachments` entry because Agent Zero `api_message` accepts only `{filename, base64}`. Principle X says the spec is the source of truth. | Update the spec assumption and FR-001 to require both the saved path and the existing Agent Zero attachment shape. Keep the plan decision. |
| I2 | Inconsistency | HIGH | spec.md FR-005; research.md R6; data-model.md FileStop; tasks.md T006, T009 | FR-005 says an unreadable file MUST NOT start evaluation. R6, the data model, and T009 start the turn with typing and `👀` before download, then post the unreadable error and `❌`. FR-004 is consistent for a declared oversize file, which refuses before the turn starts. | Clarify FR-005: evaluation means the Agent Zero call. A download failure after the turn starts posts the room error and the failure mark. Or change T009 to download before starting the turn. |
| I3 | Inconsistency | HIGH | tasks.md T004, T009, Phase 2 checkpoint; src/bot/dispatch.rs; src/bot/trigger.rs | T004 adds `Decision::FilePrompt`. `dispatch::handle`, `reply_body`, and `claim_after_reply` match on `Decision`. The Phase 2 checkpoint says `cargo test` passes, but US1 handling is T009. Adding the variant without a match arm will not compile. | Make T004 include a silent `FilePrompt` arm in `src/bot/dispatch.rs` and the `Decision` helpers, or move the variant addition into T009 and keep Phase 2 as handler-only. |
| I4 | Inconsistency | HIGH | tasks.md T012, T019; tests/server_tool_list_tests.rs | The live tool-list test asserts 25 names. T012 adds the first new tool in US2. T019 updates the count to 29 in Polish. `cargo test` after US2 or US3 fails until T019. | Update the tool-count test in US2 when the first new tool lands, then again in US3, or move T019 to run with the first tool addition. |
| I5 | Underspecification | HIGH | tasks.md T016; research.md R8; spec.md FR-015; src/bot/mod.rs | T016 says the wait observer publishes decrypted `m.room.message` events and does not depend on bot handlers. Encrypted rooms currently reach the bot through a separate encrypted handler. FR-015 requires `send_and_wait` to work in an encrypted room, including when `BOT_ENABLED` is false. | State in T016 that the observer receives decrypted room messages in both plain and encrypted rooms, and that it registers the encrypted path when the `e2ee` feature is on. |
| C1 | Coverage | MEDIUM | spec.md FR-006, SC-002; tasks.md T006, T023 | Encrypted and unencrypted file prompts must produce the same kind of result. T006 is a plain wiremock check. T023 leaves the encrypted lab check unrun until deploy. | Keep the lab check and say FR-006 is lab-only until deploy, or add an `e2ee` wiremock case. |
| C2 | Coverage | MEDIUM | spec.md FR-015; tasks.md T011, T012, T013, T014, T017 | FR-015 requires all four tools to work in encrypted and unencrypted rooms. T012 names the encrypted-room checks for `react_to_message`. Edit, redact, and wait tasks do not name that check. | Add the encrypted-room success path to T011 and T015, or record it as lab-only in T023. |
| C3 | Coverage | MEDIUM | spec.md edge case caption; tasks.md T006 | The spec says a caption on a two-member file is the prompt text. T006 covers an empty body and a filename-only body, not a real caption. | Add the caption case to T006. |
| C4 | Coverage | MEDIUM | spec.md edge case second file; tasks.md | The spec says a second file while the first is still being evaluated gets its own answer or error. No task tests that. | Add that case to T006. |
| C5 | Underspecification | MEDIUM | spec.md FR-013; data-model.md WaitedReply; tasks.md T017 | A qualifying reply is a later message from another member. The artifacts do not say whether a later `m.file` or `m.image` counts, or only text. | State that any later `m.room.message` from a qualifying sender counts, including file and image events, or restrict the wait to text. |
| A1 | Ambiguity | MEDIUM | spec.md FR-004, SC-001; plan.md Constraints; tasks.md header | The spec says 10 megabytes. The plan and tasks define that as `10_485_760` bytes. The image path uses `10_000_000`. | Put `10_485_760` in the spec assumptions so implementers do not reuse the image cap. |
| C6 | Coverage | LOW | spec.md SC-001; tasks.md T006, T023 | SC-001 requires one room answer within 2 minutes. No automated task measures that bound. | Keep it as a lab timing check. |
| D1 | Duplication | LOW | spec.md FR-003, FR-016 | FR-016 restates that image-prompt rules stay unchanged, which FR-003 already requires. | Keep both. FR-016 is the broader freeze rule. |
| A2 | Ambiguity | LOW | tasks.md T003, T004, Parallel Opportunities | The parallel section says T003 with T004. Neither task is marked `[P]`. | Mark both `[P]`, or drop that parallel claim. |
| U1 | Underspecification | LOW | tasks.md T003; src/bot/trigger.rs Incoming | T003 says copy raw file content the same way an image copies `image_content`. It does not name the new field. | Name the field, for example `file_content`, in T003. |

## Coverage Summary

| Requirement Key | Has Task? | Task IDs | Notes |
|-----------------|-----------|----------|-------|
| FR-001 | Yes | T004, T006, T007, T008, T009 | Path is covered. Base64 attachment is in tasks and not in the spec |
| FR-002 | Yes | T004, T005, T006, T009 | |
| FR-003 | Yes | T005, T006 | |
| FR-004 | Yes | T006, T007, T009 | Spec says 10 megabytes. Tasks use `10_485_760` |
| FR-005 | Partial | T006, T009 | Tasks start the turn before download. Spec says do not start evaluation |
| FR-006 | Partial | T007, T023 | Encrypted file wake is lab-only |
| FR-007 | Yes | T006, T009 | |
| FR-008 | Yes | T006, T024 | |
| FR-009 | Yes | T012, T013, T014, T017, T018, T019 | Tool-count test lags the first new tool |
| FR-010 | Yes | T011, T012 | |
| FR-011 | Yes | T011, T013 | |
| FR-012 | Yes | T011, T014 | |
| FR-013 | Yes | T015, T016, T017 | Qualifying non-text replies are unspecified |
| FR-014 | Yes | T015, T017 | |
| FR-015 | Partial | T012, T023 | Encrypted tool path is incomplete in tasks |
| FR-016 | Yes | T005, T006, T020 | |
| FR-017 | Yes | T006, T010, T011 | |
| SC-001 | Yes | T006, T007, T009, T023 | 2-minute bound is lab-only |
| SC-002 | Partial | T023 | Lab-only |
| SC-003 | Yes | T005, T006, T009 | |
| SC-004 | Yes | T006, T009 | |
| SC-005 | Yes | T011, T012, T013, T014 | |
| SC-006 | Yes | T015, T017 | Encrypted wait depends on I5 |
| SC-007 | Yes | T018, T019 | |
| SC-008 | Yes | T006, T010, T011 | |

## Constitution Alignment Issues

No CRITICAL violation. Principle IX currently ends at `006-bot-turn-signals` and still records `21 + 2`. T002 adds `007-file-wake-tools`, records 29 tools, and bumps the constitution to `2.4.0`. That amendment is required before the feature is done. Principle I is satisfied if existing tool names stay stable. Principle X requires `spec/matrix-mcp-v1-v2.yml` to gain the four tools; T018 does that. Locked stack versions stay unchanged.

## Unmapped Tasks

None. T001, T021, and T022 are quality-gate tasks from the plan. T002 is the Principle IX amendment. T020 is the DOX update named in the plan.

## Metrics

- Total Requirements: 25 (17 FR + 8 SC)
- Total Tasks: 24
- Coverage %: 88% (22 of 25 fully covered; FR-005, FR-006, FR-015, and SC-002 are partial)
- Ambiguity Count: 2
- Duplication Count: 1
- Critical Issues Count: 0
- High Issues Count: 5

## Next Actions

Resolve the five HIGH issues before `/speckit-implement`. The MEDIUM items can be fixed in the same pass.

Suggested commands:

- Manually edit `spec.md` for I1, I2, and A1.
- Manually edit `tasks.md` for I3, I4, I5, C2, C3, and C4.
- Re-run `/speckit-analyze` after those edits.

Would you like me to suggest concrete remediation edits for the top 5 issues?
