# Opt-in Rust verification harness

Only when explicitly asked to create or change the project's gates. An audit, a test failure or a request to verify a patch does not authorize installing hooks. Keep the person or process approving the gates independent of the setup work.

## Choose the enforceable promise

Inspect existing scripts, supported toolchain, workspace tasks and CI. Name the failure that must stop delivery. Reuse the project's command; don't duplicate an entire CI pipeline in a stop hook. Use [layer examples](layer-configs.md) selectively for boundaries, compile-fail tests, lints, snapshots and coverage. Examples are illustrative, not permission to install tools, change warning policy, bless output or add unrelated gates.

For an explicitly requested `scripts/verify.sh`, adapt this example to the actual package and existing **non-empty** test target. Resolve the root relative to the script, not the caller. Keep target selection explicit; use only compatible features. A missing command or target must fail.

```bash
#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")/.."
package=${VERIFY_PACKAGE:?set the package name}
suite=${VERIFY_SUITE:?set an existing integration test target}
cargo fmt --check -p "$package"
cargo clippy --locked -p "$package" --lib -- -D warnings
cargo test --locked -p "$package" --test "$suite"
```

Choose `--lib` only for a library. For a permanent gate pin the intended selection in trusted project configuration. If zero tests can exit successfully, require a runner with fail-on-empty selection or inspect its structured results for executed cases. Do not equate the sample's exit status alone with coverage. Keep any required slow checks in their appropriate CI lane.

## Stop hooks are a separate opt-in

Confirm the host, event schema, working directory, timeout and blocking exit convention. Use a project-scoped hook only when supported. Merge with existing entries without replacing the user's rules. Never install a global hook, overwrite instructions, create cross-agent symlinks or depend on a shared `/tmp` pass file. Do not run untrusted repository scripts automatically.

For a host whose documented Stop event blocks on exit 2 and forwards stderr, a project-root wrapper can use:

```bash
if ! ./scripts/verify.sh >&2; then
  printf '%s\n' 'Verification failed; inspect the first failing check.' >&2
  exit 2
fi
```

Use the host's loop guard for repeated stop events. If the host has no suitable blocking contract, offer an explicit check instead. Test a real passing case, a deliberate failure in a disposable fixture, missing prerequisites, and the hook's actual block and recovery behavior before claiming enforcement. Record how to remove only the entries you added. Never report a shell-only test as a live hook test.
