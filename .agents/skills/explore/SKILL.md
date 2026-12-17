---
name: explore
description: "Trace a behavior across a codebase, locate change impact, audit architectural drift or check the Rust 1,000-line policy. For focused investigation and architecture reviews, not routine edits."
---

# Trace one behavior

Start with a question whose answer would change a decision. “Where could a retry duplicate a record?” is more useful than “How does this repo work?” For orientation, give the shortest path from a public entry point to a result and name the best place to start reading. Don't turn a lookup into an audit.

## Build a defensible map

1. Establish the checkout, request and relevant contract. Start at the supplied path, symbol, failing case or public command. Resolve the actual definitions and callers, including generated or feature-gated implementations. Note the manifest and feature selection only if they affect the answer.
2. Trace one successful input and the nearest failure. Find where data changes representation, who makes the decision, the first irreversible effect, and how the outcome reaches a consumer. Follow each important claim to a source location or a concrete observation. Stop expanding when another hop cannot change the recommendation.
3. Find the test that would notice the proposed failure. Say exactly what it asserts and what it misses. An unrun test is evidence of intent, not a pass. Separate observed facts from inference, and identify the smallest missing observation that would settle uncertainty.

Example: a caller sees “save failed” after an export. Trace temporary write → flush → rename → confirmation. A failure before rename may leave the old file intact; failure after rename can leave new content visible. A test that checks only the returned error cannot tell those cases apart. The next useful check reads the destination after each failure.

## When asked about drift

Compare an intended boundary or invariant with the actual dependency, state transition or resource owner. Cite both. Check for policy duplicated across adapters, unvalidated construction paths, two owners of one write, or infrastructure leaking into a pure decision. A long module alone does not prove a design defect.

For the local Rust size rule, use the repository's source-length check or count logical lines including an unterminated last line. Report skipped/generated paths separately. Exactly 1,000 lines is within policy; above 1,000 propose a split at an ownership boundary. Show which callers and visibility rules would change. Do not split smaller files for length alone.

Report findings in order of impact: **promise → counterexample → location → smallest correction → check**. For review only, do not edit. If the user requested repair, preserve public behavior, update callers together and verify the affected boundary. Don't certify unexamined areas.

## Output only what was requested

Default to a short inline answer, not a project dossier. For an explicitly requested scout packet, confirm the existing isolated workspace and issue directory. Read its request, `STATE.md` and `baseline-report.md` when required. Never guess the issue path or write through a link outside the workspace. If a required input is missing, report `DISCOVERY_BLOCKED` and the missing input.

Write only `.beads/<id>/codebase-map.md` (paths, symbols, callers, tests, unknowns and exclusions) and `delivery-scope.jsonl` in the same directory. Follow the repository schema; one nonempty object per line for each affected file/API cluster, with evidence, risk and relevant checks. Verify both files are nonempty, parse each line separately and confirm cited paths. No source, tracker or configuration changes during scouting.
