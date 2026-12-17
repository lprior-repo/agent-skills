---
name: workspace-lifecycle
description: "Park, resume, protect or hand off Git worktrees, isolated clones and temporary checkouts. Land changes, reconcile a branch or publish when requested. Includes local target-reaper idle checkout risk. Not ordinary file edits, disk cleanup or permission to push."
---

# Preserve work before changing its location

Choose the requested endpoint: **resume**, **park or hand off**, **commit**, **publish**, or **merge**. Permission for one is not permission for all of them. A handoff can be an accurate status report without any mutation. Don't move someone else's work, update issues, stash, discard, prune or publish merely to produce a clean status.

## Establish identity and risk

Identify the intended checkout, branch or detached revision, base, upstream and outstanding work. For Git, scoped observations include `git -C "$dir" status --short --branch`, `git -C "$dir" rev-parse HEAD` and `git -C "$dir" worktree list --porcelain`. Distinguish your edits, unrelated work, staged changes and untracked files. Check for an unfinished merge or rebase before changing state. Don't assume the default branch is named main.

**Idle checkout risk:** check local retention policies. For example, an hourly `target-reaper-sweep.timer` may warn at 10 hours and remove checkouts at 12 hours, even with uncommitted changes. Treat the live policy and most recent report as authoritative. Check the exact path in `~/.local/state/target-reaper/at-risk.txt` if available; consult `sweep.log` and `runs.log` in that directory for removals. A missing, stale or empty report is not a lease. Worktrees, isolated clones and temporary copies can all be at risk. Build artifacts and unique source edits are not interchangeable.

- **Resume:** confirm the expected path, repository and revision before editing. If missing, distinguish deletion from a move. Locate the recorded commit or remote branch. Recreate in an unused path only with authority, using the recorded revision rather than today's default branch. Don't claim that restores uncommitted work. If the sole copy is missing, stop and identify recovery options.
- **Park:** name the durable recovery point and what it excludes. A commit in a disposable clone may disappear with the clone. Prefer an authorized durable branch or approved private backup outside the sweep scope. If unique edits remain at risk without permission to preserve them, surface that immediately; don't silently touch files, disable timers or publish the user's work.

## Land only the selected changes

1. Establish the exact intended changes and destination. Apply the project's checks to the changed behavior, including affected callers. Report failures and unrun requirements. Do not change unrelated code or open tracker tickets by default.
2. When asked to commit, use the host's selective commit mechanism. Preserve existing staged and unstaged work. Record the resulting revision. If the tool cannot separate ownership, stop before combining edits.
3. When authorized to publish, confirm the remote and ref. Protect private files and obey branch protections. Treat a non-fast-forward or conflict as new state, not a transient network failure. Inspect divergence and resolve only within scope; never force-push to get past it. After a timeout, reconcile the remote revision before retrying. Bound retries for genuinely transient failures.
4. When asked to merge, respect required checks and the established merge queue. Resolve conflicts against both intended behaviors and verify the resulting changes. A queued PR is not merged. Confirm the target actually contains the result before claiming success. Cleanup and issue changes need separate authority and verified ownership.

## Handoff

Report branch and durable revision or explicit lack of one, verification scope and results, whether work is local, published, queued or merged, any at-risk files, and the next concrete action. A temporary path alone is not a recovery point. No report file is required unless requested.
