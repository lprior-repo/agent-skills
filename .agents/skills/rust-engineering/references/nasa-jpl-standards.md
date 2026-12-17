# NASA/JPL Power of Ten PLUS For Rust

Holzmann’s original rules address safety-critical C. The Rust column gives local adaptations for reviewable, bounded code, not certification requirements. Performance evidence applies when making performance claims.

## Source Baseline

| Source | What This Skill Uses |
|---|---|
| Gerard J. Holzmann, "The Power of 10: Rules for Developing Safety-Critical Code", IEEE Computer, 2006 | Canonical ten safety-critical code rules. |
| NASA/JPL Laboratory for Reliable Software context | Reviewability, analyzability, bounded behavior, and zero-warning static checks. |
| NASA-STD-8739.8B, Software Assurance and Software Safety Standard | Assurance context for systematic software safety and IV&V expectations. |

## Canonical Rule Mapping

| # | Power of Ten Rule | Rust Enforcement |
|---|---|---|
| 1 | Restrict code to simple control flow. No `goto`, `setjmp`, `longjmp`, direct recursion, or indirect recursion. | No recursion in critical paths; no panic-driven control flow; prefer `match`, direct calls, and explicit state machines. Async/stream loops must stay inspectable. |
| 2 | Give all loops a fixed upper bound that static checking can prove. | Strict Power-of-Ten code needs a static upper bound or mathematical termination proof for each loop, retry, traversal, worker drain, and stream poll. Runtime caps, timeouts, and cancellation paths are operational containment, not Rule 2 satisfaction by themselves. |
| 3 | Do not use dynamic memory allocation after initialization. | Safety-critical and mission-critical paths allocate only during initialization. Performance-only hot paths may allocate only with explicit budget, benchmark/profiler evidence, and regression guard. |
| 4 | No function longer than one printed page, usually about 60 lines. | Hard ceiling is one-page reviewability: every function stays under 60 lines. Shorter is not required. |
| 5 | Assertion density averages at least two assertions per function; assertions are side-effect free and failures trigger explicit recovery. | Encode invariants in types or checked returns. Use typed errors even at startup. Production assertions panic; `debug_assert!` cannot enforce release behavior. |
| 6 | Declare data objects at the smallest possible scope. | Declare locals near use; keep borrows, `mut`, lock guards, unsafe-derived references, and temporary allocations short-lived. |
| 7 | Callers check non-void returns; callees check parameter validity. | Never ignore `Result`, `Option`, join handles, sends, flushes, or cleanup failures. Validate external inputs at boundaries and use `#[must_use]` where missed values are dangerous. |
| 8 | Limit preprocessor use to includes and simple macros; no token pasting, varargs, recursion, or complex conditional compilation. | Rust macros must not hide allocation, panics, unsafe, loops, or target behavior. Procedural/generated code requires review of generated behavior. Keep `cfg` branching small. |
| 9 | Restrict pointer use; no more than one dereference level; no hidden derefs; no function pointers. | Raw-pointer dereference, unsafe traits/impls, and transmute-like code are forbidden by default. Function pointers, `dyn Trait`, vtables, and FFI handles require typed safe wrappers and measured need in hot paths. |
| 10 | Compile from day one with all warnings enabled; pass strong static analysis with zero warnings. | Keep the affected production target free of compiler and Clippy warnings. Check formatting and applicable local requirements within the authorized scope. |

## Rust-Specific Strengthening

The Rust version is stricter than the original C rules where the language gives better tools:

- Apply panic freedom to generated and handwritten production paths. Use checked arithmetic and conversions rather than relying on build settings.
- Represent invariants with validated constructors and closed state types. Move repeated validation to the trust boundary, not out of the program.
- `unsafe` is forbidden by default. If FFI or target intrinsics make it unavoidable, stop and request an explicit user waiver before writing it; the waiver must define owner approval, invariants, tests, and why safe Rust cannot meet the requirement.
- Async code must preserve boundedness: spawned tasks, queues, channels, retries, streams, and cancellation paths need explicit resource limits.
- Dependencies and feature flags are part of the code shape: avoid importing allocation, dynamic dispatch, proc-macro, or runtime costs without need.

## PLUS Performance Extensions

Safety-critical reviewability is necessary but not sufficient. Performance-sensitive Rust also needs these gates:

| Extension | Requirement |
|---|---|
| Workload definition | State target hardware, input distribution, hot path, and threshold before optimizing. |
| Latency budget | Track p50/p95/p99 or max latency when user-visible, real-time, networking, UI, scheduler, or tail-stability behavior matters. |
| Throughput budget | Track operations/sec, bytes/sec, requests/sec, items/sec, or frames/sec under realistic batching and concurrency. |
| Storage placement | Choose stack, heap, arena, pool, static, mmap, or caller-owned buffers by measured size, lifetime, locality, reuse, allocation cost, and tail-latency behavior. |
| Allocation budget | Mission/safety-critical paths have no post-init allocation. Performance-only hot paths count or bound allocations and bytes; preallocate or borrow by default. |
| Cache layout | Review `size_of`, field order, contiguity, false sharing, and AoS vs SoA. |
| Static dispatch | Prefer generics/enums/inlining in hot paths; justify `dyn Trait` and callbacks with measurement. |
| Branch behavior | Split hot/cold paths and reduce unpredictable branches in tight loops. |
| Numeric semantics | Use checked/saturating/wrapping arithmetic deliberately; document float edge cases. |
| SIMD discipline | Keep scalar oracle/fallback, target gate, alignment/remainder handling, and benchmark proof. |
| Concurrency budget | Cap queues, tasks, retries, locks, and contention; document cancellation and lock ordering. |
| Code size | Check monomorphization, inlining, dependency, and feature-flag bloat when changed. |
| Regression guard | Record baseline, optimized result, command, workload, and pass/fail threshold. |

## Mechanical Empathy Standard

Fast Rust should make the machine do less work:

- Fewer bytes moved.
- Fewer cache misses.
- Fewer heap allocations and allocator lock interactions.
- Fewer unpredictable branches.
- Fewer locks, atomics, syscalls, and scheduler handoffs in hot paths.
- Fewer virtual calls and less pointer chasing.
- Simpler loops that LLVM can vectorize or optimize.

Do not accept performance claims based on style. Accept measured bottleneck removal.

## Panic-Free Standard

Production reachable code fails review when it contains:

- `unsafe` blocks, unsafe functions, unsafe traits, unsafe impls, raw-pointer dereferences, `transmute`, or unchecked access without an explicit prior user waiver.
- `unwrap`, `expect`, `panic`, `todo`, `unimplemented`, or `unreachable!`.
- Indexing like `items[i]` without a preceding bound proof or safe accessor.
- `parse().unwrap()`, `Mutex::lock().unwrap()`, or channel `send().unwrap()`.
- `assert!`, `assert_eq!`, or `assert_ne!` in production-reachable code.
- `dbg!`, ignored `Result`, ignored join handles, or `let _ =` on must-use values.

Test and benchmark setup may use assertions for deliberate failure signals. Helpers called from production remain production code.

## Bounded Resource Standard

Every hot or mission-critical path needs a resource story:

- Static maximum loop iterations or mathematical termination proof.
- Maximum retry count for Rule 2 compliance.
- Timeout and cancellation token for service containment only; never as the sole proof of a fixed bound.
- Heap allocation count or statement that allocation is outside the path.
- Maximum queue depth, buffer size, or backpressure behavior.
- Lock ordering and contention expectation for shared state.

## Arithmetic Standard

Integer operations must name overflow behavior:

- `checked_*` for invalid external input or invariants that can fail.
- `saturating_*` for counters, metrics, and bounded accumulators.
- `wrapping_*` for hashes, checksums, crypto-style arithmetic, and ring buffers.
- Plain `+`, `-`, `*` only when type/range proof is local and obvious.

## Unsafe Standard

Unsafe code must state:

- Preconditions callers must uphold.
- Postconditions the block guarantees.
- Aliasing and lifetime assumptions.
- Alignment and initialization assumptions.
- Panic behavior and drop safety.
- Test evidence: unit, property, fuzz, sanitizer, or dedicated UB tooling where applicable.

## Evidence by risk

Choose the smallest supported target and relevant checks. For example, `cargo clippy --lib -- -D warnings` checks a library in the selected package; it cannot show that an oversized frame is rejected before allocation. Exercise the decoder at the limit and one byte beyond it, and inspect where memory is reserved. If a required check is unavailable, identify the unresolved claim rather than changing the toolchain.
