---
name: planner
description: "Turn a feature or specification into independently testable tasks, or manage a Rust planner session, CUE validation and Beads issue creation. Not needed for a straightforward fix."
---

# Plan the smallest independently useful change

If the user wants a plan, give them a plan. Use the CLI only for a saved session or generated issues. No repository, tracker, model or additional workflow is needed to reason about the work.

## Decide what belongs together

1. State the result in the consumer's terms, the existing behavior that must survive, and one concrete failure. Separate decisions the owner must make from facts the repository can answer.
2. Slice by independently demonstrable outcomes, not by layers. A parser, its caller and an error assertion usually belong together. Split when two outcomes can be accepted independently, have different rollback constraints or exceed four hours each. Name prerequisites by ID and check for cycles. Don't invent scaffolding work.
3. For each task give the entry point, preconditions, result, invariants, excluded effects, a realistic example and a failure that distinguishes a correct implementation from a plausible mistake. Choose the narrowest verification that observes that difference. For irreversible work, include a recovery decision before the write.

Example: “Support import” is too broad. “Reject duplicate row IDs without modifying the destination” is a task: start with an existing record, import a duplicate on the last row, check the diagnostic and compare the destination with its original contents. An exit code alone would miss a partial write.

## Save a draft only when useful

The executable is `planner` or `$HOME/.agents/skills/planner/planner`. It stores YAML in `~/.local/share/planner/sessions`. See [installation](README.md) and [a complete task example](PROMPT.md). Use `planner list`, `planner status SESSION` and `planner show-tasks SESSION` before resuming. Never reuse an unrelated session ID.

```bash
planner init --session-id import-review --description 'Reject duplicate IDs without partial writes'
planner add-task import-review task.json
planner review-task import-review reject-duplicates
planner quality-gate import-review
```

`add-task` accepts one JSON object as a file, inline via `--task-json`, or stdin via `--task-json -`. It runs `cue vet` against the embedded [schema](schemas/task-schema.cue). The rounded review average below 60 fails, 60–79 warns and 80+ passes. Inspect the findings; the score does not prove that the tests catch a bug. `process` does not perform this review.

For a rendered draft use `planner generate-bead SESSION TASK_SLUG`, then `planner show-tasks SESSION` to get the **generated ID**. This writes a companion schema under `.beads/schemas/`; set `BEADS_SCHEMA_DIR` to an isolated directory to avoid a repository write. Inspect `planner show-bead SESSION GENERATED_ID`, `planner validate SESSION GENERATED_ID` and `planner show-errors SESSION`. Validation checks task shape and nonempty output, not implementation. Stop here for a draft.

## Tracker operations are separate

Only with authorization and the intended `bd` tracker confirmed: `planner create SESSION GENERATED_ID` writes one validated issue; `planner process SESSION` generates, validates and creates outstanding issues. Check `planner report SESSION`, `planner show-created SESSION` and live `bd show` using the returned **tracker IDs**. Dependencies are not linked automatically. Establish only approved edges and verify direction.

On interruption preserve the session: the external reference `planner:GENERATED_ID` lets creation reconcile an existing issue. Investigate multiple matches instead of repeating writes. `refresh-created` can overwrite tracker descriptions; preserve edits and confirm scope first. `reset` deletes local session state, not issues or schemas. Neither is a routine retry.

Report the plan or session, blockers and which steps actually ran. Do not equate planning, tracker creation or review with publication.
