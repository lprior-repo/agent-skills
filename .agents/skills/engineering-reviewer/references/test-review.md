# Review the promise, not the test count

Choose a concrete public requirement. For each material branch, identify the starting state, caller action, expected result, observable side effects and a plausible wrong implementation. Match those to the plan or the actual assertions. A missing test is a coverage gap, not evidence that the implementation fails.

**Plan review:** check whether a second engineer could implement the case without guessing the oracle. Include the exact boundary and nearby values, named error and fields, no partial writes on rejection, and a successful neighbor. For generated cases specify a meaningful invariant, valid generators and a way to replay failures. For races specify the allowed observations and a way to force the ordering.

**Suite review:** follow the test through fixture creation, the real public entry point and the final assertion. Ask which assertion fails if the implementation returns a constant, removes a write, changes `<=` to `<`, drops a validation step or swaps two IDs. Reject a mock returning the very answer being asserted. A narrow fake at an unavailable clock or transport boundary can be appropriate; do not let it implement the decision under test.

Example: on reserving 2 of 1 items, an error-only assertion misses a write before rejection. Require the promised error and unchanged state through a fresh read. Reserving exactly 1 of 1 must succeed. This discriminates an implementation that rejects everything.

Inspect shared directories, clocks, random seeds, cleanup, stale snapshots, hidden ordering and sleeps. Check that the relevant module, target, flags and selected name actually include the test. A dormant test isn't passing coverage. A boolean assertion is sufficient only when the entire promise is that boolean. Don't penalize test setup style that leaves readability and behavior intact.

Choose the narrowest evidence: a reasoned counterexample often suffices. Never launch mutation, fuzzing or verifier sweeps for an ordinary review. For an explicitly requested campaign check scope, timeout, resource limits and isolation. See [detailed test rules](holzmann-test-rules.md), [coverage rubric](behavior-test-rubric.md) and [determinism](determinism-and-mutation.md) for targeted questions.
