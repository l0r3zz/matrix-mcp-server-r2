# Specification Analysis Report: Bot Turn Signals (Run 2)

**Feature**: `.specify/specs/006-bot-turn-signals/`
**Date**: 2026-12-25
**Prior report**: `spec/Speckit-Analyze-006-Bot-Turn-Signals-20261225.md`
**Artifacts**: `spec.md`, `plan.md`, `tasks.md`, plus `research.md`, `data-model.md`, `contracts/bot-turn-signals.md`, and `quickstart.md`
**Constitution**: `.specify/memory/constitution.md` v2.2.0

This re-analysis follows the I1 and I2 decisions. I1 is per process. I2 is started-turn. Those two HIGH/MEDIUM conflicts are resolved in the spec, tasks, data model, and contract. No CRITICAL issue remains. Remaining findings are MEDIUM or LOW.

## Resolved since Run 1

- **I1**: FR-010 and SC-009 now limit the no-duplicate rule to one process lifetime. A restart may mark a retried event again. This matches research R5 and the in-memory MarkMemory.
- **I2**: FR-006 now places the failure mark on a started turn that posts no model answer, even if the eyes send failed. T017 matches that rule. The turn ends when the existing Agent Zero call returns, fails, or reaches its timeout.

## Findings

| ID | Category | Severity | Location(s) | Summary | Recommendation |
|----|----------|----------|-------------|---------|----------------|
| C1 | Coverage | MEDIUM | spec.md FR-012, SC-007; plan.md Testing; tasks.md T020, T022 | Encrypted-room marks are required. The plan leaves that check to the lab, and T022 leaves the lab unrun until deploy is asked. | Add an `e2ee` test, or record FR-012 as lab-only until deploy. |
| C2 | Coverage | MEDIUM | spec.md FR-002, US1 scenario 3; tasks.md T006 | The two-member unprefixed prompt is in the spec. T006 does not name that case. Quickstart lab step 4 covers it. | Add the two-member case to T006, or record it as lab-only. |
| C3 | Coverage | MEDIUM | spec.md FR-013; tasks.md | No task checks that `BOT_ENABLED` false posts no typing notice and no mark. | Add a test that the handler stays off and sends no mark. |
| C4 | Coverage | MEDIUM | spec.md FR-002; tasks.md T007, T012 | US1 tests check that an early image refusal sends no mark. The started-image `👀` assertion is only in US2 T012. | Add the started-image eyes check to a US1 test. |
| C5 | Coverage | MEDIUM | spec.md edge case, two in-flight prompts; tasks.md | No task tests that two in-flight prompts mark two events. | Add that case to T006 or T011. |
| C6 | Coverage | MEDIUM | spec.md FR-006; tasks.md T015, T017 | T017 implements the failure mark even if the eyes send failed. No test covers a failed eyes send followed by a failed turn. | Add that case to T015. |
| F1 | Inconsistency | MEDIUM | tasks.md T003, T005 | T005 is marked `[P]` with T003, but both edit `src/bot/state.rs`. | Remove `[P]` from T005. |
| I3 | Inconsistency | MEDIUM | research.md R4 rationale; spec.md FR-006 | The R4 decision matches the started-turn rule. The rationale still says FR-006 ties the failure mark to a turn that received the eyes mark. | Update the R4 rationale to the started-turn wording. |
| I4 | Inconsistency | LOW | tasks.md data-model quote; data-model.md | The task header still quotes `❌` without "even if `👀` was not sent." The data model includes that clause. | Refresh the verbatim quote in `tasks.md`. |
| I5 | Inconsistency | LOW | spec.md US3 independent test; FR-006 | The US3 independent test still expects each failed message to show eyes and the failure mark. FR-006 no longer requires the eyes mark to be visible. | Soften the independent test to require the failure mark, and eyes only when the eyes send succeeded. |
| C7 | Coverage | LOW | spec.md SC-001; tasks.md T006 | SC-001 requires the eyes mark within 10 seconds. No automated task measures that bound. | Keep it as a lab timing check. |
| A1 | Ambiguity | LOW | spec.md Assumptions; plan.md Summary | The spec says each mark is a single character. The plan uses `👀`, `✅`, and `❌`. | Name the three emoji keys in the spec assumptions. |
| D1 | Duplication | LOW | spec.md FR-003, FR-007 | FR-007 restates the fast-command case already covered by FR-003. | Keep FR-007. |
| U1 | Underspecification | LOW | spec.md FR-011; tasks.md T018 | T018 covers a failed reaction send. Typing-update failure stays on the current path and has no new task. | Note in T018 that the existing typing failure path stays unchanged. |

## Coverage Summary

| Requirement Key | Has Task? | Task IDs | Notes |
|-----------------|-----------|----------|-------|
| FR-001 | Yes | T006, T008, T009 | |
| FR-002 | Partial | T008, T009, T012 | Two-member case is lab-only. Started-image eyes assertion is in US2 |
| FR-003 | Yes | T006, T007, T010 | |
| FR-004 | Yes | T011, T013, T014 | |
| FR-005 | Yes | T011, T013 | |
| FR-006 | Yes | T015, T016, T017 | Eyes-send failure is implemented, not separately tested |
| FR-007 | Yes | T006, T010 | |
| FR-008 | Yes | T007, T009 | |
| FR-009 | Yes | T007, T010 | |
| FR-010 | Yes | T003, T005, T011 | Per-process rule matches the tasks |
| FR-011 | Yes | T004, T018 | |
| FR-012 | Partial | T020, T022 | Lab deferred |
| FR-013 | No | | Existing `BOT_ENABLED` gate is assumed |
| FR-014 | Yes | T006, T010 | |
| FR-015 | Yes | T004, T006 | |
| FR-016 | Yes | T017, T021 | |
| SC-001 | Partial | T006, T008 | 10-second bound is not automated |
| SC-002 | Yes | T011, T013 | |
| SC-003 | Yes | T006 | |
| SC-004 | Yes | T012 | |
| SC-005 | Yes | T015, T016 | |
| SC-006 | Yes | T006 | |
| SC-007 | Partial | T022 | Lab deferred |
| SC-008 | Yes | T006 | |
| SC-009 | Yes | T011 | Per-process rule matches the tasks |

## Constitution Alignment Issues

No MUST conflict. T002 still carries the planned Principle IX amendment from `2.2.0` to `2.3.0`. Implementation has not started.

## Unmapped Tasks

- T001, T002: crate pin and constitution amendment
- T019: AGENTS.md updates
- T020: fmt, clippy, and both test builds
- T021: YAML and version check
- T022: lab checks stay unrun until asked

## Metrics

- Total Requirements: 25 (16 FR + 9 SC)
- Total Tasks: 22
- Coverage: 23 of 25 requirements have at least partial task coverage (92%). Full coverage is 19 of 25 (76%) if partial rows are excluded.
- Ambiguity Count: 1
- Duplication Count: 1
- Critical Issues Count: 0
- High Issues Count: 0

## Next Actions

No CRITICAL or HIGH issue remains. Implementation may proceed. The MEDIUM items are coverage and wording cleanups, not blockers.

Would you like concrete remediation edits for the top remaining issues?
