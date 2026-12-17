# Rust behavior tests

Use the crate's manifest, feature set, public exports and existing fixtures. The examples assume a stock library exposing `remaining(available: u16, requested: u16) -> Result<u16, ReserveError>`. Adapt them to the real API; don't add a test-only implementation. Use ordinary `#[test]` cases unless an existing helper or dependency buys something specific.

## Pin the decision that could be wrong

A `#[cfg(test)]` module beside a pure rule is a good place for a small table. Keep the expected values visible, include the row on failure, and make every row assert something. For example, the equality row catches a too-strict bound while the unequal rejection catches swapped error fields.

```rust
#[cfg(test)]
mod tests {
    use super::{remaining, ReserveError};

    #[test]
    fn remaining_accepts_positive_orders_up_to_available_stock() {
        for (available, requested, expected) in [(7, 2, 5), (3, 3, 0), (u16::MAX, 1, 65534)] {
            assert_eq!(
                remaining(available, requested),
                Ok(expected),
                "available={available}, requested={requested}"
            );
        }
    }

    #[test]
    fn remaining_rejects_zero_quantity() {
        assert_eq!(remaining(3, 0), Err(ReserveError::ZeroQuantity));
    }

    #[test]
    fn remaining_reports_both_counts_when_stock_is_insufficient() {
        let error = ReserveError::Insufficient { available: 3, requested: 4 };
        assert_eq!(remaining(3, 4), Err(error));
    }
}
```

If the error type lacks `PartialEq`, match its variant and compare contractual fields. Make unexpected variants and success fail explicitly. Don't use `if let` with no failing alternative. With `rstest`, named `#[case::at_limit(...)]` rows give separate runner names; reserve `#[values(...)]` products for genuinely interacting dimensions.

## Test an effect where a caller can see it

Put black-box cases in the package's `tests/` targets. Import the public crate, not source files by path. Reuse a builder for incidental setup; keep the decisive state and assertions in the case.

- For a durable reservation, seed 7, reserve 2, assert the returned 5, close the writer and reopen the same isolated store. Assert a fresh read of 5. Checking only the return value misses a lost write.
- For a failed multi-record operation, compare both records with their known starting values and check for unwanted emitted events after processing reaches a defined completion point. An immediately empty queue isn't evidence that no event will arrive.
- For an external delivery boundary, a local recording sink can expose destination, payload and multiplicity. Assert the promised delivery request, not a private call order. Don't claim the remote recipient received it.

Use [the CLI example](bdd.md) when argument parsing, process exit and persisted effects are part of the promise.

## Generate states, not copies of the algorithm

When `proptest` is available, generate valid and invalid classes deliberately. Bound collection sizes and compose dependent inputs rather than discarding most samples. Widen the oracle's arithmetic so overflow in the implementation cannot also corrupt the expectation.

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn accepted_orders_conserve_stock(
        (available, requested) in (1u16..=u16::MAX)
            .prop_flat_map(|n| (Just(n), 1u16..=n))
    ) {
        let left = remaining(available, requested)
            .expect("a positive order within stock must succeed");
        prop_assert_eq!(u32::from(left) + u32::from(requested), u32::from(available));
    }

    #[test]
    fn excess_orders_preserve_the_requested_and_available_counts(
        (available, requested) in (0u16..u16::MAX)
            .prop_flat_map(|n| (Just(n), (n + 1)..=u16::MAX))
    ) {
        let error = ReserveError::Insufficient { available, requested };
        prop_assert_eq!(remaining(available, requested), Err(error));
    }
}
```

Here the invalid strategy excludes `u16::MAX` as starting stock before adding 1. Keep named boundary tests even when random generation can reach them. Preserve minimized failures and replay seeds using repository conventions. For codecs, pair a round trip with independently specified bytes; for sorting, check ordering **and** preservation of duplicates, not merely length.

## Select a check that can falsify the claim

Example selectors for a package named `stock`. Choose the relevant one, not the whole list. Use the runner and flags the project actually supports.

```sh
cargo test -p stock --lib tests::remaining_rejects_zero_quantity -- --exact
cargo test -p stock --test reservations
cargo nextest run -p stock -E 'test(accepted_orders_conserve_stock)'
```

`--exact` needs the full module path. If the filter matches nothing, list tests on that target (`cargo test -p stock --lib -- --list`) and correct the selector. Check that the case isn't disabled by a feature or ignored. Preserve runner exit status and failure details; don't report a successful build as an executed test.

## Optional evidence, not prerequisites

- **Snapshots (`insta`):** use for intentionally stable structured output. Mask only incidental nondeterminism, inspect the diff against the contract, and never bulk-accept unrelated changes.
- **Mutation and coverage:** a hit line need not have an effective assertion. For a missed `cargo-mutants` change, identify a reachable difference and add a discriminating case. Separate equivalent changes, compile failures and timeouts from actual catches. Scope `cargo-llvm-cov` reports to the measured target.
- **Local parser fuzzing:** seed a bounded target with valid, truncated, oversized and malformed examples. Check promised consumption, rejection or canonicalization as well as panic freedom. Reduce failures to deterministic public-API tests.
- **Kani:** for a critical bounded rule, specify the real function, symbolic inputs, preconditions and property. For stock, constrain a positive order to available units and assert success and conservation in widened arithmetic. Check rejected inputs separately; never assume away the branch at issue. Record bounds and limitations separately from behavior evidence.
- **Performance (`criterion`):** only for a requested performance claim. Use a representative bounded fixture, keep unrelated setup outside the timed loop, consume outputs and compare like-for-like baselines. Timing is not a correctness oracle.

For expensive work require explicit scope, a narrow target, wall-clock and memory limits, and bounded parallelism. A per-case timeout alone does not bound an entire campaign. If tooling, permissions or limits are unavailable, report that limitation rather than launching a broad run.
