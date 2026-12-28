# Specification Analysis Report: Bot Turn Signals

**Feature**: `.specify/specs/006-bot-turn-signals/`
**Date**: 2026-12-25
**Artifacts**: `spec.md`, `plan.md`, `tasks.md`, plus `research.md`, `data-model.md`, `contracts/bot-turn-signals.md`, and `quickstart.md`
**Constitution**: `.specify/memory/constitution.md` v2.2.0

This analysis is read-only against the feature artifacts. No CRITICAL constitution violation was found. One HIGH conflict should be resolved before `/speckit-implement`.

## Findings

| ID | Category | Severity | Location(s) | Summary | Recommendation |
|----|----------|----------|-------------|---------|----------------|
| I1 | Inconsistency | HIGH | spec.md FR-010, SC-009; research.md R5; data-model.md MarkMemory | FR-010 says a repeated delivery of the same triggering event MUST NOT add a second mark. Research R5 says a process restart may send a mark again if the same event is handled again. The spec has no restart exception. | Pick one rule. Either add a spec clarification that the no-duplicate rule is per process lifetime, or persist MarkMemory. Update tasks T003 and T011 to match. |
| I2 | Inconsistency | MEDIUM | spec.md FR-006; tasks.md T017; research.md R4 | FR-006 requires a failure mark when a turn that received an eyes mark ends with no model answer. T017 and R4 also place `❌` when the eyes mark was only attempted. | Align T017 with FR-006, or clarify the spec that a failed eyes send still counts as a started turn. |
| C1 | Coverage | MEDIUM | spec.md FR-012, SC-007; plan.md Testing; tasks.md T020, T022 | Encrypted-room marks are required. Plan and quickstart leave that check to the lab. T022 leaves the lab unrun until deploy is asked. No task asserts an encrypted reaction in CI. | Add an `e2ee` wiremock or keep the lab check and state that FR-012 is lab-only until deploy. |
| C2 | Coverage | MEDIUM | spec.md FR-002, US1 scenario 3; tasks.md T006, T008 | The two-member unprefixed prompt is in the spec. T006 tests a triggered text prompt and does not name the two-member case. Quickstart lab step 4 covers it. | Add the two-member case to T006, or record it as lab-only. |
| C3 | Coverage | MEDIUM | spec.md FR-013; tasks.md | No task checks that `BOT_ENABLED` false posts no typing notice and no mark. The contract says the feature does not run when the flag is off. | Add a short task or test that the handler stays unregistered and sends no mark. |
| C4 | Coverage | MEDIUM | spec.md FR-002; tasks.md T007, T009, T012 | US1 tests check that an early image refusal sends no mark. The assertion that a started image prompt gets `👀` appears only in US2 T012. | Move or copy the started-image `👀` assertion into a US1 test. |
| C5 | Coverage | MEDIUM | spec.md edge case, two in-flight prompts; tasks.md | The spec says two in-flight prompts mark two events. No task tests that one turn does not mark the other message. | Add that case to T006 or T011. |
| F1 | Inconsistency | MEDIUM | tasks.md T003, T005 | T005 is marked `[P]` with T003, but both edit `src/bot/state.rs`. The parallel section also says T005 runs with T003 only after those files are not being edited. | Remove `[P]` from T005, or move the unit test to a separate file. |
| C6 | Coverage | LOW | spec.md SC-001; tasks.md T006 | SC-001 requires the eyes mark within 10 seconds. No automated task measures that bound. | Keep it as a lab timing check, or drop the 10-second bound from the automated claim. |
| A1 | Ambiguity | LOW | spec.md Assumptions; plan.md Summary | The spec says each mark is a single character. The plan uses `👀`, `✅`, and `❌`, which are emoji rather than one Unicode scalar. | Name the three emoji keys in the spec assumptions. |
| D1 | Duplication | LOW | spec.md FR-003, FR-007 | FR-007 restates the fast-command case already covered by FR-003. | Keep FR-007. It is the clearer sender rule. |
| U1 | Underspecification | LOW | spec.md FR-011; tasks.md T018 | T018 covers a failed reaction send. Typing-update failure is already the current `set_typing` path and has no new task. | Note in T018 that the existing typing failure path stays unchanged. |

## Coverage Summary

| Requirement Key | Has Task? | Task IDs | Notes |
|-----------------|-----------|----------|-------|
| FR-001 | Yes | T006, T008, T009 | Start typing and eyes mark |
| FR-002 | Partial | T008, T009, T012 | Image start mark is implemented in US1 and asserted in US2. Two-member case is lab-only |
| FR-003 | Yes | T006, T007, T010 | |
| FR-004 | Yes | T011, T013, T014 | |
| FR-005 | Yes | T011, T013 | |
| FR-006 | Yes | T015, T016, T017 | T017 wording is broader than FR-006 |
| FR-007 | Yes | T006, T010 | |
| FR-008 | Yes | T007, T009 | |
| FR-009 | Yes | T007, T010 | |
| FR-010 | Partial | T003, T005, T011 | In-process redelivery is covered. Restart is contradicted by R5 |
| FR-011 | Yes | T004, T018 | |
| FR-012 | Partial | T020, T022 | Encrypted room is a deferred lab check |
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
| SC-007 | Partial | T022 | Lab only, and lab is deferred |
| SC-008 | Yes | T006 | |
| SC-009 | Partial | T011 | Same restart gap as FR-010 |

Success criteria that need buildable work are SC-001, SC-007, and SC-008. SC-008 has a task. SC-001 and SC-007 are only partly covered.

## Constitution Alignment Issues

No MUST conflict in the current spec, plan, or tasks.

- Principle I: no tool change. T021 keeps the YAML unchanged.
- Principle VII: tasks include unit and wiremock tests, and T020 runs both feature builds.
- Principle IX: the constitution still ends at `005-image-prompt`. T002 adds the `006-bot-turn-signals` roadmap line and the `2.3.0` amendment before implementation. That is the planned amendment, not a silent skip.
- Principle X: spec, plan, and tasks exist. Implementation has not started.

## Unmapped Tasks

These tasks support setup, constitution, docs, and release gates rather than one FR:

- T001, T002: crate pin and constitution amendment
- T019: AGENTS.md updates
- T020: fmt, clippy, and both test builds
- T021: YAML and version check
- T022: lab checks stay unrun until asked

## Metrics

- Total Requirements: 25 (16 FR + 9 SC)
- Total Tasks: 22
- Coverage: 22 of 25 requirements have at least partial task coverage (88%). Full coverage is 18 of 25 (72%) if partial rows are excluded.
- Ambiguity Count: 1
- Duplication Count: 1
- Critical Issues Count: 0
- High Issues Count: 1

## Next Actions

Resolve I1 before `/speckit-implement`. The other findings are MEDIUM or LOW and do not block implementation if the author accepts the current lab-only checks.

Suggested edits, after approval:

1. Add a spec clarification that FR-010 applies for the life of one process, matching research R5.
2. Align T017 with FR-006.
3. Add the two-member, `BOT_ENABLED=false`, started-image, and two-in-flight cases to the tests.
4. Remove `[P]` from T005.

Would you like concrete remediation edits for the top issues?
