---
name: rust-fuzzer
description: "Design, implement, review or triage bounded correctness fuzzing for local Rust parsers, compilers, VMs, JITs and state machines with cargo-fuzz/libFuzzer, AFL++, honggfuzz or safe LibAFL. Not live API testing, offensive work, proofs or standalone property tests."
---

# Fuzz one behavioral claim at a time

Name the authorized local target, stage, input model, observable invariant and resource ceiling. A plan or review doesn't authorize execution. A Kani-only proof or Miri-only interpreter check needs that tool's evidence, not a fuzz campaign. Exclude live services, vulnerability hunting, exploit work and load testing.

Inspect the package, pins, features, existing harnesses, CI limits, seeds, regressions and available tools. Check local help before choosing commands. Use the [language fuzzing reference](references/extreme-rust-language-fuzzing.md) for generator patterns, engine trade-offs and instrumentation details; examples aren't installation or execution instructions.

**Write only safe Rust.** Decline `LLVMFuzzerCustomMutator` ABI hooks, raw-pointer adapters, unchecked conversions and FFI shims. Use a dictionary, `Arbitrary`, safe grammar generation or fuzzcheck mutators instead. Identify existing unsafe boundaries; report a `BLOCKER` if they violate project policy.

## Choose inputs that reach the claim

Start with cargo-fuzz/libFuzzer. For broader exploration add AFL++ via afl.rs or honggfuzz-rs for complementary feedback. Reserve LibAFL for a concrete need such as custom scheduling or structured mutation. Split stages before combining them:

| Stage | Input and oracle |
| --- | --- |
| Lexer/parser | Feed raw bytes including invalid text; check error spans. Separately generate syntax and compare normalized parse → print → parse trees. |
| Checker/lowering | Generate scoped trees and invalid variants. Compare rejection categories and verify emitted IR. |
| Optimizer | Compare defined programs before and after optimization, including errors, output and ordered effects. |
| Bytecode/VM | Separate decode, encode, verify and execute. Check round trips. Execute only verified programs under fuel; compare with reference semantics. |
| JIT | Bound warm-up, exercise tier transitions and compare interpreter, baseline and optimized results. Record tiers actually reached. |
| Stateful API | Generate short operation sequences. Check transitions, failure atomicity and recovery against a simpler model. |

**Example: a local stack calculator.** Generate at most 32 operations over small signed integers. For `push 7; push 0; div; pop; pop`, if division by zero must leave operands untouched, expect a division error followed by `0`, then `7`. Compare each step with a vector model, not just the final empty stack. Keep malformed encodings in a separate decoder lane. Count how often programs reach `div`; if almost none do, seed valid operand pairs rather than extending runtime.

## Make each input independent

Bound bytes, recursion, nodes, heap, fuel, output, threads and host calls inside the harness. Use deterministic quota errors, not timeouts as semantics. Handle invalid input through normal fallible APIs. Don't collapse different errors into `None` or let harness indexing and unwraps manufacture failures.

Use synthetic fixtures, deterministic clocks and seeds, isolated temporary files and no network, secrets or real host capabilities. Reset globals, caches and runtime state; close resources and join workers. In persistent mode compare A → invalid B → A with fresh-process A. Investigate drift in results, RSS or stability before trusting findings. Never disable validation under test.

## Run only the agreed budget

Agree on target, workers, duration, memory, disk, private output paths and stop conditions. Check installed versions first. Ask before global installs, toolchain changes or system tuning, including `cargo afl system-config`. If approved, install only missing packages with `cargo install --locked <tool>`; don't retry unlocked.

For overnight or distributed work require explicit approval of machine owner, duration, quotas, cost ceiling, corpus backup and retention, monitoring and stop owner. Halt on failures, instability, quota pressure or agreed plateau. Never launch an indefinite job or promise future results.

For an existing `parser` target with supported ASan and Unix `timeout`, a short example is:

```sh
timeout -k 5s 90s cargo fuzz run parser --sanitizer address -- \
  -max_total_time=45 -timeout=3 -max_len=4096 -rss_limit_mb=1024 -print_final_stats=1
```

Use equivalent hard deadlines elsewhere. A build, startup or outer timeout isn't a completed smoke. Track executions/sec, admissions, edges, corpus growth, RSS, hangs and distinct failures. Inspect missed paths with `cargo fuzz coverage parser` or `cargo-llvm-cov` under a separate deadline.

## Preserve a failure before changing anything

1. Snapshot the original artifact and corpus outside mutable directories. Record paths and revision. Ask before destructive reduction, merging or deletion. Preserve semantically distinct seeds even when edges match.
2. Replay the exact artifact with matching features, instrumentation and limits. Separate harness faults, target failures and exhausted budgets. If unstable, retain evidence and investigate reset; don't claim resolution.
3. Minimize a working copy. Verify the same failure survives. Bucket by oracle or sanitizer, stage and top relevant frame. `tmin` reduces one input; `cmin` distills a corpus and belongs only in a disposable copy.

```sh
timeout 30s cargo fuzz run parser --sanitizer address -- fuzz/artifacts/parser/crash-abc123
timeout 60s cargo fuzz tmin parser work/crash-abc123
```

4. Capture a deterministic regression before fixing. Replay both original and reduced inputs, the regression and a bounded smoke afterward.

## Report what ran

Give target, oracle, revision, toolchain, triple, features, relevant non-secret environment, exact commands, exit status, limits, paths and observed metrics. Distinguish sanitizer flags or documented defaults from effective instrumentation and visible initialization. A green smoke proves neither memory safety nor exhaustive reachability. For missing evidence state `BLOCKER`, the prerequisite and exact command needed; never invent results. For reviews lead with file, line and impact.

For CI, replay regressions first and cap both engine and job. Don't publish artifacts automatically. Check current [OSS-Fuzz Rust support](https://google.github.io/oss-fuzz/getting-started/new-project-guide/rust-lang/) before proposing `cargo fuzz build`: assume only `libfuzzer` and `address` unless documented otherwise. Check [Fuzz Introspector support](https://google.github.io/oss-fuzz/advanced-topics/fuzz-introspector/) separately; listings for C/C++, Python and Java don't establish Rust support. Prefer measured Rust source coverage.
