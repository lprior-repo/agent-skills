# Model the states a caller can actually observe

Begin with a sentence in the caller’s vocabulary: “A held seat can be confirmed before the hold expires.” Identify the identity, the facts required to decide, and the consequence of rejection.

| Design pressure | Representation |
| --- | --- |
| Seat and booking identifiers share an encoding but are not interchangeable | Separate private-field newtypes, validated at entry |
| A hold always has an expiry; an available seat never does | `enum Seat { Available, Held(Hold), Confirmed(Booking) }` |
| Only a held seat can be confirmed | A transition taking `Hold`, not a status string and optional expiry |
| Current state is known only after reading a record | Decode into the enum and match it exhaustively before calling the transition |
| A missing record differs from a failed read | `Result<Option<Seat>, ReadError>` |

Use a closed enum for runtime alternatives. Use distinct input and output types when the compiler already knows the stage. Do not add a generic state parameter merely to rename an ordinary enum.

## Example: expired at the exact deadline

```rust
fn confirm(hold: Hold, now: Timestamp) -> Result<Booking, Expired> {
    if now >= hold.expires_at {
        return Err(Expired { hold });
    }
    Ok(Booking { seat: hold.seat, holder: hold.holder })
}
```

Here `Expired` retains the hold because the caller needs its identity to release it. The core does not read the clock or write a record. If competing writers are possible, the action must also check that the persisted hold is still the one examined. A valid in-memory `Booking` alone cannot establish that the seat was committed.

Keep fields and alternate constructors inside the module that owns the invariant. Check conversions from older formats, defaults, deserialization and mutation APIs. Borrow a validated view while its source lives; move or own only the portion that needs to survive it. Verify the last instant before expiry, equality, and a stale hold replaced between read and commit.
