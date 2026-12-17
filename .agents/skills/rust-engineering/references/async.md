# Async Rust: who finishes the work?

Trace one item from admission to its last observable effect. Identify who owns it before and after each handoff, where it can wait, and who sees failure. Repeat for a dropped caller and a stopping runtime. In a review, stay read-only and cite the triggering sequence at the relevant lines. For a snippet, distinguish visible behavior from assumptions about missing callers.

Check the actual runtime, dependency versions and enabled features. The examples use Tokio; don't introduce a runtime to fix an ownership problem.

## Keep work inside an owner's lifetime

- Borrow futures in the parent if they need not outlive it. `join!` waits for all branches on one task; `try_join!` drops unfinished futures on error. Dropping a `JoinHandle` **detaches** its task, so racing or short-circuiting a collection of handles can leave siblings running.
- For independent children, keep a `JoinSet` and reap with `join_next()` during intake and shutdown. Distinguish `Ok(Err(work_error))` from a `JoinError` caused by panic or cancellation. Record the first failure without abandoning the other joins. A `CancellationToken` signals intent, not completion.
- For `tokio::spawn`, inspect initial captures and state held across suspension: future and output must be `Send + 'static`. End synchronous guard scopes before awaiting. If state must remain `!Send`, consider a supervised `LocalSet` with `spawn_local`. `Arc` alone doesn't make shared mutation safe.

## Bound the backlog, not just execution

A bounded channel plus thousands of spawned senders still retains thousands of payloads. Limit producers, queued bytes, item size and in-flight work. Choose an explicit full-queue policy: wait until a deadline, return the item, or shed only disposable work. For streams, use positive `buffer_unordered(n)` limits or `buffered(n)` when output order matters. Check what downstream collection retains.

Acquire capacity **before** submitting blocking work; move the permit into the `spawn_blocking` closure. A started closure cannot be aborted by Tokio. Bound the underlying operation or arrange cooperative exit. A timeout cannot preempt a non-yielding poll. Check for circular waits, especially a producer holding a permit needed by the consumer.

## Inspect the losing branch

For each [`select!`](https://docs.rs/tokio/latest/tokio/macro.select.html), timeout and early return, ask what dropping the future destroys. A cancelled `read_exact` or `write_all` may already have transferred bytes. Retain the pinned operation or track progress outside it using partial reads/writes. Carry one monotonic deadline through admission, processing, retries and cleanup. A timeout after dispatch does not establish that an effect failed.

**Example: return a local indexing job when admission times out.** Racing `tx.send(job)` against the timer drops the moved job on timeout. Reserve capacity instead:

```rust
use tokio::{sync::mpsc, time::{timeout_at, Instant}};

enum Rejected<T> { FullAtDeadline(T), Closed(T) }

async fn enqueue<T>(tx: &mpsc::Sender<T>, job: T, until: Instant)
    -> Result<(), Rejected<T>>
{
    match timeout_at(until, tx.reserve()).await {
        Ok(Ok(slot)) => { slot.send(job); Ok(()) }
        Ok(Err(_)) => Err(Rejected::Closed(job)),
        Err(_) => Err(Rejected::FullAtDeadline(job)),
    }
}
```

Success means handoff, not indexing. If the caller can drop `enqueue` itself, it still loses `job`; keep ownership outside that race or persist the intent first. For completion, have the worker return an explicit result.

## Close and account

Stop producers, close intake, resolve outstanding permits and drain accepted work according to policy. Apply the grace deadline to borrowed handles, not the only owner. On expiry abort only children safe to drop, then observe joins. Keep unresolved work supervised. Reconcile accepted items against completed, failed, cancelled and outstanding items; mark ambiguous effects for reconciliation.

When execution is authorized, fill a one-slot channel, advance paused time while a second job waits, and verify the original job is returned unchanged and never consumed. Exercise receiver closure and a child failure during drain. Prefer barriers over sleeps. Report the failure path, smallest fix, observed outcomes and untested assumptions.

**Further examples:** [task ownership](structural-correctness.md), [spawning](spawn-discipline.md), [Send and Sync](send-sync-ownership.md), [streams](stream-patterns.md), [cancellation](cancellation-safety.md), [adapter boundaries](hexagonal-boundaries.md), [tracing](observability-reference.md), [focused checks](async-verification-gate.md), [benchmarks](benchmark-patterns.md). Treat examples as illustrative; the pinned API contract governs.
