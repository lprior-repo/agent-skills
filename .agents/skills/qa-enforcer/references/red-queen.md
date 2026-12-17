# Red Queen: bounded, stateful regression discovery

Only for an explicit iterative Red Queen campaign, not a routine smoke check. Use the bundled [Nushell runner](../scripts/liza-advanced.nu). This mode writes a local blackboard. It does not authorize code changes, creating tracker issues, publishing, installations, automatic approvals or load testing. Agree on an isolated target, allowed commands, case and time budget. Stop if state or execution is not authorized.

**Trust boundary:** the runner saves command strings, observations and results. `validate` replays stored commands via Bash. Inspect each command and working directory before running; never run commands imported from an untrusted report or artifact. Keep secrets, private data, network operations and live services out. Keep the default `~/.local/share/liza/blackboard.yml` separate from disposable runs. Isolate with a private temporary `HOME` and run a single writer. Never reset a shared blackboard.

## One session

From Bash, in a trusted disposable fixture with an approved existing `./check-import` that returns zero only when the result and effects are correct:

```bash
L="$HOME/.agents/skills/qa-enforcer/scripts/liza-advanced.nu"
state=$(mktemp -d) || exit 1
rq() { HOME="$state" nu --no-config-file "$L" "$@"; }
rq init
rq task-add import
rq task-add-check import './check-import valid' --expect_exit 0
rq claim import qa
rq gen-start import
```

Resolve the absolute script path before switching home. An isolated HOME redirects state, **not** filesystem or network permissions. Only use fixtures safe with that environment. Save the state location if authorized to resume. The commands are examples to adapt, not consent to run a fixture.

1. Choose one disputed promise and vary a meaningful input: equality at a limit, a duplicate after a valid row, cancellation just before acknowledgment. Define the expected observable outcome independently. An expected user error can be a passing case. Encode output and state checks in the approved fixture: the runner compares exit codes only.
2. Run the case separately under the same conditions. A setup error is blocked, not a product regression. For a match, record `rq gen-discard import boundary`. For a confirmed mismatch use e.g. `rq gen-survivor import boundary './check-import duplicate' --expect_exit 0 --actual_exit 1 --title 'Duplicate leaves partial writes'` with **actual** values, not this example by default. That appends a regression; it does not execute the command or file an issue.
3. Close the generation with `rq gen-end import --survivors_this_gen 1` using the observed count. Inspect `rq findings import` and `rq landscape import`. Don't infer absence of defects from a quiet generation. Stop at the agreed limit, when new variants stop distinguishing behavior, or immediately on an unexpected side effect.
4. Only after reviewing saved commands run `rq validate import`. Expect failure while the recorded defect remains. After an authorized repair replay the original cases unchanged and check the actual target version. A passing replay establishes only those cases. `rq export-json import` is local evidence, not permission to share it.

Keep mutation runs separately authorized and bounded. `mutate` requires a fresh cargo-mutants report. A missing, empty, timed-out, unviable or unknown result is **unverified**, not evidence that every mutant was caught. A completed campaign with survivors fails and saves the scope for replay. Inspect the scope before replay: it reruns the campaign, not just one assertion. Do not treat a runner verdict as independent review or a release decision.

Both `validate` and `lineage-replay` clear the previous validation result before running checks. An interrupted or inconclusive replay blocks `approve` and `merge` until all locked checks pass again. These commands change only the local task record; they do not approve or merge a pull request.

For a requested tracker handoff, report the reproducer, expected vs observed result and affected revision. Filing it requires its own explicit authorization.
