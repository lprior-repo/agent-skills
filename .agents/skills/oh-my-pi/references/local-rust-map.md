# Find a relevant Rust example

Prefer one implementation and its consumer-facing test in the target repository. Confirm the crate, feature flags and dependency versions from the actual manifests. Include the file path, symbol, observed behavior and any limitation in the worker's assignment. Do not inventory unrelated repositories or copy private project details into prompts.

| Task | Trace | Discriminating check |
| --- | --- | --- |
| Async cancellation | Admission, bounded channel, task owner and shutdown path | Drop the caller while a job is blocked and account for every accepted job. |
| Storage durability | Batch creation, persistence policy, commit and recovery | Reopen after the acknowledged write and verify the full record. A clean reopen is not a power-loss test. |
| UI state | State owner, action and render path | Observe the same mounted component before and after the action. |
| Concurrent updates | Revision read, conditional write and conflict handling | Force two competing claims and check that only the winner commits. |

If a matching example does not exist, state the gap and use the target's public contract. A source location is not execution evidence. Don't launch unrelated builds or copy project-specific exceptions.
