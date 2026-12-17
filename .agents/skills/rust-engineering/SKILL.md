---
name: rust-engineering
description: "Write, fix, refactor or debug Rust: Holzmann rules, Scott Wlaschin DDD, typed contracts, Tokio and async cancellation, bounded resources, Clippy, performance and Rust book lookup. Includes explicitly requested Rust verification harness setup (verify.sh). Excludes audits, formal proofs and simply running a binary."
---

# Rust engineering

## Start with the requested outcome

- **Model a domain or eliminate invalid states:** [domain decisions and migrations](references/domain.md). For design-only requests give the terms, invariants, transitions, effects and counterexamples without editing. Distinguish a local type guarantee from a storage or concurrency guarantee.
- **Tokio, futures, streams, Send errors or shutdown:** [async ownership and cancellation](references/async.md). Trace admission, capacity, losing futures, child errors and final drain. A dropped join handle may detach rather than stop the work. Preserve partial progress across cancellation and distinguish a timeout from a known failure.
- **Install a verification harness:** only when explicitly requested, see [project checks and stop hooks](references/agent-harness.md). Changing the checks does not constitute independent review. A normal fix must not install hooks or weaken gates.
- **General changes, diagnosis and performance:** use the applicable rules below. Treat linked examples as background, not a sequence of required steps. For an explanation or review, do not edit by default.

Trace one real input through a caller to an observable result. What makes the input valid? What limits the work? What has changed if the last step fails? Check the applicable contract, existing conventions, manifest, supported targets and features before choosing an API. Preserve public and serialized behavior unless the request changes it. For review, identify a reachable failure, its consequence and the smallest correction; don't rewrite the code unasked.

## Separate the decision from the effect

**Data.** Parse at each trust boundary, including persisted data. Give distinct IDs and units private fields and fallible constructors (`TryFrom`, `FromStr`); reserve `From` for infallible conversions. Route deserialization through the same checks. Replace status flags and optional lifecycle fields with variants containing exactly the valid data. See [domain types](references/scott-ddd-types.md) and [migration checklist](references/typing-refactor-checklist.md).

**Calculations.** Extract deterministic decisions from I/O. Pass time, policy and observations as values. Borrow read-only facts; consume superseded states when failure need not return them. Match closed states exhaustively. Use typed error enums (`thiserror` where available), preserving causes and recovery choices. `Option` means legitimate absence, not lookup failure. Add free-form context only after typed recovery is finished.

**Actions.** Obtain facts, execute the plan, then acknowledge confirmed effects. Keep I/O, clocks, locks and logging here. Distinguish rejection, partial completion and unknown outcome. Reconcile uncertain writes by stable identity before replay; a timeout does not imply rollback. Preserve the original failure if cleanup also fails. Report safe diagnostics, not raw inputs.

## Apply Holzmann’s Power of Ten to production Rust

These are local adaptations, not certification. See the [rule mapping](references/nasa-jpl-standards.md#canonical-rule-mapping) for rationale.

1. Keep control flow explicit. Avoid recursion. Use finite iterator transforms rather than imperative loops; `try_fold` can stop on the first failure.
2. Establish a maximum or decreasing measure for every traversal, including fan-out, retries and drains. An iterator alone proves nothing. Deadlines contain stalls but don't prove termination.
3. Cap bytes, items, expansion, queues and in-flight tasks **before** growth or spawning. Check capacity arithmetic; use `try_reserve` for recoverable allocation failure. Strict safety-critical kernels allocate only during initialization.
4. Keep functions under 60 lines with at most two nesting levels. Extract meaningful decisions, not arbitrary fragments.
5. Encode preconditions in types or return checked errors. No panic macros, production assertions, `expect` or `unwrap*` shortcuts, including defaults. Debug assertions cannot enforce correctness.
6. Minimize mutable scope. Release guards before awaiting. Assign each task an owner responsible for cancellation, joining and bounded shutdown.
7. Handle every meaningful result, including send, flush and cleanup. Never discard failed iterator items. Use `get`, checked arithmetic and `TryFrom` instead of unchecked indexing, overflow or lossy casts. Saturate only by contract.
8. Inspect affected macro expansions and conditional variants for hidden panics, allocation and unsupported targets.
9. Stay in safe Rust. Stop for explicit, scoped approval before introducing unsafe code, unchecked intrinsics or weakening safety settings. Explain the safe alternative, required invariants and residual risk.
10. Keep production source warning-free. Fix causes rather than relaxing lints, limits or assertions. Test setup may use assertions and explicit failure shortcuts.

## Worked repair: reject an oversized batch

A local importer accepts at most 128 chunks totaling 4,096 bytes. Checking only after concatenation lets rejected input consume memory. Bound ingestion first; for already borrowed chunks, plan the write without allocating:

```rust
#[derive(Debug, PartialEq)]
enum Limit { Chunks, Bytes }

fn batch_len(chunks: &[&[u8]]) -> Result<usize, Limit> {
    if chunks.len() > 128 {
        return Err(Limit::Chunks);
    }
    chunks.iter().try_fold(0usize, |total, chunk| {
        total.checked_add(chunk.len()).filter(|&n| n <= 4096).ok_or(Limit::Bytes)
    })
}
```

Call this before opening the destination. Verify 4,096 bytes succeed, 4,097 bytes and 129 empty chunks leave an existing file unchanged, and a write failure never reports success. Validation alone cannot prevent partial writes; if replacement must be atomic, stage in the destination directory and publish only after successful writes. See [checked pricing and output](references/complete-workflow.md) for another boundary.

## Make performance claims reproducible

Borrow or move before cloning. Avoid intermediate collections, repeated parsing and retaining a huge buffer for a tiny view. Measure the dominant cost before changing layout, dispatch, parallelism or allocation strategy. Compare baseline and candidate with the same optimized build settings, hardware, representative input distribution and concurrency. Report repeated measurements, variability, units and the acceptance threshold. Distinguish throughput from tail latency. Require allocation counts for allocation claims and symbol-specific evidence for vectorization. Keep a scalar fallback and test parity at alignment and remainder boundaries.

Technical background, not additional gates: [measurement](references/latency-throughput-playbook.md#measurement-tools), [cost ledger](references/zero-cost-abstractions.md#cost-ledger), [dense representations](references/runtime-performance-architecture.md#dense-runtime-ir), [SIMD tails](references/simd-patterns.md#alignment-and-remainder-rules), [assembly](references/mechanical-empathy-toolchain.md#assembly-and-ir-evidence).

## Verify the claim

Select the smallest authorized check that could disprove the change: affected target compilation, formatting or source Clippy, a caller-level regression case, or a focused benchmark. Use existing tools and supported feature combinations. Check that the intended case actually ran. Repair the first causal failure and repeat that check; never manufacture a pass. See [verification doctrine](references/rust-ai-verification-doctrine.md) for evidence limits.

For page citations or AST detector work, see [book lookup](references/corpus.md).

Return the changed behavior or finding, relevant bounds and failure semantics, checks actually run with outcomes, and any unverified claim or blocker.
