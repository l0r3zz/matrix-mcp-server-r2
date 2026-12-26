# Specification Analysis Report: Bot Turn Signals (Run 3)

**Feature**: `.specify/specs/006-bot-turn-signals/`
**Date**: 2026-12-25
**Prior report**: `spec/Speckit-Analyze-006-Bot-Turn-Signals-20261225-Run2.md`
**Artifacts**: `spec.md`, `plan.md`, `tasks.md`, plus `research.md`, `data-model.md`, `contracts/bot-turn-signals.md`, and `quickstart.md`
**Constitution**: `.specify/memory/constitution.md` v2.2.0

This re-analysis follows the MEDIUM remediations. I1 remains per process. I2 remains started-turn. The Run 2 MEDIUM items C1 through C6, F1, and I3 are resolved. No CRITICAL or HIGH issue remains. Remaining findings are LOW.

## Resolved since Run 2

- **C1**: T022 records FR-012 and SC-007 as `@agent0-5` lab checks. The plan and quickstart already leave encrypted-room marks to that lab.
- **C2**: T006 and the quickstart automated list cover the two-member unprefixed prompt.
- **C3**: T023 covers `BOT_ENABLED` false.
- **C4**: T007 asserts `👀` on a started image.
- **C5**: T011 covers two in-flight prompts.
- **C6**: T015 covers a failed `👀` send followed by a failed turn.
- **F1**: T005 is no longer marked `[P]`. It runs after T003.
- **I3**: The R4 rationale uses the started-turn failure-mark rule.

## Findings

| ID | Category | Severity | Location(s) | Summary | Recommendation |
|----|----------|----------|-------------|---------|----------------|
| I4 | Inconsistency | LOW | tasks.md data-model quote; data-model.md | The task header still quotes `❌` without "even if `👀` was not sent." The data model includes that clause. | Refresh the verbatim quote in `tasks.md`. |
| I5 | Inconsistency | LOW | spec.md US3 independent test; tasks.md US3 independent test; FR-006 | Both independent tests still expect each failed message to show eyes and the failure mark. FR-006 does not require the eyes mark to be visible. | Require the failure mark, and eyes only when the eyes send succeeded. |
| C7 | Coverage | LOW | spec.md SC-001; tasks.md T006 | SC-001 requires the eyes mark within 10 seconds. No automated task measures that bound. | Keep it as a lab timing check. |
| A1 | Ambiguity | LOW | spec.md Assumptions; plan.md Summary | The spec says each mark is a single character. The plan uses `👀`, `✅`, and `❌`. | Name the three emoji keys in the spec assumptions. |
| D1 | Duplication | LOW | spec.md FR-003, FR-007 | FR-007 restates the fast-command case already covered by FR-003. | Keep FR-007. |
| U1 | Underspecification | LOW | spec.md FR-011; tasks.md T018 | T018 covers a failed reaction send. Typing-update failure stays on the current path and has no new task. | Note in T018 that the existing typing failure path stays unchanged. |
| I6 | Inconsistency | LOW | quickstart.md Automated checks; tasks.md T007, T011, T015, T023 | The automated list omits the started-image `👀` check, two in-flight prompts, the failed-eyes then failed-turn case, and `BOT_ENABLED` false. The tasks cover those cases. | Add those four cases to the quickstart automated list. |

## Coverage Summary

| Requirement Key | Has Task? | Task IDs | Notes |
|-----------------|-----------|----------|-------|
| FR-001 | Yes | T006, T008, T009 | |
| FR-002 | Yes | T006, T007, T008, T009, T012 | Two-member case is in T006 |
| FR-003 | Yes | T006, T007, T010 | |
| FR-004 | Yes | T011, T013, T014 | |
| FR-005 | Yes | T011, T013 | |
| FR-006 | Yes | T015, T016, T017 | Eyes-send failure is in T015 |
| FR-007 | Yes | T006, T010 | |
| FR-008 | Yes | T007, T009 | |
| FR-009 | Yes | T007, T010 | |
| FR-010 | Yes | T003, T005, T011 | Per-process rule matches the tasks |
| FR-011 | Yes | T004, T018 | |
| FR-012 | Yes | T022 | Lab check on `@agent0-5` |
| FR-013 | Yes | T023 | |
| FR-014 | Yes | T006, T010 | |
| FR-015 | Yes | T004, T006 | |
| FR-016 | Yes | T017, T021 | |
| SC-001 | Partial | T006, T008 | 10-second bound is not automated |
| SC-002 | Yes | T011, T013 | |
| SC-003 | Yes | T006 | |
| SC-004 | Yes | T012 | |
| SC-005 | Yes | T015, T016 | |
| SC-006 | Yes | T006 | |
| SC-007 | Yes | T022 | Lab check on `@agent0-5` |
| SC-008 | Yes | T006 | |
| SC-009 | Yes | T011 | Per-process rule matches the tasks |

## Constitution Alignment Issues

No MUST conflict. T002 still carries the planned Principle IX amendment from `2.2.0` to `2.3.0`. Implementation has not started.

## Unmapped Tasks

- T001, T002: crate pin and constitution amendment
- T019: AGENTS.md updates
- T020: fmt, clippy, and both test builds
- T021: YAML and version check

T022 maps to FR-012 and SC-007. T023 maps to FR-013.

## Metrics

- Total Requirements: 25 (16 FR + 9 SC)
- Total Tasks: 23
- Coverage: 25 of 25 requirements have at least one task (100%). Full coverage is 24 of 25 (96%) if SC-001 stays partial for the 10-second bound.
- Ambiguity Count: 1
- Duplication Count: 1
- Critical Issues Count: 0
- High Issues Count: 0

## Next Actions

No CRITICAL or HIGH issue remains. Implementation may proceed with `/speckit-implement`. The remaining items are LOW wording and lab-timing notes.

Would you like concrete remediation edits for the top remaining issues?
