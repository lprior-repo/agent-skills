use crate::{
    render, schema,
    session::{self, Bead, Session, State, Task, now, save},
};
use anyhow::{Context, Result, bail, ensure};
use chrono::Local;
use serde::Deserialize;
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};
use tempfile::NamedTempFile;
use uuid::Uuid;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    let value = String::from_utf8(out.stdout).ok()?.trim().to_owned();
    (out.status.success() && !value.is_empty()).then_some(value)
}

fn schema_target() -> Result<(String, PathBuf)> {
    let root = match git(&["rev-parse", "--show-toplevel"]) {
        Some(path) => PathBuf::from(path),
        None => env::current_dir()?,
    };
    let dir =
        env::var_os("BEADS_SCHEMA_DIR").map_or_else(|| root.join(".beads/schemas"), PathBuf::from);
    let remote = git(&["remote", "get-url", "origin"]);
    let repo = remote
        .as_deref()
        .map_or(root.as_path(), Path::new)
        .file_name()
        .and_then(|s| s.to_str())
        .context("Cannot determine repository name")?;
    let name = repo.strip_suffix(".git").map_or(repo, |s| s);
    let random = Uuid::new_v4().simple().to_string();
    let id = format!("{name}-{}-{random:.8}", Local::now().format("%Y%m%d%H%M%S"));
    fs::create_dir_all(&dir)?;
    let path = fs::canonicalize(dir)?.join(format!("{id}.cue"));
    Ok((id, path))
}

pub fn generate(s: &mut Session, task_id: &str) -> Result<()> {
    let task = s.task(task_id)?;
    ensure!(
        task.status == "PENDING" && task.bead_id.is_none(),
        "Task '{task_id}' has already been generated"
    );
    let (id, path) = schema_target()?;
    let yaml = render::markdown(&task.data, &id)?;
    let cue = schema::implementation(&task.data, &id)?;
    let mut file = NamedTempFile::new_in(path.parent().context("Invalid schema path")?)?;
    file.write_all(cue.as_bytes())?;
    file.persist_noclobber(&path)?;
    let task = s.tasks.get_mut(task_id).context("Missing task")?;
    task.status = "GENERATED".into();
    task.bead_id = Some(id.clone());
    task.schema_file = Some(path.clone());
    s.beads.insert(
        id.clone(),
        Bead {
            id: id.clone(),
            task_id: task_id.into(),
            yaml,
            status: State::Generated,
            generated_at: now(),
            bd_id: None,
            validated_at: None,
            created_at: None,
            refreshed_at: None,
            validation_error: None,
            creation_error: None,
            extra: indexmap::IndexMap::new(),
        },
    );
    save(s)?;
    println!(
        "Bead generated: {id} for task {task_id}\nCUE validation schema: {}",
        path.display()
    );
    Ok(())
}

pub fn validate(s: &mut Session, id: &str) -> Result<()> {
    let bead = s.bead(id)?;
    ensure!(
        bead.status != State::Created,
        "Cannot revalidate an already created bead"
    );
    let task = s.task(&bead.task_id)?;
    let check = if bead.yaml.trim().is_empty() {
        Err(anyhow::anyhow!("Bead YAML is empty"))
    } else {
        schema::vet(&task.data)
    };
    let bead = s.beads.get_mut(id).context("Missing bead")?;
    bead.validated_at = Some(now());
    bead.status = if check.is_ok() {
        State::Valid
    } else {
        State::Invalid
    };
    bead.validation_error = check.as_ref().err().map(ToString::to_string);
    save(s)?;
    check?;
    println!("Bead validated: {id}");
    Ok(())
}

fn bd(args: &[&str], body: Option<&str>) -> Result<String> {
    let mut command = Command::new("bd");
    command.args(args);
    let mut file = if let Some(content) = body {
        ensure!(
            content.len() <= 1_000_000,
            "Bead description too large (max 1 MB)"
        );
        let mut tmp = NamedTempFile::new()?;
        tmp.write_all(content.as_bytes())?;
        command.arg("--body-file").arg(tmp.path());
        Some(tmp)
    } else {
        None
    };
    let out = command.output().context("Running bd")?;
    if let Some(tmp) = file.take() {
        tmp.close()?;
    }
    ensure!(
        out.status.success(),
        "bd failed ({}): {}{}",
        out.status,
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}

#[derive(Deserialize)]
struct Issue {
    id: String,
}

fn persist(task: &Task, bead: &Bead) -> Result<String> {
    // A crash can occur after bd commits but before the local YAML rename.
    let reference = format!("planner:{}", bead.id);
    let existing = bd(
        &[
            "list",
            "--all",
            "--external-ref",
            &reference,
            "--json",
            "--brief",
        ],
        None,
    )?;
    let issues: Vec<Issue> =
        serde_json::from_str(&existing).context("Reading existing bd issues")?;
    match issues.as_slice() {
        [issue] => return Ok(issue.id.clone()),
        [] => (),
        _ => bail!("More than one issue has external ref {reference}"),
    }
    let header = task.schema_file.as_ref().map_or_else(String::new, |path| {
        format!(
            "# CUE Validation Schema\n# Set schema to the path below, then run: cue vet \"$schema\" implementation.json -d '#BeadImplementation' -c\n# Schema location: {}\n\n",
            path.display()
        )
    });
    let body = format!("{header}{}", bead.yaml);
    let raw = bd(
        &[
            "create",
            "--json",
            "--title",
            &task.title,
            "-t",
            &task.kind,
            "-p",
            &task.priority.to_string(),
            "--external-ref",
            &reference,
        ],
        Some(&body),
    )?;
    let issue: Issue = serde_json::from_str(&raw)
        .context("Parsing bd create result; retry will reconcile by external ref")?;
    ensure!(!issue.id.is_empty(), "bd returned an empty ID");
    Ok(issue.id)
}

pub fn create(s: &mut Session, id: &str) -> Result<()> {
    let bead = s.bead(id)?;
    ensure!(
        bead.status == State::Valid,
        "Cannot create bead '{id}': status must be VALID"
    );
    let outcome = persist(s.task(&bead.task_id)?, bead);
    let bead = s.beads.get_mut(id).context("Missing bead")?;
    match outcome {
        Ok(issue) => {
            bead.status = State::Created;
            bead.created_at = Some(now());
            bead.creation_error = None;
            bead.bd_id = Some(issue.clone());
            save(s)?;
            println!("Bead created in bd: {id} -> {issue}");
            Ok(())
        }
        Err(err) => {
            bead.creation_error = Some(format!("{err:#}"));
            save(s)?;
            Err(err)
        }
    }
}

fn issue_id(raw: &str) -> Option<&str> {
    let candidate = raw
        .trim()
        .split_once(": ")
        .map_or(raw.trim(), |(_, rest)| rest)
        .split_whitespace()
        .next()?;
    let (prefix, suffix) = candidate.rsplit_once('-')?;
    (!prefix.is_empty()
        && !suffix.is_empty()
        && !candidate.starts_with('-')
        && candidate
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)))
    .then_some(candidate)
}

pub fn refresh(s: &mut Session) -> Result<()> {
    ensure!(!s.beads.is_empty(), "No generated beads to refresh");
    let mut refreshed = 0usize;
    let keys: Vec<_> = s.beads.keys().cloned().collect();
    keys.iter().try_for_each(|id| -> Result<()> {
        let bead = s.bead(id)?;
        let yaml = render::markdown(&s.task(&bead.task_id)?.data, id)?;
        if bead.status == State::Created {
            let Some(issue) = bead.bd_id.as_deref().and_then(issue_id) else {
                eprintln!("Skipping {id}: could not parse bd issue id");
                return Ok(());
            };
            bd(&["update", issue], Some(&yaml))?;
            refreshed += 1;
        }
        let bead = s.beads.get_mut(id).context("Missing bead")?;
        bead.yaml = yaml;
        bead.refreshed_at = Some(now());
        Ok(())
    })?;
    session::save(s)?;
    println!(
        "Refreshed {refreshed} created bd issues from planner session {}. Skipped: {}",
        s.id,
        keys.len().saturating_sub(refreshed)
    );
    Ok(())
}

pub fn process(s: &mut Session) -> Result<()> {
    let pending: Vec<_> = s
        .tasks
        .values()
        .filter(|t| t.status == "PENDING")
        .map(|t| t.id.clone())
        .collect();
    pending.iter().try_for_each(|id| generate(s, id))?;
    let generated: Vec<_> = s
        .beads
        .values()
        .filter(|b| b.status == State::Generated)
        .map(|b| b.id.clone())
        .collect();
    generated.iter().try_for_each(|id| validate(s, id))?;
    ensure!(
        !s.beads.values().any(|b| b.status == State::Invalid),
        "Session contains invalid beads; see show-errors"
    );
    let valid: Vec<_> = s
        .beads
        .values()
        .filter(|b| b.status == State::Valid)
        .map(|b| b.id.clone())
        .collect();
    valid.iter().try_for_each(|id| create(s, id))
}

#[cfg(test)]
mod tests {
    use super::issue_id;
    #[test]
    fn accepts_legacy_bd_messages_and_bare_ids_not_titles() {
        assert_eq!(issue_id("✓ Created issue: vb-xyz — fix"), Some("vb-xyz"));
        assert_eq!(issue_id("my-app-9j.1"), Some("my-app-9j.1"));
        assert_eq!(issue_id("bad output vb-xyz"), None);
    }
}
