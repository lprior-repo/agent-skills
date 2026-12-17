# Audit a completion claim

Build a short chain for the disputed behavior: requirement → implementation and revision → selected case → actual observation. Stop at the first missing link and say exactly what it prevents you concluding.

| Claim | Evidence that can support it | Important limitation |
| --- | --- | --- |
| The affected behavior passed | Exact target and feature set, executed case names, outcome and exit status | Compilation, zero matches and ignored cases do not exercise it |
| A regression is covered | A real counterexample and a discriminating assertion against the changed path | A historical failure on another revision may have a different cause |
| A runtime interaction works | Input, before and after state in the same live session | A screenshot of the initial state is not an interaction |
| A performance target was met | Comparable workload, profile, hardware, baseline, units and repeated observations | A cache hit or a single timing does not establish sustained improvement |
| A verifier checked the implementation | Actual source mapping, tool, selected harness, checked bounds, assumptions and result | Coverage shows reachability; a copied model proves nothing about unlinked code |

Check for removed assertions, changed fixtures, tests filtered by configuration, truncated logs, pipeline status hidden by a later command, stale artifacts and results produced before the last relevant edit. Distinguish original evidence from a summary. Identify provenance: observed here, supplied log, delegated result, cache hit, or not run. Never invent stdout, substitute another executor or treat missing logs as proof of deception. Quote only decisive redacted lines.

An unresolved blocker is not cleared by a later summary. Check the original finding and any owner-approved disposition against the current scope. If approval requires evidence that cannot be obtained under the requested constraints, withhold approval and explain why. Don't sign off on formal proof validity or rewrite the gate. A harness installation is a separate engineering change.
