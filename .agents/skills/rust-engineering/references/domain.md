# Model the decision that can go wrong

Start with a specific counterexample: what can be constructed, persisted or accepted today that the business rule forbids? If the only problem is naming, don't introduce a new abstraction. Use the vocabulary of the people consuming the result.

**Design request:** deliver a contract, not code. **Review:** describe a reachable failure and a narrower representation. **Refactor:** preserve observable behavior unless the user explicitly changes it. Plain documentation edits need none of these ceremonies.

## Choose the smallest useful representation

| Problem | Representation | Check for a bypass |
| --- | --- | --- |
| Two otherwise identical IDs can be swapped | Distinct newtypes with private representation | Raw parameters at the public boundary |
| A value has units, range or normalization rules | Fallible constructor, `TryFrom` or parser | Unchecked deserialization, default or database decode |
| A record contains contradictory flags or fields | Enum variants carrying only the data each state requires | An independent status field that can disagree |
| The next operation depends on a previous step | Consuming typestate if the caller knows the step; enum if the state arrives at runtime | A constructor that jumps directly to the terminal state |
| Absence and failed lookup mean different things | `Result<Option<T>, E>` or a named outcome | Treating a failed read as absence |

Keep genuinely independent optional attributes optional. Split the parsing of external data from the pure decision. Put clocks, persistence and notifications at the edge. Name errors by the choice they give the caller, not by strings from a dependency.

## Worked case: claiming a job

`ready: bool` and `claimed_by: Option<String>` admit a ready job with an owner. Replace them with `Ready` and `Claimed(OwnerId)`. Parse `OwnerId` on entry, including when loading persisted records. Write the transition before editing:

| State and input | Outcome | Durable effect |
| --- | --- | --- |
| Ready, valid claimant | Proposed claim | Compare expected revision and store the owner atomically |
| Already claimed by a different owner | `AlreadyClaimed` | None |
| Write result lost | Outcome unknown | Reconcile by operation identity before replay |

Two callers can both observe `Ready`. A Rust enum eliminates contradictory local data; it cannot serialize concurrent writers. Name the storage operation that rejects a stale revision. Whether a repeated request by the same owner is a replay or a conflict is a contract decision, not a convenient default.

## Deliver the requested scope

For design, give **terms → invariants → transitions → errors → effects → examples**. State any unresolved policy and show one consequence. Cover a success and a counterexample for each material rule. In a project requiring a formal packet, use its schemas and [model](domain-model-template.md), [types](type-contract-checklist.md) and [hazard](workflow-hazard-template.md) notes. Only when required, emit `domain-model.md`, `type-contracts.md`, `workflow-model.md`, `error-taxonomy.md`, `boundary-map.md`, `hazard-analysis.md`, `contract.md`, `traceability-matrix.jsonl` and [proof-seeds.jsonl](proof-seed-guide.md). Check IDs, clause links and JSONL shape. Seeds are not proofs or final obligations. Otherwise answer inline.

For refactoring, trace every constructor, caller and serializer first. Migrate them together. Separate wire compatibility from internal types, explicitly handling invalid legacy records. Never invent a migration default that converts an impossible state into success. Match closed alternatives exhaustively. Keep recovery paths that need the previous state usable after a rejected operation.

Run the project's focused static check for a behavior-preserving change. For changed behavior check public results, unchanged data after rejection, round trips and a contested transition where relevant. Report the invalid state removed, the runtime rule that still needs enforcement, and what was verified. See [model choices](decision-matrix.md), [migration steps](refactoring-playbook.md) and [examples](examples.md) when the design is nontrivial.
