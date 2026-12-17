# Workstation build cache

Use these conventions only where the repository opts into `.moon/tasks/cache.yml`. Check the local wrapper and project instructions; the task graph wins over remembered names. Start at the Git root. Use `moon-agent query tasks` to locate the actual ID and `moon-agent run <project>:<task>` to select it. Plain `moon` is the fallback when equivalent and allowed.

## Known differences

- A project ID may differ from the checkout: `clarity-web`, `pipeline` for Track Scrapper, `org-api` for Cloudlease and `stock-screenings` are examples. Resolve IDs at runtime.
- Scarlett contains independently scoped projects. Prefer a single target such as `moon-agent run app:check` or `moon-agent run verified-factory:fmt` when the query confirms it.
- Titan Knight uses its repository's `tools/moon-local`. Track Scrapper requires `moon ci --force` for its full gate only. Never turn that into the default for a narrow check.
- Resolve `lint-src` versus `clippy` per project, rather than assuming all workspaces use identical names.

## Identify which layer answered

A Moon action cache can restore declared outputs without running the compiler. `sccache` may reuse compiler artifacts inside an executed action. Cargo can separately reuse its build graph and incremental outputs. A fast return alone identifies none of them.

The shared local action store uses loopback gRPC at `127.0.0.1:9092`, distinct action namespaces and integrity verification. Respect the configured protocol. Do not expose a listener, switch to external uploads, relax integrity or start a new daemon to diagnose an ordinary build. The configured fallback should execute locally when the service is unavailable. Report a hard cache dependency as a configuration failure rather than a passing check.

## Check an invalidation change

1. Use a small, deterministic task and a disposable fixture. Record the effective command, compiler, features, relevant config fingerprint, selected input files, output digest and observed cache status. Never capture credentials in logs or artifact sets.
2. Reuse the unchanged task once. Confirm its reported hit and restored output, not just reduced wall time.
3. Change one meaningful input in the fixture. Require a miss or different action key and the expected new result. Test changes to compiler, flags, lockfile or shared configuration if those keys changed. Unrelated edits should not invalidate isolated work without a dependency reason.
4. When fresh execution is required for release, test, proof or audit evidence, use the repository's documented uncached path and confirm the action really ran. Don't report a previously produced result as a new test.
