---
name: qa-enforcer
description: "Smoke-test a CLI, HTTP API or user workflow, reproduce regressions and report evidence. Read-only by default. Handle Red Queen campaigns and saved command replay requests, including deciding when replay is unsafe. Not static review or test authoring."
---

# Manual QA

**Default: observe and report.** “Test thoroughly” expands coverage, not permission. Use an existing, trusted target and known read-only operations. Don't edit files, build, install, start services, change permissions, file issues, or mutate records without specific authorization. Check for implicit effects such as first-run initialization or remote calls. A local address, GET method or dry-run label alone doesn't establish safety. Skip uncertain operations and explain what's needed. Exclude destructive tests, load generation and penetration testing.

**Repair only when requested.** Preserve the failing evidence, isolate the cause and make the smallest authorized correction. Permission to edit code doesn't authorize deployment or changes to live data. Recheck the original case against the updated target and a nearby working case when permitted. If the executable still points at the old build, report the fix as unverified. Never change expectations just to pass.

**Red Queen only by explicit request.** For bounded, iterative regression discovery with local state, use the [Red Queen procedure](references/red-queen.md). A normal smoke test never starts this runner. Stateful QA does not authorize edits, issue filing or external side effects. Stop if the target, command list or state directory is not trusted.

## Check the user's outcome

1. Identify the actual binary/version or approved endpoint, input fixture and expected result from the request, documentation, help or API contract. Separate documented expectations from assumptions. Don't guess endpoints or substitute another environment silently.
2. For a smoke check, try the shortest representative success and a safe ordinary failure, such as a malformed numeric filter. For broader coverage map requested flags, subcommands or methods to cases; include boundaries that could change the result. Use the [checklist and command examples](references/checklist.md) as needed.
3. Invoke the public interface with bounded time and input. Inspect the result the user consumes, not just whether the process started. Stop dependent checks on a core failure; stop immediately on unexpected writes, sensitive output or signs of harm. Don't repeat risky actions to gather more evidence.

## Report evidence

Lead with the outcome and scope. For each case give the reproducible command or method and URL, relevant preconditions, expected versus observed behavior, numeric exit code and, for HTTP, response status. Quote decisive stdout/stderr or response excerpts verbatim, labeling omissions and redacting secrets and personal data. Distinguish empty output from unavailable capture.

- **Pass** only for observed behavior matching the contract, including expected errors. **Fail** for an observed mismatch. **Blocked** for missing prerequisites or authority. Mark unrun cases explicitly; static inspection is not a run.
- Rank findings by user impact: critical for unusable core flows, crashes or data exposure; major for wrong results or misleading success; minor for limited usability defects. Describe the next action and any repair with before/after evidence. Don't imply owner acceptance or sign off beyond the cases actually verified.
