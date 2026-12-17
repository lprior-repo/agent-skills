---
name: disk-cleanup
description: "Audit Linux and Omarchy disk pressure, stale Rust build targets and cache use. Identify recoverable space and perform only explicitly authorized cleanup. Preserve source, personal files, Steam, model stores and live data."
---

# Audit disk pressure before deleting anything

A space audit is read-only. Establish the affected filesystem, requested scope and free-space goal. Never assume another workstation's age threshold, cleanup timer or deletion policy applies here.

## Measure the right filesystem

- Use `df -hT -- "$root"` and, for inode pressure, `df -i -- "$root"`. On Btrfs, filesystem usage and exclusive bytes can differ substantially from summed logical sizes because of shared extents and snapshots.
- Start with a known project or cache directory. `du -x -h --max-depth=1 -- "$root"` ranks immediate children but still traverses their contents. Avoid broad scans, overlapping roots and active build trees, especially under I/O pressure. `dust -x -d 1 -n 20 "$root"` is an alternative when available.
- Separate regenerable Cargo targets and compiler caches from user-owned state. Resolve the actual target directory, including custom `CARGO_TARGET_DIR` settings. A shared output pool may also contain checkouts, logs and fixtures. A directory name is not proof of disposability.

## Protect unique and active data

Keep Documents, Downloads, games, model weights, databases, snapshots, backups, source trees, test corpora and evidence out of routine cleanup. Never infer that an idle worktree is disposable. Identify dirty, untracked and unmerged work; an unpushed commit in a disposable clone may be its only copy. Do not stop processes or change timers to free space.

Check for active producers, open files, build locks and retained leases before considering a candidate. If ownership or activity cannot be established, skip the path and report why. Use the repository or service's documented retention procedure for live stores, never a cache purge.

## Preview, then act only within approval

If a local `target-reaper` or scheduled cleanup service exists, inspect its actual configuration, scope and logs. Verify its installed flags and use a scoped list-only preview before any execution. No helper, timer or destructive standing policy is installed by this guide.

Report the exact candidate paths, reasons, estimated exclusive space and exclusions. Obtain explicit authorization for the selected scope before removing anything. Recheck activity and identity just before acting. Prefer the owning tool's bounded cleanup command. Avoid recursive blanket deletion, privilege escalation and package purges. Stop when the goal is met or safe candidates are exhausted.

Compare free space on the same filesystem before and after. Report the measured change separately from logical file sizes, any pending reclamation and the remaining shortfall. Never broaden scope just to reach a target.
