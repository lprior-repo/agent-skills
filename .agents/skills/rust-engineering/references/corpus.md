# Look up a Rust claim or check a rule

Use the private 66-book corpus for an attribution, disputed technique or requested rule audit. Ordinary edits don't require a book search. A book example does not establish what a particular library version, build or running program does.

1. Locate the existing checkout, normally `~/src/books`. Set `BOOKS` to its confirmed path. If missing, say which evidence is unavailable. For language semantics use the Rust Reference or relevant standard library docs; for crates inspect the locked version, features and matching API. For speed claims, measure the workload.
2. For a rule audit read `BEST_PRACTICES.md`, then the applicable `id`, `sev`, `statement`, `detect` and `source` in `rules/rust-rules.yml`. For a question, retrieve the narrowest concept you can name:

```bash
make -C "$BOOKS" lookup Q="acquire release ordering"
make -C "$BOOKS" lookup Q="split_at_mut" BOOK=rustonomicon
```

Alternatively run `python3 "$BOOKS/tools/lookup.py" "ordering acquire" --limit 3` where permitted. Locate the passage using `dataset/chunks.jsonl`; verify the `<!-- page: N -->` marker and surrounding conditions in `dataset/corpus/<book>.md`. Check any example in `code/<book>/` against the current edition and actual API. Cite the book slug and verified page range. Never infer page numbers, invent quotes, or publish the corpus or long excerpts.

3. For a requested scan, set `crate` to the affected package and use `"$BOOKS/tools/scan.sh" "$crate/src"`. Test, bench and fuzz trees are excluded by default; include `--all` only for requested coverage. Consult `ast-grep/rules/` for a surprising result. Read the matched branch and its callers: a detector hit is a lead, not a defect. A failed scan is not a clean result.
4. Report `RULE-ID path:line — concrete risk, evidence, disposition`. A confirmed `must` failure blocks acceptance; explain exceptions to `should`; `consider` is advisory. Group repeated findings. Separate rule compliance from test, proof or benchmark evidence.
