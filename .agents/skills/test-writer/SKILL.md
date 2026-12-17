---
name: test-writer
description: "Plan behavior coverage or explicitly add or extend Rust tests and executable Given/When/Then (BDD) scenarios in any language. Not for running existing checks, exercising a feature end to end, manual QA, independent review or proof audits."
---

# Plan and write behavior tests

Start with the promise a caller relies on. Name a plausible bug and the observation that would distinguish it from correct behavior. If the implementation could return a constant, drop a write or skip a rejection and still pass, strengthen the example.

## Choose the requested output

- **Plan only** — “What cases should we cover?” or “Plan tests for this issue.” Return a coverage matrix and open questions in the reply. No code, file changes or test execution. If explicitly asked to save a plan, write only the requested artifact (typically `test-plan.md`). See [planning](references/planning.md).
- **Run only** — “Exercise the finished feature end to end.” Run existing scoped checks or perform authorized manual QA. Report any missing coverage without editing tests or production code.
- **Write tests** — Only author tests when explicitly asked to add or extend them, e.g. “Add a Rust regression test” or “Extend the property tests.” Use the existing harness. See [Rust examples](references/rust-test-ecosystem.md).
- **Close scenario gaps** — “Add the missing acceptance scenarios.” Map promises to existing tests, then implement the requested Given/When/Then cases through the real user entry point. Use the project's language and runner. For scenario design only, stay in plan mode. See [BDD examples](references/bdd.md).

Tests-only work does not authorize production edits. If asked to fix behavior too, keep the regression case, repair the cause and rerun the affected checks when permitted. Independent review is separate: never approve your own plan or suite, issue a release verdict or claim proof from a passing test.

## Make each test discriminate

1. Read the relevant request, contract, existing plan if present, public caller and nearby tests. Find the actual fixtures, supported features and runner. When the contract is unclear, identify the decision rather than pinning current behavior by accident.
2. Choose the closest boundary that can reveal the bug. Use pure examples for calculations, real components for persistence and interactions, and the actual binary, server or UI for a user journey. Don't count a helper test as end-to-end coverage.
3. **Given** independent starting state, **When** one meaningful action occurs, **Then** assert the exact promised result and effects. Example: given 3 items, requesting 4 returns `Insufficient { available: 3, requested: 4 }` and a fresh read still shows 3. Requesting exactly 3 must succeed; otherwise an always-reject implementation could pass.
4. Keep expected values independent of the code under test. Prefer stable fields, typed errors and observable state over internal calls, debug output, source text, mock echoes, or success flags alone. Include the field or effect that could be wrong even if the status is right.
5. Isolate mutable fixtures, control time and ordering, and clean up after failure too. Use real local dependencies when practical. Substitute only an unavailable or unsafe boundary and state what remains untested. Don't reach live systems, install tools or change dependencies without authorization.

## Evidence, not sign-off

When execution is in scope, use the smallest project check selecting the new case and affected neighbors. Confirm the intended names actually ran; a zero-match filter, ignored test or compilation alone is not a pass. For a bug fix, capture the original behavioral failure when practical, not a setup error. Diagnose failures without weakening assertions, changing the contract or retrying until green.

Return the behaviors and test locations, actual commands and observed results, and any failing, partial, blocked or unrun cases. Distinguish a suggested check from one executed. Never infer whole-suite health from a filtered run.
