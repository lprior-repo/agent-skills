---
name: moon-v2
description: "Configure or troubleshoot Moon v2 workspaces, task graphs, CI reports and Rust builds. Includes moon-agent, .moon/tasks/cache.yml, local action-cache hits and invalidation. Not for unrelated Cargo-only projects."
---

# Moon v2: run the intended task

Start at the repository root. Match the project, command, toolchain, inputs and outputs to the behavior being checked. A green command for a different project, a skipped task and a cache hit are three different outcomes.

## Choose the command

1. Read applicable repository instructions and the actual workspace, task and project configuration. In v2 look for `.moon/workspace.yml`, `.moon/toolchains.yml`, inherited `.moon/tasks/*.yml` and project overrides. Respect a project-specific wrapper before using a generic command.
2. With `.moon/tasks/cache.yml` on this workstation prefer `moon-agent query tasks` and `moon-agent run <project>:<task>`. It fingerprints the compiler and global Cargo config. If unavailable, use `moon query tasks` and `moon run <project>:<task>` where equivalent. Resolve the project ID from configuration, not the checkout's name. In a multi-project workspace target one project, not every matching task.
3. Use the smallest equivalent task. For a mandatory target, don't add `--affected`: that can exclude the very check requested. `moon ci` selects CI-eligible work and belongs only to a requested or required full gate. `moon run :ci` is a different task selector, not a synonym. Check selection, `runInCI`, comparison base and history depth before claiming coverage.
4. If no Moon workspace exists, use the project's own check. Do not initialize, install, provision or publish merely to run a test.

For local conventions, wrapper exceptions and cache diagnostics see [workstation cache](references/workstation-cache.md). For inherited tasks, Rust source checks and migration see [task design](references/tasks.md).

## Diagnose a failure once

- Start with the reported command and existing evidence. If `.moon/cache/ciReport.json` exists, tie it to the current run, revision, selected project and failed action before relying on it. Don't rerun full CI just to collect another copy of a known failure.
- Find the first failed prerequisite, not the final list of skipped dependents. Distinguish workspace parsing, toolchain selection, missing inputs, compiler/test failures, cached output and scheduling. Inspect the failing task's effective command, current working directory, environment names, dependencies and declared outputs. Keep secret values private.
- Repair the cause and rerun that narrow target. Never add lint exemptions, remove assertions, exclude failing files or disable integrity checks to get green. Repeat a full gate only when in scope. Record unresolved failures outside the change without guessing their cause.

Example: a formatting task passes immediately but a changed source file is still unformatted. Check whether the target selected the right package and whether its inputs include that path. A cache hit on an incomplete file set is a task-definition defect. Fix the inputs and demonstrate invalidation rather than deleting everyone's cache.

Report the exact wrapper and target, failed dependency if any, fresh versus reused results, selected coverage and anything not run. Do not call a scoped pass a full CI result.
