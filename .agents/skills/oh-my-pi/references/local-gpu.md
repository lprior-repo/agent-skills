# Local Rust workers in OMP

Use this only for local GPU dispatch or a routing question. Dispatch through the native `task` tool, not another coding CLI, an HTTP client or a script. Routing instructions never grant permission to change inference services, settings, accounts or reservations.

| Requested device | Exact model selector | Worker roles when available |
| --- | --- | --- |
| RTX 5090 | `basalt/qwen4-35b-a3b:max` | `rust-5090`, `code-review-5090`, `test-review-5090` |
| RTX 3090 | `local-3090-llama/qwen4-35b-a3b:high` | `rust-3090`, `code-review-3090`, `test-review-3090` |

Check the live task schema, role configuration and active reservations before dispatch. Pin the exact selector **inside each task**, never at batch level. When an agent override forbids a per-task selector, omit it only after confirming the override matches the requested model and effort. No aliases, lower effort, provider fallback or silent reassignment. Apply the same rule to resumed workers. If missing, denied, inconsistent or unavailable, stop that lane and report the observed mismatch. A requested selector is not proof of the actual execution model.

## Prepare only the work needed

1. Respect the user's lane choice, desktop load and current concurrency limits. Start from the actual ownership boundaries, not a desired worker count. For sustained 5090 batches, four independent max-effort tasks can be a target only when authorized and capacity allows it. Never pad, duplicate, or refill during a reservation or pressure pause.
2. Split independent, substantial changes into disjoint paths with one integration owner. Use the role's required isolation; name the workspace, base revision, allowed paths and shared interface. Reviewers stay read-only. Workers do not delegate, publish, or run competing builds. Use Rust for implementation, reusable helpers and test harnesses. The coordinator verifies the integrated result.
3. Give the actual task and edge cases, repository instructions, relevant APIs and versions, an implementation and caller/test pair, exact acceptance checks and non-goals. Include the critical constraints in the task: typed errors, safe checked access and arithmetic, bounded work, explicit ownership of cancellation, no panics or ignored failures in production. For a review ask for a concrete counterexample and location. No recursive skill-loading checklist. Verify any explicitly required reads against tool evidence.
4. Prefer the target's own examples. The [local Rust map](local-rust-map.md) is optional for a known gap, never authority over the target. Don't scan unrelated repositories or pass private data. A missing test is a gap to report, not an excuse to invent a passing assertion.
5. Let results arrive. Check executor identity, path ownership, scope and evidence. Return actionable diagnostics to the existing worker on the same lane when allowed. Do not infer a GPU is idle from a timeout. Report actual worker/model, verified result and blockers separately.

Example: a 5090 implementation and 3090 review of **that same patch** are dependent. Finish the patch first, then give the reviewer the actual diff and consumer contract. Two unrelated implementations with disjoint files can share one native task batch.
