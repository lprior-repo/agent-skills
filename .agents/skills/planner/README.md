# Planner

`planner` is a standalone Rust CLI. It reads the existing YAML sessions in `~/.local/share/planner/sessions/`. It requires `cue` for task validation and `bd` for tracker operations. Git supplies the repository root and name when available. Run tracker commands in the intended initialized Beads repository.

## Build and install

```bash
cd "$HOME/.agents/skills/planner"
cargo build --locked --release --target-dir target
install -m755 target/release/planner ./planner
mkdir -p "$HOME/.local/bin"
ln -sfn "$PWD/planner" "$HOME/.local/bin/planner"
```

The task schema and Markdown template are included at compile time. Rebuild after changing either. See `planner --help` for all commands and [SKILL.md](SKILL.md) for the workflow.

## Quick start

```bash
planner init --session-id my-feature --description 'Describe the desired behavior'
planner add-task my-feature task.json
planner show-tasks my-feature
planner quality-gate my-feature
```

When ready to create issues, use `planner process my-feature` and `planner report my-feature`. Resume the same session on failure. `refresh-created` overwrites descriptions. `reset` removes only the local session file. A historical summary without editable task records remains readable but cannot be processed.

## Implementation evidence

For newly generated schemas use `cue vet "$schema" implementation.json -d '#BeadImplementation' -c`. In `code_complete`, supply `implementation_exists`, `tests_exist` and a nonempty `checks` list instead of blanket CI or language-specific flags. For example, a project with only a local test script can record `{"command":"sh tests/import.sh","exit_code":0,"evidence":"Rejected duplicate on row 3; destination unchanged"}` for a check that actually ran. Include all required checks for the target project. CUE verifies record shape, not execution or coverage. Existing generated schemas retain their original contract.
