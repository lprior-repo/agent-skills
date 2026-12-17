#!/usr/bin/env bash
# Isolate the runner from real projects, persistent state and external tools.
set -euo pipefail
runner=$(cd -- "$(dirname -- "$0")/../scripts" && pwd)/liza-advanced.nu
sandbox=$(mktemp -d)
trap 'rm -rf -- "$sandbox"' EXIT
export HOME="$sandbox" PATH="$sandbox/bin:$PATH"
mkdir -p "$sandbox/bin" "$sandbox/project dir/mutants.out"
cd "$sandbox/project dir"
touch Cargo.toml
printf '%s\n' '{"outcomes":[{"summary":"CaughtMutant"}]}' >mutants.out/outcomes.json
cat >"$sandbox/bin/cargo" <<'FIXTURE'
#!/usr/bin/env bash
set -eu
while (( $# )); do
  if [[ $1 == --output ]]; then
    if [[ $REPORT != absent ]]; then
      mkdir -p "$2/mutants.out"
      printf '%s\n' "$REPORT" >"$2/mutants.out/outcomes.json"
    fi
    exit "${STATUS:-0}"
  fi
  shift
done
exit 64
FIXTURE
chmod +x "$sandbox/bin/cargo"
rq() { nu --no-config-file "$runner" "$@"; }
rq init
rq task-add regression
rq claim regression qa
rq gen-start regression
export REPORT
for REPORT in absent '{"outcomes":[]}' '{"outcomes":[{"scenario":"Baseline","summary":"Success"}]}' '{"outcomes":[{"summary":"Timeout"}]}' '{"outcomes":[{"summary":"Unviable"}]}' '{"outcomes":[{"summary":"CaughtMutant"},{"summary":"Unknown"}]}'; do
  if rq mutate regression . >log 2>&1; then echo "Incorrect pass: $REPORT"; exit 1; fi
  grep -q UNVERIFIED log || { cat log; exit 1; }
done
rq export-json regression | jq -e '(.findings | length)==0 and (.done_when | length)==0'
REPORT='{"outcomes":[{"summary":"MissedMutant"},{"summary":"MissedMutant"}]}'
if STATUS=2 rq mutate regression . >log 2>&1; then exit 1; fi
grep -q '2 uncaught mutants' log || { cat log; exit 1; }
rq export-json regression | jq -e '(.findings | length)==2 and (.done_when | length)==1 and (.beads_filed | length)==0'
if REPORT=absent rq validate regression >log 2>&1; then exit 1; fi
grep -q UNVERIFIED log
REPORT='{"outcomes":[{"scenario":"Baseline","summary":"Success"},{"summary":"CaughtMutant"}]}'
rq validate regression | grep '1/1 passed'
rq lineage-replay regression
rq mutate regression . | grep '1 caught, 0 missed'
