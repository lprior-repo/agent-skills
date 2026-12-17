# Manual coverage checklist

Choose checks that distinguish correct behavior from a plausible failure. Examples assume an approved, already running local catalog and a trusted read-only CLI. Substitute documented operations and non-sensitive fixtures; these are not test results.

## CLI

- [ ] Confirm the executable and relevant subcommand help match the intended build. Check a documented example against known fixture values, not merely nonempty output.
- [ ] Contrast omitted and explicitly empty values, wrong types, invalid choices, or a documented lower bound and its neighbor. Use small inputs. For text handling try a quoted name containing spaces or Unicode.
- [ ] Check machine-readable stdout separately from diagnostics on stderr. Look for partial success, stray banners, crashes and errors that fail to identify the offending argument or how to correct it.

```bash
# Bash: preserve the status even with errexit enabled. Use a runner that
# reports the two streams separately when their destination matters.
probe() {
  local rc=0
  timeout 5s "$@" || rc=$?
  printf 'exit=%d\n' "$rc" >&2
  return "$rc"
}
probe ./catalog list --help
probe ./catalog list --limit 1 --format json
# Expected rejection: keep the original status visible.
probe ./catalog list --limit nope || :
```

Record the printed status, not the status of `:`. With GNU `timeout`, 124 normally indicates the time limit, 125 a wrapper error, 126 an invocation failure and 127 a missing command. Distinguish these from the program's own documented exits. Don't pipe through a formatter and report its exit as the application's. If a pipeline is necessary in Bash, save `codes=("${PIPESTATUS[@]}")` immediately afterward, before another command resets it.

## HTTP

- [ ] Verify method, path, query and fixture against the contract. Use a known small response. For an ordinary failure try an invalid filter or a documented absent fixture.
- [ ] Check transport, HTTP status, media type and body independently. Compare field types, values, ordering and pagination to the fixture. Check that an error describes the bad field rather than returning a success envelope or generic server error.

```bash
rc=0
curl -q -sS --connect-timeout 2 --max-time 5 \
  --write-out '\nHTTP %{http_code} type=%{content_type}\n' \
  'http://127.0.0.1:8080/catalog?limit=1' || rc=$?
printf 'curl exit=%d\n' "$rc" >&2
```

`-q` disables curl's default config. Don't follow redirects to an unapproved target. Without `--fail`, a completed 404 can have curl exit 0; `000` isn't a server response. A nonzero transport exit can leave a partial body even when headers arrived. Keep multiline bodies intact and exclude the status trailer from JSON checks. For a captured JSON body in `$body`, a fixture-specific assertion could be:

```bash
jq -e '.items | type == "array" and length == 1 and .[0].id == "book-17"' <<<"$body"
```

## Workflow and reporting

- [ ] Trace a meaningful result across steps, e.g. the item returned by a filter has the same identity and price in its detail view. A success message alone doesn't prove the result.
- [ ] For regressions compare like inputs and versions. With existing approved text captures, `diff -u before.txt after.txt` exits 0 for identical, 1 for differences, and greater than 1 for trouble. Explain which differences affect the contract.
- [ ] For multiple cases use `Case | Command/request | Expected | Actual excerpt | Exit/HTTP | Verdict`. Name gaps and blockers separately. Distinguish observed symptoms from suspected causes.
