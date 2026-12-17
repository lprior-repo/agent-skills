---
name: beads
description: "Work with bd issues and .beads repositories: dependencies, claims, closure, shared handoff and Dolt recovery for missing issues, locks or failed sync. Not ordinary Git or general database work."
---

# Beads: preserve ownership and history

Use the live tracker as the backlog in a `.beads/` repository. Don't create a parallel TODO file, planning database or side list. Outside a tracker, don't initialize one just to answer a question. A status request is read-only: no claim, sync or configuration changes.

## Pick the next action

| Request | Do this | Check before going further |
| --- | --- | --- |
| Inspect an issue | Confirm the checkout and pinned `bd`; use `bd where`, then `bd show "$id" --json` | ID, owner, blockers and acceptance criteria match the request |
| Find work | Inspect `bd ready --json` and `bd status` | A filtered or limited ready list is not the entire tracker |
| Take ownership | For an eligible, unclaimed issue use `bd update "$id" --claim` | Re-read owner and status; stop on contention or an ambiguous outcome |
| Record a discovery | Search for existing work first; if authorized use `bd create "Outcome" --deps "discovered-from:$id"` | Save the returned ID. Check the graph before retrying an interrupted creation |
| Close | Compare actual evidence with each acceptance criterion; use `bd close "$id" --reason "$summary"` | Verify the live status. Report any unmet condition instead of closing prematurely |

A discovery link records provenance, not a blocker. If the current task A cannot finish until B is fixed, `bd dep add A B` makes A depend on B. Check both endpoints and cycles. See [graph examples](ontology.md) when sequencing work.

## Synchronize only the intended store

Identify backend, writer and remote using repository instructions, `.beads/metadata.json`, local settings and `bd dolt remote list`. Check compatibility before opening an older database. For shared work, synchronize the approved tracker before claiming if required, after protecting pending changes. Serialize embedded access through one writer. Source Git and tracker history are distinct; keep `.beads/dolt/` and `.beads/backup/` out of source Git.

Before `bd dolt pull` or `bd dolt push`, check divergence and destination. Verify visibility and outgoing history before publication. Never expose private logs, issue contents or credentials. No implicit public mirror, remote replacement or force. For handoff report IDs, actual status, checks, unresolved work and whether tracker changes were synced or remain local. Use the [handoff checklist](workflow.md) for shared sessions.

## If the tracker looks wrong

Stop writes. Keep the sanitized error, expected ID, last known good state and pending work. Use [read-only Dolt diagnostics](references/cli-reference.md) only against the identified backend.

- **Zero ready rows:** check filters, branch, prefix, blockers and a known ID. An empty queue can be correct; a read error is not an empty database.
- **Embedded lock:** identify the writer and coordinate access. The directory may be the only live copy. Do not launch a second server, break locks or delete it.
- **Server failure:** verify the configured database, endpoint and service owner. Preserve diagnostics before an approved restart. Do not assume the local checkout is authoritative.
- **Schema or metadata mismatch:** recover the compatible CLI and matching configuration. Never auto-migrate or initialize over the old data.
- **Divergent histories or corruption:** preserve both heads and unpushed work. Follow the [isolated restore procedure](references/beads-integration.md). No destructive repair without approval and a tested rollback path.

After repair, confirm the backend, a recently changed issue, labels, statuses, typed dependencies and pending changes. `bd ready -n 1` returning successfully proves access, not completeness. State what was recovered, what remains uncertain and the next safe action.
