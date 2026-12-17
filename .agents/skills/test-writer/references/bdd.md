# Executable Given/When/Then scenarios

Take one user-visible promise per scenario. A named test with explicit setup, action and assertions is enough; use feature files and step definitions only if the project already runs them. Keep all steps in the same independently runnable case.

## Map the gap

For each promised journey, record its **Given** (state and relevant identity), **When** (user action or event), and **Then** (observable response and resulting state). Find the existing test, not just a similar title. Distinguish missing coverage, partial coverage at a lower boundary and a scenario already exercising the right path. Track execution separately.

For example, a unit test returning `Insufficient` doesn't show that the CLI exits with the documented code or preserves a file. Add the CLI case; don't reproduce the decision in a test-only command handler.

## Example: real CLI with isolated storage

Suppose `stock` reads a decimal count from `stock.txt` in its working directory. `take 4` against 3 units must exit 2, write a specific diagnostic to stderr, produce no stdout and leave the file untouched. This Rust integration example assumes the package owns that binary and already uses `tempfile`.

```rust
use std::{fs, io, process::Command};

#[test]
fn take_preserves_stock_when_the_request_exceeds_supply() -> io::Result<()> {
    // Given
    let dir = tempfile::tempdir()?;
    let stock = dir.path().join("stock.txt");
    fs::write(&stock, b"3\n")?;

    // When
    let output = Command::new(env!("CARGO_BIN_EXE_stock"))
        .current_dir(dir.path())
        .args(["take", "4"])
        .output()?;

    // Then
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stderr, b"requested 4, available 3\n");
    assert!(output.stdout.is_empty());
    assert_eq!(fs::read(stock)?, b"3\n");
    Ok(())
}
```

Pair it with a successful withdrawal at the limit: given a fresh count of 3, take 3, expect exit 0 and a subsequent read of 0. If the storage format is private, use the public read command instead of asserting bytes. If only an error code is stable, don't freeze incidental wording.

## Translate the boundary, not the syntax

| Entry point | Given | When | Then |
|---|---|---|---|
| HTTP API | local app with real middleware, item A has 3 units | submit a reservation of 2 | check the specified status and body for A; a new GET shows 1 |
| Browser | isolated context, empty saved list | save the named item | find it once by accessible name after reload, not just in a transient toast |
| Library | opened store, record at revision 7 | submit an update based on revision 6 | typed conflict identifies revision 7; reopen and verify the original record |
| Event consumer | one applied event with a stable ID | deliver the same event again | count and published effects match the documented replay policy |

Use the existing runner: one Rust integration test, one Go `t.Run` per row, or one JavaScript/TypeScript `test` with awaited actions and assertions. For a Python CLI test, use a per-test directory and `subprocess.run` with an argument list, captured streams and a timeout. Don't split steps across order-dependent tests. A handler-only test isn't HTTP end to end; a simulated browser response doesn't establish persistence.

## Keep the evidence meaningful

- Cover success, rejection and the boundary where they switch. Add denial without side effects, repeated requests, recovery or competing writes only where those guarantees apply. For races, coordinate readiness with a barrier or event and check the allowed final outcomes, not a guessed interleaving.
- Reuse local builders and immutable fixtures. Give each case a new directory, transaction, namespace or browser context. Control clocks and random inputs; await observable readiness with a deadline instead of sleeping. Ensure teardown also runs on failure.
- If an external dependency cannot be exercised locally, test the real adapter against a controlled contract fixture when possible. Report the external journey as unverified. Never substitute a fake for the very behavior under test.
- When execution is authorized, select the scenario and nearby regressions by target and name. For example, if the Rust case above lives in `tests/cli.rs`, run `cargo test -p stock --test cli take_preserves_stock_when_the_request_exceeds_supply -- --exact` from that workspace. Use the actual package and full test path.
- On failure, distinguish setup, a wrong expectation and a production defect. Correct only what is in scope. A flaky result remains unresolved until its cause is addressed. Don't ignore a case or bless the current output to make it pass.

Report **promise → test location → boundary actually exercised → observed result or blocker**. Cite the command and relevant runner evidence without sensitive data. If the case was only drafted or a dependency was substituted, say so explicitly.
