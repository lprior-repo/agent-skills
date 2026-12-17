use anyhow::{Context, Result, bail};
use serde_json::Value;
use std::fmt::Write;

fn section(label: &'static str, body: String) -> impl std::fmt::Display {
    std::fmt::from_fn(move |out| {
        if body.is_empty() {
            return Ok(());
        }
        write!(out, "\n\n{label}:\n{body}")
    })
}

pub(crate) fn markdown(task: &Value, bead_id: &str) -> Result<String> {
    let text = |key| task.get(key).and_then(Value::as_str);
    let list = |key| items(task.pointer(key), key);
    let research = list("/research/files")?;
    let related = list("/context/related_files")?;
    let similar = task
        .pointer("/context/similar")
        .or_else(|| task.pointer("/context/similar_implementations"));
    let bullets = |label, key| list(key).map(|values| section(label, md_list(values)));
    Ok(format!(
        include_str!("../templates/bead.md.tmpl"),
        bead_id = bead_id,
        title = text("title").map_or("Untitled planner bead", |s| s),
        task_type = text("type").map_or("task", |s| s),
        priority = task
            .get("priority")
            .and_then(Value::as_u64)
            .map_or(2, |p| p),
        effort = text("effort").map_or("2hr", |s| s),
        description = text("description").map_or("No task description supplied.", |s| s),
        ears_ubiq = md_list(list("/ears/ubiquitous")?),
        ears_event = event_lines(list("/ears/event_driven")?, EventKind::Event)?,
        ears_state = section(
            "While in a state",
            event_lines(list("/ears/state_driven")?, EventKind::State)?
        ),
        ears_optional = section(
            "Optional behavior",
            event_lines(list("/ears/optional")?, EventKind::Optional)?
        ),
        ears_unwanted = event_lines(list("/ears/unwanted")?, EventKind::Unwanted)?,
        ears_complex = section(
            "Combined conditions",
            event_lines(list("/ears/complex")?, EventKind::Complex)?
        ),
        preconditions = md_list(list("/contracts/preconditions")?),
        postconditions = md_list(list("/contracts/postconditions")?),
        invariants = md_list(list("/contracts/invariants")?),
        research_files = section("Files to read before writing", md_list(research)),
        research_patterns = bullets("Patterns to search", "/research/patterns")?,
        research_questions = bullets("Open questions", "/research/questions")?,
        happy_tests = numbered(list("/tests/happy")?)?,
        error_tests = numbered(list("/tests/error")?)?,
        edge_tests = section("Boundary cases", numbered(list("/tests/edge")?)?),
        contract_tests = section("Contract checks", numbered(list("/tests/contract")?)?),
        phase_0 = bullets("Phase 0 — Research", "/implementation/phase_0")?,
        phase_1 = bullets("Phase 1 — Capture the behavior", "/implementation/phase_1")?,
        phase_2 = bullets("Phase 2 — Implementation", "/implementation/phase_2")?,
        phase_3 = bullets("Phase 3 — Integration", "/implementation/phase_3")?,
        phase_4 = bullets("Phase 4 — Verification", "/implementation/phase_4")?,
        anti_reads = section(
            "Read requirements",
            anti_read_lines(list("/anti_hallucination/read_before_write")?)?
        ),
        known_apis = bullets(
            "Known interfaces to confirm",
            "/anti_hallucination/apis_that_exist"
        )?,
        forbidden_apis = bullets(
            "Do not assume these interfaces",
            "/anti_hallucination/apis_that_do_not_exist"
        )?,
        no_placeholders = bullets(
            "Values that must be grounded",
            "/anti_hallucination/no_placeholder_values"
        )?,
        related_files = section("Related files", md_list(related)),
        similar = section(
            "Similar implementations",
            md_list(items(similar, "similar")?)
        ),
    ))
}

fn items<'a>(value: Option<&'a Value>, name: &str) -> Result<&'a [Value]> {
    match value {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(values)) => Ok(values),
        Some(_) => bail!("field {name} must be an array"),
    }
}

fn value_text(value: &Value) -> std::borrow::Cow<'_, str> {
    match value {
        Value::String(text) => std::borrow::Cow::Borrowed(text),
        _ => std::borrow::Cow::Owned(value.to_string()),
    }
}

fn md_list(items: &[Value]) -> String {
    items.iter().fold(String::new(), |mut out, item| {
        let field = ["path", "task", "question"]
            .iter()
            .find_map(|key| item.get(*key))
            .map_or(item, |v| v);
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str("- ");
        out.push_str(&value_text(field));
        out
    })
}

fn numbered(items: &[Value]) -> Result<String> {
    items
        .iter()
        .enumerate()
        .try_fold(String::new(), |mut out, (index, item)| {
            if !out.is_empty() {
                out.push('\n');
            }
            write!(out, "{}. {}", index + 1, value_text(item))?;
            Ok(out)
        })
}

#[derive(Clone, Copy)]
enum EventKind {
    Event,
    State,
    Optional,
    Unwanted,
    Complex,
}

fn event_lines(items: &[Value], kind: EventKind) -> Result<String> {
    if items.is_empty() {
        return Ok(match kind {
            EventKind::Event => "- None specified. Add an event-driven requirement before implementation if this is not an epic.".to_owned(),
            EventKind::Unwanted => "- None specified. Add at least one unwanted requirement before implementation.".to_owned(),
            _ => String::new(),
        });
    }
    items
        .iter()
        .map(|item| event_line(item, kind))
        .collect::<Result<Vec<_>>>()
        .map(|lines| lines.join("\n"))
}

fn event_line(item: &Value, kind: EventKind) -> Result<String> {
    let property = |name| {
        item.get(name)
            .map(value_text)
            .with_context(|| format!("missing {name} in EARS item"))
    };
    match kind {
        EventKind::Event => Ok(format!(
            "- Trigger: {}\n  - Shall: {}",
            property("trigger")?,
            property("shall")?
        )),
        EventKind::State => Ok(format!(
            "- State: {}\n  - Shall: {}",
            property("state")?,
            property("shall")?
        )),
        EventKind::Optional => Ok(format!(
            "- Condition: {}\n  - Shall: {}",
            property("condition")?,
            property("shall")?
        )),
        EventKind::Unwanted => Ok(format!(
            "- Condition: {}\n  - Shall not: {}\n  - Because: {}",
            property("condition")?,
            property("shall_not")?,
            property("because")?
        )),
        EventKind::Complex => Ok(format!(
            "- State: {}\n  - Trigger: {}\n  - Shall: {}",
            property("state")?,
            property("trigger")?,
            property("shall")?
        )),
    }
}

fn anti_read_lines(items: &[Value]) -> Result<String> {
    items
        .iter()
        .map(|entry| {
            let file = entry
                .get("file")
                .map(value_text)
                .context("missing file in anti_hallucination.read_before_write")?;
            let must_read = entry
                .get("must_read_first")
                .map(value_text)
                .context("missing must_read_first in anti_hallucination.read_before_write")?;
            Ok(format!("- {file} — must_read_first={must_read}"))
        })
        .collect::<Result<Vec<_>>>()
        .map(|lines| lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::markdown;
    use serde_json::json;

    #[test]
    fn defaults_and_empty_lists_match_template() -> anyhow::Result<()> {
        let rendered = markdown(&json!({}), "bd-1")?;
        assert!(rendered.starts_with("# BEAD: bd-1 — Untitled planner bead\n"));
        assert!(!rendered.contains("Boundary cases:"));
        assert!(!rendered.contains("Phase 0"));
        assert!(rendered.contains("- None specified. Add an event-driven requirement before implementation if this is not an epic."));
        assert!(rendered.contains("Original task description:\nNo task description supplied."));
        Ok(())
    }

    #[test]
    fn maps_nested_records_and_fallbacks() -> anyhow::Result<()> {
        let rendered = markdown(
            &json!({
                "title":"Build", "priority":1, "description":"Do it",
                "ears":{"event_driven":[{"trigger":"start","shall":"run"}]},
                "research":{"files":[{"path":"src/lib.rs"}],"patterns":["needle"]},
                "context":{"similar_implementations":[{"question":"why"}]},
                "tests":{"happy":["works"]},
                "implementation":{"phase_0":["inspect"]},
                "anti_hallucination":{"read_before_write":[{"file":"src/lib.rs","must_read_first":true}]}
            }),
            "bd-2",
        )?;
        assert!(rendered.contains("# BEAD: bd-2 — Build"));
        assert!(rendered.contains("- Trigger: start\n  - Shall: run"));
        assert!(rendered.contains("Files to read before writing:\n- src/lib.rs"));
        assert!(rendered.contains("1. works"));
        assert!(rendered.contains("Phase 0 — Research:\n- inspect"));
        assert!(rendered.contains("- src/lib.rs — must_read_first=true"));
        assert!(rendered.contains("Similar implementations:\n- why"));
        Ok(())
    }

    #[test]
    fn errors_on_malformed_list_and_missing_ears_member() {
        assert!(markdown(&json!({"tests":{"happy":"not-list"}}), "bd").is_err());
        assert!(markdown(&json!({"ears":{"event_driven":[{"trigger":"go"}]}}), "bd").is_err());
    }
}
