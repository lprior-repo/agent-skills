# Represent work as a dependency graph

Use IDs returned by the tracker. Treat them as opaque: never guess the next ID or derive it from a title. Keep the hard dependency graph acyclic.

| Relationship | Meaning | Example |
| --- | --- | --- |
| blocks | Work cannot be completed before a prerequisite | Rollout depends on verified rollback |
| parent-child | Part of a larger outcome | A pagination fix belongs to the inventory epic |
| discovered-from | Provenance, not a scheduling constraint | A migration issue found while reviewing a collector |
| related | Context only | Two workloads use the same retry policy |

For `bd dep add A B`, A depends on B. Verify the installed CLI syntax and re-read both endpoints. If new work B blocks the current ticket A, **A** is the dependent; do not invert the edge merely because B was created later. Check for cycles and inspect the resulting ready set. Hierarchy is not a substitute for ordering.

Among ready leaves, prioritize user impact, risk reduction and prerequisites that unblock other work. Graph centrality is a hint, not an override for ownership or release approval. For multi-account changes, keep independent scopes separately observable and make production rollout depend on an accepted limited-scope result. Do not create placeholder work for unaffected environments.
