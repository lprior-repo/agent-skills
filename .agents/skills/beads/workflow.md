# Tracker handoff checklist

Use the checkout's approved `bd` executable. In an embedded repository, the coordinator alone runs these steps, sequentially. A remote name is not proof of its destination.

| Stage | Action | Stop condition |
| --- | --- | --- |
| Identify | `bd where`, `bd status`, `bd dolt remote list` privately | Wrong store, incompatible schema, unverified remote or lock owner |
| Synchronize | For authorized shared work, inspect outstanding changes before `bd dolt pull` from the approved default | Divergence, ambiguous target or unprotected local work |
| Choose | `bd ready --json` then `bd show "$id" --json` | Missing requirement, hard blocker, existing owner or wrong lane |
| Claim | `bd update "$id" --claim`, then `bd show "$id" --json` | Unexpected owner or status; never override a claim |
| Record | Add sanitized outcome and evidence references; link discovered work | Private data, unknown write outcome or duplicate ID |
| Finish | `bd close "$id" --reason "$summary"` only after verification; re-read | Failed check, incomplete acceptance, unapproved scope change |
| Sync | For approved tracker changes, `bd dolt push` to the confirmed default or use the repository's explicit remote procedure | Public release not approved, non-fast-forward, failed sync or missing destination |

For ambiguous writes, inspect affected IDs and the target history before any retry. Preserve both sides of conflicts; never infer that closure wins over another person's edit. Do not run an automatic repair, force-push, switch remotes or use source Git as a substitute for database sync.

Handoff: `ID | owner/status | acceptance evidence | outstanding dependency | tracker destination and sync result | source revision | deployment state`. A completed code bead can truthfully say “not deployed.”
