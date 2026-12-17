# External OMP calls and session visibility

Use this adapter from another agent with shell access. Inside OMP, prefer its already available native tools. The installed CLI/docs are authoritative; these commands were checked with OMP 18.20.0 on 2026-11-12 (America/Chicago).

## Choose the operation

| User intent | Action | Evidence to return |
| --- | --- | --- |
| Ask DeepSeek a new question or give OMP a separate task | Fresh bounded print/JSONL run | Exact provider/model, actual answer, terminal outcome and observed checks |
| See how other OMP sessions are going | Read-only status snapshot, then scoped native reads if needed | PID/cwd, Collab busy state when available, recent recorded events, failures and uncertainty |
| Send instructions into an existing running session | Authorized Collab control connection | Target identity and observed prompt delivery; delivery is not task completion |
| Continue a stopped saved session | Check ownership before explicit resume/restore | Lease result, reconciled working state and actual continuation outcome |

A capability question authorizes only the necessary bounded capability check, not an unrelated coding job. Follow existing session authorization for actual tasks. A request to inspect sessions does not authorize sending messages to them.

## DeepSeek V4.1 route

```bash
omp models deepseek --json
```

Find the exact object with `selector` equal to `deepseek/deepseek-flash`. Its display `name` was `DeepSeek-V4.1-Flash`; the wire `model` is `deepseek-flash`. A live text-only request returned `OMP_DEEPSEEK_OK` with process exit 0. Neither the alias nor that response establishes a dated **10/17** backend revision. If that revision is mandatory, report it as unverified rather than claiming the alias pins it. Do not switch to `deepseek-v4-flash`, Pro, another provider, or a local GPU as a fallback.

For a minimal authorized connectivity check:

```bash
omp --cwd /tmp --model deepseek/deepseek-flash --thinking low \
  --mode json -p --no-session --no-title --no-tools --no-lsp --no-pty \
  --no-extensions --no-context-files --no-skills --no-rules \
  --max-time 45s 'Reply with exactly OMP_DEEPSEEK_OK. Do not call tools.'
```

For substantive work, choose an explicit real cwd, exact model and time bound; supply the user's bounded task and necessary source context. Enable only the capabilities the task needs. The minimal check deliberately excludes skills/context/tools, so it does not prove skill loading, coding ability or a working agent workflow. Do not cargo-cult its disabled capabilities into an implementation run. Do not add `--auto-approve`, `--plan-yolo`, relaxed approval modes, settings changes or persistent configuration just to avoid a rejection. If skills are needed, allow skill discovery and require successful reads of the exact skill paths in the worker's transcript. Keep [local GPU dispatch](local-gpu.md) separate; DeepSeek is not a replacement for a user-pinned GPU lane.

Machine output is JSONL events. Capture stdout, stderr, the OS process/session handle and exit status without echoing credentials. Retain output under a uniquely named private run directory when needed; never overwrite another session's artifacts. A yielded command is still running: wait on the same returned handle rather than launching a duplicate. Parse completed messages, `turn_end`/`agent_end`, errors and nested task results. Launcher exit 0 or `isTerminal: true` alone does not establish that child tasks or requested work succeeded. Report child failures even when the launcher succeeds.

## Read-only status

```bash
# From the installed oh-my-pi skill directory
bash scripts/omp-status.sh
```

The Linux helper prints Collab metadata and live top-level OMP processes, with cwd and a bounded selection of recent runtime log metadata. It uses Bash, `omp`, `ps`, `readlink`, `tail` and `jq`; it makes no model request or configuration change. It excludes daemon/browser worker processes and never prints full argv, prompts, account records, join secrets or raw log payloads. It does not prove the health of the user's project or rerun their tests.

`collab.busy` is the live whole-turn state. Without a Collab host, a live PID proves only that OMP is open; recent log activity and a previous `stopReason` do not prove it is currently working, idle, crashed or complete. Missing/rotated logs and process-exit races are reported rather than treated as failures of the user's task. For a follow-up status request take a fresh bounded snapshot; avoid unattended busy loops. Preserve active processes and eval kernels.

For task details, prefer the target's available read-only seance contract or scoped OMP native reads. Check the installed session docs and selector schema before using them. Do not export or dump entire private transcripts to obtain one status fact. Mark another agent's claimed test results as reported unless you inspect the matching raw evidence yourself. A final user report should distinguish running, awaiting input, aborted, paused, failed and completed only where evidence supports the label.

## Reach an existing session

```bash
omp collab list --json
```

The list contains host identity, PID, session/cwd, connection state and access level. Empty `hosts` is a successful discovery result, not a reason to relaunch sessions. If needed, have the owner run `/collab` in the intended session; `/collab view` provides reading only. Do not enable automatic sharing or change relay settings as part of skill installation.

After the user authorizes sending instructions, retrieve the chosen host's control link with `omp collab link <actual-instance-id-or-pid> --json` and join using `omp join <control-link>` or the supported browser guest. Consult `omp read omp://collab.md` before first use. Treat control URLs as secrets; do not paste them into chat, reports or public artifacts. Confirm target identity and a ready connection before delivery. Guests can prompt, steer/interrupt and control host subagents; host-only slash commands (including skill commands), shell sigils, model changes and resume are not guest commands. To use a skill, send an ordinary task instruction requiring the host/worker to read its exact `skill://` URI or path, and check the actual successful read. Do not interpret a view-only link as permission to write.

If no control connection is available, report that limitation and the exact owner action needed. Do not write to `/dev/pts`, use terminal injection, alter session JSONL/leases or attach a second owner to the same conversation. Starting `omp --mode rpc` creates a separate controlled process; it does not attach to the user's existing TUI.

## Resume only when appropriate

Read `omp session --help`, then check known IDs with:

```bash
omp session lease --json -- ACTUAL_SESSION_ID
```

`held` means another live OMP owns the session; do not resume it concurrently. `unknown` is not proof the session is safe to take over: verify the target process and relevant workspace state. Resume/restore only when the user requested continuation and ownership is resolved. Restore can restart unfinished side effects; first reconcile the existing work and child results.

## Installation and verification

Check that `omp read skill://oh-my-pi` reads the intended installation. An already running host's skill catalog can be stale; a new host session may be needed to refresh discovery. Do not restart a user's live session to refresh it.

Discovery, a text ping, status inspection and cross-session control are separate checks. Report which actually passed. Do not claim prompt delivery or Collab control was tested when no host was connected.
