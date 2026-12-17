use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::fs::File;
use std::process::Command;
use tempfile::tempdir;

pub(crate) fn vet(task: &Value) -> Result<()> {
    let temp_dir = tempdir().context("creating temporary directory for CUE validation")?;
    let schema_path = temp_dir.path().join("task-schema.cue");
    std::fs::write(&schema_path, include_bytes!("../schemas/task-schema.cue"))?;
    let task_path = temp_dir.path().join("task.json");
    let task_file = File::create(&task_path).context("creating temporary task JSON")?;
    serde_json::to_writer(task_file, task).context("serializing task JSON")?;

    let output = Command::new("cue")
        .arg("vet")
        .arg(&schema_path)
        .arg(&task_path)
        .arg("-d")
        .arg("#Task")
        .output()
        .context("running `cue vet`; ensure the CUE CLI is installed")?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    bail!(
        "CUE task validation failed ({}): {}{}",
        output.status,
        stdout,
        stderr
    );
}

pub(crate) fn implementation(task: &Value, bead_id: &str) -> Result<String> {
    let title = required_string(task, "title")?;
    let preconditions = optional_string_list(task, &["contracts", "preconditions"])?;
    let postconditions = optional_string_list(task, &["contracts", "postconditions"])?;
    let invariants = optional_string_list(task, &["contracts", "invariants"])?;
    let happy_tests = optional_string_list(task, &["tests", "happy"])?;
    let error_tests = optional_string_list(task, &["tests", "error"])?;

    Ok(format!(
        r#"package validation

import "list"

#BeadImplementation: {{
  bead_id: {}
  title: {}

  contracts_verified: {{
    preconditions_checked: bool & true
    postconditions_verified: bool & true
    invariants_maintained: bool & true
    precondition_checks: {}
    postcondition_checks: {}
    invariant_checks: {}
  }}

  tests_passing: {{
    all_tests_pass: bool & true
    happy_path_tests: [...string] & list.MinItems({})
    error_path_tests: [...string] & list.MinItems({})
    required_happy_tests: {}
    required_error_tests: {}
  }}

  code_complete: {{
    implementation_exists: string
    tests_exist: string
    checks!: [...{{
      command!: string & =~"\\S"
      exit_code!: 0
      evidence!: string & =~"\\S"
    }}] & list.MinItems(1)
  }}

  completion: {{
    all_sections_complete: bool & true
    documentation_updated: bool
    beads_closed: bool
    timestamp: string
  }}
}}
"#,
        cue_string(bead_id)?,
        cue_string(title)?,
        serde_json::to_string(preconditions)?,
        serde_json::to_string(postconditions)?,
        serde_json::to_string(invariants)?,
        happy_tests.len(),
        error_tests.len(),
        serde_json::to_string(happy_tests)?,
        serde_json::to_string(error_tests)?,
    ))
}

fn required_string<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .with_context(|| format!("task field `{key}` must be a string"))
}

fn optional_string_list<'a>(value: &'a Value, path: &[&str]) -> Result<&'a [Value]> {
    let Some(value) = path
        .iter()
        .try_fold(value, |current, key| current.get(*key))
    else {
        return Ok(&[]);
    };
    let values = value
        .as_array()
        .with_context(|| format!("task field `{}` must be a string list", path.join(".")))?;
    if values.iter().any(|v| !v.is_string()) {
        bail!("task field `{}` must be a string list", path.join("."));
    }
    Ok(values)
}

fn cue_string(value: &str) -> Result<String> {
    serde_json::to_string(value).context("encoding CUE string literal")
}

#[cfg(test)]
mod tests {
    use super::implementation;
    use serde_json::json;

    #[test]
    fn implementation_escapes_hostile_strings_as_literals() -> anyhow::Result<()> {
        let task = json!({
            "title": "title \"quoted\"\n#Injected: true",
            "contracts": {
                "preconditions": ["line\nbreak", "quote: \""],
                "postconditions": [],
                "invariants": []
            },
            "tests": {"happy": ["test\nname"], "error": []}
        });
        let schema = implementation(&task, "id\n#Injected: true")?;
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("schema.cue");
        std::fs::write(&file, schema)?;
        let output = std::process::Command::new("cue")
            .arg("export")
            .arg(file)
            .args(["-e", "[#BeadImplementation.bead_id, #BeadImplementation.title, #BeadImplementation.contracts_verified.precondition_checks]"])
            .output()?;
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let fields: serde_json::Value = serde_json::from_slice(&output.stdout)?;
        assert_eq!(
            fields,
            json!([
                "id\n#Injected: true",
                task["title"],
                ["line\nbreak", "quote: \""]
            ])
        );
        Ok(())
    }

    #[test]
    fn implementation_defaults_missing_requirement_lists_to_empty() {
        let task = json!({"title": "small task"});
        let result = implementation(&task, "task-one");

        assert!(result.is_ok());
        let schema = result.as_ref().map_or("", String::as_str);
        assert!(schema.contains("precondition_checks: []"));
        assert!(schema.contains("happy_path_tests: [...string] & list.MinItems(0)"));
        assert!(schema.contains("required_error_tests: []"));
    }

    #[test]
    fn implementation_rejects_non_string_requirement_values() {
        let task = json!({"title": "task", "contracts": {"preconditions": [7]}});

        assert!(implementation(&task, "task-one").is_err());
    }
}
