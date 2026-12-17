mod quality;
mod render;
mod schema;
mod session;
mod workflow;

use anyhow::{Context, Result, ensure};
use clap::{Parser, Subcommand};
use session::{Session, State};
use std::{fs, io, path::Path};

#[derive(Parser)]
#[command(
    version,
    about = "Plan, review, validate and persist Beads tasks",
    arg_required_else_help = true
)]
struct Cli {
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Create a YAML planning session without touching the tracker.
    Init {
        #[arg(long)]
        session_id: String,
        #[arg(long)]
        description: String,
    },
    List,
    /// Delete local session state only, not issues or schemas.
    Reset {
        session: String,
    },
    Status {
        session: String,
    },
    Report {
        session: String,
    },
    /// Supply JSON on stdin (default), inline with --task-json, or as a file.
    AddTask {
        session: String,
        #[arg(long, conflicts_with = "file")]
        task_json: Option<String>,
        file: Option<String>,
    },
    ShowTasks {
        session: String,
    },
    ReviewTask {
        session: String,
        task: String,
    },
    QualityGate {
        session: String,
    },
    GenerateBead {
        session: String,
        task: String,
    },
    Validate {
        session: String,
        bead: String,
    },
    /// Create one validated issue in the current bd workspace.
    Create {
        session: String,
        bead: String,
    },
    /// Generate, validate and create all outstanding issues.
    Process {
        session: String,
    },
    /// Rewrite existing issue descriptions from the session's tasks.
    RefreshCreated {
        session: String,
    },
    ShowBead {
        session: String,
        bead: String,
    },
    ShowErrors {
        session: String,
    },
    ShowCreated {
        session: String,
    },
}

fn list() -> Result<()> {
    let dir = session::directory()?;
    if !dir.try_exists()? {
        println!("No planning sessions found.");
        return Ok(());
    }
    let mut paths = fs::read_dir(dir)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<io::Result<Vec<_>>>()?;
    paths.retain(|p| p.extension().is_some_and(|ext| ext == "yml"));
    paths.sort();
    if paths.is_empty() {
        println!("No planning sessions found.");
        return Ok(());
    }
    println!("Planning Sessions:");
    let errors = paths
        .iter()
        .filter_map(|path| match session::load(path) {
            Ok(s) => {
                println!(
                    "• {}\n  Status: {} | Tasks: {} | Created: {}\n  {}",
                    s.id, s.status, s.summary.total_tasks, s.summary.created, s.description
                );
                None
            }
            Err(err) => {
                eprintln!("{err:#}");
                Some(())
            }
        })
        .count();
    ensure!(errors == 0, "{errors} unreadable sessions");
    Ok(())
}

fn show_status(s: &Session) {
    let summary = &s.summary;
    println!(
        "Planning Session: {}\nStatus: {}\nCreated: {}\nUpdated: {}",
        s.id,
        s.status,
        s.created_at,
        s.updated_at.as_ref().map_or(&s.created_at, |v| v)
    );
    println!(
        "\nSummary:\n  Total Tasks: {}\n  Generated:   {}\n  Valid:       {}\n  Invalid:     {}\n  Created:     {}\n  Failed:      {}",
        summary.total_tasks,
        summary.generated,
        summary.valid,
        summary.invalid,
        summary.created,
        summary.failed
    );
}

fn show_beads(s: &Session, state: State) -> Result<()> {
    s.beads
        .values()
        .filter(|b| b.status == state)
        .try_for_each(|b| {
            let task = s.task(&b.task_id)?;
            if state == State::Created {
                println!(
                    "• {}: {}",
                    b.bd_id.as_ref().map_or(&b.id, |i| i),
                    task.title
                );
            } else {
                println!(
                    "• {}: {}\n  {}",
                    b.id,
                    task.title,
                    b.validation_error.as_deref().map_or("unknown error", |e| e)
                );
            }
            Ok(())
        })
}

fn report(s: &Session) -> Result<()> {
    let summary = &s.summary;
    println!(
        "PLANNING SESSION REPORT\nSession: {}\nDescription: {}\n\nRESULTS:\n  Successfully created: {} beads\n  Invalid beads: {}\n  Failed creations: {}",
        s.id, s.description, summary.created, summary.invalid, summary.failed
    );
    if summary.created > 0 {
        println!("Created Beads:");
        show_beads(s, State::Created)?;
    }
    if summary.invalid > 0 {
        println!("Invalid Beads (need fixing):");
        show_beads(s, State::Invalid)?;
    }
    println!("State file: {}", session::path(&s.id)?.display());
    Ok(())
}

fn show_tasks(s: &Session) {
    println!("Tasks in session {}:", s.id);
    s.tasks.values().for_each(|t| {
        println!(
            "• {}: {}\n  Type: {} | Priority: {} | Effort: {}\n  Status: {}",
            t.id, t.title, t.kind, t.priority, t.effort, t.status
        );
        if let Some(id) = &t.bead_id {
            println!("  Bead: {id}");
        }
    });
}

fn gate(s: &Session) -> Result<()> {
    let (mut passed, mut warned, mut failed) = (0usize, 0usize, 0usize);
    s.tasks.values().for_each(|t| {
        let score = quality::review(&t.data).score;
        let verdict = match score {
            80.. => {
                passed += 1;
                "PASS"
            }
            60..=79 => {
                warned += 1;
                "WARN"
            }
            _ => {
                failed += 1;
                "FAIL"
            }
        };
        println!("{}: {} - {verdict} {score}/100", t.id, t.title);
    });
    println!("Results: {passed} passed, {warned} warnings, {failed} failures");
    ensure!(failed == 0, "{failed} tasks failed quality review");
    Ok(())
}

fn read_task(inline: Option<&str>, file: Option<&str>) -> Result<serde_json::Value> {
    match (inline, file) {
        (Some("-"), _) | (None, None | Some("-")) => {
            serde_json::from_reader(io::stdin().lock()).context("Invalid task JSON on stdin")
        }
        (Some(raw), _) => serde_json::from_str(raw).context("Invalid task JSON"),
        (None, Some(path)) => serde_json::from_slice(&fs::read(path)?).context("Invalid task file"),
    }
}

fn change(id: &str, run: impl FnOnce(&mut Session) -> Result<()>) -> Result<()> {
    let path = session::path(id)?;
    let _lock = session::lock(&path)?;
    let mut s = session::load(&path)?;
    ensure!(
        s.updated_at.is_some(),
        "This historical summary has no editable task records"
    );
    run(&mut s)
}

fn init(id: String, description: String) -> Result<()> {
    let path = session::path(&id)?;
    let _lock = session::lock(&path)?;
    ensure!(!path.try_exists()?, "Session '{id}' already exists");
    let mut s = Session::new(id, description)?;
    session::save(&mut s)?;
    println!(
        "Planning session initialized: {}\n   Description: {}\n   State: {}",
        s.id,
        s.description,
        path.display()
    );
    Ok(())
}

fn reset(path: &Path, id: &str) -> Result<()> {
    let _lock = session::lock(path)?;
    if path.try_exists()? {
        fs::remove_file(path)?;
        println!("Session reset: {id}");
    } else {
        println!("Session not found: {id}");
    }
    Ok(())
}

fn main() -> Result<()> {
    let load = |id: &str| session::load(&session::path(id)?);
    match Cli::parse().command {
        Action::List => list()?,
        Action::Init {
            session_id,
            description,
        } => init(session_id, description)?,
        Action::Reset { session } => reset(&session::path(&session)?, &session)?,
        Action::Report { session } => report(&load(&session)?)?,
        Action::Status { session } => show_status(&load(&session)?),
        Action::ShowTasks { session } => show_tasks(&load(&session)?),
        Action::ShowCreated { session } => {
            println!("Created Beads in session {session}:");
            show_beads(&load(&session)?, State::Created)?;
        }
        Action::ShowErrors { session } => {
            let s = load(&session)?;
            println!("Validation Errors in session {session}:");
            if s.summary.invalid == 0 {
                println!("  No validation errors.");
            }
            show_beads(&s, State::Invalid)?;
        }
        Action::ShowBead { session, bead } => println!("{}", load(&session)?.bead(&bead)?.yaml),
        Action::ReviewTask { session, task } => {
            let s = load(&session)?;
            let t = s.task(&task)?;
            println!("Task: {task} - {}\n{}", t.title, quality::review(&t.data));
        }
        Action::QualityGate { session } => gate(&load(&session)?)?,
        Action::AddTask {
            session,
            task_json,
            file,
        } => {
            let data = read_task(task_json.as_deref(), file.as_deref())?;
            change(&session, |s| {
                s.add(data)?;
                session::save(s)?;
                let (_, t) = s.tasks.last().context("Missing new task")?;
                println!("Task added: {} - {}", t.id, t.title);
                Ok(())
            })?;
        }
        Action::GenerateBead { session, task } => {
            change(&session, |s| workflow::generate(s, &task))?;
        }
        Action::Validate { session, bead } => change(&session, |s| workflow::validate(s, &bead))?,
        Action::Create { session, bead } => change(&session, |s| workflow::create(s, &bead))?,
        Action::RefreshCreated { session } => change(&session, workflow::refresh)?,
        Action::Process { session } => change(&session, |s| {
            let result = workflow::process(s);
            report(s)?;
            result
        })?,
    }
    Ok(())
}
