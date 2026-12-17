# From contract to test plan

A plan tells an implementer which observable facts matter and how to expose a wrong result. Return it inline by default. If asked for `test-plan.md`, use the requested location or the established issue directory. Preserve existing decisions and test IDs when updating a plan. Don't change tests or production code, run checks or provision fixtures in planning mode.

## Derive the cases

- **Find the promise.** Read the relevant issue or specification, caller and existing tests. Record the source for each guarantee. Label assumptions separately. Current code can suggest failure modes; it cannot settle a disputed requirement.
- **Inventory behaviors, not methods.** Give each promise an ID, e.g. “R2: reserving the last item is allowed.” Include rejected requests and what must remain unchanged. For each existing test, check which result it actually asserts; a matching name alone does not close a gap.
- **Partition inputs.** Consider ordinary success, each reachable error and its fields, empty/absent/singleton values, just below/at/above each limit, overflow, text units and interacting conditions. Use representative combinations unless a small finite domain or an explicit contract calls for enumeration. Specify error precedence when multiple rules fail together, or mark it open.
- **Follow state across calls.** Consider retries, duplicate actions, cancellation, partial writes, restart, competing operations and permission boundaries where promised. Distinguish rejection from an unknown outcome. A timeout alone does not imply rollback.
- **Pick a boundary and oracle.** Use a unit table for a pure rule, public integration tests for component effects, and a real outside-in scenario for a user journey. Specify the independent expected result, required fixture and plausible defect caught. Do not duplicate the same assertion at every layer.

## Worked matrix

Example contract: a stock reservation takes a positive quantity no larger than the available count. Successful calls return the remaining count. Rejections must leave stock unchanged. The CLI persists the count and reports insufficient stock with exit 2. The rows below are proposals, not execution results.

| ID | Given | When | Then | Boundary | Defect exposed |
|---|---|---|---|---|---|
| R1 | 7 available | reserve 2 | return 5; fresh read gives 5 | store integration | returns 5 without writing it |
| R2 | 3 available | reserve 3 | return 0 | pure rule | rejects equality |
| R3 | 3 available | reserve 4 | `Insufficient { available: 3, requested: 4 }`; fresh read gives 3 | store integration | clamps the order or partially debits |
| R4 | 3 available | reserve 0 | `ZeroQuantity`; stock stays 3 | store integration | treats zero as a successful no-op |
| R5 | saved count 3 | run `stock take 4` | exit 2, documented diagnostic, count still 3 | CLI | maps rejection to exit 0 or truncates file |

For a real plan add the contract location, existing test name or missing/partial status, and suggested focused selector per group. Map any proof-to-production obligations to executable cases that call the shipped API. Note the difference between “test found” and “test observed passing.”

## Add depth where it changes confidence

- **Property:** name the input strategy, invariant, invalid class and independent oracle. Example: generate positive `u16` quantities up to available stock. In widened arithmetic, remaining plus requested equals the original stock. Generate excess orders separately and check the exact error. Include equality explicitly rather than relying on chance.
- **Parser or codec:** identify the input boundary, size limit, seeds (empty, truncated, maximum and one over), expected rejection or canonical output, and a bounded local fuzz target if useful. A round trip alone can hide two matching codec mistakes; include a known wire fixture.
- **Critical arithmetic or transitions:** for a proposed Kani harness, state production entry point, property, assumptions, input and unwind bounds, and why ordinary examples are insufficient. Keep the executable regression cases. A bounded proof is a different claim.
- **Mutation checkpoints:** pair meaningful changes with named cases, e.g. `>` to `>=` → R2, dropped write → R1. Distinguish a predicted catch from a measured result. Use project thresholds only when specified.

End with unresolved decisions and their effects. For example: “With zero available and zero requested, which error takes precedence?” Keep independent rows actionable; don't invent an answer to fill the table.
