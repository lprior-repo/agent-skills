# Migrate a primitive without changing the wire contract

Use this checklist when a representation permits a real mistake, such as passing a line number where a byte offset is required. Leave ordinary implementation counters alone.

1. **Find the boundary.** Trace construction, storage, serialization, external callers and error handling. Record units, range, normalization, valid absence and compatibility promises. Check whether a public signature change is authorized.
2. **Define the invariant.** Give the concept a private representation. Use `TryFrom` for rejection, `From` only for total conversions. Expose the operations callers actually need rather than unrestricted mutation or a blanket dereference.
3. **Close alternate entrances.** Check derives, defaults, builders, old records and test fixtures. Route external input through the constructor; reject invalid combinations rather than silently repairing them.
4. **Move the decision.** Update producers and consumers together. Keep raw encodings at real compatibility boundaries. Replace flag combinations with named states where that eliminates contradictory values. Remove obsolete validation and conversions once all paths use the invariant.
5. **Check the cost.** Prefer borrowing where the lifetime fits. Avoid cloning merely to quiet the borrow checker or retaining a large backing store for a tiny field. A type migration alone does not justify a new collection, dependency or thread pool.
6. **Check observable parity.** Compare historical input and exact output, first rejected value, maximum valid value, and error categories at a caller. Compile affected call sites when authorized. Separate intentional contract changes from regressions.

**Example:** A text editor persists one-based line numbers as decimal text. `LineNumber(NonZeroU32)` excludes zero, but a valid line number may still be outside the current document. Preserve decimal encoding, convert to a zero-based index with checked subtraction and `usize::try_from`, and use `get` against the current snapshot. Distinguish invalid syntax, zero, and a valid line absent from this revision. Do not clamp to the last line.
