# Design and migrate Moon tasks

Check the installed Moon version and schema before proposing YAML. Describe the effective task, not just an inherited fragment. Start from a nearby working task; merge precedence, file-group roots, command working directories and target names can change the result.

## Draw the dependency boundary

- Select one project for a workspace-wide Cargo action, or package-specific tasks for genuinely independent crates. Do not run `cargo test --workspace` separately for every crate. A task should not recursively invoke the same CI graph that schedules it.
- Give each action one responsibility. Declare upstream dependencies explicitly; use a dependency-only grouping task for an aggregate when supported. Keep interactive servers, installs with side effects, releases and publishing out of ordinary check pipelines.
- Include all files that affect the result: relevant source, manifests, lockfile, build scripts, generators, environment selectors and shared configuration. Use the repository's v2 file groups, inputs, outputs and toolchains. Don't share a mutable target tree as one portable output. Cache only deterministic artifacts with defined ownership.
- For v1 migrations, compare each old target with its v2 command, inherited options, selection rules and outputs. Resolve obsolete toolchain or remote keys with the installed schema; do not mechanically rename undocumented keys. Compare a focused target on the same input before expanding scope.

## Rust gates

| Intent | What the selected task should prove |
| --- | --- |
| `fmt` | The relevant formatted source passes check mode without editing it |
| `check` | The intended package and feature set compile |
| `lint-src` or `clippy` | Production targets meet the configured zero-warning standard |
| `test` | Relevant behavior and caller assertions actually executed |
| source length | The configured file set respects its limit; generated exclusions match policy |

For an applicable Rust package, a source-only lint command may use `cargo clippy --lib --bins --examples -- -D warnings -W clippy::all` with only targets that exist. Keep repository-specific lint groups and feature flags. Don't turn test implementation style into a new production gate. Correctness still requires meaningful failure assertions.

## Selection and CI

Check the base and head revisions in CI, available Git history, touched files, project boundaries and relevant graph relationships. Inspect the actual scheduled targets. A successful run with no selected checks cannot establish a required test result. When a task is unexpectedly skipped, inspect the task selector, affected filtering, inherited `runInCI` and dependency status before changing a workflow.

Use the smallest example that distinguishes the old and new graph: a change to a shared schema should invalidate its consumers; an unrelated project's README need not rebuild a binary. For an approved full run, verify that required tasks actually entered the graph.
