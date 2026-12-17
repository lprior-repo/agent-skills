# SIMD And Low-Level Rust Patterns

SIMD is allowed only when scalar code is correct, the workload is hot, and measurements show a win. Safe SIMD, auto-vectorization, and crate-provided safe APIs are preferred. Hand-written unsafe SIMD is forbidden by default; if target intrinsics make unsafe unavoidable or speed-first nightly work explicitly asks for `std::arch`, stop and request an explicit user waiver before writing it.

## When SIMD Applies

Use SIMD for repeated operations over homogeneous data:

- Numeric reductions and transforms.
- Image, audio, video, and signal processing.
- Parsing and scanning byte streams.
- Checksums, hashes, compression, and crypto-style kernels.
- Packet processing and columnar data scans.

Do not use SIMD when input is tiny, branch-heavy, allocation-heavy, or dominated by I/O.

## Required Shape

Every SIMD implementation needs:

- Scalar reference implementation.
- Scalar fallback for unsupported targets.
- Target-feature gate or runtime feature detection.
- Alignment and remainder handling.
- Tests comparing scalar and SIMD outputs across edge cases.
- Benchmark showing the SIMD path wins for intended sizes.
- Zero unsafe in generated or modified code unless the user explicitly approved an unsafe waiver before implementation.

## Safe SIMD First Pattern

Prefer simple scalar loops, iterator/zip shapes that help LLVM auto-vectorize, or project-approved safe SIMD crates/APIs. Keep the scalar oracle and fallback even when the optimized path is safe.

```rust
fn sum_f32_scalar(input: &[f32]) -> f32 {
    input.iter().copied().sum()
}

pub fn sum_f32(input: &[f32]) -> f32 {
    // Safe baseline. Replace only with a safe SIMD API after benchmark proof.
    sum_f32_scalar(input)
}
```

## Unsafe Waiver Pattern

Do not write this by default. If FFI or target intrinsics make unsafe unavoidable, stop and obtain explicit user approval. The waiver must name:

- Why safe Rust, auto-vectorization, and safe SIMD APIs are insufficient.
- CPU features and fallback behavior.
- Bounds, alignment, aliasing, lifetime, initialization, and remainder invariants.
- Tests: scalar-vs-optimized equivalence, edge cases, sanitizer or dedicated UB tooling where applicable.
- Benchmarks proving the unsafe path wins on the target workload.

## Portable SIMD Pattern

Check whether the supported compiler and project feature policy allow the chosen API. Do not switch toolchains to force availability. Prefer a safe scalar path when support is absent. Use non-panicking loads and stores; padding a tail is valid only when the extra lanes are neutral under the actual operation.

This example illustrates chunk and tail handling, not a speedup. Regrouping floating-point additions changes rounding; use it only if the numeric contract permits that difference.

```rust
fn sum_chunks(input: &[f32]) -> f32 {
    let chunks = input.chunks_exact(4);
    let remainder = chunks.remainder();

    let chunk_sum = chunks.fold(0.0f32, |acc, chunk| {
        acc + chunk.iter().copied().sum::<f32>()
    });

    chunk_sum + remainder.iter().copied().sum::<f32>()
}
```

Replace the chunk body with project-approved SIMD types only after correctness tests and baseline benchmarks exist.

## Alignment And Remainder Rules

- Never assume alignment unless the type or allocation guarantees it.
- Prefer unaligned loads when the architecture handles them cheaply and benchmark confirms.
- Always process `chunks_exact(N).remainder()`.
- Test empty, short, exactly-one-vector, non-multiple, and large inputs.
- Verify NaN, signed zero, overflow, and rounding behavior for floats when relevant.

## Unsafe Waiver Invariant Template

Only after explicit waiver, every unsafe SIMD block needs a comment that states:

```rust
// SAFETY:
// - CPU feature: <feature> is proven by <cfg/runtime detection>.
// - Bounds: chunks_exact ensures each load has <N> initialized elements.
// - Alignment: load intrinsic accepts unaligned input, or alignment is proven by <source>.
// - Aliasing: input is shared read-only, output is unique.
// - Remainder: scalar path handles trailing elements.
```

## Benchmark Pattern

Use realistic sizes and compare scalar against SIMD.

```rust
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};

fn bench_sum(c: &mut Criterion) {
    let mut group = c.benchmark_group("sum_f32");

    for size in [16usize, 256, 4096, 65_536] {
        let data: Vec<f32> = (0..size).map(|n| n as f32).collect();

        group.bench_with_input(BenchmarkId::new("scalar", size), &data, |b, data| {
            b.iter(|| sum_f32_scalar(black_box(data)));
        });

        group.bench_with_input(BenchmarkId::new("auto", size), &data, |b, data| {
            b.iter(|| sum_f32(black_box(data)));
        });
    }
}

criterion_group!(benches, bench_sum);
criterion_main!(benches);
```

## Rejection Triggers

- SIMD without scalar correctness oracle.
- Target intrinsics without `cfg` or runtime detection.
- `std::arch` intrinsics in first-party code without explicit user approval.
- An API unsupported by the chosen compiler or target.
- Panic-capable SIMD API without immediate length proof and edge-length tests.
- Missing property tests comparing scalar and SIMD paths.
- Unsafe without explicit prior user waiver.
- Unsafe blocks with no invariant comment, tests, or benchmark proof.
- Missing remainder path.
- Benchmarks only on one tiny input size.
- Different numeric semantics from scalar path without documented acceptance.

For a focused comparison, exercise the affected implementation and fallback at the same lengths and offsets. Confirm which path ran. A benchmark comparing a wrapper with the scalar routine it still delegates to does not demonstrate a SIMD gain.
