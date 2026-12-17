#!/usr/bin/env bash
# Read-only Linux snapshot. No prompts, control links, argv dumps or raw logs.
set -euo pipefail
for dependency in omp jq ps readlink tail; do
  command -v "$dependency" >/dev/null || {
    printf 'Missing dependency: %s\n' "$dependency" >&2
    exit 1
  }
done

printf 'Collab hosts (busy is live turn state):\n'
if ! omp collab list --json; then
  printf 'Collab discovery failed; process evidence follows.\n' >&2
fi
printf '\nOpen OMP processes (recorded log events are historical):\n'
process_count=0
while read -r omp_pid omp_elapsed; do
  [[ "$omp_pid" =~ ^[0-9]+$ ]] || continue
  omp_argv=()
  if ! mapfile -d '' -t omp_argv < "/proc/$omp_pid/cmdline" 2>/dev/null; then
    continue
  fi
  [[ ${#omp_argv[@]} -gt 0 ]] || continue
  # Helpers share the executable; identify them without exposing their argv.
  case "${omp_argv[*]}" in
    *__omp_worker*|*browser-relay*) continue ;;
  esac
  # Omit this snapshot's short-lived metadata probes if observed concurrently.
  case "${omp_argv[1]-}" in
    collab|models|read|session|ps|stats|usage) continue ;;
  esac
  omp_cwd=$(readlink "/proc/$omp_pid/cwd" 2>/dev/null || true)
  [[ -n "$omp_cwd" ]] || omp_cwd='unavailable (exited or inaccessible)'
  omp_log_root="${PI_CODING_AGENT_DIR:-$HOME/.omp/agent}/../logs"
  omp_latest_log=''
  for omp_candidate in "$omp_log_root"/omp.*."$omp_pid".log; do
    [[ -f "$omp_candidate" ]] || continue
    if [[ -z "$omp_latest_log" || "$omp_candidate" -nt "$omp_latest_log" ]]; then
      omp_latest_log=$omp_candidate
    fi
  done
  omp_events='[]'
  if [[ -n "$omp_latest_log" ]]; then
    # Skip a partial leading line and malformed/racing records; select metadata.
    omp_events=$(tail -c 262144 -- "$omp_latest_log" 2>/dev/null |
      jq -Rsc 'split("\n") | map(fromjson? | select(type == "object"))' || printf '[]')
  fi
  printf '%s\n' "$omp_events" | jq -s --argjson pid "$omp_pid" --arg elapsed "$omp_elapsed" \
    --arg cwd "$omp_cwd" --arg log "$omp_latest_log" '
      .[0] as $events |
      ($events | map(select(.message == "agent_end maintenance routing" and .route == "entered")) | last) as $ended |
      {pid: $pid, elapsed: $elapsed, cwd: $cwd,
       live_turn_state: "unknown; consult Collab busy if available",
       log: (if $log == "" then null else $log end),
       latest_log_at: ($events[-1].timestamp // null),
       last_recorded_turn_end: (if $ended == null then null else
         ($ended | {timestamp, sessionId, provider, model, stopReason}) end),
       recent_warning_events: ($events | map(select(.level == "warn" or .level == "error") |
         {timestamp, level, message}) | .[-3:])}'
  process_count=$((process_count + 1))
done < <(ps -C omp -o pid=,etime= 2>/dev/null || true)
if [[ $process_count -eq 0 ]]; then
  printf 'No accessible top-level OMP processes found.\n'
fi
