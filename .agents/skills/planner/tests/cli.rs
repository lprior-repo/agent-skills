use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::{
    env, fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};
use tempfile::tempdir;

fn command(dir: &Path, bin: &str) -> Command {
    let mut cmd = Command::new(bin);
    cmd.current_dir(dir)
        .env_clear()
        .env("PATH", env::var_os("PATH").unwrap_or_default())
        .env("HOME", dir)
        .env("BD_NON_INTERACTIVE", "1")
        .env("BEADS_DIR", dir.join(".beads"))
        .env("GIT_CEILING_DIRECTORIES", dir);
    cmd
}
fn run(dir: &Path, args: &[&str], success: bool) -> Result<String> {
    let output = command(dir, env!("CARGO_BIN_EXE_planner"))
        .args(args)
        .output()?;
    let text = format!(
        "{}{}",
        String::from_utf8(output.stdout)?,
        String::from_utf8(output.stderr)?
    );
    assert_eq!(output.status.success(), success, "{args:?}: {text}");
    Ok(text)
}
fn task() -> Value {
    json!({"id":"task-001","title":"Reader: preserve \"quoted\" lines", "type":"task","priority":2,"effort":"1hr","description":"Read a text file without transforming its contents.",
    "ears":{"ubiquitous":["THE SYSTEM SHALL return the exact contents"],"event_driven":[{"trigger":"WHEN given a path","shall":"THE SYSTEM SHALL read the file"}],"unwanted":[{"condition":"IF absent","shall_not":"THE SYSTEM SHALL NOT report success","because":"callers need a failure code"}]},
    "contracts":{"preconditions":["File exists"],"postconditions":["Output equals input"],"invariants":["File is unchanged"]},"tests":{"happy":["Read one line", "Read a quoted line"],"error":["Missing file returns exit 4","Invalid input returns exit 3"],"edge":["Read empty text"],"contract":["File remains unchanged"]}})
}
fn init(dir: &Path) -> Result<()> {
    run(
        dir,
        &[
            "init",
            "--session-id",
            "demo",
            "--description",
            "Read lines",
        ],
        true,
    )?;
    Ok(())
}
fn populated(dir: &Path) -> Result<String> {
    init(dir)?;
    fs::write(dir.join("task.json"), serde_json::to_vec(&task())?)?;
    run(dir, &["add-task", "demo", "task.json"], true)?;
    let result = run(dir, &["generate-bead", "demo", "task-001"], true)?;
    let id = result
        .strip_prefix("Bead generated: ")
        .and_then(|s| s.split_whitespace().next())
        .context("missing generated ID")?;
    Ok(id.to_owned())
}

#[test]
fn rejects_traversal_duplicates_and_invalid_cue_without_losing_data() -> Result<()> {
    let tmp = tempdir()?;
    let d = tmp.path();
    init(d)?;
    for id in ["../demo", "a/b", "a\\b", "..", "", &"a".repeat(101)] {
        assert!(run(d, &["reset", id], false)?.contains("Invalid session ID"));
    }
    let args = ["init", "--session-id", "demo", "--description", "different"];
    assert!(run(d, &args, false)?.contains("already exists"));
    let mut bad = task();
    bad["tests"]["happy"] = json!(["only one"]);
    assert!(
        run(
            d,
            &["add-task", "demo", "--task-json", &bad.to_string()],
            false
        )?
        .contains("CUE task validation failed")
    );
    let mut child = command(d, env!("CARGO_BIN_EXE_planner"))
        .args(["add-task", "demo", "--task-json", "-"])
        .stdin(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .context("stdin")?
        .write_all(task().to_string().as_bytes())?;
    assert!(child.wait()?.success());
    assert!(
        run(
            d,
            &["add-task", "demo", "--task-json", &task().to_string()],
            false
        )?
        .contains("already exists")
    );
    assert!(run(d, &["status", "demo"], true)?.contains("Total Tasks: 1"));
    assert!(run(d, &["list"], true)?.contains("Read lines"));
    assert!(run(d, &["review-task", "demo", "task-001"], true)?.contains("OVERALL QUALITY SCORE:"));
    assert!(run(d, &["quality-gate", "demo"], true)?.contains("0 failures"));
    run(d, &["reset", "demo"], true)?;
    assert!(run(d, &["list"], true)?.contains("No planning sessions"));
    Ok(())
}

#[test]
fn companion_schema_requires_successful_project_checks_without_assuming_ci() -> Result<()> {
    let tmp = tempdir()?;
    let d = tmp.path();
    let id = populated(d)?;
    let schema = d.join(format!(".beads/schemas/{id}.cue"));
    let mut report = json!({
        "contracts_verified": {},
        "tests_passing": {
            "happy_path_tests": ["one line", "quoted line"],
            "error_path_tests": ["missing file", "invalid input"]
        },
        "code_complete": {
            "implementation_exists": "reader.sh",
            "tests_exist": "tests/reader.sh"
        },
        "completion": {"documentation_updated": false, "beads_closed": false, "timestamp": "2026-01-01T00:00:00Z"}
    });
    let accepts = |report: &Value| -> Result<bool> {
        fs::write(d.join("report.json"), serde_json::to_vec(report)?)?;
        let output = command(d, "cue")
            .arg("vet")
            .arg(&schema)
            .args(["report.json", "-d", "#BeadImplementation", "-c"])
            .output()?;
        Ok(output.status.success())
    };
    let check = json!({"command":"sh tests/reader.sh","exit_code":0,"evidence":"quotes preserved"});
    report["code_complete"]["checks"] = json!([check]);
    assert!(accepts(&report)?);
    for invalid in [
        json!([]),
        json!([{"command":"sh tests/reader.sh","exit_code":0}]),
        json!([check, {"command":"sh tests/empty.sh","exit_code":1,"evidence":"wrong content"}]),
    ] {
        report["code_complete"]["checks"] = invalid;
        assert!(!accepts(&report)?);
    }
    Ok(())
}

#[test]
fn invalid_document_is_recorded_and_cannot_be_created() -> Result<()> {
    let tmp = tempdir()?;
    let d = tmp.path();
    let id = populated(d)?;
    let file = d.join(".local/share/planner/sessions/demo.yml");
    let mut state: Value = serde_yaml::from_slice(&fs::read(&file)?)?;
    state["beads"][&id]["yaml"] = json!("");
    fs::write(file, serde_yaml::to_string(&state)?)?;
    assert!(run(d, &["validate", "demo", &id], false)?.contains("empty"));
    assert!(run(d, &["show-errors", "demo"], true)?.contains("Bead YAML is empty"));
    assert!(run(d, &["create", "demo", &id], false)?.contains("must be VALID"));
    Ok(())
}

#[test]
fn process_resumes_after_interrupted_save_and_refreshes_one_real_issue() -> Result<()> {
    let tmp = tempdir()?;
    let d = tmp.path();
    let init_bd = command(d, "bd")
        .args([
            "init",
            "--non-interactive",
            "--skip-hooks",
            "--skip-agents",
            "--prefix",
            "ptest",
        ])
        .output()?;
    assert!(
        init_bd.status.success(),
        "{}",
        String::from_utf8_lossy(&init_bd.stderr)
    );
    let id = populated(d)?;
    assert!(run(d, &["show-tasks", "demo"], true)?.contains(&id));
    let draft = run(d, &["show-bead", "demo", &id], true)?;
    assert!(draft.contains("Output equals input"));
    assert!(draft.contains("Boundary cases:\n1. Read empty text"));
    assert!(!draft.contains("None specified"));
    assert!(!draft.contains("moon ci"));
    assert!(draft.contains("If approval or destination is missing or ambiguous, do not push"));
    let schema = command(d, "cue")
        .args(["eval"])
        .arg(d.join(format!(".beads/schemas/{id}.cue")))
        .output()?;
    assert!(
        schema.status.success(),
        "{}",
        String::from_utf8_lossy(&schema.stderr)
    );
    run(d, &["generate-bead", "demo", "task-001"], false)?;
    run(d, &["validate", "demo", &id], true)?;
    let file = d.join(".local/share/planner/sessions/demo.yml");
    let before = fs::read(&file)?;
    run(d, &["create", "demo", &id], true)?;
    let first = run(d, &["show-created", "demo"], true)?;
    assert!(first.contains("ptest-"));
    fs::write(&file, before)?;
    assert!(run(d, &["process", "demo"], true)?.contains("Successfully created: 1 beads"));
    assert_eq!(run(d, &["show-created", "demo"], true)?, first);
    run(d, &["process", "demo"], true)?;
    assert!(run(d, &["report", "demo"], true)?.contains("Failed creations: 0"));
    assert!(run(d, &["refresh-created", "demo"], true)?.contains("Refreshed 1"));
    let output = command(d, "bd")
        .args(["list", "--all", "--json"])
        .output()?;
    let issues: Vec<Value> = serde_json::from_slice(&output.stdout)?;
    assert_eq!(issues.len(), 1);
    assert!(
        issues[0]["description"]
            .as_str()
            .is_some_and(|text| text.contains("Read a quoted line"))
    );
    Ok(())
}
