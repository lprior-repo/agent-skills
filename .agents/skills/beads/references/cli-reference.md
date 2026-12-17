# Read-only Dolt diagnostics

Start at the repository root with the compatible Beads CLI. Select only the observations needed. Inspect output privately; remote URLs, commit messages and issue bodies can contain sensitive data.

```bash
bd where
bd status
bd dolt remote list
bd show "$id" --json
```

For **a verified, isolated Dolt checkout** (not a guessed path or a live server data directory), inspect local references and pending changes:

```bash
dolt status
dolt branch -av
dolt log -n 3
dolt diff --stat
dolt sql -q 'SHOW TABLES'
```

Tracking refs can be stale. Do not fetch or infer remote parity from local branches alone. Confirm the branch before comparing committed state with the working set. With a verified `main` branch and `issues` table, example queries are:

```sql
SELECT DOLT_HASHOF('main');
DESCRIBE issues;
SELECT status, COUNT(*) FROM issues GROUP BY status;
```

Inspect labels and dependency table schemas before comparing relationships. SQL column names can differ from export field names. Compare sorted keys in a private workspace, not raw rows in a public report. An existing SQL session can have a different branch from the CLI. Use an approved read-only connection to the intended branch; don't change a shared session or stage, commit, merge or push from diagnostics.
