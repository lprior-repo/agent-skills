# Price a batch and write a receipt

A local checkout takes one to 64 line items. Each line has a nonzero `u16` quantity and a `u64` price in cents. Free items are legal. Reject an empty order, zero quantity or unrepresentable total before writing anything. The caller bounds input while decoding; the calculation also enforces the line limit for callers supplying slices.

```rust
use std::{io::{self, Write}, num::NonZeroU16};

#[derive(Debug, PartialEq, Eq)]
pub enum PriceError {
    Empty,
    TooManyLines,
    ZeroQuantity,
    Overflow,
}

#[derive(Debug)]
pub enum CheckoutError {
    Price(PriceError),
    Output(io::Error),
}

pub struct Line {
    units: NonZeroU16,
    unit_cents: u64,
}

impl Line {
    pub fn new(units: u16, unit_cents: u64) -> Result<Self, PriceError> {
        let units = NonZeroU16::new(units).ok_or(PriceError::ZeroQuantity)?;
        Ok(Self { units, unit_cents })
    }
}

pub fn price(lines: &[Line]) -> Result<u64, PriceError> {
    match lines.len() {
        0 => return Err(PriceError::Empty),
        1..=64 => {}
        _ => return Err(PriceError::TooManyLines),
    }
    lines.iter().try_fold(0u64, |sum, line| {
        let subtotal = line.unit_cents
            .checked_mul(u64::from(line.units.get()))
            .ok_or(PriceError::Overflow)?;
        sum.checked_add(subtotal).ok_or(PriceError::Overflow)
    })
}

pub fn checkout(lines: &[Line], out: &mut impl Write) -> Result<(), CheckoutError> {
    let cents = price(lines).map_err(CheckoutError::Price)?;
    writeln!(out, "total_cents={cents}").map_err(CheckoutError::Output)?;
    out.flush().map_err(CheckoutError::Output)
}
```

The constructor protects quantity, the calculation checks the entire batch, and only `checkout` touches the sink. Propagate rejected lines during decoding; skipping them would silently undercharge. Calculation visits at most 64 items. That does not bound time spent inside an arbitrary writer.

| Input or failure | Observable result |
| --- | --- |
| Two units at 125 and one at 50 | Exactly `total_cents=300` plus a newline |
| One free item | A zero-total receipt, not `Empty` |
| Two units at `u64::MAX` | Multiplication overflow; output unchanged |
| One unit at `u64::MAX`, then one at 1 | Addition overflow; output unchanged |
| Writer fails after a prefix or during flush | `Output` with cause; receipt may be partial |

A successful flush is not a durable commit. If partial receipts are forbidden, change the output contract and choose a transactional sink rather than blindly retrying on the same writer.
