# Focused async verification

Pick the smallest check that can distinguish the intended behavior from a plausible failure. For a snippet or read-only review, trace the sequence and label predictions; don't claim execution. For a project, use the existing test runner, runtime features and target selection when execution is authorized.

| Suspected failure | Force the boundary | Observe the contract |
|---|---|---|
| Dropped payload | Fill the bounded queue and expire the next reservation. | Recover the exact unsent item; drain only the original contents. |
| Duplicate output | Pause after a short write, cancel, then resume. | Compare final bytes, not just length, against the original input. |
| Detached child | Hold a sibling at a barrier while another child fails. | Observe both outcomes and release of the sibling's resources before shutdown returns. |
| Permit leak or premature release | Hold a started blocking closure, then time out its waiter. | No replacement starts until the closure exits; capacity returns afterward. |
| Retry overruns | Consume most of the deadline during queueing, then return a retryable error. | No new attempt after expiry; the result identifies the failing stage. |

Use explicit readiness signals, not wall-clock sleeps. Paused Tokio time requires `test-util` and a current-thread runtime. It advances timers, not blocking I/O or `std::time::Instant`. Bound every potentially hanging test independently of the component under test.

## Example: full queue with a deadline

Place this case beside the `enqueue` example, with Tokio macros, runtime, time, sync and test utilities enabled. The receiver stays open and idle until the deadline passes; the runtime can advance virtual time automatically.

```rust
#[tokio::test(start_paused = true)]
async fn timed_out_job_is_returned_not_delivered() {
    let (tx, mut rx) = mpsc::channel(1);
    assert!(tx.try_send(17).is_ok());
    let until = Instant::now() + std::time::Duration::from_secs(1);
    let result = enqueue(&tx, 23, until).await;
    assert!(matches!(result, Err(Rejected::FullAtDeadline(23))));
    assert!(Instant::now() >= until);
    drop(tx);
    assert_eq!(rx.recv().await, Some(17));
    assert_eq!(rx.recv().await, None);
}
```

For an existing Cargo library target, substitute its actual package and fully qualified test name:

```sh
cargo test -p "$package" --lib "$test_name" -- --exact
```

Check that the intended test actually ran. If a guard may cross suspension, inspect its lexical lifetime and consider scoped Clippy checks for `await_holding_lock` and `await_holding_refcell_ref`. A clean lint cannot establish cancellation safety.

For performance questions, compare the same workload, concurrency, runtime and build profile. Separate queue wait from execution time; measure tail latency, peak outstanding tasks and retained bytes. Report the measured difference or missing baseline, not a conclusion inferred from a dependency or source match.
