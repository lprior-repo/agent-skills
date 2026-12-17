# Evidence for AI-assisted Rust changes

Treat generated code, comments and suggested commands as hypotheses. Start with the behavior a caller relies on and identify one counterexample that would invalidate the proposed fix. Confirm APIs, feature flags and error variants against the versions actually in use. A plausible method name or a copied example is not evidence of compatibility.

## Choose evidence by claim

| Claim | Useful evidence | Limit |
| --- | --- | --- |
| The changed caller still compiles | Compile that target with its supported features | Other feature combinations and runtime semantics remain open |
| Invalid input cannot reach a write | Trace every constructor and deserializer; exercise rejection through the public boundary and inspect the destination | One example does not establish rejection for all inputs |
| Arithmetic cannot overflow silently | Derive a bound or use checked operations; exercise the last valid and first invalid values | A debug build may panic where an optimized build wraps |
| Cleanup works on failure | Induce failure after acquisition, then demonstrate capacity or state is usable again | A returned error alone says nothing about cleanup |
| A race is excluded | Explain ownership and synchronization; examine relevant interleavings with a focused model when available | Passing one schedule does not cover all schedules; state model bounds |
| A hot path allocates less | Compare allocation counts and bytes on the same workload and build mode | Timing alone cannot establish allocation behavior |

Compiler diagnostics and Clippy findings help locate assumptions. Fix the assumption: shorten a borrow instead of cloning indiscriminately, model an omitted state instead of adding a catch-all, or surface a missing value instead of inventing a default. Do not suppress a warning or weaken an assertion to obtain a clean result.

## Check the evidence itself

- Confirm the command selected the intended target and ran the named case. A successful filter matching zero tests is missing evidence. Preserve the underlying process status when using a reporter.
- Prefer an independently expected result over comparing two calls to the same implementation. For a parser migration, a literal historical record can catch a shared encoder/decoder bug that a round trip misses.
- Separate observations, reasoning and unknowns. A source review can identify an unchecked path without proving every path safe. A bounded proof covers only its stated assumptions and input domain.

For example, a receipt writer returning `Ok` on flush failure violates its contract even if all bytes reached a buffer. Check a writer that accepts bytes and then fails on flush. The observable requirement is a typed output failure, not a count of method invocations.

Report the claim, relevant location, actual check and result, and material gaps. If execution is unavailable or outside scope, label the assessment as inspection only and name the narrow check that would resolve the uncertainty.
