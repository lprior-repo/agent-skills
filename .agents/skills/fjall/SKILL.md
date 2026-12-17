---
name: fjall
description: "Design, implement, review or recover Fjall 3.x embedded Rust stores: keyspaces, atomic batches, journal sync, replay, backups, scan costs and compaction stalls. Includes migration from v2 partitions. Not general SQL, filesystem repair or unrelated database tuning."
---

# Fjall 3.x: what does success guarantee?

Identify the invariant, the point where the caller hears success, and which failures the write must survive. Atomic visibility, journal persistence, a consistent read view and an independent backup are different guarantees.

**If data looks missing, don't open or initialize anything yet.** Stop writes and preserve the original. Check the intended path, mounted device, generation, expected keyspaces and owning process. Both `open()` and `keyspace()` can create missing state. Never remove a lock, journal, manifest or blob to force startup. Diagnose on an authorized isolated copy.

## Establish the storage contract

Inspect the resolved crate version, features, open options, codecs and callers. In v3, the v2 `Keyspace` became `Database` and `Partition` became `Keyspace`. Share handles from one long-lived database owner per directory. A keyspace options factory configures creation; reopening isn't a schema migration. Test format changes on copies and retain a compatible rollback generation.

- Order keys by equality prefix, then sortable fields, then a unique tie-breaker. Frame variable components unambiguously. Encode unsigned sequence numbers as fixed-width big-endian bytes so 256 sorts after 255. Check overflow, nonempty keys, [encoded size limits](https://docs.rs/fjall/3.1.13/src/fjall/batch/item.rs.html) and total batch bytes before staging.
- `insert` replaces existing values. A snapshot followed by a [write batch](https://docs.rs/fjall/3.1.13/fjall/struct.OwnedWriteBatch.html) isn't compare-and-swap. Serialize the whole read/check/write decision or use the resolved transaction API. On optimistic conflict, re-read and revalidate within a retry bound. Keep non-repeatable effects outside retries.
- Use one `db.snapshot()` with `Readable` for related reads across keyspaces. Distinguish `Ok(None)` from storage or decoding errors. Iterators yield [consuming guards](https://docs.rs/fjall/3.1.13/fjall/struct.Guard.html): use `key()?` for keys alone or `into_inner()?` for both fields. Bound scans and release views promptly; they can retain old versions.

## Choose the acknowledgement point

Check manual journal persistence and per-batch overrides. [`Buffer`](https://docs.rs/fjall/3.1.13/fjall/enum.PersistMode.html) flushes to operating-system buffers, `SyncData` requests data sync, and `SyncAll` requests data and metadata sync. For a durable group, serialize commits, bound group age, count and bytes, and acknowledge only the covered group after `db.persist(PersistMode::SyncAll)?` succeeds. Neither sync nor `Drop` replaces a backup.

**Example: record the first edit in a fresh local notebook.** This [3.1.13](https://docs.rs/fjall/3.1.13/fjall/) example assumes a new temporary directory and one writer:

```rust
use fjall::{Database, KeyspaceCreateOptions, PersistMode};

fn first_edit(path: &std::path::Path) -> fjall::Result<()> {
    let db = Database::builder(path).open()?;
    let edits = db.keyspace("edits", KeyspaceCreateOptions::default)?;
    let heads = db.keyspace("heads", KeyspaceCreateOptions::default)?;
    let receipts = db.keyspace("receipts", KeyspaceCreateOptions::default)?;
    let mut batch = db.batch().durability(Some(PersistMode::SyncAll));
    batch.insert(&edits, "note:0001", "draft");
    batch.insert(&heads, "note", "0001");
    batch.insert(&receipts, "request-7", "note:0001");
    batch.commit()
}
```

For subsequent requests, check the receipt **before** the expected head. If the reply was lost, compare the original intent against the recorded edit and return the same sequence; reject different intent under the same ID. Two distinct requests expecting head 1 cannot both claim 2, even inside one group. Check staged changes too. On commit or sync error, stop durable acknowledgements, preserve the cause and reconcile receipts after recovery rather than assuming nothing landed.

## Recover and verify

For an offline backup, stop intake, settle queued writes, sync, release all handles and copy the entire closed store plus required artifacts. Record checksums, format and durable watermark. Never copy a changing tree file by file. Restore independently with effects disabled; allow journal recovery, then validate heads, receipts, indexes and representative reads before readiness.

An MVCC view isn't a backup. A derived application snapshot only accelerates replay: validate identity, schema, checksum and sequence against the captured head. Replay contiguous history after that sequence without reissuing effects. Discard a bad derived snapshot only if complete history remains. On gaps or damaged authoritative data, stop and restore.

When authorized, test lost replies, competing edits and reopen in fresh directories. Assert all three records agree and retries create no duplicate. A killed process doesn't simulate power loss. For stalls, compare queue wait, sync latency, L0 backlog, retained views and free space before changing durability or compaction. Report version, acknowledgement boundary, recovered watermark, checks and unresolved risk.

**Reference notes:** [API](references/api-surface.md), [version changes](references/version-history.md), [replay](references/event-sourcing.md), [operations](references/operations.md), [LSM internals](references/lsm-internals.md), [configuration](references/configuration.md), [troubleshooting](references/troubleshooting.md). Verify examples against the resolved release.
