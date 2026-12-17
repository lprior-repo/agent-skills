# Write one task the planner can validate

This example specifies behavior for a hypothetical importer. Save the JSON as `task.json` only when creating a draft. Replace the example inputs with the target's actual contract. Do not assume these flags, exit codes or file formats exist in another project.

```json
{
  "id": "reject-duplicates",
  "title": "Reject repeated input IDs before replacing the destination",
  "type": "task",
  "priority": 1,
  "effort": "2hr",
  "description": "Import two-column rows with numeric IDs. On any duplicate in the input, report the two row numbers and leave the original destination intact.",
  "ears": {
    "ubiquitous": ["THE SYSTEM SHALL preserve row order on import"],
    "event_driven": [{"trigger": "WHEN an input ID repeats", "shall": "THE SYSTEM SHALL return exit 2 and identify the first and repeated row"}],
    "unwanted": [
      {"condition": "IF input contains duplicate IDs", "shall_not": "THE SYSTEM SHALL NOT replace the destination", "because": "A failed import must preserve existing data"},
      {"condition": "IF the input cannot be opened", "shall_not": "THE SYSTEM SHALL NOT create output", "because": "Missing input is not an empty import"}
    ]
  },
  "contracts": {
    "preconditions": ["The source path names a readable file"],
    "postconditions": ["Each accepted input row appears once, in source order"],
    "invariants": ["The source never changes", "Rejected input leaves the destination byte-for-byte unchanged"]
  },
  "tests": {
    "happy": ["Import ID 7 alone and observe one row with ID 7", "Import IDs 8 then 3 and read back 8 then 3"],
    "error": ["IDs 7,8,7 return exit 2 naming rows 1 and 3 and retain the original file", "Missing input returns an error and creates no output"],
    "edge": ["Adjacent IDs 7,7 report rows 1 and 2"],
    "contract": ["After rejection compare destination bytes with the saved pre-import bytes"]
  },
  "research": {"questions": ["Which function first opens the destination for writing?"]},
  "inversions": {"data_integrity_failures": [{"failure": "A late duplicate truncates the old destination", "prevention": "Complete validation before replacing output", "test_for_it": "Seed an existing destination and reject a duplicate in the last row"}]},
  "implementation": {
    "phase_1": ["Exercise a duplicate on the last row against a nonempty destination"],
    "phase_2": ["Track the first row per ID and reject duplicates before replacing output"]
  },
  "anti_hallucination": {"no_placeholder_values": ["Use the importer’s actual row numbering convention"]}
}
```

The [task schema](schemas/task-schema.cue) defines the accepted fields. Use a unique lowercase slug, a type from `feature`, `bug`, `task`, `epic`, `chore`, integer priority 0–4 and effort `15min`, `30min`, `1hr`, `2hr` or `4hr`. Preserve EARS prefixes. Include at least two distinct success and two error cases. Don't add invented paths or irrelevant tasks just to increase a score.
