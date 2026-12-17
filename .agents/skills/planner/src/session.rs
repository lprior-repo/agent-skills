use anyhow::{Context, Result, ensure};
use chrono::Local;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    env,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub fn now() -> String {
    Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Session {
    #[serde(rename = "session_id")]
    pub id: String,
    pub description: String,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
    pub status: String,
    #[serde(default)]
    pub tasks: IndexMap<String, Task>,
    #[serde(default)]
    pub beads: IndexMap<String, Bead>,
    pub summary: Summary,
    #[serde(flatten)]
    extra: IndexMap<String, Value>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Summary {
    pub total_tasks: usize,
    pub generated: usize,
    pub valid: usize,
    pub invalid: usize,
    pub created: usize,
    pub failed: usize,
    #[serde(flatten)]
    extra: IndexMap<String, Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub priority: u8,
    pub effort: String,
    pub data: Value,
    pub status: String,
    pub added_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bead_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema_file: Option<PathBuf>,
    #[serde(flatten)]
    extra: IndexMap<String, Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum State {
    Generated,
    Valid,
    Invalid,
    Created,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Bead {
    pub id: String,
    pub task_id: String,
    pub yaml: String,
    pub status: State,
    pub generated_at: String,
    #[serde(default, alias = "br_id", skip_serializing_if = "Option::is_none")]
    pub bd_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validated_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refreshed_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation_error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub creation_error: Option<String>,
    #[serde(flatten)]
    pub extra: IndexMap<String, Value>,
}

impl Session {
    pub fn new(id: String, description: String) -> Result<Self> {
        ensure!(
            !description.trim().is_empty(),
            "Description cannot be empty"
        );
        Ok(Self {
            id,
            description,
            created_at: now(),
            updated_at: Some(now()),
            status: "INITIALIZED".into(),
            tasks: IndexMap::new(),
            beads: IndexMap::new(),
            summary: Summary::default(),
            extra: IndexMap::new(),
        })
    }

    pub fn task(&self, id: &str) -> Result<&Task> {
        self.tasks
            .get(id)
            .with_context(|| format!("Task '{id}' not found in session"))
    }

    pub fn bead(&self, id: &str) -> Result<&Bead> {
        self.beads
            .get(id)
            .with_context(|| format!("Bead '{id}' not found in session"))
    }

    pub fn add(&mut self, data: Value) -> Result<()> {
        let text = |name: &str| {
            data.get(name)
                .and_then(Value::as_str)
                .with_context(|| format!("Missing task field: {name}"))
        };
        let id = text("id")?;
        ensure!(
            !self.tasks.contains_key(id),
            "Task ID '{id}' already exists in session"
        );
        let priority = data
            .get("priority")
            .and_then(Value::as_u64)
            .filter(|v| *v <= 4)
            .context("Priority must be an integer from 0 to 4")?;
        crate::schema::vet(&data)?;
        let task = Task {
            id: id.to_owned(),
            title: text("title")?.to_owned(),
            kind: text("type")?.to_owned(),
            priority: u8::try_from(priority)?,
            effort: text("effort")?.to_owned(),
            data,
            status: "PENDING".into(),
            added_at: now(),
            bead_id: None,
            schema_file: None,
            extra: IndexMap::new(),
        };
        self.tasks.insert(task.id.clone(), task);
        Ok(())
    }

    fn summarize(&mut self) {
        self.updated_at = Some(now());
        let mut counts = Summary {
            total_tasks: self.tasks.len(),
            generated: self.beads.len(),
            extra: std::mem::take(&mut self.summary.extra),
            ..Summary::default()
        };
        self.beads.values().for_each(|b| {
            counts.created += usize::from(b.status == State::Created);
            counts.valid += usize::from(matches!(b.status, State::Valid | State::Created));
            counts.failed += usize::from(b.creation_error.is_some() && b.status != State::Created);
            counts.invalid += usize::from(b.status == State::Invalid);
        });
        self.summary = counts;
    }
}

pub fn directory() -> Result<PathBuf> {
    let home = env::var_os("HOME").context("HOME is not set")?;
    Ok(PathBuf::from(home).join(".local/share/planner/sessions"))
}

pub fn path(id: &str) -> Result<PathBuf> {
    ensure!(
        !id.trim().is_empty()
            && id.chars().count() <= 100
            && !id.contains(['/', '\\'])
            && !id.contains("..")
            && !id.chars().any(char::is_control),
        "Invalid session ID: use 1–100 characters without separators, control characters or '..'"
    );
    Ok(directory()?.join(format!("{id}.yml")))
}

pub fn lock(path: &Path) -> Result<File> {
    let dir = path.parent().context("Missing session directory")?;
    fs::create_dir_all(dir)?;
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("lock"))?;
    file.lock().context("Locking planner session")?;
    Ok(file)
}

pub fn load(path: &Path) -> Result<Session> {
    let raw = fs::read(path).with_context(|| format!("Cannot open session {}", path.display()))?;
    let s: Session = serde_yaml::from_slice(&raw)
        .with_context(|| format!("Cannot parse session {}", path.display()))?;
    ensure!(
        path.file_stem().and_then(|v| v.to_str()) == Some(&s.id),
        "Session ID and filename differ"
    );
    Ok(s)
}

pub fn save(s: &mut Session) -> Result<()> {
    let path = path(&s.id)?;
    let dir = path.parent().context("Missing session directory")?;
    s.summarize();
    let mut tmp = NamedTempFile::new_in(dir)?;
    serde_yaml::to_writer(&mut tmp, s)?;
    tmp.flush()?;
    tmp.as_file().sync_all()?;
    tmp.persist(&path)?;
    File::open(dir)?.sync_all()?;
    Ok(())
}
